# Записи 143001–144000

[По модулям](README.md) · [Предыдущий том](symbols-0143.md) · [Следующий том](symbols-0145.md)

<a id="sym-143001"></a>

## FConcertLocalEndpoint::InternalRemoveRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 182 · function

```
void FConcertLocalEndpoint::InternalRemoveRequestHandler(const FTopLevelAssetPath & RequestMessageType)
```

Передаёт управление RequestHandlers.Remove с аргументами RequestMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает RequestHandlers.Remove(RequestMessageType)
```

<a id="sym-143002"></a>

## FConcertLocalEndpoint::InternalRemoveEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 187 · function

```
void FConcertLocalEndpoint::InternalRemoveEventHandler(const FTopLevelAssetPath & EventMessageType)
```

Передаёт управление EventHandlers.Remove с аргументами EventMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает EventHandlers.Remove(EventMessageType)
```

<a id="sym-143003"></a>

## FConcertLocalEndpoint::InternalSubscribeToEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 192 · function

```
void FConcertLocalEndpoint::InternalSubscribeToEvent(const FTopLevelAssetPath & EventMessageType)
```

AST · строки 192–198

```
194 Если (MessageEndpoint.IsValid())
196   Вызывает MessageEndpoint->Subscribe(EventMessageType, FMessageScopeRange::AtLeast(EMessageScope::Thread))
```

<a id="sym-143004"></a>

## FConcertLocalEndpoint::InternalUnsubscribeFromEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 200 · function

```
void FConcertLocalEndpoint::InternalUnsubscribeFromEvent(const FTopLevelAssetPath & EventMessageType)
```

AST · строки 200–206

```
202 Если (MessageEndpoint.IsValid())
204   Вызывает MessageEndpoint->Unsubscribe(EventMessageType)
```

<a id="sym-143005"></a>

## FConcertLocalEndpoint::InternalQueueRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 208 · function

```
void FConcertLocalEndpoint::InternalQueueRequest(const TSharedRef<IConcertRequest> & Request,const FGuid & Endpoint)
```

AST · строки 208–228

```
211 Вызывает SetMessageSendingInfo(Request)
214 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Endpoint);
215 Если (!RemoteEndpoint.IsValid())
217   Вызывает Logger.LogTimeOut(Request, Endpoint, Request->GetCreationDate())
218   Вызывает Request->TimeOut()
219   Завершает вызов без значения
223 Вызывает RemoteEndpoint->QueueMessageToSend(Request)
224 Если (RemoteEndpoint->HasReliableChannel())
226   Вызывает SendMessage(Request, RemoteEndpoint.ToSharedRef(), Request->GetCreationDate())
```

<a id="sym-143006"></a>

## FConcertLocalEndpoint::InternalQueueResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 230 · function

```
void FConcertLocalEndpoint::InternalQueueResponse(const TSharedRef<IConcertResponse> & Response,const FGuid & Endpoint)
```

AST · строки 230–247

```
233 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Endpoint);
234 Если (!RemoteEndpoint.IsValid())
237   Вызывает check(false)
238   Завершает вызов без значения
242 Вызывает RemoteEndpoint->QueueMessageToSend(Response)
243 Если (RemoteEndpoint->HasReliableChannel())
245   Вызывает SendMessage(Response, RemoteEndpoint.ToSharedRef(), Response->GetCreationDate())
```

<a id="sym-143007"></a>

## FConcertLocalEndpoint::InternalQueueEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 249 · function

```
void FConcertLocalEndpoint::InternalQueueEvent(const TSharedRef<IConcertEvent> & Event,const FGuid & Endpoint,EConcertMessageFlags Flags)
```

AST · строки 249–274

```
252 Вызывает SetMessageSendingInfo(Event)
255 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Endpoint);
256 Если (!RemoteEndpoint.IsValid())
258   Вызывает Logger.LogTimeOut(Event, Endpoint, Event->GetCreationDate())
259   Вызывает Event->TimeOut()
260   Завершает вызов без значения
264 Если (EnumHasAnyFlags(Flags, EConcertMessageFlags::ReliableOrdered))
266   Вызывает RemoteEndpoint->QueueMessageToSend(Event)
267   Если (!RemoteEndpoint->HasReliableChannel())
269     Завершает вызов без значения
273 Вызывает SendMessage(Event, RemoteEndpoint.ToSharedRef(), Event->GetCreationDate(), Flags)
```

<a id="sym-143008"></a>

## FConcertLocalEndpoint::InternalPublishEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 276 · function

```
void FConcertLocalEndpoint::InternalPublishEvent(const TSharedRef<IConcertEvent> & Event)
```

AST · строки 276–283

```
279 Вызывает SetMessageSendingInfo(Event)
282 Вызывает PublishMessage(Event)
```

<a id="sym-143009"></a>

## FConcertLocalEndpoint::CreateRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 285 · function

```
FConcertRemoteEndpointRef FConcertLocalEndpoint::CreateRemoteEndpoint(const FConcertEndpointContext & InEndpointContext,const FDateTime & InLastReceivedMessageTime,const FMessageAddress & InRemoteAddress)
```

AST · строки 285–313

```
287 Объявляет — const uint16 NewRemoteEndpointChannelId = NextReliableChannelId++;
288 Если (NextReliableChannelId == FConcertMessageData::UnreliableChannelId)
290   Операция — ++NextReliableChannelId
293 Объявляет — const FTimespan RemoteTimeoutspan(0, 0, Settings.RemoteEndpointTimeoutSeconds);
296 Объявляет — FConcertRemoteEndpointRef NewRemoteEndpoint = MakeShared<FConcertRemoteEndpoint, ESPMode::ThreadSafe>(InEndpointContext, NewRemoteEndpointChannelId, InLastReceivedMessageTime, RemoteTimeoutspan, InRemoteAddress, Logger.GetLogger());
298 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
299 Вызывает RemoteEndpoints.Add(InEndpointContext.EndpointId, NewRemoteEndpoint)
303 Объявляет — FScopeLock RemoteAddressesLock(&RemoteAddressesCS);
304 Вызывает RemoteAddresses.Add(InRemoteAddress)
307 Вызывает NewRemoteEndpoint->OnConcertMessageAcknowledgementReceived().AddLambda( [this](const FConcertEndpointContext& Context, const TSharedRef<IConcertMessage>& AckedMessage, const FConcertMessageContext& AckMessageContext) { OnConcertMessageAcknowledgementReceivedDelegate.Broadcast(GetEndpointContext(), Context, AckedMessage, AckMessageContext); })
312 Возвращает NewRemoteEndpoint
```

<a id="sym-143010"></a>

## FConcertLocalEndpoint::CreateRemoteEndpoint::__anon3a281d890202

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 309 · function

```
FConcertLocalEndpoint::CreateRemoteEndpoint::__anon3a281d890202(const FConcertEndpointContext& Context, const TSharedRef<IConcertMessage>& AckedMessage, const FConcertMessageContext& AckMessageContext)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [this]
310 Вызывает OnConcertMessageAcknowledgementReceivedDelegate.Broadcast(GetEndpointContext(), Context, AckedMessage, AckMessageContext)
```

<a id="sym-143011"></a>

## FConcertLocalEndpoint::FindRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 315 · function

```
FConcertRemoteEndpointPtr FConcertLocalEndpoint::FindRemoteEndpoint(const FGuid & InEndpointId) const
```

AST · строки 315–319

```
317 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
318 Возвращает RemoteEndpoints.FindRef(InEndpointId)
```

<a id="sym-143012"></a>

## FConcertLocalEndpoint::FindRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 321 · function

```
FConcertRemoteEndpointPtr FConcertLocalEndpoint::FindRemoteEndpoint(const FMessageAddress & InAddress) const
```

AST · строки 321–332

```
323 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
324 Перебор — for (const auto& RemoteEndpointPair : RemoteEndpoints)
326   Если (RemoteEndpointPair.Value->GetAddress() == InAddress)
328     Возвращает RemoteEndpointPair.Value
331 Возвращает nullptr
```

<a id="sym-143013"></a>

## FConcertLocalEndpoint::RemoveRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 334 · function

```
void FConcertLocalEndpoint::RemoveRemoteEndpoint(const FMessageAddress & EndpointAddress)
```

AST · строки 334–357

```
336 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
338 Объявляет — TArray<FConcertRemoteEndpointPtr> Endpoints;
339 Вызывает RemoteEndpoints.GenerateValueArray(Endpoints)
341 Перебор — for (FConcertRemoteEndpointPtr RemoteEndpoint : Endpoints)
343   Если (RemoteEndpoint->GetAddress() == EndpointAddress)
345     Объявляет — const FGuid& EndpointId = RemoteEndpoint->GetEndpointContext().EndpointId;
347     Вызывает PendingRemoteEndpointConnectionChangedEvents.Add(MakeTuple(RemoteEndpoint->GetEndpointContext(), EConcertRemoteEndpointConnection::ClosedRemotely))
348     Вызывает Logger.LogRemoteEndpointClosure(EndpointId, FDateTime::UtcNow())
349     Вызывает RemoteEndpoints.Remove(EndpointId)
351     Объявляет — FScopeLock RemoteAddressesLock(&RemoteAddressesCS);
352     Вызывает RemoteAddresses.Remove(EndpointAddress)
354     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-143014"></a>

## FConcertLocalEndpoint::HandleTick

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 359 · function

```
bool FConcertLocalEndpoint::HandleTick(float DeltaTime)
```

AST · строки 359–404

```
361 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertLocalEndpoint)
362 Вызывает SCOPED_CONCERT_TRACE(FConcertLocalEndpoint_HandleTick)
367 Если (!FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread))
369   Вызывает DECLARE_CYCLE_STAT(TEXT("FConcertLocalEndpoint.HandleTick"), STAT_FConcertLocalEndpoint_HandleTick, STATGROUP_TaskGraphTasks)
370   Объявляет — FGraphEventRef FenceHandle = FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(FSimpleDelegateGraphTask::FDelegate(), GET_STATID(STAT_FConcertLocalEndpoint_HandleTick), nullptr, ENamedThreads::GameThread);
371   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(FenceHandle, ENamedThreads::GameThread)
374 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
375 Вызывает HandleInboundMessages(UtcNow)
377 Вызывает ProcessQueuedReceivedMessages(UtcNow)
378 Вызывает TimeoutRemoteEndpoints(UtcNow)
380 Объявляет — TArray<FConcertRemoteEndpointPtr> RemoteEndpointArray;
382 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
383 Вызывает RemoteEndpoints.GenerateValueArray(RemoteEndpointArray)
386 Вызывает PurgeOldReceivedMessages(RemoteEndpointArray, UtcNow)
387 Вызывает SendAcks(RemoteEndpointArray, UtcNow)
388 Вызывает ResendPendingMessages(RemoteEndpointArray, UtcNow)
390 Если (!KeepAliveRunnable->IsRunning())
392   Вызывает SendKeepAlives(UtcNow)
395 Перебор — for (const auto& PendingRemoteEndpointConnectionChangedEvent : PendingRemoteEndpointConnectionChangedEvents)
397   Вызывает OnRemoteEndpointConnectionChangedDelegate.Broadcast(PendingRemoteEndpointConnectionChangedEvent.Get<0>(), PendingRemoteEndpointConnectionChangedEvent.Get<1>())
399 Вызывает PendingRemoteEndpointConnectionChangedEvents.Reset()
401 Вызывает Logger.FlushLog()
403 Возвращает true
```

<a id="sym-143015"></a>

## FConcertLocalEndpoint::QueueAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 406 · function

```
void FConcertLocalEndpoint::QueueAck(const FConcertMessageContext & ConcertContext)
```

AST · строки 406–417

```
409 Если (ConcertContext.Message->IsReliable())
411   Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(ConcertContext.SenderConcertEndpointId);
412   Если (RemoteEndpoint.IsValid())
414     Вызывает RemoteEndpoint->QueueAcknowledgmentToSend(ConcertContext.Message->MessageId)
```

<a id="sym-143016"></a>

## FConcertLocalEndpoint::SendAcks

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 419 · function

```
void FConcertLocalEndpoint::SendAcks(const TArray<FConcertRemoteEndpointPtr> & InRemoteEndpoints,const FDateTime & UtcNow)
```

AST · строки 419–430

```
421 Перебор — for (const auto& RemoteEndpoint : InRemoteEndpoints)
423   Вызывает check(RemoteEndpoint.IsValid())
424   Объявляет — TOptional<FGuid> NextAcknowledgmentToSend = RemoteEndpoint->GetNextAcknowledgmentToSend();
425   Если (NextAcknowledgmentToSend.IsSet())
427     Вызывает SendAck(NextAcknowledgmentToSend.GetValue(), RemoteEndpoint.ToSharedRef(), UtcNow)
```

<a id="sym-143017"></a>

## FConcertLocalEndpoint::SendAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 432 · function

```
void FConcertLocalEndpoint::SendAck(const FGuid & AcknowledgmentToSend,const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

AST · строки 432–458

```
434 Если (!MessageEndpoint.IsValid())
436   Завершает вызов без значения
439 Объявляет — FConcertAckData* Ack = FMessageEndpoint::MakeMessage<FConcertAckData>();
440 Записывает в Ack->ConcertEndpointId значение EndpointContext.EndpointId
441 Записывает в Ack->MessageId значение FGuid::NewGuid()
442 Записывает в Ack->AckSendTimeTicks значение UtcNow.GetTicks()
443 Записывает в Ack->SourceMessageId значение AcknowledgmentToSend
446 Вызывает RemoteEndpoint->SetLastSentMessageTime(UtcNow)
448 Вызывает Logger.LogSendAck(*Ack, RemoteEndpoint->GetEndpointContext().EndpointId)
450 Вызывает MessageEndpoint->Send( Ack, // Should be deleted by MessageBus EMessageFlags::Reliable, nullptr, // No Attachment TArrayBuilder<FMessageAddress>().Add(RemoteEndpoint->GetAddress()), FTimespan::Zero(), // No Delay FDateTime::MaxValue() // No Expiration )
```

<a id="sym-143018"></a>

## FConcertLocalEndpoint::SendEndpointClosed

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 460 · function

```
void FConcertLocalEndpoint::SendEndpointClosed(const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

AST · строки 460–484

```
462 Если (!MessageEndpoint.IsValid())
464   Завершает вызов без значения
467 Объявляет — FConcertEndpointClosedData* EndpointClosed = FMessageEndpoint::MakeMessage<FConcertEndpointClosedData>();
468 Записывает в EndpointClosed->ConcertEndpointId значение EndpointContext.EndpointId
469 Записывает в EndpointClosed->MessageId значение FGuid::NewGuid()
472 Вызывает RemoteEndpoint->SetLastSentMessageTime(UtcNow)
474 Вызывает Logger.LogSendEndpointClosed(*EndpointClosed, RemoteEndpoint->GetEndpointContext().EndpointId, UtcNow)
476 Вызывает MessageEndpoint->Send( EndpointClosed, // Should be deleted by MessageBus EMessageFlags::None, nullptr, // No Attachment TArrayBuilder<FMessageAddress>().Add(RemoteEndpoint->GetAddress()), FTimespan::Zero(), // No Delay FDateTime::MaxValue() // No Expiration )
```

<a id="sym-143019"></a>

## FConcertLocalEndpoint::PublishMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 486 · function

```
void FConcertLocalEndpoint::PublishMessage(const TSharedRef<IConcertMessage> & Message)
```

AST · строки 486–502

```
488 Если (!MessageEndpoint.IsValid())
491   Завершает вызов без значения
494 Вызывает Logger.LogPublish(Message)
495 Вызывает MessageEndpoint->Publish( Message->ConstructMessage(), Message->GetMessageType(), EMessageScope::Network, FTimespan::Zero(), // No Delay FDateTime::MaxValue() // No Expiration )
```

<a id="sym-143020"></a>

## FConcertLocalEndpoint::SendMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 504 · function

```
void FConcertLocalEndpoint::SendMessage(const TSharedRef<IConcertMessage> & Message,const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow,EConcertMessageFlags Flags)
```

AST · строки 504–527

```
506 Если (!MessageEndpoint.IsValid())
509   Завершает вызов без значения
512 Вызывает SCOPED_CONCERT_TRACE(FConcertLocalEndpoint_SendMessage)
514 Вызывает RemoteEndpoint->SetLastSentMessageTime(UtcNow)
516 Вызывает Logger.LogSend(Message, RemoteEndpoint->GetEndpointContext().EndpointId)
517 Вызывает MessageEndpoint->Send( Message->ConstructMessage(), // Should be deleted by MessageBus Message->GetMessageType(), Message->IsReliable() ? EMessageFlags::Reliable : EMessageFlags::None, Message->GetAnnotations(), nullptr, // No Attachment TArrayBuilder<FMessageAddress>().Add(RemoteEndpoint->GetAddress()), FTimespan::Zero(), // No Delay FDateTime::MaxValue() // No Expiration )
```

<a id="sym-143021"></a>

## FConcertLocalEndpoint::HandleInboundMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 529 · function

```
void FConcertLocalEndpoint::HandleInboundMessages(const FDateTime & UtcNow)
```

AST · строки 529–563

```
531 Объявляет — TSharedPtr<IMessageContext, ESPMode::ThreadSafe> InContext;
532 Цикл с условием — while(InboundMessages.Dequeue(InContext))
534   Объявляет — const TSharedRef<IMessageContext, ESPMode::ThreadSafe> Context = InContext.ToSharedRef();
535   Объявляет — const UScriptStruct* MessageTypeInfo = Context->GetMessageTypeInfo().Get();
538   Объявляет — const FConcertMessageData* Message = (const FConcertMessageData*)Context->GetMessage();
539   Объявляет — const FConcertMessageContext ConcertContext(Message->ConcertEndpointId, UtcNow, Message, MessageTypeInfo, Context->GetAnnotations());
540   Вызывает Logger.LogMessageReceived(ConcertContext, EndpointContext.EndpointId)
543   Если (MessageTypeInfo->IsChildOf(FConcertEndpointDiscoveryEvent::StaticStruct()))
545     Вызывает ProcessEndpointDiscovery(ConcertContext, Context->GetSender())
548   Если (MessageTypeInfo->IsChildOf(FConcertSendResendPending::StaticStruct()))
550     Вызывает ForcePendingResend()
551     Переходит к следующей итерации — continue;
555   Если (MessageTypeInfo->IsChildOf(FConcertReliableHandshakeData::StaticStruct()))
557     Вызывает ProcessReliableHandshake(ConcertContext)
558     Переходит к следующей итерации — continue;
561   Вызывает QueueReceivedMessage(ConcertContext)
```

<a id="sym-143022"></a>

## FConcertLocalEndpoint::ForcePendingResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 565 · function

```
void FConcertLocalEndpoint::ForcePendingResend()
```

AST · строки 565–574

```
567 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
568 Цикл — for (auto It = RemoteEndpoints.CreateIterator(); It; ++It)
570   Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = It->Value;
571   Вызывает check(RemoteEndpoint.IsValid())
572   Вызывает RemoteEndpoint->MarkForResend()
```

<a id="sym-143023"></a>

## FConcertLocalEndpoint::ProcessKeepAliveMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 576 · function

```
void FConcertLocalEndpoint::ProcessKeepAliveMessage(const TSharedPtr<IMessageContext,ESPMode::ThreadSafe> & Context,const FDateTime & UtcNow)
```

AST · строки 576–583

```
578 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Context->GetSender());
579 Если (RemoteEndpoint)
581   Вызывает RemoteEndpoint->UpdateLastMessageReceivedTime(UtcNow)
```

<a id="sym-143024"></a>

## FConcertLocalEndpoint::InternalHandleMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 585 · function

```
void FConcertLocalEndpoint::InternalHandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 585–611

```
587 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertLocalEndpoint)
588 Вызывает SCOPED_CONCERT_TRACE(FConcertLocalEndpoint_InternalHandleMessage)
589 Объявляет — const UScriptStruct* MessageTypeInfo = Context->GetMessageTypeInfo().Get();
591 Если (!MessageTypeInfo)
594   Завершает вызов без значения
597 Если (!MessageTypeInfo->IsChildOf(FConcertMessageData::StaticStruct()))
600   Завершает вызов без значения
603 Объявляет — TSharedPtr<IMessageContext, ESPMode::ThreadSafe> ContextPtr(Context);
604 Если (MessageTypeInfo->IsChildOf(FConcertKeepAlive::StaticStruct()))
606   Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
607   Вызывает ProcessKeepAliveMessage(Context, UtcNow)
610 Вызывает InboundMessages.Enqueue(MoveTemp(ContextPtr))
```

<a id="sym-143025"></a>

## FConcertLocalEndpoint::InternalHandleBusNotification

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 613 · function

```
void FConcertLocalEndpoint::InternalHandleBusNotification(const FMessageBusNotification & Notification)
```

AST · строки 613–634

```
615 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Notification.RegistrationAddress);
616 Если (RemoteEndpoint.IsValid())
618   Вызывает RemoteEndpoint->ForwardBusNotification(Notification.NotificationType)
621 Если (Notification.NotificationType == EMessageBusNotification::Unregistered)
624   Объявляет — FScopeLock RemoteAddressesLock(&RemoteAddressesCS);
626   Если (!RemoteAddresses.Contains(Notification.RegistrationAddress))
628     Завершает вызов без значения
632   Вызывает RemoveRemoteEndpoint(Notification.RegistrationAddress)
```

<a id="sym-143026"></a>

## FConcertLocalEndpoint::ProcessEndpointDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 636 · function

```
void FConcertLocalEndpoint::ProcessEndpointDiscovery(const FConcertMessageContext & ConcertContext,const FMessageAddress & InRemoteAddress)
```

AST · строки 636–677

```
639 Объявляет — const FConcertEndpointDiscoveryEvent* Message = ConcertContext.GetMessage<FConcertEndpointDiscoveryEvent>();
641 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Message->ConcertEndpointId);
642 Если (!RemoteEndpoint.IsValid())
644   Объявляет — FConcertRemoteEndpointRef NewRemoteEndpoint = CreateRemoteEndpoint(FConcertEndpointContext{ Message->ConcertEndpointId, EndpointContext.EndpointFriendlyName }, ConcertContext.UtcNow, InRemoteAddress);
645   Вызывает Logger.LogRemoteEndpointDiscovery(ConcertContext, EndpointContext.EndpointId)
646   Вызывает PendingRemoteEndpointConnectionChangedEvents.Add(MakeTuple(NewRemoteEndpoint->GetEndpointContext(), EConcertRemoteEndpointConnection::Discovered))
649   Если (MessageEndpoint.IsValid())
651     Объявляет — FConcertReliableHandshakeData* InitialHandshake = FMessageEndpoint::MakeMessage<FConcertReliableHandshakeData>();
652     Записывает в InitialHandshake->ConcertEndpointId значение EndpointContext.EndpointId
653     Записывает в InitialHandshake->MessageId значение FGuid::NewGuid()
654     Записывает в InitialHandshake->EndpointTimeoutTick значение FTimespan(0, 0, Settings.RemoteEndpointTimeoutSeconds).GetTicks()
655     Вызывает NewRemoteEndpoint->FillReliableHandshakeResponse(EConcertReliableHandshakeState::Negotiate, *InitialHandshake)
657     Вызывает Logger.LogSendReliableHandshake(*InitialHandshake, Message->ConcertEndpointId, ConcertContext.UtcNow)
660     Вызывает NewRemoteEndpoint->SetLastSentMessageTime(ConcertContext.UtcNow)
662     Вызывает MessageEndpoint->Send( InitialHandshake, // Should be deleted by MessageBus EMessageFlags::Reliable, nullptr, // No Attachment TArrayBuilder<FMessageAddress>().Add(NewRemoteEndpoint->GetAddress()), FTimespan::Zero(), // No Delay FDateTime::MaxValue() // No Expiration )
672 Иначе
675   Вызывает RemoteEndpoint->UpdateLastMessageReceivedTime(ConcertContext.UtcNow)
```

<a id="sym-143027"></a>

## FConcertLocalEndpoint::ProcessReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 679 · function

```
void FConcertLocalEndpoint::ProcessReliableHandshake(const FConcertMessageContext & ConcertContext)
```

AST · строки 679–717

```
681 Вызывает SCOPED_CONCERT_TRACE(FConcertLocalEndpoint_ProcessReliableHandshake)
682 Объявляет — const FConcertReliableHandshakeData* Message = ConcertContext.GetMessage<FConcertReliableHandshakeData>();
685 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Message->ConcertEndpointId);
686 Вызывает check(RemoteEndpoint.IsValid())
688 Вызывает Logger.LogReceiveReliableHandshake(*Message, EndpointContext.EndpointId, ConcertContext.UtcNow)
690 Объявляет — FConcertReliableHandshakeData* HandshakeResponse = FMessageEndpoint::MakeMessage<FConcertReliableHandshakeData>();
691 Записывает в HandshakeResponse->ConcertEndpointId значение EndpointContext.EndpointId
692 Записывает в HandshakeResponse->MessageId значение FGuid::NewGuid()
693 Записывает в HandshakeResponse->EndpointTimeoutTick значение FTimespan(0, 0, Settings.RemoteEndpointTimeoutSeconds).GetTicks()
694 Если (!RemoteEndpoint->HandleReliableHandshake(*Message, *HandshakeResponse) || !MessageEndpoint.IsValid())
696   Вызывает HandshakeResponse->~FConcertReliableHandshakeData()
697   Вызывает FMemory::Free(HandshakeResponse)
698   Завершает вызов без значения
701 Вызывает Logger.LogSendReliableHandshake(*HandshakeResponse, Message->ConcertEndpointId, ConcertContext.UtcNow)
704 Вызывает RemoteEndpoint->SetLastSentMessageTime(ConcertContext.UtcNow)
706 Вызывает MessageEndpoint->Send( HandshakeResponse, // Should be deleted by MessageBus EMessageFlags::Reliable, nullptr, // No Attachment TArrayBuilder<FMessageAddress>().Add(RemoteEndpoint->GetAddress()), FTimespan::Zero(), // No Delay FDateTime::MaxValue() // No Expiration )
716 Вызывает SendPendingMessages(RemoteEndpoint.ToSharedRef(), ConcertContext.UtcNow)
```

<a id="sym-143028"></a>

## FConcertLocalEndpoint::HandleMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 719 · function

```
void FConcertLocalEndpoint::HandleMessage(const FConcertMessageContext & ConcertContext)
```

AST · строки 719–743

```
721 Вызывает checkf(!bIsHandlingMessage, TEXT("Re-entrant call to HandleMessage!"))
722 Объявляет — TGuardValue<bool> SetIsHandlingMessage(bIsHandlingMessage, true);
725 Вызывает QueueAck(ConcertContext)
727 Если (ConcertContext.MessageType->IsChildOf(FConcertEventData::StaticStruct()))
729   Вызывает ProcessEvent(ConcertContext)
731 Иначе
731   Если (ConcertContext.MessageType->IsChildOf(FConcertRequestData::StaticStruct()))
733     Вызывает ProcessRequest(ConcertContext)
735   Иначе
735     Если (ConcertContext.MessageType->IsChildOf(FConcertResponseData::StaticStruct()))
737       Вызывает ProcessResponse(ConcertContext)
739     Иначе
739       Если (ConcertContext.MessageType->IsChildOf(FConcertAckData::StaticStruct()))
741         Вызывает ProcessAck(ConcertContext)
```

<a id="sym-143029"></a>

## FConcertLocalEndpoint::ProcessEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 745 · function

```
void FConcertLocalEndpoint::ProcessEvent(const FConcertMessageContext & ConcertContext)
```

AST · строки 745–761

```
747 Объявляет — const FConcertEventData* Event = ConcertContext.GetMessage<FConcertEventData>();
748 Объявляет — const FTopLevelAssetPath EventType = ConcertContext.MessageType->GetStructPathName();
750 Вызывает Logger.LogProcessEvent(ConcertContext, EndpointContext.EndpointId)
751 Объявляет — TSharedPtr<IConcertEventHandler> Handler = EventHandlers.FindRef(EventType);
752 Если (Handler.IsValid())
755   Вызывает Handler->HandleEvent(ConcertContext)
757 Иначе
```

<a id="sym-143030"></a>

## FConcertLocalEndpoint::ProcessRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 763 · function

```
void FConcertLocalEndpoint::ProcessRequest(const FConcertMessageContext & ConcertContext)
```

AST · строки 763–791

```
765 Объявляет — const FConcertRequestData* Request = ConcertContext.GetMessage<FConcertRequestData>();
766 Объявляет — const FTopLevelAssetPath RequestType = ConcertContext.MessageType->GetStructPathName();
769 Объявляет — auto DispatchResponse = [this, RequestMessageId = ConcertContext.Message->MessageId, ResponseDestinationEndpointId = Request->ConcertEndpointId](TSharedPtr<IConcertResponse> Response) { // if we didn't generate a response we had no handler for the request send generic unknown request response if (!Response.IsValid()) { Response = MakeShared<TConcertResponse<FConcertResponseData>>(FConcertResponseData(EConcertResponseCode::UnknownRequest)); } SetResponseSendingInfo(Response.ToSharedRef(), RequestMessageId); InternalQueueResponse(Response.ToSharedRef(), ResponseDestinationEndpointId); };
781 Вызывает Logger.LogProcessRequest(ConcertContext, EndpointContext.EndpointId)
782 Объявляет — TSharedPtr<IConcertRequestHandler> Handler = RequestHandlers.FindRef(RequestType);
783 Если (Handler.IsValid())
785   Вызывает Handler->HandleRequest(ConcertContext).Next(MoveTemp(DispatchResponse))
787 Иначе
789   Вызывает DispatchResponse(nullptr)
```

<a id="sym-143031"></a>

## FConcertLocalEndpoint::ProcessRequest::__anon3a281d890302

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 770 · function

```
FConcertLocalEndpoint::ProcessRequest::__anon3a281d890302(TSharedPtr<IConcertResponse> Response)
```

Лямбда AST · строки 770–779

```
769 Захват лямбды — [this, RequestMessageId = ConcertContext.Message->MessageId, ResponseDestinationEndpointId = Request->ConcertEndpointId]
772 Если (!Response.IsValid())
774   Записывает в Response значение MakeShared<TConcertResponse<FConcertResponseData>>(FConcertResponseData(EConcertResponseCode::UnknownRequest))
777 Вызывает SetResponseSendingInfo(Response.ToSharedRef(), RequestMessageId)
778 Вызывает InternalQueueResponse(Response.ToSharedRef(), ResponseDestinationEndpointId)
```

<a id="sym-143032"></a>

## FConcertLocalEndpoint::ProcessResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 793 · function

```
void FConcertLocalEndpoint::ProcessResponse(const FConcertMessageContext & ConcertContext)
```

AST · строки 793–806

```
796 Объявляет — const FConcertResponseData* Response = ConcertContext.GetMessage<FConcertResponseData>();
798 Вызывает Logger.LogProcessResponse(ConcertContext, EndpointContext.EndpointId)
801 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Response->ConcertEndpointId);
802 Если (RemoteEndpoint.IsValid())
804   Вызывает RemoteEndpoint->HandleResponse(ConcertContext)
```

<a id="sym-143033"></a>

## FConcertLocalEndpoint::ProcessAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 808 · function

```
void FConcertLocalEndpoint::ProcessAck(const FConcertMessageContext & ConcertContext)
```

AST · строки 808–818

```
810 Вызывает Logger.LogProcessAck(ConcertContext, EndpointContext.EndpointId)
813 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(ConcertContext.SenderConcertEndpointId);
814 Если (RemoteEndpoint.IsValid())
816   Вызывает RemoteEndpoint->HandleAcknowledgement(ConcertContext)
```

<a id="sym-143034"></a>

## FConcertLocalEndpoint::QueueReceivedMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 820 · function

```
void FConcertLocalEndpoint::QueueReceivedMessage(const FConcertMessageContext & ConcertContext)
```

AST · строки 820–834

```
822 Объявляет — const FConcertMessageData* Message = ConcertContext.GetMessage<FConcertMessageData>();
825 Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(Message->ConcertEndpointId);
826 Если (!RemoteEndpoint.IsValid())
828   Вызывает Logger.LogMessageDiscarded(ConcertContext, EndpointContext.EndpointId, IConcertTransportLogger::EMessageDiscardedReason::UnknownEndpoint)
829   Завершает вызов без значения
833 Вызывает RemoteEndpoint->QueueMessageToReceive(ConcertContext)
```

<a id="sym-143035"></a>

## FConcertLocalEndpoint::SendPendingMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 836 · function

```
void FConcertLocalEndpoint::SendPendingMessages(const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

AST · строки 836–846

```
838 Перебор — for (const TSharedPtr<IConcertMessage>& PendingMessage : RemoteEndpoint->GetPendingMessages())
840   Если (PendingMessage->GetState() == EConcertMessageState::Pending)
842     Вызывает SendMessage(PendingMessage.ToSharedRef(), RemoteEndpoint, UtcNow)
845 Вызывает RemoteEndpoint->ClearPendingResend()
```

<a id="sym-143036"></a>

## FConcertLocalEndpoint::SendKeepAlive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 848 · function

```
void FConcertLocalEndpoint::SendKeepAlive(const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

AST · строки 848–871

```
850 Если (!MessageEndpoint.IsValid())
852   Завершает вызов без значения
855 Объявляет — FConcertKeepAlive* KeepAlive = new FConcertKeepAlive();
856 Записывает в KeepAlive->ConcertEndpointId значение EndpointContext.EndpointId
857 Записывает в KeepAlive->MessageId значение FGuid::NewGuid()
860 Вызывает RemoteEndpoint->SetLastSentMessageTime(UtcNow)
862 Если (RemoteEndpoint->IsRegistered())
864   Вызывает MessageEndpoint->Send<FConcertKeepAlive>(KeepAlive, RemoteEndpoint->GetAddress())
867 Иначе
869   Вызывает MessageEndpoint->Publish<FConcertKeepAlive>(KeepAlive)
```

<a id="sym-143037"></a>

## FConcertLocalEndpoint::SendKeepAlives

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 873 · function

```
void FConcertLocalEndpoint::SendKeepAlives(const FDateTime & UtcNow)
```

AST · строки 873–890

```
875 Вызывает SCOPED_CONCERT_TRACE(FConcertLocalEndpoint_SendKeepAlives)
876 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
878 Перебор — for (const auto& RemoteEndpointPair : RemoteEndpoints)
880   Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = RemoteEndpointPair.Value;
881   Вызывает check(RemoteEndpoint.IsValid())
884   Объявляет — FTimespan KeepAliveSpan = RemoteEndpoint->GetEndpointTimeoutSpan().IsZero() ? FTimespan(0, 0, 10) : RemoteEndpoint->GetEndpointTimeoutSpan() * 0.25f;
885   Если (RemoteEndpoint->GetLastSentMessageTime() + KeepAliveSpan <= UtcNow)
887     Вызывает SendKeepAlive(RemoteEndpoint.ToSharedRef(), UtcNow)
```

<a id="sym-143038"></a>

## FConcertLocalEndpoint::TimeoutRemoteEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 892 · function

```
void FConcertLocalEndpoint::TimeoutRemoteEndpoints(const FDateTime & UtcNow)
```

AST · строки 892–921

```
894 Объявляет — const FTimespan RemoteEndpointTimeoutSpan = FTimespan(0, 0, Settings.RemoteEndpointTimeoutSeconds);
896 Если (!RemoteEndpointTimeoutSpan.IsZero())
898   Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
900   Цикл — for (auto It = RemoteEndpoints.CreateIterator(); It; ++It)
902     Объявляет — const FGuid EndpointId = It->Key;
903     Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = It->Value;
904     Вызывает check(RemoteEndpoint.IsValid())
905     Если (RemoteEndpoint->GetLastReceivedMessageTime() + RemoteEndpointTimeoutSpan <= UtcNow)
907       Вызывает PendingRemoteEndpointConnectionChangedEvents.Add(MakeTuple(RemoteEndpoint->GetEndpointContext(), EConcertRemoteEndpointConnection::TimedOut))
908       Вызывает Logger.LogRemoteEndpointTimeOut(EndpointId, UtcNow)
909       Вызывает SendEndpointClosed(RemoteEndpoint.ToSharedRef(), UtcNow)
912       Объявляет — FScopeLock RemoteAddressesLock(&RemoteAddressesCS);
913       Вызывает RemoteAddresses.Remove(RemoteEndpoint->GetAddress())
916       Вызывает It.RemoveCurrent()
917       Переходит к следующей итерации — continue;
```

<a id="sym-143039"></a>

## FConcertLocalEndpoint::ProcessQueuedReceivedMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 923 · function

```
void FConcertLocalEndpoint::ProcessQueuedReceivedMessages(const FDateTime & UtcNow)
```

AST · строки 923–965

```
925 Если (bIsHandlingMessage)
927   Завершает вызов без значения
930 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
932 Цикл — for (auto It = RemoteEndpoints.CreateIterator(); It; ++It)
934   Объявляет — const FGuid EndpointId = It->Key;
935   Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = It->Value;
937   Вызывает check(RemoteEndpoint.IsValid())
939   Объявляет — bool bEndpointClosedRemotely = false;
940   Цикл — for (;;)
942     Объявляет — TSharedPtr<FConcertMessageCapturedContext> QueuedMessage = RemoteEndpoint->GetNextMessageToReceive(UtcNow);
943     Если (!QueuedMessage.IsValid())
945       Выходит из ближайшего цикла или switch — break;
948     Если (QueuedMessage->CapturedContext.MessageType->IsChildOf(FConcertEndpointClosedData::StaticStruct()))
950       Записывает в bEndpointClosedRemotely значение true
951       Выходит из ближайшего цикла или switch — break;
954     Вызывает HandleMessage(QueuedMessage->CapturedContext)
957   Если (bEndpointClosedRemotely)
959     Вызывает PendingRemoteEndpointConnectionChangedEvents.Add(MakeTuple(RemoteEndpoint->GetEndpointContext(), EConcertRemoteEndpointConnection::ClosedRemotely))
960     Вызывает Logger.LogRemoteEndpointClosure(EndpointId, UtcNow)
961     Вызывает It.RemoveCurrent()
962     Переходит к следующей итерации — continue;
```

<a id="sym-143040"></a>

## FConcertLocalEndpoint::PurgeOldReceivedMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 967 · function

```
void FConcertLocalEndpoint::PurgeOldReceivedMessages(const TArray<FConcertRemoteEndpointPtr> & InRemoteEndpoints,const FDateTime & UtcNow)
```

AST · строки 967–975

```
969 Объявляет — const FTimespan PurgeProcessedMessageSpan = FTimespan(0, 0, Settings.PurgeProcessedMessageDelaySeconds);
970 Перебор — for (const auto& RemoteEndpoint : InRemoteEndpoints)
972   Вызывает check(RemoteEndpoint.IsValid())
973   Вызывает RemoteEndpoint->PurgeOldReceivedMessages(UtcNow, PurgeProcessedMessageSpan)
```

<a id="sym-143041"></a>

## FConcertLocalEndpoint::ResendPendingMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 977 · function

```
void FConcertLocalEndpoint::ResendPendingMessages(const TArray<FConcertRemoteEndpointPtr> & InRemoteEndpoints,const FDateTime & UtcNow)
```

AST · строки 977–986

```
979 Перебор — for (const FConcertRemoteEndpointPtr& RemoteEndpoint : InRemoteEndpoints)
981   Если (RemoteEndpoint->IsPendingResend())
983     Вызывает SendPendingMessages(RemoteEndpoint.ToSharedRef(), UtcNow)
```

<a id="sym-143042"></a>

## FConcertLocalEndpoint::FConcertLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 30 · prototype

```
FConcertLocalEndpoint::FConcertLocalEndpoint(const FString & InEndpointFriendlyName,const FConcertEndpointSettings & InEndpointSettings,const FConcertTransportLoggerFactory & InLogFactory)
```

[Разбор связанной реализации](symbols-0143.md#sym-142991)

<a id="sym-143043"></a>

## FConcertLocalEndpoint::~FConcertLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 31 · prototype

```
FConcertLocalEndpoint::~FConcertLocalEndpoint()
```

[Разбор связанной реализации](symbols-0143.md#sym-142992)

<a id="sym-143044"></a>

## FConcertLocalEndpoint::GetEndpointContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 33 · prototype

```
const FConcertEndpointContext & FConcertLocalEndpoint::GetEndpointContext() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142993)

<a id="sym-143045"></a>

## FConcertLocalEndpoint::GetRemoteEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 34 · prototype

```
TArray<FConcertEndpointContext> FConcertLocalEndpoint::GetRemoteEndpoints() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142994)

<a id="sym-143046"></a>

## FConcertLocalEndpoint::GetRemoteAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 35 · prototype

```
FMessageAddress FConcertLocalEndpoint::GetRemoteAddress(const FGuid & ConcertEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142996)

<a id="sym-143047"></a>

## FConcertLocalEndpoint::OnRemoteEndpointConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 37 · prototype

```
FOnConcertRemoteEndpointConnectionChanged & FConcertLocalEndpoint::OnRemoteEndpointConnectionChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142997)

<a id="sym-143048"></a>

## FConcertLocalEndpoint::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 38 · prototype

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & FConcertLocalEndpoint::OnConcertMessageAcknowledgementReceived()
```

[Разбор связанной реализации](symbols-0143.md#sym-142998)

<a id="sym-143049"></a>

## FConcertLocalEndpoint::InternalAddRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 41 · prototype

```
void FConcertLocalEndpoint::InternalAddRequestHandler(const FTopLevelAssetPath & RequestMessageType,const TSharedRef<IConcertRequestHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142999)

<a id="sym-143050"></a>

## FConcertLocalEndpoint::InternalAddEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 42 · prototype

```
void FConcertLocalEndpoint::InternalAddEventHandler(const FTopLevelAssetPath & EventMessageType,const TSharedRef<IConcertEventHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-143000)

<a id="sym-143051"></a>

## FConcertLocalEndpoint::InternalRemoveRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 44 · prototype

```
void FConcertLocalEndpoint::InternalRemoveRequestHandler(const FTopLevelAssetPath & RequestMessageType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143001)

<a id="sym-143052"></a>

## FConcertLocalEndpoint::InternalRemoveEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 45 · prototype

```
void FConcertLocalEndpoint::InternalRemoveEventHandler(const FTopLevelAssetPath & EventMessageType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143002)

<a id="sym-143053"></a>

## FConcertLocalEndpoint::InternalSubscribeToEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 47 · prototype

```
void FConcertLocalEndpoint::InternalSubscribeToEvent(const FTopLevelAssetPath & EventMessageType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143003)

<a id="sym-143054"></a>

## FConcertLocalEndpoint::InternalUnsubscribeFromEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 48 · prototype

```
void FConcertLocalEndpoint::InternalUnsubscribeFromEvent(const FTopLevelAssetPath & EventMessageType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143004)

<a id="sym-143055"></a>

## FConcertLocalEndpoint::InternalQueueRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 50 · prototype

```
void FConcertLocalEndpoint::InternalQueueRequest(const TSharedRef<IConcertRequest> & Request,const FGuid & Endpoint)
```

[Разбор связанной реализации](symbols-0144.md#sym-143005)

<a id="sym-143056"></a>

## FConcertLocalEndpoint::InternalQueueResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 51 · prototype

```
void FConcertLocalEndpoint::InternalQueueResponse(const TSharedRef<IConcertResponse> & Response,const FGuid & Endpoint)
```

[Разбор связанной реализации](symbols-0144.md#sym-143006)

<a id="sym-143057"></a>

## FConcertLocalEndpoint::InternalQueueEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 52 · prototype

```
void FConcertLocalEndpoint::InternalQueueEvent(const TSharedRef<IConcertEvent> & Event,const FGuid & Endpoint,EConcertMessageFlags Flags)
```

[Разбор связанной реализации](symbols-0144.md#sym-143007)

<a id="sym-143058"></a>

## FConcertLocalEndpoint::InternalPublishEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 53 · prototype

```
void FConcertLocalEndpoint::InternalPublishEvent(const TSharedRef<IConcertEvent> & Event)
```

[Разбор связанной реализации](symbols-0144.md#sym-143008)

<a id="sym-143059"></a>

## FConcertLocalEndpoint::CreateRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 57 · prototype

```
FConcertRemoteEndpointRef FConcertLocalEndpoint::CreateRemoteEndpoint(const FConcertEndpointContext & InEndpointContext,const FDateTime & InLastReceivedMessageTime,const FMessageAddress & InRemoteAddress)
```

[Разбор связанной реализации](symbols-0144.md#sym-143009)

Комментарий исходника

```
Create a new remote endpoint and add it to the RemoteEndpoints map
```

<a id="sym-143060"></a>

## FConcertLocalEndpoint::FindRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 60 · prototype

```
FConcertRemoteEndpointPtr FConcertLocalEndpoint::FindRemoteEndpoint(const FGuid & InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143011)

Комментарий исходника

```
Find the remote endpoint with the given ID
```

<a id="sym-143061"></a>

## FConcertLocalEndpoint::FindRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 63 · prototype

```
FConcertRemoteEndpointPtr FConcertLocalEndpoint::FindRemoteEndpoint(const FMessageAddress & InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143012)

Комментарий исходника

```
Find the remote endpoint with the given Message Address
```

<a id="sym-143062"></a>

## FConcertLocalEndpoint::RemoveRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 66 · prototype

```
void FConcertLocalEndpoint::RemoveRemoteEndpoint(const FMessageAddress & EndpointAddress)
```

[Разбор связанной реализации](symbols-0144.md#sym-143013)

Комментарий исходника

```
Remove the remote endpoint with the given Message Address.
```

<a id="sym-143063"></a>

## FConcertLocalEndpoint::HandleTick

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 69 · prototype

```
bool FConcertLocalEndpoint::HandleTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0144.md#sym-143014)

Комментарий исходника

```
Handle the endpoint ticker
```

<a id="sym-143064"></a>

## FConcertLocalEndpoint::QueueAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 72 · prototype

```
void FConcertLocalEndpoint::QueueAck(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143015)

Комментарий исходника

```
Queue an acknowledgment to a specific message
```

<a id="sym-143065"></a>

## FConcertLocalEndpoint::SendAcks

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 75 · prototype

```
void FConcertLocalEndpoint::SendAcks(const TArray<FConcertRemoteEndpointPtr> & InRemoteEndpoints,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143016)

Комментарий исходника

```
Send any pending acknowledgments
```

<a id="sym-143066"></a>

## FConcertLocalEndpoint::SendAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 78 · prototype

```
void FConcertLocalEndpoint::SendAck(const FGuid & AcknowledgmentToSend,const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143017)

Комментарий исходника

```
Send any pending acknowledgment to the remote endpoint
```

<a id="sym-143067"></a>

## FConcertLocalEndpoint::SendEndpointClosed

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 81 · prototype

```
void FConcertLocalEndpoint::SendEndpointClosed(const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143018)

Комментарий исходника

```
Send a notification to this endpoint that it has been closed on the remote peer (us!)
```

<a id="sym-143068"></a>

## FConcertLocalEndpoint::PublishMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 84 · prototype

```
void FConcertLocalEndpoint::PublishMessage(const TSharedRef<IConcertMessage> & Message)
```

[Разбор связанной реализации](symbols-0144.md#sym-143019)

Комментарий исходника

```
Publish a message
```

<a id="sym-143069"></a>

## FConcertLocalEndpoint::SendMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 87 · prototype

```
void FConcertLocalEndpoint::SendMessage(const TSharedRef<IConcertMessage> & Message,const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow,EConcertMessageFlags Flags=EConcertMessageFlags::None)
```

[Разбор связанной реализации](symbols-0144.md#sym-143020)

Комментарий исходника

```
Send a message to a specific remote endpoint
```

<a id="sym-143070"></a>

## FConcertLocalEndpoint::InternalHandleMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 90 · prototype

```
void FConcertLocalEndpoint::InternalHandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0144.md#sym-143024)

Комментарий исходника

```
Handle an incoming message from the message bus
```

<a id="sym-143071"></a>

## FConcertLocalEndpoint::InternalHandleBusNotification

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 93 · prototype

```
void FConcertLocalEndpoint::InternalHandleBusNotification(const FMessageBusNotification & Notification)
```

[Разбор связанной реализации](symbols-0144.md#sym-143025)

Комментарий исходника

```
Handle disconnection notifications coming from MessageBus
```

<a id="sym-143072"></a>

## FConcertLocalEndpoint::ProcessEndpointDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 96 · prototype

```
void FConcertLocalEndpoint::ProcessEndpointDiscovery(const FConcertMessageContext & ConcertContext,const FMessageAddress & InRemoteAddress)
```

[Разбор связанной реализации](symbols-0144.md#sym-143026)

Комментарий исходника

```
Process an endpoint discovery message to add a new known remote endpoint
```

<a id="sym-143073"></a>

## FConcertLocalEndpoint::ProcessReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 99 · prototype

```
void FConcertLocalEndpoint::ProcessReliableHandshake(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143027)

Комментарий исходника

```
Process a reliable handshake message for a known remote endpoint
```

<a id="sym-143074"></a>

## FConcertLocalEndpoint::HandleMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 102 · prototype

```
void FConcertLocalEndpoint::HandleMessage(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143028)

Комментарий исходника

```
Handle a concert message
```

<a id="sym-143075"></a>

## FConcertLocalEndpoint::ProcessEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 105 · prototype

```
void FConcertLocalEndpoint::ProcessEvent(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143029)

Комментарий исходника

```
Process a concert event using a registered event handler
```

<a id="sym-143076"></a>

## FConcertLocalEndpoint::ProcessRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 108 · prototype

```
void FConcertLocalEndpoint::ProcessRequest(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143030)

Комментарий исходника

```
Process a concert request using a registered request handler
```

<a id="sym-143077"></a>

## FConcertLocalEndpoint::ProcessResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 111 · prototype

```
void FConcertLocalEndpoint::ProcessResponse(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143032)

Комментарий исходника

```
Process a concert response from a remote endpoint
```

<a id="sym-143078"></a>

## FConcertLocalEndpoint::ProcessAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 114 · prototype

```
void FConcertLocalEndpoint::ProcessAck(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143033)

Комментарий исходника

```
Process an acknowledgment to a reliable event sent from this endpoint
```

<a id="sym-143079"></a>

## FConcertLocalEndpoint::QueueReceivedMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 117 · prototype

```
void FConcertLocalEndpoint::QueueReceivedMessage(const FConcertMessageContext & ConcertContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143034)

Комментарий исходника

```
Queue a received message for processing by ProcessQueuedReceivedMessages
```

<a id="sym-143080"></a>

## FConcertLocalEndpoint::SendPendingMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 120 · prototype

```
void FConcertLocalEndpoint::SendPendingMessages(const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143035)

Комментарий исходника

```
Resend pending reliable messages
```

<a id="sym-143081"></a>

## FConcertLocalEndpoint::SendKeepAlive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 123 · prototype

```
void FConcertLocalEndpoint::SendKeepAlive(const FConcertRemoteEndpointRef & RemoteEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143036)

Комментарий исходника

```
Send a keep alive message the a remote endpoint
```

<a id="sym-143082"></a>

## FConcertLocalEndpoint::SendKeepAlives

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 126 · prototype

```
void FConcertLocalEndpoint::SendKeepAlives(const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143037)

Комментарий исходника

```
Send keep alive messages to remote endpoint we haven't sent to in a while.
```

<a id="sym-143083"></a>

## FConcertLocalEndpoint::TimeoutRemoteEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 129 · prototype

```
void FConcertLocalEndpoint::TimeoutRemoteEndpoints(const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143038)

Комментарий исходника

```
Timeout remote endpoint from which we haven't received a message or keep alive in a while
```

<a id="sym-143084"></a>

## FConcertLocalEndpoint::ProcessQueuedReceivedMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 132 · prototype

```
void FConcertLocalEndpoint::ProcessQueuedReceivedMessages(const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143039)

Комментарий исходника

```
Process messages that have been received out of order
```

<a id="sym-143085"></a>

## FConcertLocalEndpoint::PurgeOldReceivedMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 135 · prototype

```
void FConcertLocalEndpoint::PurgeOldReceivedMessages(const TArray<FConcertRemoteEndpointPtr> & InRemoteEndpoints,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143040)

Комментарий исходника

```
Purge old already received messages after a certain period of time
```

<a id="sym-143086"></a>

## FConcertLocalEndpoint::ResendPendingMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 138 · prototype

```
void FConcertLocalEndpoint::ResendPendingMessages(const TArray<FConcertRemoteEndpointPtr> & InRemoteEndpoints,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143041)

Комментарий исходника

```
Resend pending messages to remote endpoints if need be.
```

<a id="sym-143087"></a>

## FConcertLocalEndpoint::HandleInboundMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 141 · prototype

```
void FConcertLocalEndpoint::HandleInboundMessages(const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143021)

Комментарий исходника

```
Handles the inbound message from MessageBus. Operates on the game thread.
```

<a id="sym-143088"></a>

## FConcertLocalEndpoint::ProcessKeepAliveMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 144 · prototype

```
void FConcertLocalEndpoint::ProcessKeepAliveMessage(const TSharedPtr<IMessageContext,ESPMode::ThreadSafe> & Context,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143023)

Комментарий исходника

```
Updates the last receive time for a KeepAlive message.
```

<a id="sym-143089"></a>

## FConcertLocalEndpoint::ForcePendingResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.h, строка 147 · prototype

```
void FConcertLocalEndpoint::ForcePendingResend()
```

[Разбор связанной реализации](symbols-0144.md#sym-143022)

Комментарий исходника

```
Force pending resend on endpoints
```

<a id="sym-143090"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLogGlobal.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogConcert)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-143091"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLogGlobal.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogConcertDebug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-143092"></a>

## FConcertMessageCapturedContext::FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertMessageContext.cpp, строка 5 · function

```
FConcertMessageCapturedContext::FConcertMessageCapturedContext(const FConcertMessageContext & InContext)
```

AST · строки 5–12

```
6 Инициализирует — : CapturedContext()
8 Записывает в CapturedContext.SenderConcertEndpointId значение InContext.SenderConcertEndpointId
9 Записывает в CapturedContext.UtcNow значение InContext.UtcNow
10 Записывает в CapturedContext.Annotations значение InContext.Annotations
11 Вызывает MallocCapturedContextMessage(InContext.Message, InContext.MessageType)
```

<a id="sym-143093"></a>

## FConcertMessageCapturedContext::~FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertMessageContext.cpp, строка 14 · function

```
FConcertMessageCapturedContext::~FConcertMessageCapturedContext()
```

Передаёт управление FreeCapturedContextMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FreeCapturedContextMessage()
```

<a id="sym-143094"></a>

## FConcertMessageCapturedContext::FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertMessageContext.cpp, строка 19 · function

```
FConcertMessageCapturedContext::FConcertMessageCapturedContext(FConcertMessageCapturedContext && Other)
```

AST · строки 19–27

```
20 Инициализирует — : CapturedContext()
22 Записывает в CapturedContext.SenderConcertEndpointId значение Other.CapturedContext.SenderConcertEndpointId
23 Записывает в CapturedContext.UtcNow значение Other.CapturedContext.UtcNow
24 Записывает в CapturedContext.Annotations значение MoveTemp(Other.CapturedContext.Annotations)
25 Вызывает Exchange(CapturedContext.MessageType, Other.CapturedContext.MessageType)
26 Вызывает Exchange(CapturedContext.Message, Other.CapturedContext.Message)
```

<a id="sym-143095"></a>

## FConcertMessageCapturedContext::operator =

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertMessageContext.cpp, строка 29 · function

```
const FConcertMessageCapturedContext & FConcertMessageCapturedContext::operator =(FConcertMessageCapturedContext && Other)
```

Границы Ctags · строки 29–42

```
31 Если (this != &Other)
33   Вызывает FreeCapturedContextMessage()
35   Записывает в CapturedContext.SenderConcertEndpointId значение Other.CapturedContext.SenderConcertEndpointId
36   Записывает в CapturedContext.UtcNow значение Other.CapturedContext.UtcNow
37   Записывает в CapturedContext.Annotations значение MoveTemp(Other.CapturedContext.Annotations)
38   Вызывает Exchange(CapturedContext.MessageType, Other.CapturedContext.MessageType)
39   Вызывает Exchange(CapturedContext.Message, Other.CapturedContext.Message)
41 Возвращает *this
```

<a id="sym-143096"></a>

## FConcertMessageCapturedContext::MallocCapturedContextMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertMessageContext.cpp, строка 44 · function

```
void FConcertMessageCapturedContext::MallocCapturedContextMessage(const FConcertMessageData * InMessage,const UScriptStruct * InMessageType)
```

AST · строки 44–55

```
46 Вызывает check(CapturedContext.Message == nullptr)
49 Объявляет — void* MessageData = FMemory::Malloc(InMessageType->GetStructureSize());
50 Вызывает InMessageType->InitializeStruct(MessageData)
51 Вызывает InMessageType->CopyScriptStruct(MessageData, InMessage)
53 Записывает в CapturedContext.MessageType значение InMessageType
54 Записывает в CapturedContext.Message значение (FConcertMessageData*)MessageData
```

<a id="sym-143097"></a>

## FConcertMessageCapturedContext::FreeCapturedContextMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertMessageContext.cpp, строка 57 · function

```
void FConcertMessageCapturedContext::FreeCapturedContextMessage()
```

AST · строки 57–68

```
60 Объявляет — void* MessageData = (void*)CapturedContext.Message;
61 Если (MessageData)
63   Вызывает FMemory::Free(MessageData)
66 Записывает в CapturedContext.MessageType значение nullptr
67 Записывает в CapturedContext.Message значение nullptr
```

<a id="sym-143098"></a>

## FConcertRemoteEndpoint::FConcertRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 7 · function

```
FConcertRemoteEndpoint::FConcertRemoteEndpoint(const FConcertEndpointContext & InEndpointContext,const uint16 InReliableChannelId,const FDateTime & InLastReceivedMessageTime,const FTimespan & InEndpointTimeoutSpan,const FMessageAddress & InAddress,const IConcertTransportLoggerPtr & InLogger)
```

AST · строки 7–23

```
8 Инициализирует — : EndpointContext(InEndpointContext) , ReliableChannelIdToSend(InReliableChannelId) , ReliableChannelIdToReceive(FConcertMessageData::UnreliableChannelId) , LastAckTime(0) , EndpointTimeoutSpan(InEndpointTimeoutSpan) , LastReceivedMessageTime(InLastReceivedMessageTime) , LastSentMessageTime(0) , NextMessageIndexToSend(0) , NextMessageIndexToReceive(0) , NextAcknowledgmentToSend() , bNeedResendPendingMessages(false) , bIsRegistered(true) , Address(InAddress) , Logger(InLogger)
22 Пустое тело функции.
```

<a id="sym-143099"></a>

## FConcertRemoteEndpoint::~FConcertRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 25 · function

```
FConcertRemoteEndpoint::~FConcertRemoteEndpoint()
```

Передаёт управление TimeoutAllMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает TimeoutAllMessages()
```

<a id="sym-143100"></a>

## FConcertRemoteEndpoint::GetEndpointContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 31 · function

```
const FConcertEndpointContext & FConcertRemoteEndpoint::GetEndpointContext() const
```

Границы Ctags · строки 31–34

```
33 Возвращает EndpointContext
```

<a id="sym-143101"></a>

## FConcertRemoteEndpoint::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 36 · function

```
FOnConcertMessageAcknowledgementReceived & FConcertRemoteEndpoint::OnConcertMessageAcknowledgementReceived()
```

Границы Ctags · строки 36–39

```
38 Возвращает OnConcertMessageAcknowledgementReceivedDelegate
```

<a id="sym-143102"></a>

## FConcertRemoteEndpoint::HasReliableChannel

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 41 · function

```
bool FConcertRemoteEndpoint::HasReliableChannel() const
```

Результат определяет оператор != для левого операнда ReliableChannelIdToReceive и правого операнда FConcertMessageData::UnreliableChannelId.

AST · строки 41–44

```
43 Возвращает ReliableChannelIdToReceive != FConcertMessageData::UnreliableChannelId
```

<a id="sym-143103"></a>

## FConcertRemoteEndpoint::IsRegistered

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 46 · function

```
bool FConcertRemoteEndpoint::IsRegistered() const
```

AST · строки 46–49

```
48 Возвращает bIsRegistered
```

<a id="sym-143104"></a>

## FConcertRemoteEndpoint::IsPendingResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 51 · function

```
bool FConcertRemoteEndpoint::IsPendingResend() const
```

AST · строки 51–54

```
53 Возвращает bNeedResendPendingMessages
```

<a id="sym-143105"></a>

## FConcertRemoteEndpoint::ClearPendingResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 56 · function

```
void FConcertRemoteEndpoint::ClearPendingResend()
```

Выполняет присваивание bNeedResendPendingMessages из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в bNeedResendPendingMessages значение false
```

<a id="sym-143106"></a>

## FConcertRemoteEndpoint::QueueMessageToSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 61 · function

```
void FConcertRemoteEndpoint::QueueMessageToSend(const TSharedRef<IConcertMessage> & Message)
```

AST · строки 61–68

```
64 Вызывает SetMessageOrderIndex(Message, NextMessageIndexToSend++)
65 Вызывает SetMessageChannelId(Message, ReliableChannelIdToSend)
67 Вызывает PendingMessages.Add(Message)
```

<a id="sym-143107"></a>

## FConcertRemoteEndpoint::QueueMessageToReceive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 70 · function

```
void FConcertRemoteEndpoint::QueueMessageToReceive(const FConcertMessageContext & Context)
```

AST · строки 70–97

```
72 Вызывает UpdateLastMessageReceivedTime(Context.UtcNow)
75 Если (Context.MessageType->IsChildOf(FConcertKeepAlive::StaticStruct()))
77   Завершает вызов без значения
81 Если (Context.Message->IsReliable())
83   Объявляет — FDateTime* LastReceivedTime = RecentlyReceivedMessages.Find(Context.Message->MessageId);
84   Если (LastReceivedTime)
86     Записывает в *LastReceivedTime значение Context.UtcNow
87     Вызывает Logger.LogMessageDiscarded(Context, EndpointContext.EndpointId, IConcertTransportLogger::EMessageDiscardedReason::AlreadyProcessed)
88     Завершает вызов без значения
92   Вызывает RecentlyReceivedMessages.Add(Context.Message->MessageId, Context.UtcNow)
96 Вызывает QueuedMessagesToReceive.Add(MakeShared<FConcertMessageCapturedContext>(Context))
```

<a id="sym-143108"></a>

## FConcertRemoteEndpoint::HandleReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 99 · function

```
bool FConcertRemoteEndpoint::HandleReliableHandshake(const FConcertReliableHandshakeData & InHandshakeRequest,FConcertReliableHandshakeData & OutHandshakeResponse)
```

AST · строки 99–149

```
101 Если (ReliableChannelIdToReceive != InHandshakeRequest.ReliableChannelId)
104   Записывает в NextMessageIndexToReceive значение InHandshakeRequest.NextMessageIndex
105   Записывает в ReliableChannelIdToReceive значение InHandshakeRequest.ReliableChannelId
106   Записывает в EndpointTimeoutSpan значение FTimespan(InHandshakeRequest.EndpointTimeoutTick)
107   Вызывает RecentlyReceivedMessages.Reset()
108   Вызывает NextAcknowledgmentToSend.Reset()
109   Записывает в LastAckTime значение FDateTime::UtcNow()
112   Цикл — for (auto It = PendingMessages.CreateIterator(); It; ++It)
114     Объявляет — TSharedRef<IConcertMessage> PendingMessage = It->ToSharedRef();
115     Если (PendingMessage->GetState() != EConcertMessageState::Pending)
117       Вызывает It.RemoveCurrent()
118       Переходит к следующей итерации — continue;
120     Вызывает SetMessageChannelId(PendingMessage, ReliableChannelIdToSend)
125   Объявляет — int32 PendingMessageSendIndex = NextMessageIndexToSend - 1;
126   Цикл — for (int32 PendingMessageIndex = PendingMessages.Num() - 1; PendingMessageIndex >= 0; --PendingMessageIndex)
128     Объявляет — TSharedRef<IConcertMessage> PendingMessage = PendingMessages[PendingMessageIndex].ToSharedRef();
129     Вызывает SetMessageOrderIndex(PendingMessage, PendingMessageSendIndex--)
134   Цикл — for (auto It = QueuedOutOfOrderMessagesToReceive.CreateIterator(); It; ++It)
136     Если (It.Key().ChannelId != ReliableChannelIdToReceive)
138       Вызывает It.RemoveCurrent()
139       Переходит к следующей итерации — continue;
144   Вызывает FillReliableHandshakeResponse(EConcertReliableHandshakeState::Success, OutHandshakeResponse)
145   Возвращает true
148 Возвращает false
```

<a id="sym-143109"></a>

## FConcertRemoteEndpoint::FillReliableHandshakeResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 151 · function

```
void FConcertRemoteEndpoint::FillReliableHandshakeResponse(const EConcertReliableHandshakeState InResponseState,FConcertReliableHandshakeData & OutHandshakeResponse) const
```

AST · строки 151–170

```
153 Записывает в OutHandshakeResponse.HandshakeState значение InResponseState
154 Записывает в OutHandshakeResponse.ReliableChannelId значение ReliableChannelIdToSend
155 Записывает в OutHandshakeResponse.NextMessageIndex значение NextMessageIndexToSend
160 Объявляет — int32 NumPendingMessages = 0;
161 Перебор — for (const TSharedPtr<IConcertMessage>& PendingMessage : PendingMessages)
163   Если (PendingMessage->GetState() == EConcertMessageState::Pending)
165     Операция — ++NumPendingMessages
168 Обновляет OutHandshakeResponse.NextMessageIndex операцией -= с NumPendingMessages
```

<a id="sym-143110"></a>

## FConcertRemoteEndpoint::QueueAcknowledgmentToSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 172 · function

```
void FConcertRemoteEndpoint::QueueAcknowledgmentToSend(const FGuid & MessageId)
```

Выполняет присваивание NextAcknowledgmentToSend из MessageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в NextAcknowledgmentToSend значение MessageId
```

<a id="sym-143111"></a>

## FConcertRemoteEndpoint::GetNextAcknowledgmentToSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 177 · function

```
TOptional<FGuid> FConcertRemoteEndpoint::GetNextAcknowledgmentToSend()
```

AST · строки 177–182

```
179 Объявляет — TOptional<FGuid> NextAcknowledgmentToSendCopy = NextAcknowledgmentToSend;
180 Вызывает NextAcknowledgmentToSend.Reset()
181 Возвращает NextAcknowledgmentToSendCopy
```

<a id="sym-143112"></a>

## FConcertRemoteEndpoint::HandleAcknowledgement

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 184 · function

```
void FConcertRemoteEndpoint::HandleAcknowledgement(const FConcertMessageContext & Context)
```

AST · строки 184–221

```
186 Объявляет — const FConcertAckData* Message = Context.GetMessage<FConcertAckData>();
189 Объявляет — const FDateTime AckSendTime = Message->AckSendTimeTicks;
190 Если (AckSendTime <= LastAckTime)
192   Завершает вызов без значения
194 Записывает в LastAckTime значение AckSendTime
197 Объявляет — bool bFoundMessageToAck = false;
198 Цикл — for (auto It = PendingMessages.CreateIterator(); It; ++It)
200   Объявляет — TSharedRef<IConcertMessage> PendingMessage = It->ToSharedRef();
202   Если (PendingMessage->GetState() == EConcertMessageState::Pending)
204     Вызывает PendingMessage->Acknowledge(Context)
205     Вызывает OnConcertMessageAcknowledgementReceivedDelegate.Broadcast(GetEndpointContext(), PendingMessage, Context)
207   Если (PendingMessage->GetState() == EConcertMessageState::Completed)
210     Вызывает It.RemoveCurrent()
213   Если (PendingMessage->GetMessageId() == Message->SourceMessageId)
216     Записывает в bFoundMessageToAck значение true
217     Выходит из ближайшего цикла или switch — break;
220 Вызывает UE_CLOGF(!bFoundMessageToAck, LogConcert, Warning, "%ls: Failed to find message '%ls' to acknowledge.", *EndpointContext.ToString(), *Message->SourceMessageId.ToString())
```

<a id="sym-143113"></a>

## FConcertRemoteEndpoint::HandleResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 223 · function

```
void FConcertRemoteEndpoint::HandleResponse(const FConcertMessageContext & Context)
```

AST · строки 223–237

```
225 Объявляет — const FConcertResponseData* Message = Context.GetMessage<FConcertResponseData>();
228 Перебор — for (TSharedPtr<IConcertMessage> PendingMessage : PendingMessages)
230   Если (PendingMessage->GetMessageId() == Message->RequestMessageId)
232     Вызывает PendingMessage->Acknowledge(Context)
233     Вызывает check(PendingMessage->GetState() == EConcertMessageState::Completed)
234     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-143114"></a>

## FConcertRemoteEndpoint::ForwardBusNotification

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 239 · function

```
void FConcertRemoteEndpoint::ForwardBusNotification(EMessageBusNotification Notification)
```

AST · строки 239–243

```
241 Обновляет bNeedResendPendingMessages операцией |= с !bIsRegistered && Notification == EMessageBusNotification::Registered
242 Записывает в bIsRegistered значение Notification == EMessageBusNotification::Registered
```

<a id="sym-143115"></a>

## FConcertRemoteEndpoint::PurgeOldReceivedMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 245 · function

```
void FConcertRemoteEndpoint::PurgeOldReceivedMessages(const FDateTime & UtcNow,const FTimespan & PurgeProcessedMessageSpan)
```

AST · строки 245–255

```
247 Цикл — for (auto It = RecentlyReceivedMessages.CreateIterator(); It; ++It)
249   Если (It.Value() + PurgeProcessedMessageSpan <= UtcNow)
251     Вызывает It.RemoveCurrent()
252     Переходит к следующей итерации — continue;
```

<a id="sym-143116"></a>

## FConcertRemoteEndpoint::GetNextMessageToReceive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 257 · function

```
TSharedPtr<FConcertMessageCapturedContext> FConcertRemoteEndpoint::GetNextMessageToReceive(const FDateTime & UtcNow)
```

AST · строки 257–331

```
261 Объявляет — TSharedPtr<FConcertMessageCapturedContext> NextMessageToReceive;
262 Цикл с условием — while (QueuedMessagesToReceive.Num() > 0 && !NextMessageToReceive.IsValid())
265   Записывает в NextMessageToReceive значение QueuedMessagesToReceive[0]
266   Вызывает QueuedMessagesToReceive.RemoveAt(0, EAllowShrinking::No)
268   Записывает в NextMessageToReceive->CapturedContext.UtcNow значение UtcNow
270   Объявляет — const bool bIsSafeToHandle = NextMessageToReceive->CapturedContext.Message->IsSafeToHandle();
271   Объявляет — const bool bIsReliable = NextMessageToReceive->CapturedContext.Message->IsReliable();
272   Объявляет — const bool bIsValidChannel = !bIsReliable || NextMessageToReceive->CapturedContext.Message->ChannelId == ReliableChannelIdToReceive;
273   Объявляет — const bool bCanProcessMessage = bIsSafeToHandle && bIsValidChannel && (!bIsReliable || NextMessageToReceive->CapturedContext.Message->MessageOrderIndex == NextMessageIndexToReceive);
277   Если (bCanProcessMessage)
280     Если (bIsReliable && NextMessageToReceive->CapturedContext.Message->MessageOrderIndex == NextMessageIndexToReceive)
282       Операция — ++NextMessageIndexToReceive
285   Иначе
288     Если (bIsReliable)
290       Вызывает QueuedOutOfOrderMessagesToReceive.Add(FChannelIdAndOrderIndex{ NextMessageToReceive->CapturedContext.Message->ChannelId, NextMessageToReceive->CapturedContext.Message->MessageOrderIndex }, NextMessageToReceive)
291       Вызывает Logger.LogMessageQueued(NextMessageToReceive->CapturedContext, EndpointContext.EndpointId)
295     Вызывает NextMessageToReceive.Reset()
298 Если (NextMessageToReceive.IsValid())
300   Возвращает NextMessageToReceive
306 Объявляет — TSharedPtr<FConcertMessageCapturedContext> NextMessageToReceive;
307 Если (QueuedOutOfOrderMessagesToReceive.RemoveAndCopyValue(FChannelIdAndOrderIndex{ ReliableChannelIdToReceive, NextMessageIndexToReceive }, NextMessageToReceive))
309   Записывает в NextMessageToReceive->CapturedContext.UtcNow значение UtcNow
311   Объявляет — const bool bIsSafeToHandle = NextMessageToReceive->CapturedContext.Message->IsSafeToHandle();
314   Если (bIsSafeToHandle)
316     Операция — ++NextMessageIndexToReceive
318   Иначе
320     Вызывает QueuedOutOfOrderMessagesToReceive.Add(FChannelIdAndOrderIndex{ ReliableChannelIdToReceive, NextMessageIndexToReceive }, NextMessageToReceive)
321     Вызывает NextMessageToReceive.Reset()
324 Если (NextMessageToReceive.IsValid())
326   Возвращает NextMessageToReceive
330 Возвращает nullptr
```

<a id="sym-143117"></a>

## FConcertRemoteEndpoint::TimeoutAllMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.cpp, строка 333 · function

```
void FConcertRemoteEndpoint::TimeoutAllMessages()
```

AST · строки 333–343

```
335 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
336 Перебор — for (const TSharedPtr<IConcertMessage>& PendingMessage : PendingMessages)
338   Вызывает Logger.LogTimeOut(PendingMessage.ToSharedRef(), EndpointContext.EndpointId, UtcNow)
339   Вызывает PendingMessage->TimeOut()
341 Вызывает PendingMessages.Reset()
342 Записывает в LastAckTime значение FDateTime::UtcNow()
```

<a id="sym-143118"></a>

## FConcertRemoteEndpoint::FConcertRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 18 · prototype

```
FConcertRemoteEndpoint::FConcertRemoteEndpoint(const FConcertEndpointContext & InEndpointContext,const uint16 InReliableChannelId,const FDateTime & InLastReceivedMessageTime,const FTimespan & InEndpointTimeoutSpan,const FMessageAddress & InAddress,const IConcertTransportLoggerPtr & InLogger)
```

[Разбор связанной реализации](symbols-0144.md#sym-143098)

<a id="sym-143119"></a>

## FConcertRemoteEndpoint::~FConcertRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 20 · prototype

```
FConcertRemoteEndpoint::~FConcertRemoteEndpoint()
```

[Разбор связанной реализации](symbols-0144.md#sym-143099)

<a id="sym-143120"></a>

## FConcertRemoteEndpoint::GetEndpointContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 22 · prototype

```
const FConcertEndpointContext & FConcertRemoteEndpoint::GetEndpointContext() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143100)

<a id="sym-143121"></a>

## FConcertRemoteEndpoint::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 24 · prototype

```
FOnConcertMessageAcknowledgementReceived & FConcertRemoteEndpoint::OnConcertMessageAcknowledgementReceived()
```

[Разбор связанной реализации](symbols-0144.md#sym-143101)

<a id="sym-143122"></a>

## FConcertRemoteEndpoint::HasReliableChannel

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 27 · prototype

```
bool FConcertRemoteEndpoint::HasReliableChannel() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143102)

Комментарий исходника

```
Does this remote endpoint have a reliable channel?
```

<a id="sym-143123"></a>

## FConcertRemoteEndpoint::IsRegistered

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 30 · prototype

```
bool FConcertRemoteEndpoint::IsRegistered() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143103)

Комментарий исходника

```
Is the remote endpoint registered in the underlying bus.
```

<a id="sym-143124"></a>

## FConcertRemoteEndpoint::IsPendingResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 33 · prototype

```
bool FConcertRemoteEndpoint::IsPendingResend() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143104)

Комментарий исходника

```
Does this remote endpoint needs to resend any of its pending messages.
```

<a id="sym-143125"></a>

## FConcertRemoteEndpoint::ClearPendingResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 36 · prototype

```
void FConcertRemoteEndpoint::ClearPendingResend()
```

[Разбор связанной реализации](symbols-0144.md#sym-143105)

Комментарий исходника

```
Clear the pending resend flag.
```

<a id="sym-143126"></a>

## FConcertRemoteEndpoint::QueueMessageToSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 41 · prototype

```
void FConcertRemoteEndpoint::QueueMessageToSend(const TSharedRef<IConcertMessage> & Message)
```

[Разбор связанной реализации](symbols-0144.md#sym-143106)

Комментарий исходника

```
Queue a message to send to this endpoint reliably
```

<a id="sym-143127"></a>

## FConcertRemoteEndpoint::QueueMessageToReceive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 46 · prototype

```
void FConcertRemoteEndpoint::QueueMessageToReceive(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0144.md#sym-143107)

Комментарий исходника

```
Queue a message to receive from this endpoint
```

<a id="sym-143128"></a>

## FConcertRemoteEndpoint::HandleReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 49 · prototype

```
bool FConcertRemoteEndpoint::HandleReliableHandshake(const FConcertReliableHandshakeData & InHandshakeRequest,FConcertReliableHandshakeData & OutHandshakeResponse)
```

[Разбор связанной реализации](symbols-0144.md#sym-143108)

Комментарий исходника

```
Handle a reliable handshake message for a known remote endpoint
```

<a id="sym-143129"></a>

## FConcertRemoteEndpoint::FillReliableHandshakeResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 52 · prototype

```
void FConcertRemoteEndpoint::FillReliableHandshakeResponse(const EConcertReliableHandshakeState InResponseState,FConcertReliableHandshakeData & OutHandshakeResponse) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143109)

Комментарий исходника

```
Fill a reliable handshake response message based on the current state of this endpoint
```

<a id="sym-143130"></a>

## FConcertRemoteEndpoint::QueueAcknowledgmentToSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 57 · prototype

```
void FConcertRemoteEndpoint::QueueAcknowledgmentToSend(const FGuid & MessageId)
```

[Разбор связанной реализации](symbols-0144.md#sym-143110)

Комментарий исходника

```
Queue an acknowledgment to send for the given message id
```

<a id="sym-143131"></a>

## FConcertRemoteEndpoint::GetNextAcknowledgmentToSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 62 · prototype

```
TOptional<FGuid> FConcertRemoteEndpoint::GetNextAcknowledgmentToSend()
```

[Разбор связанной реализации](symbols-0144.md#sym-143111)

Комментарий исходника

```
Get the pending acknowledgment to send on this endpoint, and reset the pending request
```

<a id="sym-143132"></a>

## FConcertRemoteEndpoint::HandleAcknowledgement

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 67 · prototype

```
void FConcertRemoteEndpoint::HandleAcknowledgement(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0144.md#sym-143112)

Комментарий исходника

```
Handle an acknowledgment received from this remote endpoint
```

<a id="sym-143133"></a>

## FConcertRemoteEndpoint::HandleResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 72 · prototype

```
void FConcertRemoteEndpoint::HandleResponse(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0144.md#sym-143113)

Комментарий исходника

```
Handle a response to a request made to this remote endpoint
```

<a id="sym-143134"></a>

## FConcertRemoteEndpoint::ForwardBusNotification

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 75 · prototype

```
void FConcertRemoteEndpoint::ForwardBusNotification(EMessageBusNotification Notification)
```

[Разбор связанной реализации](symbols-0144.md#sym-143114)

Комментарий исходника

```
Pass MessageBus notification to the endpoint
```

<a id="sym-143135"></a>

## FConcertRemoteEndpoint::PurgeOldReceivedMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 78 · prototype

```
void FConcertRemoteEndpoint::PurgeOldReceivedMessages(const FDateTime & UtcNow,const FTimespan & PurgeProcessedMessageSpan)
```

[Разбор связанной реализации](symbols-0144.md#sym-143115)

Комментарий исходника

```
Purge old already received messages after a certain period of time
```

<a id="sym-143136"></a>

## FConcertRemoteEndpoint::GetEndpointTimeoutSpan

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 81 · function

```
FTimespan FConcertRemoteEndpoint::GetEndpointTimeoutSpan() const
```

AST · строки 81–81

```
81 Возвращает EndpointTimeoutSpan
```

<a id="sym-143137"></a>

## FConcertRemoteEndpoint::UpdateLastMessageReceivedTime

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 83 · function

```
void FConcertRemoteEndpoint::UpdateLastMessageReceivedTime(const FDateTime & Now)
```

AST · строки 83–86

```
85 Записывает в LastReceivedMessageTime значение FGenericPlatformMath::Max<FDateTime>(LastReceivedMessageTime, Now)
```

<a id="sym-143138"></a>

## FConcertRemoteEndpoint::GetLastReceivedMessageTime

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 89 · function

```
FDateTime FConcertRemoteEndpoint::GetLastReceivedMessageTime() const
```

AST · строки 89–89

```
89 Возвращает LastReceivedMessageTime
```

<a id="sym-143139"></a>

## FConcertRemoteEndpoint::GetLastSentMessageTime

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 92 · function

```
FDateTime FConcertRemoteEndpoint::GetLastSentMessageTime() const
```

AST · строки 92–92

```
92 Возвращает LastSentMessageTime
```

<a id="sym-143140"></a>

## FConcertRemoteEndpoint::SetLastSentMessageTime

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 95 · function

```
void FConcertRemoteEndpoint::SetLastSentMessageTime(const FDateTime & SendTime)
```

Выполняет присваивание LastSentMessageTime из SendTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в LastSentMessageTime значение SendTime
```

<a id="sym-143141"></a>

## FConcertRemoteEndpoint::GetAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 98 · function

```
const FMessageAddress & FConcertRemoteEndpoint::GetAddress() const
```

Границы Ctags · строки 98–98

```
98 Возвращает Address
```

<a id="sym-143142"></a>

## FConcertRemoteEndpoint::GetPendingMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 101 · function

```
const TArray<TSharedPtr<IConcertMessage>> & FConcertRemoteEndpoint::GetPendingMessages() const
```

Границы Ctags · строки 101–101

```
101 Возвращает PendingMessages
```

<a id="sym-143143"></a>

## FConcertRemoteEndpoint::GetNextMessageToReceive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 104 · prototype

```
TSharedPtr<FConcertMessageCapturedContext> FConcertRemoteEndpoint::GetNextMessageToReceive(const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143116)

Комментарий исходника

```
Get the next message to handle from the queued list, if any.
```

<a id="sym-143144"></a>

## FConcertRemoteEndpoint::MarkForResend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 107 · function

```
void FConcertRemoteEndpoint::MarkForResend()
```

Выполняет присваивание bNeedResendPendingMessages из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в bNeedResendPendingMessages значение true
```

<a id="sym-143145"></a>

## FConcertRemoteEndpoint::TimeoutAllMessages

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 114 · prototype

```
void FConcertRemoteEndpoint::TimeoutAllMessages()
```

[Разбор связанной реализации](symbols-0144.md#sym-143117)

<a id="sym-143146"></a>

## FConcertRemoteEndpoint::FChannelIdAndOrderIndex::operator ==

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 121 · function

```
bool FConcertRemoteEndpoint::FChannelIdAndOrderIndex::operator ==(const FChannelIdAndOrderIndex & Other) const
```

AST · строки 121–125

```
123 Возвращает ChannelId == Other.ChannelId && OrderIndex == Other.OrderIndex
```

<a id="sym-143147"></a>

## FConcertRemoteEndpoint::GetTypeHash

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertRemoteEndpoint.h, строка 127 · function

```
uint32 FConcertRemoteEndpoint::GetTypeHash(const FChannelIdAndOrderIndex & Key)
```

AST · строки 127–130

```
129 Возвращает HashCombine(GetTypeHash(Key.ChannelId), GetTypeHash(Key.OrderIndex))
```

<a id="sym-143148"></a>

## FConcertEndpointProvider::CreateLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertTransportModule.cpp, строка 12 · function

```
TSharedPtr<IConcertLocalEndpoint> FConcertEndpointProvider::CreateLocalEndpoint(const FString & InEndpointFriendlyName,const FConcertEndpointSettings & InEndpointSettings,const FConcertTransportLoggerFactory & InLogFactory) const
```

AST · строки 12–15

```
14 Возвращает MakeShared<FConcertLocalEndpoint>(InEndpointFriendlyName, InEndpointSettings, InLogFactory)
```

<a id="sym-143149"></a>

## FConcertTransportModule::CreateEndpointProvider

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertTransportModule.cpp, строка 22 · function

```
TSharedPtr<IConcertEndpointProvider> FConcertTransportModule::CreateEndpointProvider() const
```

AST · строки 22–26

```
24 Вызывает LLM_SCOPE_BYNAME(TEXT("Concert/ConcertTransport"))
25 Возвращает MakeShared<FConcertEndpointProvider>()
```

<a id="sym-143150"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertTransportModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FConcertTransportModule,ConcertTransport)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-143151"></a>

## FConcertLocalIdentifierTable::FConcertLocalIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 7 · function

```
FConcertLocalIdentifierTable::FConcertLocalIdentifierTable(const FConcertLocalIdentifierState & InState)
```

Передаёт управление SetState с аргументами InState. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает SetState(InState)
```

<a id="sym-143152"></a>

## FConcertLocalIdentifierTable::HasMappings

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 12 · function

```
bool FConcertLocalIdentifierTable::HasMappings() const
```

AST · строки 12–15

```
14 Возвращает MappedNames.Num() > 0
```

<a id="sym-143153"></a>

## FConcertLocalIdentifierTable::MapName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 17 · function

```
int32 FConcertLocalIdentifierTable::MapName(const FName & InName)
```

AST · строки 17–28

```
19 Если (const int32* ExistingIndex = NameToMappedIndex.Find(InName))
21   Возвращает *ExistingIndex
24 Объявляет — const int32 NewIndex = MappedNames.Num();
25 Объявляет — FName& MappedName = MappedNames.Add_GetRef(InName);
26 Вызывает MappedName.SetNumber(NAME_NO_NUMBER_INTERNAL)
27 Возвращает NameToMappedIndex.Add(MappedName, NewIndex)
```

<a id="sym-143154"></a>

## FConcertLocalIdentifierTable::UnmapName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 30 · function

```
bool FConcertLocalIdentifierTable::UnmapName(const int32 InIndex,FName & OutName) const
```

AST · строки 30–35

```
32 Объявляет — const bool bIsMapped = MappedNames.IsValidIndex(InIndex);
33 Записывает в OutName значение bIsMapped ? MappedNames[InIndex] : FName()
34 Возвращает bIsMapped
```

<a id="sym-143155"></a>

## FConcertLocalIdentifierTable::HasName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 37 · function

```
bool FConcertLocalIdentifierTable::HasName(const int32 InIndex) const
```

Возвращает результат MappedNames.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MappedNames.IsValidIndex(InIndex)
```

<a id="sym-143156"></a>

## FConcertLocalIdentifierTable::HasName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 42 · function

```
bool FConcertLocalIdentifierTable::HasName(const FName & InName,int32 * OutIndexPtr) const
```

AST · строки 42–58

```
44 Если (const int32* ExistingIndex = NameToMappedIndex.Find(InName))
46   Если (OutIndexPtr)
48     Записывает в *OutIndexPtr значение *ExistingIndex
50   Возвращает true
53 Если (OutIndexPtr)
55   Записывает в *OutIndexPtr значение INDEX_NONE
57 Возвращает false
```

<a id="sym-143157"></a>

## FConcertLocalIdentifierTable::SetState

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 60 · function

```
void FConcertLocalIdentifierTable::SetState(const FConcertLocalIdentifierState & InState)
```

AST · строки 60–74

```
62 Вызывает MappedNames.Reset()
63 Вызывает NameToMappedIndex.Reset()
65 Вызывает MappedNames.Reserve(InState.MappedNames.Num())
66 Вызывает NameToMappedIndex.Reserve(InState.MappedNames.Num())
67 Перебор — for (const FString& MappedNameStr : InState.MappedNames)
69   Объявляет — const FName MappedName = FName(*MappedNameStr, NAME_NO_NUMBER_INTERNAL, /*bSplitName*/false);
70   Объявляет — const int32 NewIndex = MappedNames.Num();
71   Вызывает MappedNames.Add(MappedName)
72   Вызывает NameToMappedIndex.Add(MappedName, NewIndex)
```

<a id="sym-143158"></a>

## FConcertLocalIdentifierTable::GetState

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertIdentifierTable.cpp, строка 76 · function

```
void FConcertLocalIdentifierTable::GetState(FConcertLocalIdentifierState & OutState) const
```

AST · строки 76–83

```
78 Вызывает OutState.MappedNames.Reserve(MappedNames.Num())
79 Перебор — for (const FName& MappedName : MappedNames)
81   Вызывает OutState.MappedNames.Add(MappedName.GetPlainNameString())
```

<a id="sym-143159"></a>

## UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 25 · function

```
void UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName(FArchive & Ar,const FName & Name,FConcertLocalIdentifierTable * LocalIdentifierTable)
```

AST · строки 25–85

```
27 Объявляет — auto SerializeConcertIdentifierSource = [&Ar](EConcertIdentifierSource InSource) { Ar.Serialize(&InSource, sizeof(EConcertIdentifierSource)); };
32 Объявляет — auto SerializeIndexValue = [&Ar](int32 InIndex) { check(InIndex >= 0); uint32 UnsignedIndex = (uint32)InIndex; Ar.SerializeIntPacked(UnsignedIndex); };
39 Объявляет — bool bSerializeNumberAsPacked = true;
40 Если (const EName* Ename = Name.ToEName(); Ename && ShouldReplicateAsInteger(*Ename, Name))
42   Если (LocalIdentifierTable)
44     Вызывает SerializeConcertIdentifierSource(EConcertIdentifierSource::HardcodedIndex_FixedSizeInt32)
45     Объявляет — int32 ENameInt = (int32)*Ename;
46     Операция — Ar << ENameInt
47     Записывает в bSerializeNumberAsPacked значение false
49   Иначе
51     Вызывает SerializeConcertIdentifierSource(EConcertIdentifierSource::HardcodedIndex_PackedInt)
52     Вызывает SerializeIndexValue((int32)*Ename)
55 Иначе
55   Если (LocalIdentifierTable == FConcertLocalIdentifierTable::ForceFNameTableIndex)
57     Вызывает SerializeConcertIdentifierSource(EConcertIdentifierSource::FNameTableIndex_FixedSizeUInt32)
58     Объявляет — uint32 FNameTableIndex = Name.GetDisplayIndex().ToUnstableInt();
59     Операция — Ar << FNameTableIndex
60     Записывает в bSerializeNumberAsPacked значение false
62   Иначе
62     Если (LocalIdentifierTable)
64       Вызывает SerializeConcertIdentifierSource(EConcertIdentifierSource::LocalIdentifierTableIndex_FixedSizeInt32)
65       Объявляет — int32 IdentifierTableIndex = LocalIdentifierTable->MapName(Name);
66       Операция — Ar << IdentifierTableIndex
67       Записывает в bSerializeNumberAsPacked значение false
69     Иначе
71       Вызывает SerializeConcertIdentifierSource(EConcertIdentifierSource::PlainString)
72       Объявляет — FString PlainString = Name.GetPlainNameString();
73       Операция — Ar << PlainString
76 Объявляет — int32 NameNumber = Name.GetNumber();
77 Если (bSerializeNumberAsPacked)
79   Вызывает SerializeIndexValue(NameNumber)
81 Иначе
83   Операция — Ar << NameNumber
```

<a id="sym-143160"></a>

## UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName::__anon3232ff390102

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 28 · function

```
UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName::__anon3232ff390102(EConcertIdentifierSource InSource)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [&Ar]
29 Вызывает Ar.Serialize(&InSource, sizeof(EConcertIdentifierSource))
```

<a id="sym-143161"></a>

## UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName::__anon3232ff390202

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 33 · function

```
UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName::__anon3232ff390202(int32 InIndex)
```

Лямбда AST · строки 33–37

```
32 Захват лямбды — [&Ar]
34 Вызывает check(InIndex >= 0)
35 Объявляет — uint32 UnsignedIndex = (uint32)InIndex;
36 Вызывает Ar.SerializeIntPacked(UnsignedIndex)
```

<a id="sym-143162"></a>

## UE::Concert::Private::ConcertIdentifierArchiveUtil::ReadName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 87 · function

```
void UE::Concert::Private::ConcertIdentifierArchiveUtil::ReadName(FArchive & Ar,FName & Name,const FConcertLocalIdentifierTable * LocalIdentifierTable)
```

AST · строки 87–176

```
89 Вызывает checkf(LocalIdentifierTable != FConcertLocalIdentifierTable::ForceFNameTableIndex, TEXT("FConcertLocalIdentifierTable::ForceFNameTableIndex can only be used when writing!"))
91 Объявляет — auto SerializeIndexValue = [&Ar]() -> int32 { uint32 UnsignedIndex = 0; Ar.SerializeIntPacked(UnsignedIndex); return (int32)UnsignedIndex; };
98 Объявляет — EConcertIdentifierSource Source;
99 Вызывает Ar.Serialize(&Source, sizeof(EConcertIdentifierSource))
101 Объявляет — bool bSerializeNumberAsPacked = true;
102 Выбор ветви — switch (Source)
104   Ветка EConcertIdentifierSource::PlainString
106     Объявляет — FString PlainString;
107     Операция — Ar << PlainString
108     Записывает в Name значение FName(*PlainString, NAME_NO_NUMBER_INTERNAL, /*bSplitName*/false)
110     Выходит из ближайшего цикла или switch — break;
112   Ветка EConcertIdentifierSource::HardcodedIndex_PackedInt
114     Объявляет — const int32 HardcodedIndex = SerializeIndexValue();
115     Записывает в Name значение EName(HardcodedIndex)
117     Выходит из ближайшего цикла или switch — break;
119   Ветка EConcertIdentifierSource::HardcodedIndex_FixedSizeInt32
121     Объявляет — int32 HardcodedIndex = INDEX_NONE;
122     Операция — Ar << HardcodedIndex
123     Записывает в Name значение EName(HardcodedIndex)
124     Записывает в bSerializeNumberAsPacked значение false
126     Выходит из ближайшего цикла или switch — break;
128   Ветка EConcertIdentifierSource::LocalIdentifierTableIndex_PackedInt
130     Объявляет — const int32 IdentifierTableIndex = SerializeIndexValue();
131     Если (!LocalIdentifierTable || !LocalIdentifierTable->UnmapName(IdentifierTableIndex, Name))
133       Вызывает Ar.SetError()
134       Завершает вызов без значения
137     Выходит из ближайшего цикла или switch — break;
139   Ветка EConcertIdentifierSource::LocalIdentifierTableIndex_FixedSizeInt32
141     Объявляет — int32 IdentifierTableIndex = INDEX_NONE;
142     Операция — Ar << IdentifierTableIndex
143     Если (!LocalIdentifierTable || !LocalIdentifierTable->UnmapName(IdentifierTableIndex, Name))
145       Вызывает Ar.SetError()
146       Завершает вызов без значения
148     Записывает в bSerializeNumberAsPacked значение false
150     Выходит из ближайшего цикла или switch — break;
152   Ветка EConcertIdentifierSource::FNameTableIndex_FixedSizeUInt32
154     Объявляет — uint32 FNameTableIndex = 0;
155     Операция — Ar << FNameTableIndex
156     Записывает в Name значение FName::CreateFromDisplayId(FNameEntryId::FromUnstableInt(FNameTableIndex), 0)
157     Записывает в bSerializeNumberAsPacked значение false
159     Выходит из ближайшего цикла или switch — break;
161   Ветка default
162     Вызывает checkf(false, TEXT("Unknown EConcertIdentifierSource!"))
163     Выходит из ближайшего цикла или switch — break;
166 Объявляет — int32 NameNumber = 0;
167 Если (bSerializeNumberAsPacked)
169   Записывает в NameNumber значение SerializeIndexValue()
171 Иначе
173   Операция — Ar << NameNumber
175 Вызывает Name.SetNumber(NameNumber)
```

<a id="sym-143163"></a>

## UE::Concert::Private::ConcertIdentifierArchiveUtil::ReadName::__anon3232ff390302

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 92 · function

```
int32 UE::Concert::Private::ConcertIdentifierArchiveUtil::ReadName::__anon3232ff390302()
```

Лямбда AST · строки 92–96

```
91 Захват лямбды — [&Ar]
93 Объявляет — uint32 UnsignedIndex = 0;
94 Вызывает Ar.SerializeIntPacked(UnsignedIndex)
95 Возвращает (int32)UnsignedIndex
```

<a id="sym-143164"></a>

## FConcertIdentifierWriter::FConcertIdentifierWriter

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 180 · function

```
FConcertIdentifierWriter::FConcertIdentifierWriter(FConcertLocalIdentifierTable * InLocalIdentifierTable,TArray<uint8> & InBytes,bool bIsPersistent)
```

AST · строки 180–184

```
181 Инициализирует — : FMemoryWriter(InBytes, bIsPersistent) , LocalIdentifierTable(InLocalIdentifierTable)
183 Пустое тело функции.
```

<a id="sym-143165"></a>

## FConcertIdentifierWriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 186 · function

```
FArchive & FConcertIdentifierWriter::operator <<(FName & Name)
```

Границы Ctags · строки 186–190

```
188 Вызывает UE::Concert::Private::ConcertIdentifierArchiveUtil::WriteName(*this, Name, LocalIdentifierTable)
189 Возвращает *this
```

<a id="sym-143166"></a>

## FConcertIdentifierWriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 192 · function

```
FArchive & FConcertIdentifierWriter::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 192–196

```
194 Вызывает AssetPtr.SerializePath(*this)
195 Возвращает *this
```

<a id="sym-143167"></a>

## FConcertIdentifierWriter::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 198 · function

```
FString FConcertIdentifierWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FConcertIdentifierWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает TEXT("FConcertIdentifierWriter")
```

<a id="sym-143168"></a>

## FConcertIdentifierReader::FConcertIdentifierReader

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 204 · function

```
FConcertIdentifierReader::FConcertIdentifierReader(const FConcertLocalIdentifierTable * InLocalIdentifierTable,const TArray<uint8> & InBytes,bool bIsPersistent)
```

AST · строки 204–208

```
205 Инициализирует — : FMemoryReader(InBytes, bIsPersistent) , LocalIdentifierTable(InLocalIdentifierTable)
207 Пустое тело функции.
```

<a id="sym-143169"></a>

## FConcertIdentifierReader::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 210 · function

```
FArchive & FConcertIdentifierReader::operator <<(FName & Name)
```

Границы Ctags · строки 210–219

```
212 Если (GetError())
214   Возвращает *this
217 Вызывает UE::Concert::Private::ConcertIdentifierArchiveUtil::ReadName(*this, Name, LocalIdentifierTable)
218 Возвращает *this
```

<a id="sym-143170"></a>

## FConcertIdentifierReader::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 221 · function

```
FArchive & FConcertIdentifierReader::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 221–225

```
223 Вызывает AssetPtr.SerializePath(*this)
224 Возвращает *this
```

<a id="sym-143171"></a>

## FConcertIdentifierReader::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 227 · function

```
FString FConcertIdentifierReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FConcertIdentifierReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает TEXT("FConcertIdentifierReader")
```

<a id="sym-143172"></a>

## FConcertIdentifierRewriter::FConcertIdentifierRewriter

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 233 · function

```
FConcertIdentifierRewriter::FConcertIdentifierRewriter(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertLocalIdentifierTable * InRewriteIdentifierTable,TArray<uint8> & InBytes,bool bIsPersistent)
```

AST · строки 233–241

```
234 Инициализирует — : LocalIdentifierTable(InLocalIdentifierTable) , RewriteIdentifierTable(InRewriteIdentifierTable) , Bytes(InBytes)
238 Вызывает checkf(LocalIdentifierTable && RewriteIdentifierTable, TEXT("FConcertIdentifierRewriter can only rewrite data via an identifier table, as the rewritten data must be the same size!"))
239 Вызывает SetIsLoading(true)
240 Вызывает SetIsPersistent(bIsPersistent)
```

<a id="sym-143173"></a>

## FConcertIdentifierRewriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 243 · function

```
FArchive & FConcertIdentifierRewriter::operator <<(FName & Name)
```

Границы Ctags · строки 243–263

```
245 Если (GetError())
247   Возвращает *this
250 Объявляет — const int64 OffsetBeforeNameRead = Offset;
251 Вызывает UE::Concert::Private::ConcertIdentifierArchiveUtil::ReadName(*this, Name, LocalIdentifierTable)
252 Объявляет — const int64 OffsetAfterNameRead = Offset;
254 Если (!LocalIdentifierTable->HasMappings())
257   Возвращает *this
261 Вызывает RewriteData(OffsetBeforeNameRead, OffsetAfterNameRead - OffsetBeforeNameRead, Name)
262 Возвращает *this
```

<a id="sym-143174"></a>

## FConcertIdentifierRewriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 265 · function

```
FArchive & FConcertIdentifierRewriter::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 265–269

```
267 Вызывает AssetPtr.SerializePath(*this)
268 Возвращает *this
```

<a id="sym-143175"></a>

## FConcertIdentifierRewriter::TotalSize

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 271 · function

```
int64 FConcertIdentifierRewriter::TotalSize()
```

AST · строки 271–274

```
273 Возвращает (int64)Bytes.Num()
```

<a id="sym-143176"></a>

## FConcertIdentifierRewriter::Serialize

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 276 · function

```
void FConcertIdentifierRewriter::Serialize(void * Data,int64 Num)
```

AST · строки 276–291

```
278 Если (Num && !IsError())
281   Если (Offset + Num <= TotalSize())
283     Вызывает FMemory::Memcpy(Data, Bytes.GetData() + Offset, Num)
284     Обновляет Offset операцией += с Num
286   Иначе
288     Вызывает SetError()
```

<a id="sym-143177"></a>

## FConcertIdentifierRewriter::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/IdentifierTable/ConcertTransportArchives.cpp, строка 293 · function

```
FString FConcertIdentifierRewriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FConcertIdentifierRewriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает TEXT("FConcertIdentifierRewriter")
```

<a id="sym-143178"></a>

## FConcertScratchpad::HasValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Scratchpad/ConcertScratchpad.cpp, строка 6 · function

```
bool FConcertScratchpad::HasValue(const FName & InId) const
```

AST · строки 6–10

```
8 Объявляет — FScopeLock ScratchpadValuesLock(&ScratchpadValuesCS);
9 Возвращает ScratchpadValues.Contains(InId)
```

<a id="sym-143179"></a>

## FConcertScratchpad::InternalSetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Scratchpad/ConcertScratchpad.cpp, строка 12 · function

```
void FConcertScratchpad::InternalSetValue(const FName & InId,IScratchpadValuePtr && InValue)
```

AST · строки 12–16

```
14 Объявляет — FScopeLock ScratchpadValuesLock(&ScratchpadValuesCS);
15 Вызывает ScratchpadValues.Emplace(InId, MoveTemp(InValue))
```

<a id="sym-143180"></a>

## FConcertScratchpad::InternalGetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Scratchpad/ConcertScratchpad.cpp, строка 18 · function

```
FConcertScratchpad::IScratchpadValuePtr FConcertScratchpad::InternalGetValue(const FName & InId) const
```

AST · строки 18–22

```
20 Объявляет — FScopeLock ScratchpadValuesLock(&ScratchpadValuesCS);
21 Возвращает ScratchpadValues.FindRef(InId)
```

<a id="sym-143181"></a>

## UE::ConcertTrace::IsTracing

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/ConcertProtocolTrace.cpp, строка 7 · function

```
bool UE::ConcertTrace::IsTracing(EProtocolSuite Id)
```

AST · строки 7–12

```
11 Возвращает Trace::IsTracing() && Trace::IsChannel(TEXT("ConcertChannel"))
```

<a id="sym-143182"></a>

## UE::ConcertTrace::Init

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/ConcertProtocolTraceInternal.cpp, строка 60 · function

```
void UE::ConcertTrace::Init(const TOptional<FGuid> & LocalEndpointId,const FString & ClientDisplayName,bool bIsServer)
```

AST · строки 60–92

```
62 Объявляет — const bool bIsConnected = FTraceAuxiliary::IsConnected();
63 Объявляет — const bool bHasSentInitEventBefore = HasSentInitEventToCurrentSession();
64 Если (!bIsConnected || bHasSentInitEventBefore)
67   Завершает вызов без значения
70 Объявляет — const bool bIsChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(ConcertChannel);
71 Если (!bIsChannelEnabled)
74   Вызывает UE_LOGF(LogConcert, Warning, "Skipping Concert init event because the Concert channel is not enabled.")
75   Завершает вызов без значения
78 Вызывает OnSendInitEvent()
80 Операция — UE_TRACE_LOG(ConcertLogger, Init, ConcertChannel) << Init.Version(static_cast<uint8>(EConcertTraceVersion::Latest)) << Init.EndpointId_A(LocalEndpointId.IsSet() ? LocalEndpointId->A : 0) << Init.EndpointId_B(LocalEndpointId.IsSet() ? LocalEndpointId->B : 0) << Init.EndpointId_C(LocalEndpointId.IsSet() ? LocalEndpointId->C : 0) << Init.EndpointId_D(LocalEndpointId.IsSet() ? LocalEndpointId->D : 0) << Init.DateTimeTicks(FDateTime::UtcNow().GetTicks()) << Init.Cycle(FPlatformTime::Cycles64()) << Init.ClientDisplayName(*ClientDisplayName) << Init.IsServer(bIsServer) << Init.HasEndpointId(LocalEndpointId.IsSet()) << Init.HasDisplayName(!ClientDisplayName.IsEmpty())
```

<a id="sym-143183"></a>

## UE::ConcertTrace::LogTransmissionStart

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/ConcertProtocolTraceInternal.cpp, строка 94 · function

```
void UE::ConcertTrace::LogTransmissionStart(uint8 Protocol,uint32 SequenceId,const FSoftObjectPath & ObjectPath,const FGuid & TargetEndpointId)
```

AST · строки 94–110

```
96 Если (!ShouldTraceConcertProtocols())
98   Завершает вызов без значения
101 Операция — UE_TRACE_LOG(ConcertLogger, ObjectTransmissionStart, ConcertChannel) << ObjectTransmissionStart.DestEndpointId_A(TargetEndpointId.A) << ObjectTransmissionStart.DestEndpointId_B(TargetEndpointId.B) << ObjectTransmissionStart.DestEndpointId_C(TargetEndpointId.C) << ObjectTransmissionStart.DestEndpointId_D(TargetEndpointId.D) << ObjectTransmissionStart.Protocol(Protocol) << ObjectTransmissionStart.SequenceId(SequenceId) << ObjectTransmissionStart.ObjectPath(*ObjectPath.ToString()) << ObjectTransmissionStart.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-143184"></a>

## UE::ConcertTrace::LogTransmissionReceive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/ConcertProtocolTraceInternal.cpp, строка 112 · function

```
void UE::ConcertTrace::LogTransmissionReceive(uint8 Protocol,uint32 SequenceId,const FSoftObjectPath & ObjectPath)
```

AST · строки 112–124

```
114 Если (!ShouldTraceConcertProtocols())
116   Завершает вызов без значения
119 Операция — UE_TRACE_LOG(ConcertLogger, ObjectTransmissionReceive, ConcertChannel) << ObjectTransmissionReceive.Protocol(Protocol) << ObjectTransmissionReceive.SequenceId(SequenceId) << ObjectTransmissionReceive.ObjectPath(*ObjectPath.ToString()) << ObjectTransmissionReceive.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-143185"></a>

## UE::ConcertTrace::LogSink

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/ConcertProtocolTraceInternal.cpp, строка 126 · function

```
void UE::ConcertTrace::LogSink(uint8 Protocol,uint32 SequenceId,const ANSICHAR * SinkName,const FSoftObjectPath & ObjectPath)
```

AST · строки 126–139

```
128 Если (!ShouldTraceConcertProtocols())
130   Завершает вызов без значения
133 Операция — UE_TRACE_LOG(ConcertLogger, ObjectSink, ConcertChannel) << ObjectSink.Protocol(Protocol) << ObjectSink.SequenceId(SequenceId) << ObjectSink.SinkName(SinkName) << ObjectSink.ObjectPath(*ObjectPath.ToString()) << ObjectSink.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-143186"></a>

## UE::ConcertTrace::FConcertScopedObjectTrace::FConcertScopedObjectTrace

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/ConcertScopedObjectTrace.cpp, строка 32 · function

```
UE::ConcertTrace::FConcertScopedObjectTrace::FConcertScopedObjectTrace(uint8 InProtocol,uint32 InSequenceId,const ANSICHAR * InEventName,FSoftObjectPath InObjectPath)
```

AST · строки 32–57

```
38 Инициализирует — : bShouldTrace(ShouldTraceConcertProtocols()) , Protocol(InProtocol) , SequenceId(InSequenceId) , EventName(InEventName) , ObjectPath(MoveTemp(InObjectPath))
44 Если (!bShouldTrace)
46   Завершает вызов без значения
51 Операция — UE_TRACE_LOG(ConcertLogger, ObjectTraceBegin, ConcertChannel) << ObjectTraceBegin.Protocol(Protocol) << ObjectTraceBegin.SequenceId(SequenceId) << ObjectTraceBegin.ObjectPath(*ObjectPath.ToString()) << ObjectTraceBegin.Cycle(FPlatformTime::Cycles64()) << ObjectTraceBegin.EventName(EventName)
```

<a id="sym-143187"></a>

## UE::ConcertTrace::FConcertScopedObjectTrace::~FConcertScopedObjectTrace

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/ConcertScopedObjectTrace.cpp, строка 59 · function

```
UE::ConcertTrace::FConcertScopedObjectTrace::~FConcertScopedObjectTrace()
```

AST · строки 59–72

```
61 Если (!bShouldTrace)
63   Завершает вызов без значения
66 Операция — UE_TRACE_LOG(ConcertLogger, ObjectTraceEnd, ConcertChannel) << ObjectTraceEnd.Protocol(Protocol) << ObjectTraceEnd.SequenceId(SequenceId) << ObjectTraceEnd.ObjectPath(*ObjectPath.ToString()) << ObjectTraceEnd.Cycle(FPlatformTime::Cycles64()) << ObjectTraceEnd.EventName(EventName)
```

<a id="sym-143188"></a>

## UE::ConcertTrace::HasSentInitEventToCurrentSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/InitEventTracking.cpp, строка 20 · function

```
bool UE::ConcertTrace::HasSentInitEventToCurrentSession()
```

AST · строки 20–23

```
22 Возвращает TraceDestinationsWithInitEvent.Contains(FTraceAuxiliary::GetTraceDestinationString())
```

<a id="sym-143189"></a>

## UE::ConcertTrace::ShouldTraceConcertProtocols

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/InitEventTracking.cpp, строка 25 · function

```
bool UE::ConcertTrace::ShouldTraceConcertProtocols()
```

AST · строки 25–29

```
27 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(ConcertChannel) && HasSentInitEventToCurrentSession()
```

<a id="sym-143190"></a>

## UE::ConcertTrace::OnSendInitEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/InitEventTracking.cpp, строка 31 · function

```
void UE::ConcertTrace::OnSendInitEvent()
```

AST · строки 31–35

```
33 Вызывает UE_LOGF(LogConcert, Log, "Sending trace init event")
34 Вызывает TraceDestinationsWithInitEvent.Add(FTraceAuxiliary::GetTraceDestinationString())
```

<a id="sym-143191"></a>

## UE::ConcertTrace::HasSentInitEventToCurrentSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/InitEventTracking.h, строка 12 · prototype

```
bool UE::ConcertTrace::HasSentInitEventToCurrentSession()
```

[Разбор связанной реализации](symbols-0144.md#sym-143188)

Комментарий исходника

```
Checks whether an init event has been sent for the current trace session already.
```

<a id="sym-143192"></a>

## UE::ConcertTrace::ShouldTraceConcertProtocols

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/InitEventTracking.h, строка 15 · prototype

```
bool UE::ConcertTrace::ShouldTraceConcertProtocols()
```

[Разбор связанной реализации](symbols-0144.md#sym-143189)

Комментарий исходника

```
@return Whether protocol tracing should generate data.
```

<a id="sym-143193"></a>

## UE::ConcertTrace::OnSendInitEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/Trace/Private/InitEventTracking.h, строка 18 · prototype

```
void UE::ConcertTrace::OnSendInitEvent()
```

[Разбор связанной реализации](symbols-0144.md#sym-143190)

Комментарий исходника

```
Tracks that for the current tracing session, and init event was been sent.
```

<a id="sym-143194"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertLogGlobal.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConcert,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-143195"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertLogGlobal.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConcertDebug,UE_LOG_CONCERT_DEBUG_VERBOSITY_LEVEL,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-143196"></a>

## FConcertMessageContext::FConcertMessageContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 11 · function

```
FConcertMessageContext::FConcertMessageContext()
```

AST · строки 11–17

```
12 Инициализирует — : SenderConcertEndpointId() , UtcNow(0) , Message(nullptr) , MessageType(nullptr)
16 Пустое тело функции.
```

<a id="sym-143197"></a>

## FConcertMessageContext::FConcertMessageContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 20 · function

```
FConcertMessageContext::FConcertMessageContext(const FGuid & InSenderConcertEndpointId,const FDateTime & InUtcNow,const FConcertMessageData * InMessage,const UScriptStruct * InMessageType,const TMap<FName,FString> & InAnnotations)
```

AST · строки 20–27

```
21 Инициализирует — : SenderConcertEndpointId(InSenderConcertEndpointId) , UtcNow(InUtcNow) , Message(InMessage) , MessageType(InMessageType) , Annotations(InAnnotations)
26 Пустое тело функции.
```

<a id="sym-143198"></a>

## FConcertMessageContext::GetMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 31 · function

```
const T * FConcertMessageContext::GetMessage() const
```

AST · строки 31–35

```
33 Вызывает check(MessageType->IsChildOf(T::StaticStruct()))
34 Возвращает static_cast<const T*>(Message)
```

<a id="sym-143199"></a>

## FConcertMessageCapturedContext::FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 47 · prototype

```
FConcertMessageCapturedContext::FConcertMessageCapturedContext(const FConcertMessageContext & InContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143092)

<a id="sym-143200"></a>

## FConcertMessageCapturedContext::~FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 48 · prototype

```
FConcertMessageCapturedContext::~FConcertMessageCapturedContext()
```

[Разбор связанной реализации](symbols-0144.md#sym-143093)

<a id="sym-143201"></a>

## FConcertMessageCapturedContext::FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 50 · prototype

```
FConcertMessageCapturedContext::FConcertMessageCapturedContext(const FConcertMessageCapturedContext & Other)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-143202"></a>

## FConcertMessageCapturedContext::operator =

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 51 · prototype

```
const FConcertMessageCapturedContext & FConcertMessageCapturedContext::operator =(const FConcertMessageCapturedContext & Other)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-143203"></a>

## FConcertMessageCapturedContext::FConcertMessageCapturedContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 53 · prototype

```
FConcertMessageCapturedContext::FConcertMessageCapturedContext(FConcertMessageCapturedContext && Other)
```

[Разбор связанной реализации](symbols-0144.md#sym-143094)

<a id="sym-143204"></a>

## FConcertMessageCapturedContext::operator =

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 54 · prototype

```
const FConcertMessageCapturedContext & FConcertMessageCapturedContext::operator =(FConcertMessageCapturedContext && Other)
```

[Разбор связанной реализации](symbols-0144.md#sym-143095)

<a id="sym-143205"></a>

## FConcertMessageCapturedContext::MallocCapturedContextMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 59 · prototype

```
void FConcertMessageCapturedContext::MallocCapturedContextMessage(const FConcertMessageData * InMessage,const UScriptStruct * InMessageType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143096)

<a id="sym-143206"></a>

## FConcertMessageCapturedContext::FreeCapturedContextMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertMessageContext.h, строка 60 · prototype

```
void FConcertMessageCapturedContext::FreeCapturedContextMessage()
```

[Разбор связанной реализации](symbols-0144.md#sym-143097)

<a id="sym-143207"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EConcertMessageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-143208"></a>

## FConcertMessageData::FConcertMessageData

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 71 · function

```
FConcertMessageData::FConcertMessageData()
```

AST · строки 71–75

```
72 Инициализирует — : MessageOrderIndex(0) , ChannelId(UnreliableChannelId)
74 Пустое тело функции.
```

<a id="sym-143209"></a>

## FConcertMessageData::~FConcertMessageData

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 77 · prototype

```
FConcertMessageData::~FConcertMessageData()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143210"></a>

## FConcertMessageData::IsReliable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 79 · function

```
bool FConcertMessageData::IsReliable() const
```

Результат определяет оператор != для левого операнда ChannelId и правого операнда UnreliableChannelId.

AST · строки 79–82

```
81 Возвращает ChannelId != UnreliableChannelId
```

<a id="sym-143211"></a>

## FConcertMessageData::GetMessageFlags

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 84 · function

```
EConcertMessageFlags FConcertMessageData::GetMessageFlags() const
```

AST · строки 84–87

```
86 Возвращает IsReliable() ? EConcertMessageFlags::ReliableOrdered : EConcertMessageFlags::None
```

<a id="sym-143212"></a>

## FConcertMessageData::IsSafeToHandle

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 89 · function

```
bool FConcertMessageData::IsSafeToHandle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–92

```
91 Возвращает true
```

<a id="sym-143213"></a>

## FConcertResponseData::FConcertResponseData

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 134 · function

```
FConcertResponseData::FConcertResponseData()
```

AST · строки 134–137

```
135 Инициализирует — : ResponseCode(EConcertResponseCode::Pending)
136 Пустое тело функции.
```

<a id="sym-143214"></a>

## FConcertResponseData::FConcertResponseData

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 139 · function

```
FConcertResponseData::FConcertResponseData(EConcertResponseCode InResponseCode)
```

AST · строки 139–142

```
140 Инициализирует — : ResponseCode(InResponseCode)
141 Пустое тело функции.
```

<a id="sym-143215"></a>

## FConcertResponseData::AsFuture

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportMessages.h, строка 146 · function

```
TFuture<ResponseType> FConcertResponseData::AsFuture(ResponseType && ResponseData)
```

AST · строки 146–149

```
148 Возвращает MakeFulfilledPromise<ResponseType>(Forward<ResponseType>(ResponseData)).GetFuture()
```

<a id="sym-143216"></a>

## FConcertEndpointSettings::FConcertEndpointSettings

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/ConcertTransportSettings.h, строка 15 · function

```
FConcertEndpointSettings::FConcertEndpointSettings()
```

AST · строки 15–19

```
16 Инициализирует — : bEnableLogging(false) , PurgeProcessedMessageDelaySeconds(30) , RemoteEndpointTimeoutSeconds(60)
19 Пустое тело функции.
```

<a id="sym-143217"></a>

## FConcertEndpointContext::ToString

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 19 · function

```
FString FConcertEndpointContext::ToString() const
```

AST · строки 19–22

```
21 Возвращает FString::Printf(TEXT("%s (%s)"), *EndpointFriendlyName, *EndpointId.ToString())
```

<a id="sym-143218"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConcertMessageAcknowledgementReceived,const FConcertEndpointContext &,const TSharedRef<IConcertMessage> &,const FConcertMessageContext &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertMessageAcknowledgementReceived,const FConcertEndpointContext &,const TSharedRef<IConcertMessage> &,const FConcertMessageContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-143219"></a>

## IConcertRemoteEndpoint::~IConcertRemoteEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 58 · prototype

```
IConcertRemoteEndpoint::~IConcertRemoteEndpoint()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143220"></a>

## IConcertRemoteEndpoint::GetEndpointContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 61 · prototype

```
const FConcertEndpointContext & IConcertRemoteEndpoint::GetEndpointContext() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143221"></a>

## IConcertRemoteEndpoint::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 64 · prototype

```
FOnConcertMessageAcknowledgementReceived & IConcertRemoteEndpoint::OnConcertMessageAcknowledgementReceived()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143222"></a>

## IConcertRemoteEndpoint::SetMessageOrderIndex

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 70 · function

```
void IConcertRemoteEndpoint::SetMessageOrderIndex(const TSharedRef<IConcertMessage> & Message,uint16 OrderIndex)
```

Передаёт управление Message->SetOrderIndex с аргументами OrderIndex. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Message->SetOrderIndex(OrderIndex)
```

<a id="sym-143223"></a>

## IConcertRemoteEndpoint::SetMessageChannelId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 78 · function

```
void IConcertRemoteEndpoint::SetMessageChannelId(const TSharedRef<IConcertMessage> & Message,uint16 ChannelId)
```

Передаёт управление Message->SetChannelId с аргументами ChannelId. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Message->SetChannelId(ChannelId)
```

<a id="sym-143224"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 85 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertRemoteEndpointConnectionChanged,const FConcertEndpointContext &,EConcertRemoteEndpointConnection)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertRemoteEndpointConnectionChanged,const FConcertEndpointContext &,EConcertRemoteEndpointConnection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-143225"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 86 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint,const FConcertEndpointContext &,const FConcertEndpointContext &,const TSharedRef<IConcertMessage> &,const FConcertMessageContext &)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint,const FConcertEndpointContext &,const FConcertEndpointContext &,const TSharedRef<IConcertMessage> &,const FConcertMessageContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-143226"></a>

## IConcertLocalEndpoint::~IConcertLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 101 · prototype

```
IConcertLocalEndpoint::~IConcertLocalEndpoint()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143227"></a>

## IConcertLocalEndpoint::GetEndpointContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 104 · prototype

```
const FConcertEndpointContext & IConcertLocalEndpoint::GetEndpointContext() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143228"></a>

## IConcertLocalEndpoint::GetRemoteEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 107 · prototype

```
TArray<FConcertEndpointContext> IConcertLocalEndpoint::GetRemoteEndpoints() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143229"></a>

## IConcertLocalEndpoint::GetRemoteAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 110 · prototype

```
FMessageAddress IConcertLocalEndpoint::GetRemoteAddress(const FGuid & ConcertEndpointId) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143230"></a>

## IConcertLocalEndpoint::OnRemoteEndpointConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 113 · prototype

```
FOnConcertRemoteEndpointConnectionChanged & IConcertLocalEndpoint::OnRemoteEndpointConnectionChanged()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143231"></a>

## IConcertLocalEndpoint::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 116 · prototype

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & IConcertLocalEndpoint::OnConcertMessageAcknowledgementReceived()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143232"></a>

## IConcertLocalEndpoint::SendRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 125 · function

```
TFuture<ResponseType> IConcertLocalEndpoint::SendRequest(const RequestType & Request,const FGuid & Endpoint)
```

AST · строки 125–133

```
127 Операция — static_assert(TIsDerivedFrom<RequestType, FConcertRequestData>::IsDerived, "Sent RequestType need to be a UStruct deriving of FConcertRequestData.");
128 Операция — typedef TConcertRequest<RequestType, ResponseType> ConcertRequestType;
129 Объявляет — TSharedRef<ConcertRequestType> RequestRef = MakeShared<ConcertRequestType>(Request);
131 Вызывает InternalQueueRequest(RequestRef, Endpoint)
132 Возвращает RequestRef->GetFuture()
```

<a id="sym-143233"></a>

## IConcertLocalEndpoint::Get

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 149 · prototype

```
EventRef. IConcertLocalEndpoint::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-143234"></a>

## IConcertLocalEndpoint::InternalQueueEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 150 · prototype

```
IConcertLocalEndpoint::InternalQueueEvent(EventRef,Endpoint,Flags)
```

Вхождение вызова · строки 150–150

```
150 В теле другой функции вызывается InternalQueueEvent(EventRef, Endpoint, Flags). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-143235"></a>

## IConcertLocalEndpoint::PublishEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 158 · function

```
void IConcertLocalEndpoint::PublishEvent(const EventType & Event)
```

AST · строки 158–165

```
160 Операция — static_assert(TIsDerivedFrom<EventType, FConcertEventData>::IsDerived, "Sent EventType need to be a UStruct deriving of FConcertEventData.");
161 Операция — typedef TConcertEvent<EventType> ConcertEventType;
162 Объявляет — TSharedRef<ConcertEventType> EventRef = MakeShared<ConcertEventType>(Event);
164 Вызывает InternalPublishEvent(EventRef)
```

<a id="sym-143236"></a>

## IConcertLocalEndpoint::RegisterRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 172 · function

```
void IConcertLocalEndpoint::RegisterRequestHandler(typename TConcertFunctionRequestHandler<ResponseType>::FFuncType Func)
```

AST · строки 172–176

```
174 Операция — static_assert(TIsDerivedFrom<RequestType, FConcertRequestData>::IsDerived, "RequestType need to be a UStruct deriving of FConcertRequestData.");
175 Вызывает InternalAddRequestHandler(RequestType::StaticStruct()->GetStructPathName(), MakeShared<TConcertFunctionRequestHandler<ResponseType>>(MoveTemp(Func)))
```

<a id="sym-143237"></a>

## IConcertLocalEndpoint::RegisterRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 184 · function

```
void IConcertLocalEndpoint::RegisterRequestHandler(HandlerType * Handler,typename TConcertRawRequestHandler<ResponseType,HandlerType>::FFuncType Func)
```

AST · строки 184–188

```
186 Операция — static_assert(TIsDerivedFrom<RequestType, FConcertRequestData>::IsDerived, "RequestType need to be a UStruct deriving of FConcertRequestData.");
187 Вызывает InternalAddRequestHandler(RequestType::StaticStruct()->GetStructPathName(), MakeShared<TConcertRawRequestHandler<ResponseType, HandlerType>>(Handler, Func))
```

<a id="sym-143238"></a>

## IConcertLocalEndpoint::UnregisterRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 194 · function

```
void IConcertLocalEndpoint::UnregisterRequestHandler()
```

AST · строки 194–198

```
196 Операция — static_assert(TIsDerivedFrom<RequestType, FConcertRequestData>::IsDerived, "RequestType need to be a UStruct deriving of FConcertRequestData.");
197 Вызывает InternalRemoveRequestHandler(RequestType::StaticStruct()->GetStructPathName())
```

<a id="sym-143239"></a>

## IConcertLocalEndpoint::RegisterEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 205 · function

```
void IConcertLocalEndpoint::RegisterEventHandler(typename TConcertFunctionEventHandler::FFuncType Func)
```

AST · строки 205–209

```
207 Операция — static_assert(TIsDerivedFrom<EventType, FConcertEventData>::IsDerived, "EventType need to be a UStruct deriving of FConcertEventData.");
208 Вызывает InternalAddEventHandler(EventType::StaticStruct()->GetStructPathName(), MakeShared<TConcertFunctionEventHandler>(MoveTemp(Func)))
```

<a id="sym-143240"></a>

## IConcertLocalEndpoint::RegisterEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 217 · function

```
void IConcertLocalEndpoint::RegisterEventHandler(HandlerType * Handler,typename TConcertRawEventHandler<HandlerType>::FFuncType Func)
```

AST · строки 217–221

```
219 Операция — static_assert(TIsDerivedFrom<EventType, FConcertEventData>::IsDerived, "EventType need to be a UStruct deriving of FConcertEventData.");
220 Вызывает InternalAddEventHandler(EventType::StaticStruct()->GetStructPathName(), MakeShared<TConcertRawEventHandler<HandlerType>>(Handler, Func))
```

<a id="sym-143241"></a>

## IConcertLocalEndpoint::UnregisterEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 227 · function

```
void IConcertLocalEndpoint::UnregisterEventHandler()
```

AST · строки 227–231

```
229 Операция — static_assert(TIsDerivedFrom<EventType, FConcertEventData>::IsDerived, "EventType need to be a UStruct deriving of FConcertEventData.");
230 Вызывает InternalRemoveEventHandler(EventType::StaticStruct()->GetStructPathName())
```

<a id="sym-143242"></a>

## IConcertLocalEndpoint::SubscribeEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 239 · function

```
void IConcertLocalEndpoint::SubscribeEventHandler(HandlerType * Handler,typename TConcertRawEventHandler<HandlerType>::FFuncType Func)
```

AST · строки 239–244

```
241 Операция — static_assert(TIsDerivedFrom<EventType, FConcertEventData>::IsDerived, "EventType need to be a UStruct deriving of FConcertEventData.");
242 Вызывает InternalAddEventHandler(EventType::StaticStruct()->GetStructPathName(), MakeShared<TConcertRawEventHandler<HandlerType>>(Handler, Func))
243 Вызывает InternalSubscribeToEvent(EventType::StaticStruct()->GetStructPathName())
```

<a id="sym-143243"></a>

## IConcertLocalEndpoint::UnsubscribeEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 252 · function

```
void IConcertLocalEndpoint::UnsubscribeEventHandler()
```

AST · строки 252–263

```
254 Операция — static_assert(TIsDerivedFrom<EventType, FConcertEventData>::IsDerived, "EventType need to be a UStruct deriving of FConcertEventData.");
257 Объявляет — const FTopLevelAssetPath EventName = EventType::StaticStruct()->GetStructPathName();
258 Если (EventName.IsValid())
260   Вызывает InternalRemoveEventHandler(EventName)
261   Вызывает InternalUnsubscribeFromEvent(EventName)
```

<a id="sym-143244"></a>

## IConcertLocalEndpoint::SetMessageSendingInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 267 · function

```
void IConcertLocalEndpoint::SetMessageSendingInfo(const TSharedRef<IConcertMessage> & Message)
```

AST · строки 267–271

```
269 Вызывает Message->SetMessageId(FGuid::NewGuid())
270 Вызывает Message->SetSenderId(GetEndpointContext().EndpointId)
```

<a id="sym-143245"></a>

## IConcertLocalEndpoint::SetResponseSendingInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 274 · function

```
void IConcertLocalEndpoint::SetResponseSendingInfo(const TSharedRef<IConcertResponse> & Response,const FGuid & RequestMessageId)
```

AST · строки 274–278

```
276 Вызывает SetMessageSendingInfo(Response)
277 Вызывает Response->SetRequestMessageId(RequestMessageId)
```

<a id="sym-143246"></a>

## IConcertLocalEndpoint::InternalAddRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 283 · prototype

```
void IConcertLocalEndpoint::InternalAddRequestHandler(const FTopLevelAssetPath & RequestMessageType,const TSharedRef<IConcertRequestHandler> & Handler)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143247"></a>

## IConcertLocalEndpoint::InternalRemoveRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 288 · prototype

```
void IConcertLocalEndpoint::InternalRemoveRequestHandler(const FTopLevelAssetPath & RequestMessageType)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143248"></a>

## IConcertLocalEndpoint::InternalAddEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 293 · prototype

```
void IConcertLocalEndpoint::InternalAddEventHandler(const FTopLevelAssetPath & EventMessageType,const TSharedRef<IConcertEventHandler> & Handler)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143249"></a>

## IConcertLocalEndpoint::InternalRemoveEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 298 · prototype

```
void IConcertLocalEndpoint::InternalRemoveEventHandler(const FTopLevelAssetPath & EventMessageType)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143250"></a>

## IConcertLocalEndpoint::InternalSubscribeToEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 303 · prototype

```
void IConcertLocalEndpoint::InternalSubscribeToEvent(const FTopLevelAssetPath & EventMessageType)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143251"></a>

## IConcertLocalEndpoint::InternalUnsubscribeFromEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 308 · prototype

```
void IConcertLocalEndpoint::InternalUnsubscribeFromEvent(const FTopLevelAssetPath & EventMessageType)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143252"></a>

## IConcertLocalEndpoint::InternalQueueRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 316 · prototype

```
void IConcertLocalEndpoint::InternalQueueRequest(const TSharedRef<IConcertRequest> & Request,const FGuid & Endpoint)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143253"></a>

## IConcertLocalEndpoint::InternalQueueResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 324 · prototype

```
void IConcertLocalEndpoint::InternalQueueResponse(const TSharedRef<IConcertResponse> & Response,const FGuid & Endpoint)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143254"></a>

## IConcertLocalEndpoint::InternalQueueEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 332 · prototype

```
void IConcertLocalEndpoint::InternalQueueEvent(const TSharedRef<IConcertEvent> & Event,const FGuid & Endpoint,EConcertMessageFlags Flags)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143255"></a>

## IConcertLocalEndpoint::InternalPublishEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertEndpoint.h, строка 338 · prototype

```
void IConcertLocalEndpoint::InternalPublishEvent(const TSharedRef<IConcertEvent> & Event)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143256"></a>

## IConcertRequestHandler::~IConcertRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 17 · prototype

```
IConcertRequestHandler::~IConcertRequestHandler()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143257"></a>

## IConcertRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 24 · prototype

```
TFuture<TSharedPtr<IConcertResponse>> IConcertRequestHandler::HandleRequest(const FConcertMessageContext & Context) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143258"></a>

## IConcertEventHandler::~IConcertEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 33 · prototype

```
IConcertEventHandler::~IConcertEventHandler()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143259"></a>

## IConcertEventHandler::HandleEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 39 · prototype

```
void IConcertEventHandler::HandleEvent(const FConcertMessageContext & Context) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143260"></a>

## TConcertFunctionEventHandler::TConcertFunctionEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 51 · function

```
TConcertFunctionEventHandler::TConcertFunctionEventHandler(FFuncType InFunc)
```

AST · строки 51–53

```
52 Инициализирует — : Func(MoveTemp(InFunc))
53 Пустое тело функции.
```

<a id="sym-143261"></a>

## TConcertFunctionEventHandler::~TConcertFunctionEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 54 · prototype

```
TConcertFunctionEventHandler::~TConcertFunctionEventHandler()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143262"></a>

## TConcertFunctionEventHandler::HandleEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 56 · function

```
void TConcertFunctionEventHandler::HandleEvent(const FConcertMessageContext & Context) const
```

Передаёт управление Func с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 56–60

```
59 Вызывает Func(Context)
```

<a id="sym-143263"></a>

## TConcertRawEventHandler::TConcertRawEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 76 · function

```
TConcertRawEventHandler::TConcertRawEventHandler(HandlerType * InHandler,FFuncType InFunc)
```

AST · строки 76–81

```
77 Инициализирует — : Handler(InHandler) , Func(InFunc)
80 Вызывает check(InHandler != nullptr)
```

<a id="sym-143264"></a>

## TConcertRawEventHandler::~TConcertRawEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 82 · prototype

```
TConcertRawEventHandler::~TConcertRawEventHandler()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143265"></a>

## TConcertRawEventHandler::HandleEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 84 · function

```
void TConcertRawEventHandler::HandleEvent(const FConcertMessageContext & Context) const
```

AST с фрагментами · строки 84–87

```
86 Вызывает (Handler->*Func)(Context)
```

<a id="sym-143266"></a>

## TConcertFunctionRequestHandler::TConcertFunctionRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 104 · function

```
TConcertFunctionRequestHandler::TConcertFunctionRequestHandler(FFuncType InFunc)
```

AST · строки 104–106

```
105 Инициализирует — : Func(MoveTemp(InFunc))
106 Пустое тело функции.
```

<a id="sym-143267"></a>

## TConcertFunctionRequestHandler::~TConcertFunctionRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 107 · prototype

```
TConcertFunctionRequestHandler::~TConcertFunctionRequestHandler()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143268"></a>

## TConcertFunctionRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 109 · function

```
TFuture<TSharedPtr<IConcertResponse>> TConcertFunctionRequestHandler::HandleRequest(const FConcertMessageContext & Context) const
```

AST · строки 109–116

```
111 Возвращает Func(Context) .Next([](ResponseType&& Response) { return TSharedPtr<IConcertResponse>(MakeShared<TConcertResponse<ResponseType>>(Forward<ResponseType>(Response))); })
```

<a id="sym-143269"></a>

## TConcertFunctionRequestHandler::HandleRequest::__anonecee55520102

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 113 · function

```
TConcertFunctionRequestHandler::HandleRequest::__anonecee55520102(ResponseType&& Response)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает TSharedPtr<IConcertResponse>(MakeShared<TConcertResponse<ResponseType>>(Forward<ResponseType>(Response)))
```

<a id="sym-143270"></a>

## TConcertRawRequestHandler::TConcertRawRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 132 · function

```
TConcertRawRequestHandler::TConcertRawRequestHandler(HandlerType * InHandler,FFuncType InFunc)
```

AST · строки 132–137

```
133 Инициализирует — : Handler(InHandler) , Func(InFunc)
136 Вызывает check(InHandler != nullptr)
```

<a id="sym-143271"></a>

## TConcertRawRequestHandler::~TConcertRawRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 138 · prototype

```
TConcertRawRequestHandler::~TConcertRawRequestHandler()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143272"></a>

## TConcertRawRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 140 · function

```
TFuture<TSharedPtr<IConcertResponse>> TConcertRawRequestHandler::HandleRequest(const FConcertMessageContext & Context) const
```

AST с фрагментами · строки 140–147

```
142 Возвращает (Handler->*Func)(Context) .Next([](ResponseType&& Response) { return TSharedPtr<IConcertResponse>(MakeShared<TConcertResponse<ResponseType>>(Forward<ResponseType>(Response))); })
```

<a id="sym-143273"></a>

## TConcertRawRequestHandler::HandleRequest::__anonecee55520202

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessageHandler.h, строка 144 · function

```
TConcertRawRequestHandler::HandleRequest::__anonecee55520202(ResponseType&& Response)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает TSharedPtr<IConcertResponse>(MakeShared<TConcertResponse<ResponseType>>(Forward<ResponseType>(Response)))
```

<a id="sym-143274"></a>

## IConcertMessage::~IConcertMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 38 · prototype

```
IConcertMessage::~IConcertMessage()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143275"></a>

## IConcertMessage::GetMessageId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 41 · prototype

```
FGuid IConcertMessage::GetMessageId() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143276"></a>

## IConcertMessage::GetMessageOrderIndex

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 44 · prototype

```
uint16 IConcertMessage::GetMessageOrderIndex() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143277"></a>

## IConcertMessage::GetChannelId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 47 · prototype

```
uint16 IConcertMessage::GetChannelId() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143278"></a>

## IConcertMessage::IsReliable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 50 · prototype

```
bool IConcertMessage::IsReliable() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143279"></a>

## IConcertMessage::GetType

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 53 · prototype

```
EConcertMessageType IConcertMessage::GetType() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143280"></a>

## IConcertMessage::GetState

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 56 · prototype

```
EConcertMessageState IConcertMessage::GetState() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143281"></a>

## IConcertMessage::GetSenderId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 59 · prototype

```
const FGuid & IConcertMessage::GetSenderId() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143282"></a>

## IConcertMessage::GetCreationDate

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 62 · prototype

```
FDateTime IConcertMessage::GetCreationDate() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143283"></a>

## IConcertMessage::ConstructMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 65 · prototype

```
void * IConcertMessage::ConstructMessage() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143284"></a>

## IConcertMessage::GetMessageType

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 68 · prototype

```
UScriptStruct * IConcertMessage::GetMessageType() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143285"></a>

## IConcertMessage::GetMessageTemplate

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 71 · prototype

```
const void * IConcertMessage::GetMessageTemplate() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143286"></a>

## IConcertMessage::Acknowledge

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 74 · prototype

```
void IConcertMessage::Acknowledge(const FConcertMessageContext & ConcertContext)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143287"></a>

## IConcertMessage::TimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 77 · prototype

```
void IConcertMessage::TimeOut()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143288"></a>

## IConcertMessage::SetAnnotations

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 80 · prototype

```
void IConcertMessage::SetAnnotations(TMap<FName,FString> Annotations)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143289"></a>

## IConcertMessage::GetAnnotations

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 83 · prototype

```
const TMap<FName,FString> & IConcertMessage::GetAnnotations() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143290"></a>

## IConcertMessage::SetMessageId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 90 · prototype

```
void IConcertMessage::SetMessageId(const FGuid & MessageId)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143291"></a>

## IConcertMessage::SetOrderIndex

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 93 · prototype

```
void IConcertMessage::SetOrderIndex(uint16 OrderIndex)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143292"></a>

## IConcertMessage::SetChannelId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 96 · prototype

```
void IConcertMessage::SetChannelId(uint16 Channel)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143293"></a>

## IConcertMessage::SetSenderId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 99 · prototype

```
void IConcertMessage::SetSenderId(const FGuid & SenderId)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143294"></a>

## IConcertEvent::~IConcertEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 106 · prototype

```
IConcertEvent::~IConcertEvent()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143295"></a>

## IConcertEvent::GetType

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 108 · function

```
EConcertMessageType IConcertEvent::GetType() const
```

AST · строки 108–111

```
110 Возвращает EConcertMessageType::Event
```

<a id="sym-143296"></a>

## IConcertRequest::~IConcertRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 118 · prototype

```
IConcertRequest::~IConcertRequest()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143297"></a>

## IConcertRequest::GetType

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 120 · function

```
EConcertMessageType IConcertRequest::GetType() const
```

AST · строки 120–123

```
122 Возвращает EConcertMessageType::Request
```

<a id="sym-143298"></a>

## IConcertResponse::~IConcertResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 130 · prototype

```
IConcertResponse::~IConcertResponse()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143299"></a>

## IConcertResponse::GetType

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 132 · function

```
EConcertMessageType IConcertResponse::GetType() const
```

AST · строки 132–135

```
134 Возвращает EConcertMessageType::Response
```

<a id="sym-143300"></a>

## IConcertResponse::SetRequestMessageId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 141 · prototype

```
void IConcertResponse::SetRequestMessageId(const FGuid & RequestMessageId)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143301"></a>

## TConcertMessage::TConcertMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 152 · function

```
TConcertMessage::TConcertMessage(const MessageType & Message)
```

AST · строки 152–157

```
153 Инициализирует — : CreationDate(FDateTime::UtcNow()) , MessageState(EConcertMessageState::Pending) , MessageTemplate(Message)
156 Пустое тело функции.
```

<a id="sym-143302"></a>

## TConcertMessage::TConcertMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 159 · function

```
TConcertMessage::TConcertMessage(MessageType && Message)
```

AST · строки 159–164

```
160 Инициализирует — : CreationDate(FDateTime::UtcNow()) , MessageState(EConcertMessageState::Pending) , MessageTemplate(MoveTemp(Message))
163 Пустое тело функции.
```

<a id="sym-143303"></a>

## TConcertMessage::~TConcertMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 166 · prototype

```
TConcertMessage::~TConcertMessage()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143304"></a>

## TConcertMessage::GetMessageId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 168 · function

```
FGuid TConcertMessage::GetMessageId() const
```

AST · строки 168–171

```
170 Возвращает MessageTemplate.MessageId
```

<a id="sym-143305"></a>

## TConcertMessage::GetMessageOrderIndex

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 173 · function

```
uint16 TConcertMessage::GetMessageOrderIndex() const
```

AST · строки 173–176

```
175 Возвращает MessageTemplate.MessageOrderIndex
```

<a id="sym-143306"></a>

## TConcertMessage::GetChannelId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 178 · function

```
uint16 TConcertMessage::GetChannelId() const
```

AST · строки 178–181

```
180 Возвращает MessageTemplate.ChannelId
```

<a id="sym-143307"></a>

## TConcertMessage::IsReliable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 183 · function

```
bool TConcertMessage::IsReliable() const
```

Возвращает результат MessageTemplate.IsReliable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает MessageTemplate.IsReliable()
```

<a id="sym-143308"></a>

## TConcertMessage::GetState

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 188 · function

```
EConcertMessageState TConcertMessage::GetState() const
```

AST · строки 188–191

```
190 Возвращает MessageState
```

<a id="sym-143309"></a>

## TConcertMessage::GetSenderId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 193 · function

```
const FGuid & TConcertMessage::GetSenderId() const
```

Границы Ctags · строки 193–196

```
195 Возвращает MessageTemplate.ConcertEndpointId
```

<a id="sym-143310"></a>

## TConcertMessage::GetCreationDate

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 198 · function

```
FDateTime TConcertMessage::GetCreationDate() const
```

AST · строки 198–201

```
200 Возвращает CreationDate
```

<a id="sym-143311"></a>

## TConcertMessage::ConstructMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 203 · function

```
void * TConcertMessage::ConstructMessage() const
```

AST · строки 203–206

```
205 Возвращает FMessageEndpoint::MakeMessage<MessageType>(MessageTemplate)
```

<a id="sym-143312"></a>

## TConcertMessage::GetMessageType

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 208 · function

```
UScriptStruct * TConcertMessage::GetMessageType() const
```

Возвращает результат MessageType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает MessageType::StaticStruct()
```

<a id="sym-143313"></a>

## TConcertMessage::GetMessageTemplate

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 213 · function

```
const void * TConcertMessage::GetMessageTemplate() const
```

Применяет унарный оператор & к MessageTemplate и возвращает результат.

AST · строки 213–216

```
215 Возвращает &MessageTemplate
```

<a id="sym-143314"></a>

## TConcertMessage::Acknowledge

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 218 · function

```
void TConcertMessage::Acknowledge(const FConcertMessageContext & ConcertContext)
```

Выполняет присваивание MessageState из EConcertMessageState::Completed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в MessageState значение EConcertMessageState::Completed
```

<a id="sym-143315"></a>

## TConcertMessage::TimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 223 · function

```
void TConcertMessage::TimeOut()
```

Выполняет присваивание MessageState из EConcertMessageState::TimedOut. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в MessageState значение EConcertMessageState::TimedOut
```

<a id="sym-143316"></a>

## TConcertMessage::SetAnnotations

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 228 · function

```
void TConcertMessage::SetAnnotations(TMap<FName,FString> InAnnotations)
```

AST · строки 228–231

```
230 Записывает в Annotations значение MoveTemp(InAnnotations)
```

<a id="sym-143317"></a>

## TConcertMessage::GetAnnotations

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 233 · function

```
const TMap<FName,FString> & TConcertMessage::GetAnnotations() const
```

Границы Ctags · строки 233–236

```
235 Возвращает Annotations
```

<a id="sym-143318"></a>

## TConcertMessage::SetMessageId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 238 · function

```
void TConcertMessage::SetMessageId(const FGuid & MessageId)
```

Выполняет присваивание MessageTemplate.MessageId из MessageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в MessageTemplate.MessageId значение MessageId
```

<a id="sym-143319"></a>

## TConcertMessage::SetOrderIndex

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 243 · function

```
void TConcertMessage::SetOrderIndex(uint16 OrderIndex)
```

Выполняет присваивание MessageTemplate.MessageOrderIndex из OrderIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в MessageTemplate.MessageOrderIndex значение OrderIndex
```

<a id="sym-143320"></a>

## TConcertMessage::SetChannelId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 248 · function

```
void TConcertMessage::SetChannelId(uint16 Channel)
```

Выполняет присваивание MessageTemplate.ChannelId из Channel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в MessageTemplate.ChannelId значение Channel
```

<a id="sym-143321"></a>

## TConcertMessage::SetSenderId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 253 · function

```
void TConcertMessage::SetSenderId(const FGuid & SenderId)
```

Выполняет присваивание MessageTemplate.ConcertEndpointId из SenderId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в MessageTemplate.ConcertEndpointId значение SenderId
```

<a id="sym-143322"></a>

## TConcertEvent::TConcertEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 269 · function

```
TConcertEvent::TConcertEvent(const EventType & Event)
```

AST · строки 269–271

```
270 Инициализирует — : TConcertMessage<IConcertEvent, EventType>(Event)
271 Пустое тело функции.
```

<a id="sym-143323"></a>

## TConcertEvent::TConcertEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 273 · function

```
TConcertEvent::TConcertEvent(EventType && Event)
```

AST · строки 273–275

```
274 Инициализирует — : TConcertMessage<IConcertEvent, EventType>(MoveTemp(Event))
275 Пустое тело функции.
```

<a id="sym-143324"></a>

## TConcertEvent::~TConcertEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 277 · prototype

```
TConcertEvent::~TConcertEvent()
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143325"></a>

## TConcertRequest::TConcertRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 286 · function

```
TConcertRequest::TConcertRequest(const RequestType & Request)
```

AST · строки 286–288

```
287 Инициализирует — : TConcertMessage<IConcertRequest, RequestType>(Request)
288 Пустое тело функции.
```

<a id="sym-143326"></a>

## TConcertRequest::TConcertRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 290 · function

```
TConcertRequest::TConcertRequest(RequestType && Request)
```

AST · строки 290–292

```
291 Инициализирует — : TConcertMessage<IConcertRequest, RequestType>(MoveTemp(Request))
292 Пустое тело функции.
```

<a id="sym-143327"></a>

## TConcertRequest::~TConcertRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 294 · prototype

```
TConcertRequest::~TConcertRequest()
```

Явное объявление · строки 294–294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143328"></a>

## TConcertRequest::GetFuture

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 296 · function

```
TFuture<ResponseType> TConcertRequest::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает Promise.GetFuture()
```

<a id="sym-143329"></a>

## TConcertRequest::Acknowledge

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 301 · function

```
void TConcertRequest::Acknowledge(const FConcertMessageContext & ConcertContext)
```

AST · строки 301–334

```
303 Вызывает check(ConcertContext.Message != nullptr)
304 Если (ConcertContext.MessageType->IsChildOf(FConcertAckData::StaticStruct()))
307   Записывает в this->MessageState значение EConcertMessageState::Acknowledged
308   Завершает вызов без значения
311 Записывает в this->MessageState значение EConcertMessageState::Completed
313 Если (ConcertContext.MessageType == ResponseType::StaticStruct())
315   Объявляет — ResponseType* Response = (ResponseType*)ConcertContext.Message;
316   Вызывает Promise.SetValue(*Response)
318 Иначе
318   Если (ConcertContext.MessageType->IsChildOf(FConcertResponseData::StaticStruct()))
321     Объявляет — FConcertResponseData* GenericResponse = (FConcertResponseData*)ConcertContext.Message;
322     Объявляет — ResponseType Response;
323     Записывает в Response.ResponseCode значение GenericResponse->ResponseCode
324     Записывает в Response.Reason значение GenericResponse->Reason
325     Вызывает Promise.SetValue(MoveTemp(Response))
327   Иначе
330     Объявляет — ResponseType Response;
331     Записывает в Response.ResponseCode значение EConcertResponseCode::InvalidRequest
332     Вызывает Promise.SetValue(MoveTemp(Response))
```

<a id="sym-143330"></a>

## TConcertRequest::TimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 336 · function

```
void TConcertRequest::TimeOut()
```

AST · строки 336–346

```
338 Если (this->MessageState != EConcertMessageState::Completed)
340   Записывает в this->MessageState значение EConcertMessageState::TimedOut
342   Объявляет — ResponseType Response;
343   Записывает в Response.ResponseCode значение EConcertResponseCode::TimedOut
344   Вызывает Promise.SetValue(Response)
```

<a id="sym-143331"></a>

## TConcertResponse::TConcertResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 357 · function

```
TConcertResponse::TConcertResponse(const ResponseType & Response)
```

AST · строки 357–361

```
358 Инициализирует — : TConcertMessage<IConcertResponse, ResponseType>(Response)
360 Вызывает ValidateResponseCode()
```

<a id="sym-143332"></a>

## TConcertResponse::TConcertResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 363 · function

```
TConcertResponse::TConcertResponse(ResponseType && Response)
```

AST · строки 363–367

```
364 Инициализирует — : TConcertMessage<IConcertResponse, ResponseType>(MoveTemp(Response))
366 Вызывает ValidateResponseCode()
```

<a id="sym-143333"></a>

## TConcertResponse::~TConcertResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 369 · prototype

```
TConcertResponse::~TConcertResponse()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143334"></a>

## TConcertResponse::SetRequestMessageId

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 372 · function

```
void TConcertResponse::SetRequestMessageId(const FGuid & RequestMessageId)
```

Выполняет присваивание this->MessageTemplate.RequestMessageId из RequestMessageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в this->MessageTemplate.RequestMessageId значение RequestMessageId
```

<a id="sym-143335"></a>

## TConcertResponse::ValidateResponseCode

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertMessages.h, строка 379 · function

```
void TConcertResponse::ValidateResponseCode()
```

AST · строки 379–382

```
381 Записывает в this->MessageTemplate.ResponseCode значение this->MessageTemplate.ResponseCode == EConcertResponseCode::Pending ? EConcertResponseCode::Success : this->MessageTemplate.ResponseCode
```

<a id="sym-143336"></a>

## IConcertTransportLogger::~IConcertTransportLogger

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 29 · prototype

```
IConcertTransportLogger::~IConcertTransportLogger()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143337"></a>

## IConcertTransportLogger::IsLogging

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 32 · prototype

```
bool IConcertTransportLogger::IsLogging() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143338"></a>

## IConcertTransportLogger::StartLogging

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 35 · prototype

```
void IConcertTransportLogger::StartLogging()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143339"></a>

## IConcertTransportLogger::StopLogging

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 38 · prototype

```
void IConcertTransportLogger::StopLogging()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143340"></a>

## IConcertTransportLogger::FlushLog

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 41 · prototype

```
void IConcertTransportLogger::FlushLog()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143341"></a>

## IConcertTransportLogger::LogTimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 44 · prototype

```
void IConcertTransportLogger::LogTimeOut(const TSharedRef<IConcertMessage> & Message,const FGuid & EndpointId,const FDateTime & UtcNow)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143342"></a>

## IConcertTransportLogger::LogSendAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 47 · prototype

```
void IConcertTransportLogger::LogSendAck(const FConcertAckData & AckData,const FGuid & DestEndpoint)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143343"></a>

## IConcertTransportLogger::LogSendEndpointClosed

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 50 · prototype

```
void IConcertTransportLogger::LogSendEndpointClosed(const FConcertEndpointClosedData & EndpointClosedData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143344"></a>

## IConcertTransportLogger::LogSendReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 53 · prototype

```
void IConcertTransportLogger::LogSendReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143345"></a>

## IConcertTransportLogger::LogReceiveReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 56 · prototype

```
void IConcertTransportLogger::LogReceiveReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143346"></a>

## IConcertTransportLogger::LogPublish

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 59 · prototype

```
void IConcertTransportLogger::LogPublish(const TSharedRef<IConcertMessage> & Message)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143347"></a>

## IConcertTransportLogger::LogSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 62 · prototype

```
void IConcertTransportLogger::LogSend(const TSharedRef<IConcertMessage> & Message,const FGuid & DestEndpoint)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143348"></a>

## IConcertTransportLogger::LogMessageReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 65 · prototype

```
void IConcertTransportLogger::LogMessageReceived(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143349"></a>

## IConcertTransportLogger::LogMessageQueued

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 68 · prototype

```
void IConcertTransportLogger::LogMessageQueued(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143350"></a>

## IConcertTransportLogger::LogMessageDiscarded

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 71 · prototype

```
void IConcertTransportLogger::LogMessageDiscarded(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint,const EMessageDiscardedReason Reason)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143351"></a>

## IConcertTransportLogger::LogProcessEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 74 · prototype

```
void IConcertTransportLogger::LogProcessEvent(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143352"></a>

## IConcertTransportLogger::LogProcessRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 77 · prototype

```
void IConcertTransportLogger::LogProcessRequest(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143353"></a>

## IConcertTransportLogger::LogProcessResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 80 · prototype

```
void IConcertTransportLogger::LogProcessResponse(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143354"></a>

## IConcertTransportLogger::LogProcessAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 83 · prototype

```
void IConcertTransportLogger::LogProcessAck(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143355"></a>

## IConcertTransportLogger::LogRemoteEndpointDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 86 · prototype

```
void IConcertTransportLogger::LogRemoteEndpointDiscovery(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143356"></a>

## IConcertTransportLogger::LogRemoteEndpointTimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 89 · prototype

```
void IConcertTransportLogger::LogRemoteEndpointTimeOut(const FGuid & EndpointId,const FDateTime & UtcNow)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143357"></a>

## IConcertTransportLogger::LogRemoteEndpointClosure

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 92 · prototype

```
void IConcertTransportLogger::LogRemoteEndpointClosure(const FGuid & EndpointId,const FDateTime & UtcNow)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143358"></a>

## FConcertTransportLoggerWrapper::FConcertTransportLoggerWrapper

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 101 · function

```
FConcertTransportLoggerWrapper::FConcertTransportLoggerWrapper(const IConcertTransportLoggerPtr & InLogger)
```

AST · строки 101–104

```
102 Инициализирует — : Logger(InLogger)
103 Пустое тело функции.
```

<a id="sym-143359"></a>

## FConcertTransportLoggerWrapper::GetLogger

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 106 · function

```
IConcertTransportLoggerPtr FConcertTransportLoggerWrapper::GetLogger() const
```

AST · строки 106–109

```
108 Возвращает Logger
```

<a id="sym-143360"></a>

## FConcertTransportLoggerWrapper::IsLogging

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 111 · function

```
bool FConcertTransportLoggerWrapper::IsLogging() const
```

AST · строки 111–114

```
113 Возвращает Logger.IsValid() && Logger->IsLogging()
```

<a id="sym-143361"></a>

## FConcertTransportLoggerWrapper::StartLogging

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 116 · function

```
void FConcertTransportLoggerWrapper::StartLogging() const
```

AST · строки 116–122

```
118 Если (Logger.IsValid())
120   Вызывает Logger->StartLogging()
```

<a id="sym-143362"></a>

## FConcertTransportLoggerWrapper::StopLogging

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 124 · function

```
void FConcertTransportLoggerWrapper::StopLogging() const
```

AST · строки 124–130

```
126 Если (Logger.IsValid())
128   Вызывает Logger->StopLogging()
```

<a id="sym-143363"></a>

## FConcertTransportLoggerWrapper::FlushLog

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 132 · function

```
void FConcertTransportLoggerWrapper::FlushLog() const
```

AST · строки 132–138

```
134 Если (Logger.IsValid())
136   Вызывает Logger->FlushLog()
```

<a id="sym-143364"></a>

## FConcertTransportLoggerWrapper::LogTimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 140 · function

```
void FConcertTransportLoggerWrapper::LogTimeOut(const TSharedRef<IConcertMessage> & Message,const FGuid & EndpointId,const FDateTime & UtcNow) const
```

AST · строки 140–146

```
142 Если (Logger.IsValid())
144   Вызывает Logger->LogTimeOut(Message, EndpointId, UtcNow)
```

<a id="sym-143365"></a>

## FConcertTransportLoggerWrapper::LogSendAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 148 · function

```
void FConcertTransportLoggerWrapper::LogSendAck(const FConcertAckData & AckData,const FGuid & DestEndpoint) const
```

AST · строки 148–154

```
150 Если (Logger.IsValid())
152   Вызывает Logger->LogSendAck(AckData, DestEndpoint)
```

<a id="sym-143366"></a>

## FConcertTransportLoggerWrapper::LogSendEndpointClosed

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 156 · function

```
void FConcertTransportLoggerWrapper::LogSendEndpointClosed(const FConcertEndpointClosedData & EndpointClosedData,const FGuid & DestEndpoint,const FDateTime & UtcNow) const
```

AST · строки 156–162

```
158 Если (Logger.IsValid())
160   Вызывает Logger->LogSendEndpointClosed(EndpointClosedData, DestEndpoint, UtcNow)
```

<a id="sym-143367"></a>

## FConcertTransportLoggerWrapper::LogSendReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 164 · function

```
void FConcertTransportLoggerWrapper::LogSendReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

AST · строки 164–170

```
166 Если (Logger.IsValid())
168   Вызывает Logger->LogSendReliableHandshake(ReliableHandshakeData, DestEndpoint, UtcNow)
```

<a id="sym-143368"></a>

## FConcertTransportLoggerWrapper::LogReceiveReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 172 · function

```
void FConcertTransportLoggerWrapper::LogReceiveReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & SrcEndpoint,const FDateTime & UtcNow)
```

AST · строки 172–178

```
174 Если (Logger.IsValid())
176   Вызывает Logger->LogReceiveReliableHandshake(ReliableHandshakeData, SrcEndpoint, UtcNow)
```

<a id="sym-143369"></a>

## FConcertTransportLoggerWrapper::LogPublish

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 180 · function

```
void FConcertTransportLoggerWrapper::LogPublish(const TSharedRef<IConcertMessage> & Message) const
```

AST · строки 180–186

```
182 Если (Logger.IsValid())
184   Вызывает Logger->LogPublish(Message)
```

<a id="sym-143370"></a>

## FConcertTransportLoggerWrapper::LogSend

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 188 · function

```
void FConcertTransportLoggerWrapper::LogSend(const TSharedRef<IConcertMessage> & Message,const FGuid & DestEndpoint) const
```

AST · строки 188–194

```
190 Если (Logger.IsValid())
192   Вызывает Logger->LogSend(Message, DestEndpoint)
```

<a id="sym-143371"></a>

## FConcertTransportLoggerWrapper::LogMessageReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 196 · function

```
void FConcertTransportLoggerWrapper::LogMessageReceived(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 196–202

```
198 Если (Logger.IsValid())
200   Вызывает Logger->LogMessageReceived(ConcertContext, DestEndpoint)
```

<a id="sym-143372"></a>

## FConcertTransportLoggerWrapper::LogMessageQueued

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 204 · function

```
void FConcertTransportLoggerWrapper::LogMessageQueued(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 204–210

```
206 Если (Logger.IsValid())
208   Вызывает Logger->LogMessageQueued(ConcertContext, DestEndpoint)
```

<a id="sym-143373"></a>

## FConcertTransportLoggerWrapper::LogMessageDiscarded

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 212 · function

```
void FConcertTransportLoggerWrapper::LogMessageDiscarded(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint,const IConcertTransportLogger::EMessageDiscardedReason Reason) const
```

AST · строки 212–218

```
214 Если (Logger.IsValid())
216   Вызывает Logger->LogMessageDiscarded(ConcertContext, DestEndpoint, Reason)
```

<a id="sym-143374"></a>

## FConcertTransportLoggerWrapper::LogProcessEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 220 · function

```
void FConcertTransportLoggerWrapper::LogProcessEvent(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 220–226

```
222 Если (Logger.IsValid())
224   Вызывает Logger->LogProcessEvent(ConcertContext, DestEndpoint)
```

<a id="sym-143375"></a>

## FConcertTransportLoggerWrapper::LogProcessRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 228 · function

```
void FConcertTransportLoggerWrapper::LogProcessRequest(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 228–234

```
230 Если (Logger.IsValid())
232   Вызывает Logger->LogProcessRequest(ConcertContext, DestEndpoint)
```

<a id="sym-143376"></a>

## FConcertTransportLoggerWrapper::LogProcessResponse

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 236 · function

```
void FConcertTransportLoggerWrapper::LogProcessResponse(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 236–242

```
238 Если (Logger.IsValid())
240   Вызывает Logger->LogProcessResponse(ConcertContext, DestEndpoint)
```

<a id="sym-143377"></a>

## FConcertTransportLoggerWrapper::LogProcessAck

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 244 · function

```
void FConcertTransportLoggerWrapper::LogProcessAck(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 244–250

```
246 Если (Logger.IsValid())
248   Вызывает Logger->LogProcessAck(ConcertContext, DestEndpoint)
```

<a id="sym-143378"></a>

## FConcertTransportLoggerWrapper::LogRemoteEndpointDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 252 · function

```
void FConcertTransportLoggerWrapper::LogRemoteEndpointDiscovery(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint) const
```

AST · строки 252–258

```
254 Если (Logger.IsValid())
256   Вызывает Logger->LogRemoteEndpointDiscovery(ConcertContext, DestEndpoint)
```

<a id="sym-143379"></a>

## FConcertTransportLoggerWrapper::LogRemoteEndpointTimeOut

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 260 · function

```
void FConcertTransportLoggerWrapper::LogRemoteEndpointTimeOut(const FGuid & EndpointId,const FDateTime & UtcNow) const
```

AST · строки 260–266

```
262 Если (Logger.IsValid())
264   Вызывает Logger->LogRemoteEndpointTimeOut(EndpointId, UtcNow)
```

<a id="sym-143380"></a>

## FConcertTransportLoggerWrapper::LogRemoteEndpointClosure

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 268 · function

```
void FConcertTransportLoggerWrapper::LogRemoteEndpointClosure(const FGuid & EndpointId,const FDateTime & UtcNow) const
```

AST · строки 268–274

```
270 Если (Logger.IsValid())
272   Вызывает Logger->LogRemoteEndpointClosure(EndpointId, UtcNow)
```

<a id="sym-143381"></a>

## FConcertTransportLoggerWrapper::Reset

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportLogger.h, строка 276 · function

```
void FConcertTransportLoggerWrapper::Reset()
```

Передаёт управление Logger.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает Logger.Reset()
```

<a id="sym-143382"></a>

## IConcertEndpointProvider::~IConcertEndpointProvider

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportModule.h, строка 19 · prototype

```
IConcertEndpointProvider::~IConcertEndpointProvider()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143383"></a>

## IConcertEndpointProvider::CreateLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportModule.h, строка 22 · prototype

```
TSharedPtr<IConcertLocalEndpoint> IConcertEndpointProvider::CreateLocalEndpoint(const FString & InEndpointFriendlyName,const FConcertEndpointSettings & InEndpointSettings,const FConcertTransportLoggerFactory & InLogFactory) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143384"></a>

## IConcertTransportModule::Get

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportModule.h, строка 37 · function

```
IConcertTransportModule & IConcertTransportModule::Get()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static const FName ModuleName = "ConcertTransport";
40 Возвращает FModuleManager::LoadModuleChecked<IConcertTransportModule>(ModuleName)
```

<a id="sym-143385"></a>

## IConcertTransportModule::IsAvailable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportModule.h, строка 48 · function

```
bool IConcertTransportModule::IsAvailable()
```

AST · строки 48–52

```
50 Объявляет — static const FName ModuleName = "ConcertTransport";
51 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-143386"></a>

## IConcertTransportModule::CreateEndpointProvider

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IConcertTransportModule.h, строка 55 · prototype

```
TSharedPtr<IConcertEndpointProvider> IConcertTransportModule::CreateEndpointProvider() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143387"></a>

## TConcertIdentifierTable_CaseSensitivePlainNameKeyFuncs::GetSetKey

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 14 · function

```
const FName & TConcertIdentifierTable_CaseSensitivePlainNameKeyFuncs::GetSetKey(const TPair<FName,ValueType> & Element)
```

Границы Ctags · строки 14–17

```
16 Возвращает Element.Key
```

<a id="sym-143388"></a>

## TConcertIdentifierTable_CaseSensitivePlainNameKeyFuncs::Matches

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 18 · function

```
bool TConcertIdentifierTable_CaseSensitivePlainNameKeyFuncs::Matches(const FName & A,const FName & B)
```

AST · строки 18–21

```
20 Возвращает A.GetDisplayIndex() == B.GetDisplayIndex()
```

<a id="sym-143389"></a>

## TConcertIdentifierTable_CaseSensitivePlainNameKeyFuncs::GetKeyHash

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 22 · function

```
uint32 TConcertIdentifierTable_CaseSensitivePlainNameKeyFuncs::GetKeyHash(const FName & Key)
```

AST · строки 22–25

```
24 Возвращает GetTypeHash(Key.GetDisplayIndex())
```

<a id="sym-143390"></a>

## FConcertLocalIdentifierTable::FConcertLocalIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 32 · prototype

```
FConcertLocalIdentifierTable::FConcertLocalIdentifierTable()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143391"></a>

## FConcertLocalIdentifierTable::FConcertLocalIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 33 · prototype

```
UE_API FConcertLocalIdentifierTable::FConcertLocalIdentifierTable(const FConcertLocalIdentifierState & InState)
```

[Разбор связанной реализации](symbols-0144.md#sym-143151)

<a id="sym-143392"></a>

## FConcertLocalIdentifierTable::HasMappings

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 43 · prototype

```
UE_API bool FConcertLocalIdentifierTable::HasMappings() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143152)

Комментарий исходника

```
Does this table have any mappings in it?
```

<a id="sym-143393"></a>

## FConcertLocalIdentifierTable::MapName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 48 · prototype

```
UE_API int32 FConcertLocalIdentifierTable::MapName(const FName & InName)
```

[Разбор связанной реализации](symbols-0144.md#sym-143153)

Комментарий исходника

```
Map the given name to its identifier index.
```

<a id="sym-143394"></a>

## FConcertLocalIdentifierTable::UnmapName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 54 · prototype

```
UE_API bool FConcertLocalIdentifierTable::UnmapName(const int32 InIndex,FName & OutName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143154)

Комментарий исходника

```
Unmap the given name from its identifier index (or NAME_None).
@return true if the name was unmapped, false if the name wasn't mapped (OutName will be set to NAME_None).
```

<a id="sym-143395"></a>

## FConcertLocalIdentifierTable::HasName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 59 · prototype

```
UE_API bool FConcertLocalIdentifierTable::HasName(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143155)

Комментарий исходника

```
Is the given identifier index mapped?
```

<a id="sym-143396"></a>

## FConcertLocalIdentifierTable::HasName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 64 · prototype

```
UE_API bool FConcertLocalIdentifierTable::HasName(const FName & InName,int32 * OutIndexPtr=nullptr) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143156)

Комментарий исходника

```
Is the given name mapped?
```

<a id="sym-143397"></a>

## FConcertLocalIdentifierTable::SetState

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 69 · prototype

```
UE_API void FConcertLocalIdentifierTable::SetState(const FConcertLocalIdentifierState & InState)
```

[Разбор связанной реализации](symbols-0144.md#sym-143157)

Комментарий исходника

```
Set the state of this identifier table.
```

<a id="sym-143398"></a>

## FConcertLocalIdentifierTable::GetState

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTable.h, строка 74 · prototype

```
UE_API void FConcertLocalIdentifierTable::GetState(FConcertLocalIdentifierState & OutState) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143158)

Комментарий исходника

```
Get the state of this identifier table.
```

<a id="sym-143399"></a>

## FConcertLocalIdentifierState::Reset

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTableData.h, строка 13 · function

```
void FConcertLocalIdentifierState::Reset(const int32 NewSize=0)
```

Передаёт управление MappedNames.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает MappedNames.Reset(NewSize)
```

<a id="sym-143400"></a>

## FConcertLocalIdentifierState::Empty

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTableData.h, строка 18 · function

```
void FConcertLocalIdentifierState::Empty(const int32 Slack=0)
```

Передаёт управление MappedNames.Empty с аргументами Slack. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает MappedNames.Empty(Slack)
```

<a id="sym-143401"></a>

## FConcertLocalIdentifierState::IsEmpty

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertIdentifierTableData.h, строка 23 · function

```
bool FConcertLocalIdentifierState::IsEmpty() const
```

AST · строки 23–26

```
25 Возвращает MappedNames.Num() == 0
```

<a id="sym-143402"></a>

## FConcertIdentifierWriter::FConcertIdentifierWriter

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 17 · prototype

```
UE_API FConcertIdentifierWriter::FConcertIdentifierWriter(FConcertLocalIdentifierTable * InLocalIdentifierTable,TArray<uint8> & InBytes,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143164)

<a id="sym-143403"></a>

## FConcertIdentifierWriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 22 · prototype

```
UE_API FArchive & FConcertIdentifierWriter::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-0144.md#sym-143165)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-143404"></a>

## FConcertIdentifierWriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 23 · prototype

```
UE_API FArchive & FConcertIdentifierWriter::operator <<(FSoftObjectPath & AssetPtr)
```

[Разбор связанной реализации](symbols-0144.md#sym-143166)

<a id="sym-143405"></a>

## FConcertIdentifierWriter::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 24 · prototype

```
UE_API FString FConcertIdentifierWriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143167)

<a id="sym-143406"></a>

## FConcertIdentifierWriter::GetLocalIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 28 · function

```
FConcertLocalIdentifierTable * FConcertIdentifierWriter::GetLocalIdentifierTable() const
```

AST · строки 28–28

```
28 Возвращает LocalIdentifierTable
```

<a id="sym-143407"></a>

## FConcertIdentifierReader::FConcertIdentifierReader

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 38 · prototype

```
UE_API FConcertIdentifierReader::FConcertIdentifierReader(const FConcertLocalIdentifierTable * InLocalIdentifierTable,const TArray<uint8> & InBytes,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143168)

<a id="sym-143408"></a>

## FConcertIdentifierReader::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 43 · prototype

```
UE_API FArchive & FConcertIdentifierReader::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-0144.md#sym-143169)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-143409"></a>

## FConcertIdentifierReader::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 44 · prototype

```
UE_API FArchive & FConcertIdentifierReader::operator <<(FSoftObjectPath & AssetPtr)
```

[Разбор связанной реализации](symbols-0144.md#sym-143170)

<a id="sym-143410"></a>

## FConcertIdentifierReader::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 45 · prototype

```
UE_API FString FConcertIdentifierReader::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143171)

<a id="sym-143411"></a>

## FConcertIdentifierReader::GetLocalIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 49 · function

```
const FConcertLocalIdentifierTable * FConcertIdentifierReader::GetLocalIdentifierTable() const
```

AST · строки 49–49

```
49 Возвращает LocalIdentifierTable
```

<a id="sym-143412"></a>

## FConcertIdentifierRewriter::FConcertIdentifierRewriter

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 59 · prototype

```
UE_API FConcertIdentifierRewriter::FConcertIdentifierRewriter(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertLocalIdentifierTable * InRewriteIdentifierTable,TArray<uint8> & InBytes,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143172)

<a id="sym-143413"></a>

## FConcertIdentifierRewriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 64 · prototype

```
UE_API FArchive & FConcertIdentifierRewriter::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-0144.md#sym-143173)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-143414"></a>

## FConcertIdentifierRewriter::operator <<

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 65 · prototype

```
UE_API FArchive & FConcertIdentifierRewriter::operator <<(FSoftObjectPath & AssetPtr)
```

[Разбор связанной реализации](symbols-0144.md#sym-143174)

<a id="sym-143415"></a>

## FConcertIdentifierRewriter::TotalSize

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 66 · prototype

```
UE_API int64 FConcertIdentifierRewriter::TotalSize()
```

[Разбор связанной реализации](symbols-0144.md#sym-143175)

<a id="sym-143416"></a>

## FConcertIdentifierRewriter::Serialize

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 67 · prototype

```
UE_API void FConcertIdentifierRewriter::Serialize(void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-0144.md#sym-143176)

<a id="sym-143417"></a>

## FConcertIdentifierRewriter::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 68 · prototype

```
UE_API FString FConcertIdentifierRewriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143177)

<a id="sym-143418"></a>

## FConcertIdentifierRewriter::GetLocalIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 72 · function

```
const FConcertLocalIdentifierTable * FConcertIdentifierRewriter::GetLocalIdentifierTable() const
```

AST · строки 72–72

```
72 Возвращает LocalIdentifierTable
```

<a id="sym-143419"></a>

## FConcertIdentifierRewriter::GetRewriteIdentifierTable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 73 · function

```
FConcertLocalIdentifierTable * FConcertIdentifierRewriter::GetRewriteIdentifierTable() const
```

AST · строки 73–73

```
73 Возвращает RewriteIdentifierTable
```

<a id="sym-143420"></a>

## FConcertIdentifierRewriter::RewriteData

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/IdentifierTable/ConcertTransportArchives.h, строка 76 · function

```
void FConcertIdentifierRewriter::RewriteData(const int64 OldDataOffset,const int64 OldDataSize,T & NewData)
```

AST с фрагментами · строки 76–99

```
80 Вызывает ScratchBytes.Reset()
81 Объявляет — FConcertIdentifierWriter ScratchWriter(RewriteIdentifierTable, ScratchBytes, IsPersistent());
82 Вызывает checkf(ScratchBytes.Num() == 0, TEXT("FConcertIdentifierWriter wrote extra data!"))
83 Операция — ScratchWriter << NewData
89 Объявляет — const int64 NewDataSize = ScratchBytes.Num();
90 Если (ensureAlwaysMsgf(OldDataSize == NewDataSize, TEXT("FConcertIdentifierRewriter: Rewritten data must be the same size to avoid issues with tagged property serialization! (old: %" INT64_FMT ", new: %" INT64_FMT ")"), OldDataSize, NewDataSize))
92   Вызывает FMemory::Memcpy(Bytes.GetData() + OldDataOffset, ScratchBytes.GetData(), NewDataSize)
94 Иначе
96   Вызывает SetError()
```

<a id="sym-143421"></a>

## FConcertScratchpad::IScratchpadValue::~IScratchpadValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 16 · prototype

```
FConcertScratchpad::IScratchpadValue::~IScratchpadValue()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143422"></a>

## FConcertScratchpad::IScratchpadValue::GetValuePtr

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 17 · prototype

```
void * FConcertScratchpad::IScratchpadValue::GetValuePtr()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143423"></a>

## FConcertScratchpad::IScratchpadValue::GetValuePtr

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 18 · prototype

```
const void * FConcertScratchpad::IScratchpadValue::GetValuePtr() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-143424"></a>

## FConcertScratchpad::TScratchpadValue::TScratchpadValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 26 · function

```
FConcertScratchpad::TScratchpadValue::TScratchpadValue(T && InValue)
```

AST · строки 26–29

```
27 Инициализирует — : Value(Forward<T>(InValue))
28 Пустое тело функции.
```

<a id="sym-143425"></a>

## FConcertScratchpad::TScratchpadValue::GetValuePtr

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 31 · function

```
void * FConcertScratchpad::TScratchpadValue::GetValuePtr()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 31–34

```
33 Возвращает &Value
```

<a id="sym-143426"></a>

## FConcertScratchpad::TScratchpadValue::GetValuePtr

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 36 · function

```
const void * FConcertScratchpad::TScratchpadValue::GetValuePtr() const
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 36–39

```
38 Возвращает &Value
```

<a id="sym-143427"></a>

## FConcertScratchpad::HasValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 48 · prototype

```
UE_API bool FConcertScratchpad::HasValue(const FName & InId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143178)

Комментарий исходника

```
Does the scratchpad have a value for the given key?
```

<a id="sym-143428"></a>

## FConcertScratchpad::SetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 54 · function

```
void FConcertScratchpad::SetValue(const FName & InId,const T & InValue)
```

AST · строки 54–57

```
56 Вызывает InternalSetValue(InId, MakeShared<TScratchpadValue<T>, ESPMode::ThreadSafe>(CopyTemp(InValue)))
```

<a id="sym-143429"></a>

## FConcertScratchpad::SetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 63 · function

```
void FConcertScratchpad::SetValue(const FName & InId,T && InValue)
```

AST · строки 63–66

```
65 Вызывает InternalSetValue(InId, MakeShared<TScratchpadValue<T>, ESPMode::ThreadSafe>(Forward<T>(InValue)))
```

<a id="sym-143430"></a>

## FConcertScratchpad::GetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 72 · function

```
T * FConcertScratchpad::GetValue(const FName & InId)
```

AST · строки 72–76

```
74 Объявляет — IScratchpadValuePtr ScratchpadValue = InternalGetValue(InId);
75 Возвращает ScratchpadValue.IsValid() ? static_cast<T*>(ScratchpadValue->GetValuePtr()) : nullptr
```

<a id="sym-143431"></a>

## FConcertScratchpad::GetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 82 · function

```
const T * FConcertScratchpad::GetValue(const FName & InId) const
```

AST · строки 82–86

```
84 Объявляет — IScratchpadValuePtr ScratchpadValue = InternalGetValue(InId);
85 Возвращает ScratchpadValue.IsValid() ? static_cast<T*>(ScratchpadValue->GetValuePtr()) : nullptr
```

<a id="sym-143432"></a>

## FConcertScratchpad::GetValueChecked

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 92 · function

```
T & FConcertScratchpad::GetValueChecked(const FName & InId)
```

Границы Ctags · строки 92–97

```
94 Объявляет — T* ValuePtr = GetValue<T>(InId);
95 Вызывает check(ValuePtr)
96 Возвращает *ValuePtr
```

<a id="sym-143433"></a>

## FConcertScratchpad::GetValueChecked

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 103 · function

```
const T & FConcertScratchpad::GetValueChecked(const FName & InId) const
```

Границы Ctags · строки 103–108

```
105 Объявляет — const T* ValuePtr = GetValue<T>(InId);
106 Вызывает check(ValuePtr)
107 Возвращает *ValuePtr
```

<a id="sym-143434"></a>

## FConcertScratchpad::InternalSetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 114 · prototype

```
UE_API void FConcertScratchpad::InternalSetValue(const FName & InId,IScratchpadValuePtr && InValue)
```

[Разбор связанной реализации](symbols-0144.md#sym-143179)

Комментарий исходника

```
Set the internal scratchpad value associated with the given key.
```

<a id="sym-143435"></a>

## FConcertScratchpad::InternalGetValue

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Scratchpad/ConcertScratchpad.h, строка 119 · prototype

```
UE_API IScratchpadValuePtr FConcertScratchpad::InternalGetValue(const FName & InId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143180)

Комментарий исходника

```
Get the internal scratchpad value associated with the given key (if any).
```

<a id="sym-143436"></a>

## UE::ConcertTrace::ProtocolSuiteToInt

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/ConcertProtocolTrace.h, строка 49 · function

```
uint8 UE::ConcertTrace::ProtocolSuiteToInt(EProtocolSuite Id)
```

AST · строки 49–49

```
49 Возвращает static_cast<uint8>(Id)
```

<a id="sym-143437"></a>

## UE::ConcertTrace::IsTracing

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/ConcertProtocolTrace.h, строка 52 · prototype

```
bool UE::ConcertTrace::IsTracing(EProtocolSuite Id)
```

[Разбор связанной реализации](symbols-0144.md#sym-143181)

Комментарий исходника

```
@return Whether the given protocol is currently being traced
```

<a id="sym-143438"></a>

## UE::ConcertTrace::IsTracingReplication

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/ConcertProtocolTrace.h, строка 54 · function

```
bool UE::ConcertTrace::IsTracingReplication()
```

Возвращает результат IsTracing с аргументами EProtocolSuite::Replication. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает IsTracing(EProtocolSuite::Replication)
```

<a id="sym-143439"></a>

## UE::ConcertTrace::Init

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertProtocolTraceInternal.h, строка 24 · prototype

```
void UE::ConcertTrace::Init(const TOptional<FGuid> & LocalEndpointId,const FString & ClientDisplayName,bool bIsServer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143182)

<a id="sym-143440"></a>

## UE::ConcertTrace::LogTransmissionStart

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertProtocolTraceInternal.h, строка 25 · prototype

```
void UE::ConcertTrace::LogTransmissionStart(uint8 Protocol,uint32 SequenceId,const FSoftObjectPath & ObjectPath,const FGuid & TargetEndpointId)
```

[Разбор связанной реализации](symbols-0144.md#sym-143183)

<a id="sym-143441"></a>

## UE::ConcertTrace::LogTransmissionReceive

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertProtocolTraceInternal.h, строка 26 · prototype

```
void UE::ConcertTrace::LogTransmissionReceive(uint8 Protocol,uint32 SequenceId,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0144.md#sym-143184)

<a id="sym-143442"></a>

## UE::ConcertTrace::LogSink

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertProtocolTraceInternal.h, строка 27 · prototype

```
void UE::ConcertTrace::LogSink(uint8 Protocol,uint32 SequenceId,const ANSICHAR * SinkName,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0144.md#sym-143185)

<a id="sym-143443"></a>

## UE::ConcertTrace::Private::FConcertReplicationSequenceContext::ToString

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertReplicationSequenceContext.h, строка 15 · function

```
FString UE::ConcertTrace::Private::FConcertReplicationSequenceContext::ToString() const
```

AST · строки 15–15

```
15 Возвращает Object.ToString() + FString::FromInt(FrameNumber)
```

<a id="sym-143444"></a>

## UE::ConcertTrace::FConcertScopedObjectTrace::FConcertScopedObjectTrace

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertScopedObjectTrace.h, строка 26 · prototype

```
UE::ConcertTrace::FConcertScopedObjectTrace::FConcertScopedObjectTrace(uint8 InProtocol,uint32 InSequenceId,const ANSICHAR * InEventName,FSoftObjectPath InObjectPath)
```

[Разбор связанной реализации](symbols-0144.md#sym-143186)

<a id="sym-143445"></a>

## UE::ConcertTrace::FConcertScopedObjectTrace::~FConcertScopedObjectTrace

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Public/Trace/Private/ConcertScopedObjectTrace.h, строка 27 · prototype

```
UE::ConcertTrace::FConcertScopedObjectTrace::~FConcertScopedObjectTrace()
```

[Разбор связанной реализации](symbols-0144.md#sym-143187)

<a id="sym-143446"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertPropertyChainWrapper.cpp, строка 5 · function

```
uint32 GetTypeHash(const FConcertPropertyChainWrapper & ChainWrapper)
```

Возвращает результат GetTypeHash с аргументами ChainWrapper.PropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает GetTypeHash(ChainWrapper.PropertyChain)
```

<a id="sym-143447"></a>

## UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 9 · function

```
bool UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath(const TSubclassOf<UObject> & Class,const TArray<FName> & PathToProperty,FConcertPropertyChainWrapper & Result)
```

AST с фрагментами · строки 9–39

```
11 Если (!Class)
13   Вызывает UE_LOGF(LogConcert, Error, "UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath: Invalid class!")
14   Возвращает false
17 Объявляет — TOptional<FConcertPropertyChain> PropertyChain = FConcertPropertyChain::CreateFromPath(**Class, PathToProperty);
18 Если (PropertyChain)
20   Объявляет — constexpr bool bLogOnFail = false;
21   Объявляет — const FProperty* Property = PropertyChain->ResolveProperty(**Class, bLogOnFail);
22   Если (!ensure(Property) || !UE::ConcertSyncCore::PropertyChain::IsReplicatableProperty(*Property))
24     Вызывает UE_LOGF(LogConcert, Error, "UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath: Property path [%ls] resolved to a property that is not replicatable!", *FString::JoinBy(PathToProperty, TEXT(", "), [](const FName& Name){ return TEXT("\"") + Name.ToString() + TEXT("\""); }) )
27     Возвращает false
30   Записывает в Result.PropertyChain значение MoveTemp(*PropertyChain)
31   Возвращает true
34 Вызывает UE_LOGF(LogConcert, Error, "UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath: Path [%ls] does not point to any property in class %ls or it is not replicatable!", *FString::JoinBy(PathToProperty, TEXT(", "), [](const FName& Name){ return TEXT("\"") + Name.ToString() + TEXT("\""); }), *Class->GetPathName() )
38 Возвращает false
```

<a id="sym-143448"></a>

## UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath::__anon6ba8d3df0102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 25 · function

```
UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath::__anon6ba8d3df0102(const FName& Name)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает TEXT("\"") + Name.ToString() + TEXT("\"")
```

<a id="sym-143449"></a>

## UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath::__anon6ba8d3df0202

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 35 · function

```
UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath::__anon6ba8d3df0202(const FName& Name)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает TEXT("\"") + Name.ToString() + TEXT("\"")
```

<a id="sym-143450"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 41 · function

```
TArray<FConcertPropertyChainWrapper> UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn(const TSubclassOf<UObject> & Class,FPropertyChainPredicate Filter)
```

AST с фрагментами · строки 41–62

```
43 Если (!Class)
45   Вызывает UE_LOGF(LogConcert, Error, "UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn: No class set!")
46   Возвращает {}
49 Объявляет — TArray<FConcertPropertyChainWrapper> Result;
50 Вызывает UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty( **Class, [&Filter, &Result](FConcertPropertyChain&& PropertyChain) { FConcertPropertyChainWrapper Wrapper { MoveTemp(PropertyChain) }; if (!Filter.IsBound() || Filter.Execute(Wrapper)) { Result.Emplace(MoveTemp(Wrapper.PropertyChain)); } return EBreakBehavior::Continue; })
61 Возвращает Result
```

<a id="sym-143451"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn::__anon6ba8d3df0302

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 53 · function

```
UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn::__anon6ba8d3df0302(FConcertPropertyChain&& PropertyChain)
```

Лямбда AST · строки 53–60

```
52 Захват лямбды — [&Filter, &Result]
54 Объявляет — FConcertPropertyChainWrapper Wrapper { MoveTemp(PropertyChain) };
55 Если (!Filter.IsBound() || Filter.Execute(Wrapper))
57   Вызывает Result.Emplace(MoveTemp(Wrapper.PropertyChain))
59 Возвращает EBreakBehavior::Continue
```

<a id="sym-143452"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetAllProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 64 · function

```
TArray<FConcertPropertyChainWrapper> UConcertReplicationBlueprintFunctionLibrary::GetAllProperties(const TSubclassOf<UObject> & Class)
```

AST с фрагментами · строки 64–81

```
66 Если (!Class)
68   Вызывает UE_LOGF(LogConcert, Error, "UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn: No class set!")
69   Возвращает {}
72 Объявляет — TArray<FConcertPropertyChainWrapper> Result;
73 Вызывает UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty( **Class, [&Result](FConcertPropertyChain&& PropertyChain) { Result.Emplace(MoveTemp(PropertyChain)); return EBreakBehavior::Continue; })
80 Возвращает Result
```

<a id="sym-143453"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetAllProperties::__anon6ba8d3df0402

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 76 · function

```
UConcertReplicationBlueprintFunctionLibrary::GetAllProperties::__anon6ba8d3df0402(FConcertPropertyChain&& PropertyChain)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&Result]
77 Вызывает Result.Emplace(MoveTemp(PropertyChain))
78 Возвращает EBreakBehavior::Continue
```

<a id="sym-143454"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetChildProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 83 · function

```
TArray<FConcertPropertyChainWrapper> UConcertReplicationBlueprintFunctionLibrary::GetChildProperties(const FConcertPropertyChainWrapper & Parent,const TSubclassOf<UObject> & Class,bool bOnlyDirect)
```

AST с фрагментами · строки 83–103

```
85 Если (!Class)
87   Вызывает UE_LOGF(LogConcert, Error, "UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn: No class set!")
88   Возвращает {}
91 Объявляет — TArray<FConcertPropertyChainWrapper> Result;
92 Вызывает UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty( **Class, [bOnlyDirect, &Result, &Parent](FConcertPropertyChain&& PropertyChain) { if ((bOnlyDirect && PropertyChain.IsDirectChildOf(Parent.PropertyChain)) || (!bOnlyDirect && PropertyChain.IsChildOf(Parent.PropertyChain))) { Result.Emplace(MoveTemp(PropertyChain)); } return EBreakBehavior::Continue; })
102 Возвращает Result
```

<a id="sym-143455"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetChildProperties::__anon6ba8d3df0502

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 95 · function

```
UConcertReplicationBlueprintFunctionLibrary::GetChildProperties::__anon6ba8d3df0502(FConcertPropertyChain&& PropertyChain)
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [bOnlyDirect, &Result, &Parent]
96 Если ((bOnlyDirect && PropertyChain.IsDirectChildOf(Parent.PropertyChain)) || (!bOnlyDirect && PropertyChain.IsChildOf(Parent.PropertyChain)))
98   Вызывает Result.Emplace(MoveTemp(PropertyChain))
100 Возвращает EBreakBehavior::Continue
```

<a id="sym-143456"></a>

## UConcertReplicationBlueprintFunctionLibrary::ToString

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 105 · function

```
FString UConcertReplicationBlueprintFunctionLibrary::ToString(const FConcertPropertyChainWrapper & PropertyChain)
```

Возвращает результат PropertyChain.PropertyChain.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает PropertyChain.PropertyChain.ToString()
```

<a id="sym-143457"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertyStringPath

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 110 · function

```
const TArray<FName> & UConcertReplicationBlueprintFunctionLibrary::GetPropertyStringPath(const FConcertPropertyChainWrapper & Path)
```

Возвращает результат Path.PropertyChain.GetPathToProperty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–113

```
112 Возвращает Path.PropertyChain.GetPathToProperty()
```

<a id="sym-143458"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromRoot

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 115 · function

```
FName UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromRoot(const FConcertPropertyChainWrapper & Path,int32 Index)
```

AST · строки 115–119

```
117 Объявляет — const TArray<FName>& StringPath = Path.PropertyChain.GetPathToProperty();
118 Возвращает StringPath.IsValidIndex(Index) ? StringPath[Index] : NAME_None
```

<a id="sym-143459"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromLeaf

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 121 · function

```
FName UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromLeaf(const FConcertPropertyChainWrapper & Path,int32 Index)
```

AST · строки 121–126

```
123 Объявляет — const TArray<FName>& StringPath = Path.PropertyChain.GetPathToProperty();
124 Объявляет — const int32 RealIndex = StringPath.Num() - 1 - Index;
125 Возвращает StringPath.IsValidIndex(RealIndex) ? StringPath[RealIndex] : NAME_None
```

<a id="sym-143460"></a>

## UConcertReplicationBlueprintFunctionLibrary::IsChildOf

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 128 · function

```
bool UConcertReplicationBlueprintFunctionLibrary::IsChildOf(const FConcertPropertyChainWrapper & ToTest,const FConcertPropertyChainWrapper & Parent)
```

Возвращает результат ToTest.PropertyChain.IsChildOf с аргументами Parent.PropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ToTest.PropertyChain.IsChildOf(Parent.PropertyChain)
```

<a id="sym-143461"></a>

## UConcertReplicationBlueprintFunctionLibrary::IsDirectChildOf

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationBlueprintFunctionLibrary.cpp, строка 133 · function

```
bool UConcertReplicationBlueprintFunctionLibrary::IsDirectChildOf(const FConcertPropertyChainWrapper & ToTest,const FConcertPropertyChainWrapper & Parent)
```

Возвращает результат ToTest.PropertyChain.IsDirectChildOf с аргументами Parent.PropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает ToTest.PropertyChain.IsDirectChildOf(Parent.PropertyChain)
```

<a id="sym-143462"></a>

## UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::StartupModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationScriptingModule.cpp, строка 9 · function

```
void UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::StartupModule()
```

AST · строки 9–10

```
10 Пустое тело функции.
```

<a id="sym-143463"></a>

## UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::ShutdownModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationScriptingModule.cpp, строка 12 · function

```
void UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::ShutdownModule()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-143464"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationScriptingModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(UE::ConcertReplicationScripting::FConcertReplicationScriptingModule,ConcertReplicationScripting)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-143465"></a>

## UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::StartupModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationScriptingModule.h, строка 14 · prototype

```
void UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0144.md#sym-143462)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-143466"></a>

## UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::ShutdownModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Private/ConcertReplicationScriptingModule.h, строка 15 · prototype

```
void UE::ConcertReplicationScripting::FConcertReplicationScriptingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0144.md#sym-143463)

<a id="sym-143467"></a>

## FConcertPropertyChainWrapper::FConcertPropertyChainWrapper

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertPropertyChainWrapper.h, строка 16 · prototype

```
FConcertPropertyChainWrapper::FConcertPropertyChainWrapper()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143468"></a>

## FConcertPropertyChainWrapper::FConcertPropertyChainWrapper

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertPropertyChainWrapper.h, строка 17 · function

```
FConcertPropertyChainWrapper::FConcertPropertyChainWrapper(FConcertPropertyChain InPropertyChain)
```

AST · строки 17–19

```
18 Инициализирует — : PropertyChain(MoveTemp(InPropertyChain))
19 Пустое тело функции.
```

<a id="sym-143469"></a>

## operator ==

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertPropertyChainWrapper.h, строка 21 · function

```
bool operator ==(const FConcertPropertyChainWrapper & Left,const FConcertPropertyChainWrapper & Right)
```

Результат определяет оператор == для левого операнда Left.PropertyChain и правого операнда Right.PropertyChain.

AST · строки 21–21

```
21 Возвращает Left.PropertyChain == Right.PropertyChain
```

<a id="sym-143470"></a>

## operator !=

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertPropertyChainWrapper.h, строка 22 · function

```
bool operator !=(const FConcertPropertyChainWrapper & Left,const FConcertPropertyChainWrapper & Right)
```

AST · строки 22–22

```
22 Возвращает !(Left == Right)
```

<a id="sym-143471"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertPropertyChainWrapper.h, строка 25 · prototype

```
uint32 GetTypeHash(const FConcertPropertyChainWrapper & ChainWrapper)
```

[Разбор связанной реализации](symbols-0144.md#sym-143446)

<a id="sym-143472"></a>

## UConcertReplicationBlueprintFunctionLibrary::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 17 · prototype

```
UConcertReplicationBlueprintFunctionLibrary::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FPropertyChainPredicate,const FConcertPropertyChainWrapper &,PathToProperty)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPropertyChainPredicate,const FConcertPropertyChainWrapper &,PathToProperty). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-143473"></a>

## UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 31 · prototype

```
bool UConcertReplicationBlueprintFunctionLibrary::MakePropertyChainByLiteralPath(const TSubclassOf<UObject> & Class,const TArray<FName> & PathToProperty,FConcertPropertyChainWrapper & Result)
```

[Разбор связанной реализации](symbols-0144.md#sym-143447)

Комментарий исходника

```
Tries to make concert property chain by specifying a path manually.

@param Class The class in which to search for the property path 
@param PathToProperty The path to the property
@param Result The resulting path

@return Whether Result is valid.
```

<a id="sym-143474"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 42 · prototype

```
TArray<FConcertPropertyChainWrapper> UConcertReplicationBlueprintFunctionLibrary::GetPropertiesIn(const TSubclassOf<UObject> & Class,FPropertyChainPredicate Filter)
```

[Разбор связанной реализации](symbols-0144.md#sym-143450)

Комментарий исходника

```
Builds an array of property paths that pass the given filter.

@param Class The class in which to search for properties
@param Filter Decides whether a property path should be included

@return An array of all property paths in the given class that passed the filter
```

<a id="sym-143475"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetAllProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 50 · prototype

```
TArray<FConcertPropertyChainWrapper> UConcertReplicationBlueprintFunctionLibrary::GetAllProperties(const TSubclassOf<UObject> & Class)
```

[Разбор связанной реализации](symbols-0144.md#sym-143452)

Комментарий исходника

```
Gets all properties in the class that are valid for replicating.
@param Class The class in which to search
@return All properties in the class that are valid for replicating.
```

<a id="sym-143476"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetChildProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 60 · prototype

```
TArray<FConcertPropertyChainWrapper> UConcertReplicationBlueprintFunctionLibrary::GetChildProperties(const FConcertPropertyChainWrapper & Parent,const TSubclassOf<UObject> & Class,bool bOnlyDirect=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143454)

Комментарий исходника

```
Returns all child properties of Parent that are valid for replicating.
@param Parent The property of which to find child properties
@param Class The class in which to search
@param bOnlyDirect Whether you only want direct children of Parent
@return All child properties of Parent that are valid for replicating.
```

<a id="sym-143477"></a>

## UConcertReplicationBlueprintFunctionLibrary::ToString

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 64 · prototype

```
FString UConcertReplicationBlueprintFunctionLibrary::ToString(const FConcertPropertyChainWrapper & PropertyChain)
```

[Разбор связанной реализации](symbols-0144.md#sym-143456)

Комментарий исходника

```
Converts the the property to a string.
```

<a id="sym-143478"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertyStringPath

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 77 · prototype

```
const TArray<FName> & UConcertReplicationBlueprintFunctionLibrary::GetPropertyStringPath(const FConcertPropertyChainWrapper & Path)
```

[Разбор связанной реализации](symbols-0144.md#sym-143457)

Комментарий исходника

```
Gets the path as string array.
Example: ["RelativeLocation", "X"]

@param Path The property path to extract from

@return The path as string array
```

<a id="sym-143479"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromRoot

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 89 · prototype

```
FName UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromRoot(const FConcertPropertyChainWrapper & Path,int32 Index=0)
```

[Разбор связанной реализации](symbols-0144.md#sym-143458)

Комментарий исходника

```
Gets the property at Index starting from the root most property.
Example: The root Index 0 for ["RelativeLocation", "X"] would return "RelativeLocation".

@param Path The property path to get the sub-property from.
@param Index The index in the path counting from the left, root property.

@return The property name at Index or None if Index is invalid.
```

<a id="sym-143480"></a>

## UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromLeaf

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 101 · prototype

```
FName UConcertReplicationBlueprintFunctionLibrary::GetPropertyFromLeaf(const FConcertPropertyChainWrapper & Path,int32 Index=0)
```

[Разбор связанной реализации](symbols-0144.md#sym-143459)

Комментарий исходника

```
Gets the property at Index starting from the leaf most property.
Example: The leaf Index 0 for ["RelativeLocation", "X"] would return "X".

@param Path The property path to get the sub-property from.
@param Index The index in the path counting from the right, leaf property.

@return The property name at Index or None if Index is invalid.
```

<a id="sym-143481"></a>

## UConcertReplicationBlueprintFunctionLibrary::IsChildOf

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 112 · prototype

```
bool UConcertReplicationBlueprintFunctionLibrary::IsChildOf(const FConcertPropertyChainWrapper & ToTest,const FConcertPropertyChainWrapper & Parent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143460)

Комментарий исходника

```
Checks whether ToTest is a child property of Parent.

@param ToTest The property for which to check whether it is a child property
@param Parent The property which is supposed to be the parent of ToTest

@return Whether ToTest is a child property of Parent
```

<a id="sym-143482"></a>

## UConcertReplicationBlueprintFunctionLibrary::IsDirectChildOf

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/Public/ConcertReplicationBlueprintFunctionLibrary.h, строка 123 · prototype

```
bool UConcertReplicationBlueprintFunctionLibrary::IsDirectChildOf(const FConcertPropertyChainWrapper & ToTest,const FConcertPropertyChainWrapper & Parent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143461)

Комментарий исходника

```
Checks whether ToTest is a direct child property of Parent.

@param ToTest The property for which to check whether it is a child property
@param Parent The property which is supposed to be the parent of ToTest

@return Whether ToTest is a direct child property of Parent
```

<a id="sym-143483"></a>

## UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::StartupModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ConcertReplicationScriptingEditorModule.cpp, строка 16 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::StartupModule()
```

AST · строки 16–29

```
18 Вызывает FReplicationScriptingStyle::Initialize()
20 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FConcertPropertyChainWrapper::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConcertPropertyCustomization::MakeInstance, &SharedClassRememberer) )
25 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FConcertPropertyChainWrapperContainer::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConcertPropertyContainerCustomization::MakeInstance, &SharedClassRememberer) )
```

<a id="sym-143484"></a>

## UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::ShutdownModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ConcertReplicationScriptingEditorModule.cpp, строка 31 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::ShutdownModule()
```

Передаёт управление FReplicationScriptingStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FReplicationScriptingStyle::Shutdown()
```

<a id="sym-143485"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ConcertReplicationScriptingEditorModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule,ConcertReplicationScriptingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-143486"></a>

## UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::StartupModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ConcertReplicationScriptingEditorModule.h, строка 15 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0144.md#sym-143483)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-143487"></a>

## UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::ShutdownModule

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ConcertReplicationScriptingEditorModule.h, строка 16 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertReplicationScriptingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0144.md#sym-143484)

<a id="sym-143488"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::MakeInstance

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::MakeInstance(FClassRememberer * ClassRememberer)
```

AST · строки 17–21

```
19 Вызывает check(ClassRememberer)
20 Возвращает MakeShared<FConcertPropertyContainerCustomization>(*ClassRememberer)
```

<a id="sym-143489"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::~FConcertPropertyContainerCustomization

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 23 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::~FConcertPropertyContainerCustomization()
```

Передаёт управление FCoreUObjectDelegates::OnObjectTransacted.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-143490"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeHeader

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 28 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–57

```
30 Записывает в PropertyHandle значение StructPropertyHandle
31 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FConcertPropertyContainerCustomization::RefreshPropertiesAndUpdateUI))
32 Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FConcertPropertyContainerCustomization::RefreshPropertiesAndUpdateUI))
33 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &FConcertPropertyContainerCustomization::OnObjectTransacted)
34 Вызывает RefreshProperties()
36 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0,2,0,1)) [ SAssignNew(PropertyComboBox, SConcertPropertyChainCombo) .InitialClassSelection(ClassRememberer.GetLastUsedContextClassFor(*PropertyHandle)) .IsEditable(!PropertyHandle->IsEditConst()) .ContainedProperties(&Properties) .OnClassChanged_Lambda([this](const UClass* Class) { ClassRememberer.OnUseClass(*PropertyHandle, Class); }) .OnPropertySelectionChanged(this, &FConcertPropertyContainerCustomization::OnPropertySelectionChanged) ] ]
```

<a id="sym-143491"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeHeader::__anon201e90c50102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 51 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeHeader::__anon201e90c50102(const UClass* Class)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Вызывает ClassRememberer.OnUseClass(*PropertyHandle, Class)
```

<a id="sym-143492"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 59 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshProperties()
```

AST · строки 59–90

```
61 Объявляет — TArray<const void*> RawStructData;
62 Вызывает PropertyHandle->AccessRawData(RawStructData)
64 Вызывает Properties.Reset()
65 Записывает в bHasMultipleValues значение false
68 Операция — using FChainSet = TSet<FConcertPropertyChainWrapper, DefaultKeyFuncs<FConcertPropertyChainWrapper>, TInlineSetAllocator<64>>;
69 Объявляет — TOptional<FChainSet> SharedValue;
71 Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
73   Если (!RawStructData[Idx])
75     Переходит к следующей итерации — continue;
78   Объявляет — const FConcertPropertyChainWrapperContainer& CurrentValue = *(FConcertPropertyChainWrapperContainer*)RawStructData[Idx];
79   Вызывает Algo::Transform(CurrentValue.PropertyChains, Properties, [](const FConcertPropertyChainWrapper& Wrapper){ return Wrapper.PropertyChain; })
81   Объявляет — FChainSet ValueAsSet(CurrentValue.PropertyChains);
82   Если (!SharedValue)
84     Вызывает SharedValue.Emplace(ValueAsSet)
87   Объявляет — const bool bValueIsDifferent = SharedValue->Num() != ValueAsSet.Num() || !SharedValue->Includes(ValueAsSet);
88   Обновляет bHasMultipleValues операцией |= с bValueIsDifferent
```

<a id="sym-143493"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshProperties::__anon201e90c50202

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 79 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshProperties::__anon201e90c50202(const FConcertPropertyChainWrapper& Wrapper)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает Wrapper.PropertyChain
```

<a id="sym-143494"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshPropertiesAndUpdateUI

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 92 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshPropertiesAndUpdateUI()
```

AST · строки 92–96

```
94 Вызывает RefreshProperties()
95 Вызывает PropertyComboBox->RefreshPropertyContent()
```

<a id="sym-143495"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnPropertySelectionChanged

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 98 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnPropertySelectionChanged(const FConcertPropertyChain & Property,bool bIsSelected)
```

AST с фрагментами · строки 98–126

```
100 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeProperty", "Modify property container"));
101 Вызывает PropertyHandle->NotifyPreChange()
102 Операция — ON_SCOPE_EXIT{ PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); }
104 Если (bIsSelected)
106   Вызывает Properties.Add(Property)
108 Иначе
110   Вызывает Properties.Remove(Property)
114 Объявляет — TArray<void*> RawStructData;
115 Вызывает PropertyHandle->AccessRawData(RawStructData)
116 Объявляет — FConcertPropertyChainWrapperContainer NewValue;
117 Вызывает Algo::Transform(Properties, NewValue.PropertyChains, [](const FConcertPropertyChain& PropertyChain){ return FConcertPropertyChainWrapper{ PropertyChain }; })
118 Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
120   Объявляет — FConcertPropertyChainWrapperContainer& Value = *(FConcertPropertyChainWrapperContainer*)RawStructData[Idx];
121   Записывает в Value значение NewValue
125 Вызывает PropertyComboBox->RefreshPropertyContent()
```

<a id="sym-143496"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnPropertySelectionChanged::__anon201e90c50302

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 117 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnPropertySelectionChanged::__anon201e90c50302(const FConcertPropertyChain& PropertyChain)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает FConcertPropertyChainWrapper{ PropertyChain }
```

<a id="sym-143497"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnObjectTransacted

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.cpp, строка 128 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 128–136

```
130 Объявляет — TArray<UObject*> CustomizedObjects;
131 Вызывает PropertyHandle->GetOuterObjects(CustomizedObjects)
132 Если (CustomizedObjects.Contains(Object))
134   Вызывает RefreshPropertiesAndUpdateUI()
```

<a id="sym-143498"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::MakeInstance

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::MakeInstance(FClassRememberer * ClassRememberer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143488)

<a id="sym-143499"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeHeader

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 27 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0144.md#sym-143490)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-143500"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeChildren

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 28 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-143501"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::FConcertPropertyContainerCustomization

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 33 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::FConcertPropertyContainerCustomization(FClassRememberer & InClassRememberer)
```

AST · строки 33–35

```
34 Инициализирует — : ClassRememberer(InClassRememberer)
35 Пустое тело функции.
```

<a id="sym-143502"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 53 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshProperties()
```

[Разбор связанной реализации](symbols-0144.md#sym-143492)

<a id="sym-143503"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshPropertiesAndUpdateUI

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 54 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::RefreshPropertiesAndUpdateUI()
```

[Разбор связанной реализации](symbols-0144.md#sym-143494)

<a id="sym-143504"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnPropertySelectionChanged

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 56 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnPropertySelectionChanged(const FConcertPropertyChain & Property,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0144.md#sym-143495)

<a id="sym-143505"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnObjectTransacted

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyContainerCustomization.h, строка 57 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyContainerCustomization::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143497)

<a id="sym-143506"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::MakeInstance

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::MakeInstance(FClassRememberer * ClassRememberer)
```

AST · строки 16–20

```
18 Вызывает check(ClassRememberer)
19 Возвращает MakeShared<FConcertPropertyCustomization>(*ClassRememberer)
```

<a id="sym-143507"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::~FConcertPropertyCustomization

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 22 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::~FConcertPropertyCustomization()
```

Передаёт управление FCoreUObjectDelegates::OnObjectTransacted.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-143508"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeHeader

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 27 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–55

```
29 Записывает в PropertyHandle значение StructPropertyHandle
30 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FConcertPropertyCustomization::RefreshPropertiesAndUpdateUI))
31 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &FConcertPropertyCustomization::OnObjectTransacted)
32 Вызывает RefreshProperties()
34 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0,2,0,1)) [ SAssignNew(PropertyComboBox, SConcertPropertyChainCombo) .InitialClassSelection(ClassRememberer.GetLastUsedContextClassFor(*PropertyHandle)) .IsEditable(!PropertyHandle->IsEditConst()) .ContainedProperties(&Properties) .OnClassChanged_Lambda([this](const UClass* Class) { ClassRememberer.OnUseClass(*PropertyHandle, Class); }) .OnPropertySelectionChanged(this, &FConcertPropertyCustomization::OnPropertySelectionChanged) ] ]
```

<a id="sym-143509"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeHeader::__anonbe4f14a20102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 49 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeHeader::__anonbe4f14a20102(const UClass* Class)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Вызывает ClassRememberer.OnUseClass(*PropertyHandle, Class)
```

<a id="sym-143510"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 57 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshProperties()
```

AST · строки 57–84

```
59 Объявляет — TArray<const void*> RawStructData;
60 Вызывает PropertyHandle->AccessRawData(RawStructData)
62 Вызывает Properties.Reset()
63 Записывает в bHasMultipleValues значение false
65 Объявляет — TOptional<FConcertPropertyChain> SharedValue;
66 Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
68   Если (!RawStructData[Idx])
70     Переходит к следующей итерации — continue;
73   Объявляет — const FConcertPropertyChainWrapper& CurrentValue = *(FConcertPropertyChainWrapper*)RawStructData[Idx];
74   Вызывает Properties.Add(CurrentValue.PropertyChain)
76   Если (!SharedValue)
78     Записывает в SharedValue значение CurrentValue.PropertyChain
81   Объявляет — const bool bValueIsDifferent = *SharedValue != CurrentValue.PropertyChain;
82   Обновляет bHasMultipleValues операцией |= с bValueIsDifferent
```

<a id="sym-143511"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshPropertiesAndUpdateUI

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 86 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshPropertiesAndUpdateUI()
```

AST · строки 86–90

```
88 Вызывает RefreshProperties()
89 Вызывает PropertyComboBox->RefreshPropertyContent()
```

<a id="sym-143512"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnPropertySelectionChanged

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 92 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnPropertySelectionChanged(const FConcertPropertyChain & Property,bool bIsSelected)
```

AST с фрагментами · строки 92–112

```
94 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeProperty", "Modify property"));
95 Вызывает PropertyHandle->NotifyPreChange()
96 Операция — ON_SCOPE_EXIT{ PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); }
99 Объявляет — TArray<void*> RawStructData;
100 Вызывает PropertyHandle->AccessRawData(RawStructData)
101 Объявляет — FConcertPropertyChainWrapper NewValue = bIsSelected ? FConcertPropertyChainWrapper{ Property } : FConcertPropertyChainWrapper{};
102 Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
104   Объявляет — FConcertPropertyChainWrapper& Value = *(FConcertPropertyChainWrapper*)RawStructData[Idx];
105   Записывает в Value значение NewValue
109 Записывает в Properties значение { NewValue.PropertyChain }
111 Вызывает PropertyComboBox->RefreshPropertyContent()
```

<a id="sym-143513"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnObjectTransacted

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.cpp, строка 114 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 114–122

```
116 Объявляет — TArray<UObject*> CustomizedObjects;
117 Вызывает PropertyHandle->GetOuterObjects(CustomizedObjects)
118 Если (CustomizedObjects.Contains(Object))
120   Вызывает RefreshPropertiesAndUpdateUI()
```

<a id="sym-143514"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::MakeInstance

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::MakeInstance(FClassRememberer * ClassRememberer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143506)

<a id="sym-143515"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeHeader

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 27 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0144.md#sym-143508)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-143516"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeChildren

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 28 · function

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-143517"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::FConcertPropertyCustomization

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 33 · function

```
UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::FConcertPropertyCustomization(FClassRememberer & InClassRememberer)
```

AST · строки 33–35

```
34 Инициализирует — : ClassRememberer(InClassRememberer)
35 Пустое тело функции.
```

<a id="sym-143518"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshProperties

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 53 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshProperties()
```

[Разбор связанной реализации](symbols-0144.md#sym-143510)

<a id="sym-143519"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshPropertiesAndUpdateUI

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 54 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::RefreshPropertiesAndUpdateUI()
```

[Разбор связанной реализации](symbols-0144.md#sym-143511)

<a id="sym-143520"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnPropertySelectionChanged

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 56 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnPropertySelectionChanged(const FConcertPropertyChain & Property,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0144.md#sym-143512)

<a id="sym-143521"></a>

## UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnObjectTransacted

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Customization/ConcertPropertyCustomization.h, строка 57 · prototype

```
void UE::ConcertReplicationScriptingEditor::FConcertPropertyCustomization::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143513)

<a id="sym-143522"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.cpp, строка 21 · function

```
FName UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::GetStyleSetName()
```

AST · строки 21–24

```
23 Возвращает FName(TEXT("ReplicationScriptingStyle"))
```

<a id="sym-143523"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Initialize

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.cpp, строка 26 · function

```
void UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Initialize()
```

AST · строки 26–70

```
29 Если (StyleSet.IsValid())
31   Завершает вызов без значения
34 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
35 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
36 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
39 Объявляет — const FLinearColor ChipColor = FStyleColors::Hover.GetSpecifiedColor();
40 Объявляет — const FLinearColor ChipColorHover = FStyleColors::Hover2.GetSpecifiedColor();
41 Объявляет — const FLinearColor ChipColorDisable = ChipColor.CopyWithNewOpacity(0.35f);
42 Объявляет — FButtonStyle ChipButtonSelected = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
43 Вызывает ChipButtonSelected .SetNormal(FSlateRoundedBoxBrush(ChipColor, 3.0f)) .SetHovered(FSlateRoundedBoxBrush(ChipColorHover, 3.0f)) .SetPressed(FSlateRoundedBoxBrush(ChipColorHover, 3.0f)) .SetDisabled(FSlateRoundedBoxBrush(ChipColorDisable, 3.0f)) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::White) .SetPressedForeground(FStyleColors::White) .SetDisabledForeground(FStyleColors::ForegroundHover) .SetNormalPadding(FMargin(5,2,2,2)) .SetPressedPadding(FMargin(5,3,2,1))
54 Вызывает StyleSet->Set("ConcertProperty.ChipButton.Selected", ChipButtonSelected)
56 Объявляет — FButtonStyle ChipClearButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
57 Вызывает ChipClearButton.SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetNormalForeground(FStyleColors::ForegroundHeader) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2,0,2,0)) .SetPressedPadding(FMargin(2,0,2,0))
67 Вызывает StyleSet->Set("ConcertProperty.ChipClearButton", ChipClearButton)
69 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-143524"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Shutdown

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.cpp, строка 72 · function

```
void UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Shutdown()
```

AST · строки 72–80

```
74 Если (StyleSet.IsValid())
76   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
77   Вызывает ensure(StyleSet.IsUnique())
78   Вызывает StyleSet.Reset()
```

<a id="sym-143525"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Get

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.cpp, строка 82 · function

```
TSharedPtr<ISlateStyle> UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Get()
```

AST · строки 82–85

```
84 Возвращает StyleSet
```

<a id="sym-143526"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Initialize

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.h, строка 14 · prototype

```
void UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Initialize()
```

[Разбор связанной реализации](symbols-0144.md#sym-143523)

<a id="sym-143527"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Shutdown

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.h, строка 15 · prototype

```
void UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0144.md#sym-143524)

<a id="sym-143528"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Get

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.h, строка 17 · prototype

```
TSharedPtr<ISlateStyle> UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::Get()
```

[Разбор связанной реализации](symbols-0144.md#sym-143525)

<a id="sym-143529"></a>

## UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/ReplicationScriptingStyle.h, строка 18 · prototype

```
FName UE::ConcertReplicationScriptingEditor::FReplicationScriptingStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0144.md#sym-143522)

<a id="sym-143530"></a>

## UE::ConcertReplicationScriptingEditor::FClassRememberer::GetLastUsedContextClassFor

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Util/ClassRememberer.cpp, строка 9 · function

```
const UClass * UE::ConcertReplicationScriptingEditor::FClassRememberer::GetLastUsedContextClassFor(IPropertyHandle & Property) const
```

AST · строки 9–15

```
11 Объявляет — const FString PropertyPath(Property.GetPropertyPath());
12 Объявляет — const TWeakObjectPtr<const UClass>* LastBoundClass = PropertyToLastUsedClass.Find(PropertyPath);
13 Объявляет — const TWeakObjectPtr<const UClass> ClassToUse = LastBoundClass ? *LastBoundClass : LastSelectedClass;
14 Возвращает ClassToUse.IsValid() ? ClassToUse.Get() : nullptr
```

<a id="sym-143531"></a>

## UE::ConcertReplicationScriptingEditor::FClassRememberer::OnUseClass

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Util/ClassRememberer.cpp, строка 17 · function

```
void UE::ConcertReplicationScriptingEditor::FClassRememberer::OnUseClass(IPropertyHandle & Property,const UClass * Class)
```

AST · строки 17–25

```
19 Если (Class)
21   Записывает в LastSelectedClass значение Class
22   Объявляет — const FString PropertyPath(Property.GetPropertyPath());
23   Вызывает PropertyToLastUsedClass.Add(PropertyPath, Class)
```

<a id="sym-143532"></a>

## UE::ConcertReplicationScriptingEditor::FClassRememberer::GetLastUsedContextClassFor

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Util/ClassRememberer.h, строка 20 · prototype

```
const UClass * UE::ConcertReplicationScriptingEditor::FClassRememberer::GetLastUsedContextClassFor(IPropertyHandle & Property) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143530)

Комментарий исходника

```
Gets the class to use for searching properties in the FConcertPropertyChainWrapper or FConcertPropertyChainWrapperContainer.
```

<a id="sym-143533"></a>

## UE::ConcertReplicationScriptingEditor::FClassRememberer::OnUseClass

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Util/ClassRememberer.h, строка 23 · prototype

```
void UE::ConcertReplicationScriptingEditor::FClassRememberer::OnUseClass(IPropertyHandle & Property,const UClass * Class)
```

[Разбор связанной реализации](symbols-0144.md#sym-143531)

Комментарий исходника

```
Caches a class for the property.
```

<a id="sym-143534"></a>

## UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertyChainDelegates.h, строка 12 · prototype

```
UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE(FOnPressed)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-143535"></a>

## UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertyChainDelegates.h, строка 14 · prototype

```
UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE_OneParam(FOnClassChanged,const UClass * Class)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClassChanged,const UClass * Class). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-143536"></a>

## UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertyChainDelegates.h, строка 15 · prototype

```
UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE_TwoParams(FOnSelectedPropertiesChanged,const FConcertPropertyChain & Property,bool bIsSelected)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectedPropertiesChanged,const FConcertPropertyChain & Property,bool bIsSelected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-143537"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.cpp, строка 14 · function

```
ConcertSharedSlate::FPropertyColumnEntry UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn(const TSet<FConcertPropertyChain> & SelectedProperties,FOnSelectProperty OnSelectPropertyDelegate,bool bIsEditable,int32 SortPriority)
```

AST · строки 14–55

```
21 Объявляет — using namespace ConcertSharedSlate;
22 Операция — using FPropertyColumnDelegates = TCheckboxColumnDelegates<FPropertyTreeRowContext>;
23 Возвращает MakeCheckboxColumn<FPropertyTreeRowContext>( PropertySelectionCheckboxColumnId, FPropertyColumnDelegates( FPropertyColumnDelegates::FGetColumnCheckboxState::CreateLambda( [&SelectedProperties](const FPropertyTreeRowContext& Data) { const FConcertPropertyChain& DisplayProperty = Data.RowData.GetProperty(); const bool bShouldBeSelected = SelectedProperties.Contains(DisplayProperty) || Algo::AnyOf(SelectedProperties, [&DisplayProperty](const FConcertPropertyChain& SelectedProperty) { return SelectedProperty.IsChildOf(DisplayProperty); }); return bShouldBeSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }), FPropertyColumnDelegates::FOnColumnCheckboxChanged::CreateLambda( [OnSelectPropertyDelegate = MoveTemp(OnSelectPropertyDelegate)](bool bIsChecked, const FPropertyTreeRowContext& Data) { OnSelectPropertyDelegate.Execute(Data.RowData.GetProperty(), bIsChecked); }), FPropertyColumnDelegates::FGetToolTipText::CreateLambda( [](const FPropertyTreeRowContext&) { return LOCTEXT("IncludePropertyTooltip", "Whether the property is included"); }), FPropertyColumnDelegates::FIsEnabled::CreateLambda([bIsEditable](const FPropertyTreeRowContext&) { return bIsEditable; })), FText::GetEmpty(), SortPriority, 20.f )
```

<a id="sym-143538"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.cpp, строка 28 · function

```
UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0102(const FPropertyTreeRowContext& Data)
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — [&SelectedProperties]
29 Объявляет — const FConcertPropertyChain& DisplayProperty = Data.RowData.GetProperty();
30 Объявляет — const bool bShouldBeSelected = SelectedProperties.Contains(DisplayProperty) || Algo::AnyOf(SelectedProperties, [&DisplayProperty](const FConcertPropertyChain& SelectedProperty) { return SelectedProperty.IsChildOf(DisplayProperty); });
35 Возвращает bShouldBeSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-143539"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0102::__anonc65dca8d0202

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.cpp, строка 32 · function

```
UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0102::__anonc65dca8d0202(const FConcertPropertyChain& SelectedProperty)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&DisplayProperty]
33 Возвращает SelectedProperty.IsChildOf(DisplayProperty)
```

<a id="sym-143540"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0302

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.cpp, строка 39 · function

```
UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0302(bool bIsChecked, const FPropertyTreeRowContext& Data)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [OnSelectPropertyDelegate = MoveTemp(OnSelectPropertyDelegate)]
40 Вызывает OnSelectPropertyDelegate.Execute(Data.RowData.GetProperty(), bIsChecked)
```

<a id="sym-143541"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0402

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.cpp, строка 44 · function

```
UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0402(const FPropertyTreeRowContext&)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — []
45 Возвращает LOCTEXT("IncludePropertyTooltip", "Whether the property is included")
```

<a id="sym-143542"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0502

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.cpp, строка 48 · function

```
UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn::__anonc65dca8d0502(const FPropertyTreeRowContext&)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [bIsEditable]
49 Возвращает bIsEditable
```

<a id="sym-143543"></a>

## UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.h, строка 12 · prototype

```
UE::ConcertReplicationScriptingEditor::DECLARE_DELEGATE_TwoParams(FOnSelectProperty,const FConcertPropertyChain & PropertyChain,bool bIsSelected)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectProperty,const FConcertPropertyChain & PropertyChain,bool bIsSelected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-143544"></a>

## UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/PropertySelectionColumn.h, строка 20 · prototype

```
ConcertSharedSlate::FPropertyColumnEntry UE::ConcertReplicationScriptingEditor::MakePropertySelectionCheckboxColumn(const TSet<FConcertPropertyChain> & SelectedProperties,FOnSelectProperty OnSelectPropertyDelegate,bool bIsEditable,int32 SortPriority=0)
```

[Разбор связанной реализации](symbols-0144.md#sym-143537)

Комментарий исходника

```
Creates a checkbox column.

@param SelectedProperties The checkbox is checked if the path is in SelectedProperties.
@param OnSelectPropertyDelegate Executed when a checkbox is checked or unchecked.
```

<a id="sym-143545"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::Construct

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainChip.cpp, строка 21 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::Construct(const FArguments & InArgs)
```

AST · строки 21–95

```
23 Объявляет — const FConcertPropertyChain PropertyChain = InArgs._DisplayedProperty.Get();
24 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex(PropertyChain.IsEmpty() ? 1 : 0) +SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FReplicationScriptingStyle::Get(), "ConcertProperty.ChipButton.Selected") .OnClicked_Lambda([OnEditPressed = InArgs._OnEditPressed](){ OnEditPressed.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(PropertyChain.ToString())) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(!PropertyChain.IsEmpty() && InArgs._ShowClearButton ? EVisibility::Visible : EVisibility::Collapsed) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FReplicationScriptingStyle::Get(), "ConcertProperty.ChipClearButton") .ToolTipText(LOCTEXT("Remove", "Remove")) .ContentPadding(FMargin(2, 0, 0, 0)) .OnClicked_Lambda([OnClearPressed = InArgs._OnClearPressed]() { OnClearPressed.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SImage) .ColorAndOpacity(FStyleColors::Foreground) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) ] ] ] ] // So that the chip does not take up the entire row and leaves a lot of empty space next to the remove button +SHorizontalBox::Slot() .FillWidth(1.f) [ SNullWidget::NullWidget ] ] +SWidgetSwitcher::Slot() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("EmptyPropertyChain.Label", "Empty")) .ToolTipText(LOCTEXT("EmptyPropertyChain.Tooltip", "Empty property")) ] ]
```

<a id="sym-143546"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::Construct::__anona22159c10102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainChip.cpp, строка 38 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::Construct::__anona22159c10102()
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [OnEditPressed = InArgs._OnEditPressed]
38 Вызывает OnEditPressed.ExecuteIfBound()
38 Возвращает FReply::Handled()
```

<a id="sym-143547"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::Construct::__anona22159c10202

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainChip.cpp, строка 63 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::Construct::__anona22159c10202()
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [OnClearPressed = InArgs._OnClearPressed]
64 Вызывает OnClearPressed.ExecuteIfBound()
65 Возвращает FReply::Handled()
```

<a id="sym-143548"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainChip.h, строка 18 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::SLATE_BEGIN_ARGS(SConcertPropertyChainChip)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-143549"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainChip.h, строка 21 · prototype

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainChip::SLATE_ATTRIBUTE(FConcertPropertyChain,DisplayedProperty)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The property to display
```

<a id="sym-143550"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::Construct

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 17 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::Construct(const FArguments & InArgs)
```

AST · строки 17–67

```
19 Записывает в LastClassUsed значение InArgs._InitialClassSelection
20 Записывает в ContainedProperties значение InArgs._ContainedProperties
21 Записывает в bIsEditable значение InArgs._IsEditable
22 Записывает в HasMultipleValuesAttribute значение InArgs._HasMultipleValues
23 Записывает в OnClassChangedDelegate значение InArgs._OnClassChanged
24 Записывает в OnPropertySelectionChangedDelegate значение InArgs._OnPropertySelectionChanged
26 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .HasDownArrow(true) .ContentPadding(1) .OnGetMenuContent(this, &SConcertPropertyChainCombo::OnGetMenuContent) .ButtonContent() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return HasMultipleValuesAttribute.Get() ? 0 : DisplayedProperties.IsEmpty() ? 1 : 2; }) +SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) ] +SWidgetSwitcher::Slot() [ SNew(SConcertPropertyChainChip) .DisplayedProperty(FConcertPropertyChain{}) .ShowClearButton(false) ] +SWidgetSwitcher::Slot() [ SAssignNew(PropertyListView, SListView<TSharedPtr<FConcertPropertyChain>>) .ListItemsSource(&DisplayedProperties) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SConcertPropertyChainCombo::MakePropertyChainRow) ] ] ]
66 Вызывает RefreshPropertyContent()
```

<a id="sym-143551"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::Construct::__anon73d5100d0102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 36 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::Construct::__anon73d5100d0102()
```

Лямбда AST · строки 36–42

```
35 Захват лямбды — [this]
37 Возвращает HasMultipleValuesAttribute.Get() ? 0 : DisplayedProperties.IsEmpty() ? 1 : 2
```

<a id="sym-143552"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::RefreshPropertyContent

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 69 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::RefreshPropertyContent()
```

AST с фрагментами · строки 69–87

```
71 Вызывает DisplayedProperties.Reset()
72 Операция — ON_SCOPE_EXIT{ PropertyListView->RequestListRefresh(); }
74 Если (HasMultipleValuesAttribute.Get() || !ensureAlwaysMsgf(ContainedProperties, TEXT("You forgot to specified ContainedProperties during construction!")))
76   Завершает вызов без значения
79 Перебор — for (const FConcertPropertyChain& Property : *ContainedProperties)
81   Вызывает DisplayedProperties.Emplace(MakeShared<FConcertPropertyChain>(Property))
83 Вызывает DisplayedProperties.Sort([](const TSharedPtr<FConcertPropertyChain>& Left, const TSharedPtr<FConcertPropertyChain>& Right) { return Left->ToString() <= Right->ToString(); })
```

<a id="sym-143553"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::RefreshPropertyContent::__anon73d5100d0202

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 84 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::RefreshPropertyContent::__anon73d5100d0202(const TSharedPtr<FConcertPropertyChain>& Left, const TSharedPtr<FConcertPropertyChain>& Right)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — []
85 Возвращает Left->ToString() <= Right->ToString()
```

<a id="sym-143554"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::OnGetMenuContent

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 89 · function

```
TSharedRef<SWidget> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::OnGetMenuContent()
```

AST · строки 89–103

```
91 Объявляет — const TSharedRef<SConcertPropertyChainPicker> Menu = SNew(SConcertPropertyChainPicker) .ContainedProperties(ContainedProperties) .IsEditable(bIsEditable) .InitialClassSelection(LastClassUsed) .OnClassChanged_Lambda([this](const UClass* Class) { LastClassUsed = Class; OnClassChangedDelegate.ExecuteIfBound(Class); }) .OnSelectedPropertiesChanged(OnPropertySelectionChangedDelegate);
101 Записывает в WeakButtonMenu значение Menu
102 Возвращает Menu
```

<a id="sym-143555"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::OnGetMenuContent::__anon73d5100d0302

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 96 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::OnGetMenuContent::__anon73d5100d0302(const UClass* Class)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [this]
97 Записывает в LastClassUsed значение Class
98 Вызывает OnClassChangedDelegate.ExecuteIfBound(Class)
```

<a id="sym-143556"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 105 · function

```
TSharedRef<ITableRow> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow(TSharedPtr<FConcertPropertyChain> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 105–131

```
107 Объявляет — const FConcertPropertyChain PropertyChain = *Item.Get();
108 Возвращает SNew(STableRow<TSharedPtr<FConcertPropertyChain>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")) .Padding(FMargin(0,2)) [ SNew(SConcertPropertyChainChip) .DisplayedProperty(*Item) .ShowClearButton(bIsEditable) .OnClearPressed_Lambda([this, PropertyChain](){ OnPropertySelectionChangedDelegate.ExecuteIfBound(PropertyChain, false); }) .OnEditPressed_Lambda([this, PropertyChain]() { // Handle being pressed while menu is open already if (!ComboButton->IsOpen()) { ComboButton->SetIsOpen(true); } // Should have been created by SetIsOpen if (const TSharedPtr<SConcertPropertyChainPicker> MenuPin = WeakButtonMenu.Pin()) { MenuPin->RequestScrollIntoView(PropertyChain); } }) ]
```

<a id="sym-143557"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow::__anon73d5100d0402

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 115 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow::__anon73d5100d0402()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this, PropertyChain]
115 Вызывает OnPropertySelectionChangedDelegate.ExecuteIfBound(PropertyChain, false)
```

<a id="sym-143558"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow::__anon73d5100d0502

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.cpp, строка 117 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow::__anon73d5100d0502()
```

Лямбда AST · строки 117–129

```
116 Захват лямбды — [this, PropertyChain]
119 Если (!ComboButton->IsOpen())
121   Вызывает ComboButton->SetIsOpen(true)
125 Если (const TSharedPtr<SConcertPropertyChainPicker> MenuPin = WeakButtonMenu.Pin())
127   Вызывает MenuPin->RequestScrollIntoView(PropertyChain)
```

<a id="sym-143559"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.h, строка 25 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::SLATE_BEGIN_ARGS(SConcertPropertyChainCombo)
```

AST · строки 25–27

```
26 Инициализирует — : _InitialClassSelection(nullptr)
27 Пустое тело функции.
```

<a id="sym-143560"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.h, строка 34 · prototype

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::SLATE_ARGUMENT(const TSet<FConcertPropertyChain> *,ContainedProperties)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The properties that are supposed to be displayed inside of the button.

This must always contain at least one property. If there are "no" properties, this should contain the empty, default constructed FConcertPropertyChain.
This requirement is needed so the button shows the "Empty" widget.
```

<a id="sym-143561"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::RefreshPropertyContent

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.h, строка 53 · prototype

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::RefreshPropertyContent()
```

[Разбор связанной реализации](symbols-0144.md#sym-143552)

Комментарий исходника

```
Regenerates the button's content.
```

<a id="sym-143562"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::OnGetMenuContent

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.h, строка 84 · prototype

```
TSharedRef<SWidget> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0144.md#sym-143554)

Комментарий исходника

```
Generates the combo button menu content.
```

<a id="sym-143563"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainCombo.h, строка 86 · prototype

```
TSharedRef<ITableRow> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainCombo::MakePropertyChainRow(TSharedPtr<FConcertPropertyChain> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0144.md#sym-143556)

<a id="sym-143564"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::Construct

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 19 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::Construct(const FArguments & InArgs)
```

AST · строки 19–58

```
21 Записывает в SelectedClass значение InArgs._InitialClassSelection
22 Записывает в ContainedProperties значение InArgs._ContainedProperties
23 Записывает в OnClassChangedDelegate значение InArgs._OnClassChanged
24 Записывает в OnSelectedPropertiesChangedDelegate значение InArgs._OnSelectedPropertiesChanged
26 Операция — ChildSlot [ SNew(SBox) .MinDesiredHeight(750.f) .MaxDesiredHeight(750.f) .MinDesiredWidth(350.f) .MaxDesiredWidth(350.f) [ SNew(SBorder) .Padding(2.f) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ CreateClassPickerSection() ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(2.f) [ CreatePropertyTreeView(InArgs) ] ] ] ]
57 Вызывает RefreshPropertiesDisplayedInTree()
```

<a id="sym-143565"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RequestScrollIntoView

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 60 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RequestScrollIntoView(const FConcertPropertyChain & PropertyChain)
```

Передаёт управление TreeView->RequestScrollIntoView с аргументами PropertyChain. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает TreeView->RequestScrollIntoView(PropertyChain)
```

<a id="sym-143566"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreateClassPickerSection

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreateClassPickerSection()
```

AST · строки 65–89

```
67 Возвращает SNew(SHorizontalBox) .ToolTipText(LOCTEXT("Class.Tooltip", "The class for which to display the tree hierarchy")) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Class.Label", "Class Context")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(50.f, 0.f, 0.f, 0.f) [ SNew(SClassPropertyEntryBox) .MetaClass(UObject::StaticClass()) .SelectedClass_Lambda([this]() { return SelectedClass; }) .OnSetClass(this, &SConcertPropertyChainPicker::OnSetClass) ]
```

<a id="sym-143567"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreateClassPickerSection::__anoncfad415b0102

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 86 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreateClassPickerSection::__anoncfad415b0102()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Возвращает SelectedClass
```

<a id="sym-143568"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreatePropertyTreeView

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 91 · function

```
TSharedRef<SWidget> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreatePropertyTreeView(const FArguments & InArgs)
```

AST · строки 91–113

```
93 Объявляет — ConcertSharedSlate::FCreatePropertyTreeViewParams Params { .PropertyColumns ={ ConcertSharedSlate::ReplicationColumns::Property::LabelColumn()} };
97 Записывает в Params.NoItemsContent.Widget значение SNew(STextBlock).Text(LOCTEXT("NoClass", "Select a class"))
99 Если (ensureAlwaysMsgf(ContainedProperties, TEXT("You forgot to pass in the required ContainedProperties argument for widget construction!")))
101   Записывает в Params.PrimaryPropertySort значение { PropertySelectionCheckboxColumnId, EColumnSortMode::Ascending }
102   Вызывает Params.PropertyColumns.Add( MakePropertySelectionCheckboxColumn( *ContainedProperties, FOnSelectProperty::CreateSP(this, &SConcertPropertyChainPicker::OnPropertySelected), InArgs._IsEditable ) )
111 Записывает в TreeView значение ConcertSharedSlate::CreateSearchablePropertyTreeView(Params)
112 Возвращает TreeView->GetWidget()
```

<a id="sym-143569"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnSetClass

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 115 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnSetClass(const UClass * Class)
```

AST · строки 115–120

```
117 Записывает в SelectedClass значение Class
118 Вызывает OnClassChangedDelegate.ExecuteIfBound(Class)
119 Вызывает RefreshPropertiesDisplayedInTree()
```

<a id="sym-143570"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RefreshPropertiesDisplayedInTree

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 122 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RefreshPropertiesDisplayedInTree()
```

AST · строки 122–138

```
124 Объявляет — ConcertSharedSlate::FPropertyAssignmentEntry Entry { .Class = SelectedClass };
125 Объявляет — TSet<FConcertPropertyChain>& Properties = Entry.PropertiesToDisplay;
127 Если (SelectedClass)
129   Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*SelectedClass, [&Properties](FConcertPropertyChain&& PropertyChain) { Properties.Emplace(MoveTemp(PropertyChain)); return EBreakBehavior::Continue; })
137 Вызывает TreeView->RefreshPropertyData({ Entry })
```

<a id="sym-143571"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RefreshPropertiesDisplayedInTree::__anoncfad415b0202

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 130 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RefreshPropertiesDisplayedInTree::__anoncfad415b0202(FConcertPropertyChain&& PropertyChain)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [&Properties]
131 Вызывает Properties.Emplace(MoveTemp(PropertyChain))
132 Возвращает EBreakBehavior::Continue
```

<a id="sym-143572"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnPropertySelected

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.cpp, строка 140 · function

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnPropertySelected(const FConcertPropertyChain & ConcertPropertyChain,bool bIsSelected)
```

AST · строки 140–146

```
142 Вызывает OnSelectedPropertiesChangedDelegate.ExecuteIfBound(ConcertPropertyChain, bIsSelected)
145 Вызывает TreeView->RequestResortForColumn(PropertySelectionCheckboxColumnId)
```

<a id="sym-143573"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 24 · function

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::SLATE_BEGIN_ARGS(SConcertPropertyChainPicker)
```

AST · строки 24–27

```
25 Инициализирует — : _InitialClassSelection(nullptr) , _ContainedProperties(nullptr)
27 Пустое тело функции.
```

<a id="sym-143574"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 29 · prototype

```
UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::SLATE_ARGUMENT(const UClass *,InitialClassSelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The initial class to search in
```

<a id="sym-143575"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RequestScrollIntoView

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 44 · prototype

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RequestScrollIntoView(const FConcertPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0144.md#sym-143565)

<a id="sym-143576"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreateClassPickerSection

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 61 · prototype

```
TSharedRef<SWidget> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreateClassPickerSection()
```

[Разбор связанной реализации](symbols-0144.md#sym-143566)

<a id="sym-143577"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreatePropertyTreeView

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::CreatePropertyTreeView(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0144.md#sym-143568)

<a id="sym-143578"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnSetClass

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 64 · prototype

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnSetClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-0144.md#sym-143569)

<a id="sym-143579"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RefreshPropertiesDisplayedInTree

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 65 · prototype

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::RefreshPropertiesDisplayedInTree()
```

[Разбор связанной реализации](symbols-0144.md#sym-143570)

<a id="sym-143580"></a>

## UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnPropertySelected

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/Private/Widgets/SConcertPropertyChainPicker.h, строка 66 · prototype

```
void UE::ConcertReplicationScriptingEditor::SConcertPropertyChainPicker::OnPropertySelected(const FConcertPropertyChain & ConcertPropertyChain,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0144.md#sym-143572)

<a id="sym-143581"></a>

## FConcertActivityStream::FConcertActivityStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertActivityStream.cpp, строка 12 · function

```
FConcertActivityStream::FConcertActivityStream(TWeakPtr<IConcertClient,ESPMode::ThreadSafe> InConcertClient,const FGuid & InAdminEndpointId,const FGuid & InSessionId,bool bInIncludeActivityDetails,uint32 InBufferSize)
```

AST · строки 12–22

```
13 Инициализирует — : WeakConcertClient(MoveTemp(InConcertClient)) , AdminEndpointId(InAdminEndpointId) , SessionId(InSessionId) , FetchRequestContinuationToken(MakeShared<uint8, ESPMode::ThreadSafe>(0)) , BufferSize(FMath::Max(InBufferSize, 1u)) , bIncludeActivityDetails(bInIncludeActivityDetails)
21 Вызывает Fetch(-GetRequestBatchSize())
```

<a id="sym-143582"></a>

## FConcertActivityStream::Read

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertActivityStream.cpp, строка 24 · function

```
bool FConcertActivityStream::Read(TArray<TSharedPtr<FConcertSessionActivity>> & InOutArray,int32 & OutReadCount,FText & OutErrorMsg)
```

AST · строки 24–49

```
26 Записывает в OutErrorMsg значение LastErrorMsg
27 Если (!OutErrorMsg.IsEmpty())
29   Записывает в OutReadCount значение 0
30   Записывает в bAllActivitiesFetched значение true
31   Возвращает true
34 Если (!bAllActivitiesFetched)
37   Вызывает Fetch(GetRequestBatchSize())
41 Записывает в OutReadCount значение AvailableActivities.Num()
42 Если (OutReadCount)
44   Вызывает InOutArray.Append(MoveTemp(AvailableActivities))
45   Вызывает check(AvailableActivities.Num() == 0)
48 Возвращает bAllActivitiesFetched
```

<a id="sym-143583"></a>

## FConcertActivityStream::Fetch

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertActivityStream.cpp, строка 51 · function

```
void FConcertActivityStream::Fetch(int64 RequestFetchCount)
```

AST · строки 51–148

```
53 Вызывает check(RequestFetchCount != 0)
55 Если (bFetching)
57   Завершает вызов без значения
60 Объявляет — IConcertClientPtr ConcertClient = WeakConcertClient.Pin();
61 Если (!ConcertClient)
63   Записывает в LastErrorMsg значение LOCTEXT("InvalidClient", "Failed to fetch activities from the server. Concert client pointer was invalidated.")
64   Завершает вызов без значения
67 Вызывает check((RequestFetchCount < 0 && LowestFetchedActivityId == 0) || (RequestFetchCount > 0 && LowestFetchedActivityId > 1))
68 Записывает в bFetching значение true
71 Объявляет — int64 FetchFrom = FMath::Max(1ll, LowestFetchedActivityId - RequestFetchCount);
72 Объявляет — int64 FetchCount = RequestFetchCount < 0 ? RequestFetchCount : FMath::Min(RequestFetchCount, LowestFetchedActivityId - 1);
74 Объявляет — TWeakPtr<uint8, ESPMode::ThreadSafe> ContinuationExecutionToken = FetchRequestContinuationToken;
75 Вызывает ConcertClient->GetSessionActivities(AdminEndpointId, SessionId, FetchFrom, FetchCount, bIncludeActivityDetails).Next([this, RequestFetchCount, ContinuationExecutionToken](const FConcertAdmin_GetSessionActivitiesResponse& Response) { if (TSharedPtr<uint8, ESPMode::ThreadSafe> ExecutionToken = ContinuationExecutionToken.Pin()) // Ensures the 'this' object still exists. { if (Response.ResponseCode == EConcertResponseCode::Success) { // Merge the previous map with the latest one. EndpointClientInfoMap.Append(Response.EndpointClientInfoMap); // Received activities are in ascending order (older first), but the stream requirement is to store them in opposite order. (most recent first) for (int Index = Response.Activities.Num() - 1; Index >= 0; --Index) { FConcertSyncActivity* SyncActivity; FStructOnScope ActivityPayload; TUniquePtr<FConcertSessionSerializedPayload> EventPayload; Response.Activities[Index].GetPayload(ActivityPayload); if (ActivityPayload.GetStruct()->IsChildOf(FConcertSyncTransactionActivity::StaticStruct())) { FConcertSyncTransactionActivity* SyncTransactionActivity = (FConcertSyncTransactionActivity*)ActivityPayload.GetStructMemory(); SyncActivity = SyncTransactionActivity; EventPayload = MakeUnique<FConcertSessionSerializedPayload>(); EventPayload->SetTypedPayload(SyncTransactionActivity->EventData); } else if (ActivityPayload.GetStruct()->IsChildOf(FConcertSyncPackageActivity::StaticStruct())) { FConcertSyncPackageActivity* SyncPackageActivity = (FConcertSyncPackageActivity*)ActivityPayload.GetStructMemory(); SyncActivity = SyncPackageActivity; EventPayload = MakeUnique<FConcertSessionSerializedPayload>(); EventPayload->SetTypedPayload(SyncPackageActivity->EventData); checkf(!SyncPackageActivity->EventData.Package.HasPackageData(), TEXT("The concert activity stream should only stream the package meta data. The package data itself should not be required where ConcertActivityStream is used. (The package data can be very large)")); } else // bIncludeActivityDetails was false/Other type of activities (lock/connection) don't have interesting data to inspect other than the one already provided by the generic activity.
					{
						check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncActivity::StaticStruct()));
						SyncActivity = (FConcertSyncActivity*)ActivityPayload.GetStructMemory();
					}

					// Get the Activity summary.
					FStructOnScope EventSummaryPayload;
					SyncActivity->EventSummary.GetPayload(EventSummaryPayload);
					
					// Note: Moving the 'SyncActivity' slices the derived type on purpose when this is a transaction/package activity. Details are decoupled in EventPayload.
					AvailableActivities.Add(MakeShared<FConcertSessionActivity>(MoveTemp(*SyncActivity), MoveTemp(EventSummaryPayload), MoveTemp(EventPayload)));
				}

				if (RequestFetchCount > 0) // Response to second and subsequent requests.
				{
					check(Response.Activities.Num()); // We received 0 activities, but expected some. We fired a request because we did not reach to activity ID 1 yet.
					LowestFetchedActivityId = AvailableActivities.Last()->Activity.ActivityId;
					bAllActivitiesFetched = LowestFetchedActivityId == 1; // Activity ID are 1-based (1 being the very first activity)
				}
				else if (AvailableActivities.Num()) // Response to the first request, the tail query, used to discovery the max activity id.
				{
					TotalActivityCount = AvailableActivities[0]->Activity.ActivityId; // This is last activity recorded and has the max id which is also the total count (activity ids are 1-based)
					LowestFetchedActivityId = AvailableActivities.Last()->Activity.ActivityId; // The lowest activity ID fetched until now.
					bAllActivitiesFetched = LowestFetchedActivityId == 1; // Activity ID are 1-based (1 being the very first activity)
				}
				else // Response to the first request but no session activities reported. The session doesn't have any activities. { TotalActivityCount = 0; LowestFetchedActivityId = 0; bAllActivitiesFetched = true; } } else { LastErrorMsg = FText::Format(LOCTEXT("ActivityRequestFailed", "Failed to retrieve {0} activities from session '{1}'. Reason: {2}"), RequestFetchCount, FText::AsCultureInvariant(SessionId.ToString()), Response.Reason); } bFetching = false; // Clear the flag, allowing a new request. } })
```

<a id="sym-143584"></a>

## FConcertActivityStream::Fetch::__anonf6a493960102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertActivityStream.cpp, строка 76 · function

```
FConcertActivityStream::Fetch::__anonf6a493960102(const FConcertAdmin_GetSessionActivitiesResponse& Response)
```

Лямбда AST · строки 76–147

```
75 Захват лямбды — [this, RequestFetchCount, ContinuationExecutionToken]
77 Если (TSharedPtr<uint8, ESPMode::ThreadSafe> ExecutionToken = ContinuationExecutionToken.Pin())
79   Если (Response.ResponseCode == EConcertResponseCode::Success)
82     Вызывает EndpointClientInfoMap.Append(Response.EndpointClientInfoMap)
85     Цикл — for (int Index = Response.Activities.Num() - 1; Index >= 0; --Index)
87       Объявляет — FConcertSyncActivity* SyncActivity;
88       Объявляет — FStructOnScope ActivityPayload;
89       Объявляет — TUniquePtr<FConcertSessionSerializedPayload> EventPayload;
91       Вызывает Response.Activities[Index].GetPayload(ActivityPayload)
92       Если (ActivityPayload.GetStruct()->IsChildOf(FConcertSyncTransactionActivity::StaticStruct()))
94         Объявляет — FConcertSyncTransactionActivity* SyncTransactionActivity = (FConcertSyncTransactionActivity*)ActivityPayload.GetStructMemory();
95         Записывает в SyncActivity значение SyncTransactionActivity
96         Записывает в EventPayload значение MakeUnique<FConcertSessionSerializedPayload>()
97         Вызывает EventPayload->SetTypedPayload(SyncTransactionActivity->EventData)
99       Иначе
99         Если (ActivityPayload.GetStruct()->IsChildOf(FConcertSyncPackageActivity::StaticStruct()))
101           Объявляет — FConcertSyncPackageActivity* SyncPackageActivity = (FConcertSyncPackageActivity*)ActivityPayload.GetStructMemory();
102           Записывает в SyncActivity значение SyncPackageActivity
103           Записывает в EventPayload значение MakeUnique<FConcertSessionSerializedPayload>()
104           Вызывает EventPayload->SetTypedPayload(SyncPackageActivity->EventData)
105           Вызывает checkf(!SyncPackageActivity->EventData.Package.HasPackageData(), TEXT("The concert activity stream should only stream the package meta data. The package data itself should not be required where ConcertActivityStream is used. (The package data can be very large)"))
107         Иначе
109           Вызывает check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncActivity::StaticStruct()))
110           Записывает в SyncActivity значение (FConcertSyncActivity*)ActivityPayload.GetStructMemory()
114       Объявляет — FStructOnScope EventSummaryPayload;
115       Вызывает SyncActivity->EventSummary.GetPayload(EventSummaryPayload)
118       Вызывает AvailableActivities.Add(MakeShared<FConcertSessionActivity>(MoveTemp(*SyncActivity), MoveTemp(EventSummaryPayload), MoveTemp(EventPayload)))
121     Если (RequestFetchCount > 0)
123       Вызывает check(Response.Activities.Num())
124       Записывает в LowestFetchedActivityId значение AvailableActivities.Last()->Activity.ActivityId
125       Записывает в bAllActivitiesFetched значение LowestFetchedActivityId == 1
127     Иначе
127       Если (AvailableActivities.Num())
129         Записывает в TotalActivityCount значение AvailableActivities[0]->Activity.ActivityId
130         Записывает в LowestFetchedActivityId значение AvailableActivities.Last()->Activity.ActivityId
131         Записывает в bAllActivitiesFetched значение LowestFetchedActivityId == 1
133       Иначе
135         Записывает в TotalActivityCount значение 0
136         Записывает в LowestFetchedActivityId значение 0
137         Записывает в bAllActivitiesFetched значение true
140   Иначе
142     Записывает в LastErrorMsg значение FText::Format(LOCTEXT("ActivityRequestFailed", "Failed to retrieve {0} activities from session '{1}'. Reason: {2}"), RequestFetchCount, FText::AsCultureInvariant(SessionId.ToString()), Response.Reason)
145   Записывает в bFetching значение false
```

<a id="sym-143585"></a>

## UE::ConcertSyncClient::FConcertBridges::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertBridges.h, строка 20 · function

```
bool UE::ConcertSyncClient::FConcertBridges::IsValid() const
```

AST · строки 20–20

```
20 Возвращает PackageBridge && TransactionBridge && ReplicationBridge
```

<a id="sym-143586"></a>

## FConcertClientDataStore::FConcertClientDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 23 · function

```
FConcertClientDataStore::FConcertClientDataStore(TSharedRef<FConcertSyncClientLiveSession> InLiveSession)
```

AST · строки 23–27

```
24 Инициализирует — : LiveSession(MoveTemp(InLiveSession))
26 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertDataStore_ReplicateEvent>(this, &FConcertClientDataStore::OnReplicationEvent)
```

<a id="sym-143587"></a>

## FConcertClientDataStore::~FConcertClientDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 29 · function

```
FConcertClientDataStore::~FConcertClientDataStore()
```

AST · строки 29–32

```
31 Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertDataStore_ReplicateEvent>(this)
```

<a id="sym-143588"></a>

## FConcertClientDataStore::InternalFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 34 · function

```
TFuture<FConcertDataStoreResult> FConcertClientDataStore::InternalFetchOrAdd(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Value)
```

AST · строки 34–58

```
36 Объявляет — FScopeLock ScopeLock(&CritSection);
39 Объявляет — FConcertDataStoreResult Result = LocalCache.Fetch(Key, TypeName);
40 Если (Result.Code == EConcertDataStoreResultCode::TypeMismatch || Result.Code == EConcertDataStoreResultCode::Fetched)
44   Возвращает MakeFulfilledPromise<FConcertDataStoreResult>(MoveTemp(Result)).GetFuture()
48 Объявляет — FConcertDataStore_FetchOrAddRequest FetchOrAddRequest;
49 Записывает в FetchOrAddRequest.Key значение Key
50 Записывает в FetchOrAddRequest.TypeName значение TypeName
51 Вызывает FetchOrAddRequest.SerializedValue.SetPayload(Type, Value)
53 Возвращает LiveSession->GetSession().SendCustomRequest<FConcertDataStore_FetchOrAddRequest, FConcertDataStore_Response>(FetchOrAddRequest, LiveSession->GetSession().GetSessionServerEndpointId()).Next( [this, SentKey = Key, SentTypeName = TypeName, SentValue = FetchOrAddRequest.SerializedValue](const FConcertDataStore_Response& Response) { return HandleResponse(SentKey, SentTypeName, SentValue, Response); })
```

<a id="sym-143589"></a>

## FConcertClientDataStore::InternalFetchOrAdd::__anonea79b7830102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 55 · function

```
FConcertClientDataStore::InternalFetchOrAdd::__anonea79b7830102(const FConcertDataStore_Response& Response)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this, SentKey = Key, SentTypeName = TypeName, SentValue = FetchOrAddRequest.SerializedValue]
56 Возвращает HandleResponse(SentKey, SentTypeName, SentValue, Response)
```

<a id="sym-143590"></a>

## FConcertClientDataStore::InternalFetchAs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 60 · function

```
TFuture<FConcertDataStoreResult> FConcertClientDataStore::InternalFetchAs(const FName & Key,const UScriptStruct * Type,const FName & TypeName) const
```

AST · строки 60–69

```
62 Объявляет — FScopeLock ScopeLock(&CritSection);
68 Возвращает MakeFulfilledPromise<FConcertDataStoreResult>(LocalCache.Fetch(Key, TypeName)).GetFuture()
```

<a id="sym-143591"></a>

## FConcertClientDataStore::InternalCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 71 · function

```
TFuture<FConcertDataStoreResult> FConcertClientDataStore::InternalCompareExchange(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Expected,const void * Desired)
```

AST · строки 71–124

```
73 Объявляет — FScopeLock ScopeLock(&CritSection);
76 Объявляет — FConcertDataStoreResult Result = LocalCache.Fetch(Key, TypeName);
77 Если (Result.Code == EConcertDataStoreResultCode::TypeMismatch || Result.Code == EConcertDataStoreResultCode::NotFound)
80   Возвращает MakeFulfilledPromise<FConcertDataStoreResult>(MoveTemp(Result)).GetFuture()
84 Вызывает check(Result.Code == EConcertDataStoreResultCode::Fetched)
86 Объявляет — FConcertDataStore_CompareExchangeRequest CompareExchangeRequest;
87 Записывает в CompareExchangeRequest.Key значение Key
88 Записывает в CompareExchangeRequest.TypeName значение TypeName
91 Вызывает CompareExchangeRequest.Expected.SetPayload(Type, Expected)
94 Если (Result.Value->SerializedValue.PayloadBytes.Bytes == CompareExchangeRequest.Expected.PayloadBytes.Bytes)
97   Если (CompareExchangeRequest.Expected.PayloadSize > ConcertDataStoreUtils::CompareExchangePayloadSizeOptimizationThreshold)
100     Записывает в CompareExchangeRequest.ExpectedVersion значение Result.Value->Version
101     Записывает в CompareExchangeRequest.Expected.PayloadTypeName значение TEXT("")
102     Записывает в CompareExchangeRequest.Expected.PayloadCompressionMethod значение EConcertCompressionMethod::Uncompressed
103     Записывает в CompareExchangeRequest.Expected.PayloadCompressionBias значение EConcertCompressionBias::None
104     Записывает в CompareExchangeRequest.Expected.PayloadSize значение 0
105     Вызывает CompareExchangeRequest.Expected.PayloadBytes.Bytes.Reset()
108 Иначе
113   Возвращает MakeFulfilledPromise<FConcertDataStoreResult>(MoveTemp(Result)).GetFuture()
117 Вызывает CompareExchangeRequest.Desired.SetPayload(Type, Desired)
119 Возвращает LiveSession->GetSession().SendCustomRequest<FConcertDataStore_CompareExchangeRequest, FConcertDataStore_Response>(CompareExchangeRequest, LiveSession->GetSession().GetSessionServerEndpointId()).Next( [this, SentKey = Key, SentTypeName = TypeName, SentValue = CompareExchangeRequest.Desired](const FConcertDataStore_Response& Response) { return HandleResponse(SentKey, SentTypeName, SentValue, Response); })
```

<a id="sym-143592"></a>

## FConcertClientDataStore::InternalCompareExchange::__anonea79b7830202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 121 · function

```
FConcertClientDataStore::InternalCompareExchange::__anonea79b7830202(const FConcertDataStore_Response& Response)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [this, SentKey = Key, SentTypeName = TypeName, SentValue = CompareExchangeRequest.Desired]
122 Возвращает HandleResponse(SentKey, SentTypeName, SentValue, Response)
```

<a id="sym-143593"></a>

## FConcertClientDataStore::InternalRegisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 126 · function

```
void FConcertClientDataStore::InternalRegisterChangeNotificationHandler(const FName & Key,const FName & TypeName,const FChangeNotificationHandler & Handler,EConcertDataStoreChangeNotificationOptions Options)
```

AST · строки 126–149

```
128 Объявляет — FScopeLock ScopeLock(&CritSection);
130 Вызывает ChangeNotificationHandlers.Add(Key, Handler)
133 Если ((Options & EConcertDataStoreChangeNotificationOptions::NotifyOnInitialValue) == EConcertDataStoreChangeNotificationOptions::NotifyOnInitialValue)
135   Объявляет — FConcertDataStoreResult Result = LocalCache.Fetch(Key, TypeName);
136   Если (Result.Code == EConcertDataStoreResultCode::Fetched)
139     Вызывает Handler(Key, Result.Value.Get())
141   Иначе
141     Если (Result.Code == EConcertDataStoreResultCode::TypeMismatch)
146       Вызывает Handler(Key, nullptr)
```

<a id="sym-143594"></a>

## FConcertClientDataStore::InternalUnregisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 151 · function

```
void FConcertClientDataStore::InternalUnregisterChangeNotificationHandler(const FName & Key)
```

AST · строки 151–155

```
153 Объявляет — FScopeLock ScopeLock(&CritSection);
154 Вызывает ChangeNotificationHandlers.Remove(Key)
```

<a id="sym-143595"></a>

## FConcertClientDataStore::OnReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 157 · function

```
void FConcertClientDataStore::OnReplicationEvent(const FConcertSessionContext & Context,const FConcertDataStore_ReplicateEvent & Event)
```

AST · строки 157–177

```
159 Объявляет — FScopeLock ScopeLock(&CritSection);
161 Перебор — for (const FConcertDataStore_KeyValuePair& Pair : Event.Values)
166   Объявляет — FConcertDataStoreResult Result = LocalCache.Store(Pair.Key, Pair.Value.TypeName, Pair.Value.SerializedValue);
167   Вызывает check(Result.Code != EConcertDataStoreResultCode::TypeMismatch)
172   Если (FChangeNotificationHandler* Handler = ChangeNotificationHandlers.Find(Pair.Key))
174     Вызывает (*Handler)(Pair.Key, Result.Value.Get())
```

<a id="sym-143596"></a>

## FConcertClientDataStore::HandleResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 179 · function

```
FConcertDataStoreResult FConcertClientDataStore::HandleResponse(const FName & SentKey,const FName & SentValueTypeName,const FConcertSessionSerializedPayload & SentValue,const FConcertDataStore_Response & Response)
```

AST · строки 179–223

```
181 Объявляет — FConcertDataStoreResult Result;
184 Если (Response.ResultCode == EConcertDataStoreResultCode::Added || Response.ResultCode == EConcertDataStoreResultCode::Exchanged)
187   Вызывает check(Response.Value.TypeName.IsNone())
188   Вызывает check(Response.Value.SerializedValue.PayloadTypeName.IsNone())
189   Вызывает check(Response.Value.SerializedValue.PayloadCompressionMethod == EConcertCompressionMethod::Uncompressed)
190   Вызывает check(Response.Value.SerializedValue.PayloadCompressionBias == EConcertCompressionBias::None)
191   Вызывает check(Response.Value.SerializedValue.PayloadBytes.Bytes.Num() == 0)
194   Вызывает check(Response.ResultCode == EConcertDataStoreResultCode::Added || (Response.ResultCode == EConcertDataStoreResultCode::Exchanged && Response.Value.Version > 0))
197   Вызывает check(SentValue.PayloadBytes.Bytes.Num() > 0)
200   Объявляет — FScopeLock ScopeLock(&CritSection);
201   Записывает в Result значение LocalCache.Store(SentKey, SentValueTypeName, SentValue, Response.ResultCode == EConcertDataStoreResultCode::Added ? 1 : Response.Value.Version)
202   Записывает в Result.Code значение Response.ResultCode
204 Иначе
204   Если (Response.ResultCode == EConcertDataStoreResultCode::Fetched)
207     Вызывает check(Response.Value.TypeName == SentValueTypeName)
208     Объявляет — FScopeLock ScopeLock(&CritSection);
209     Записывает в Result значение LocalCache.Store(SentKey, Response.Value.TypeName, Response.Value.SerializedValue, Response.Value.Version)
210     Записывает в Result.Code значение Response.ResultCode
212   Иначе
216     Вызывает check(Response.ResultCode == EConcertDataStoreResultCode::UnexpectedError || Response.ResultCode == EConcertDataStoreResultCode::TypeMismatch || Response.ResultCode == EConcertDataStoreResultCode::NotFound)
217     Вызывает check(Response.Value.SerializedValue.PayloadTypeName.IsNone())
218     Вызывает check(Response.Value.SerializedValue.PayloadBytes.Bytes.Num() == 0)
219     Записывает в Result.Code значение Response.ResultCode
222 Возвращает Result
```

<a id="sym-143597"></a>

## FConcertClientDataStore::GetCachedValue

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 225 · function

```
FConcertDataStoreValueConstPtr FConcertClientDataStore::GetCachedValue(const FName & Key,const FName & TypeName) const
```

AST · строки 225–229

```
227 Объявляет — FScopeLock ScopeLock(&CritSection);
228 Возвращает LocalCache.Fetch(Key, TypeName).Value
```

<a id="sym-143598"></a>

## FConcertClientDataStore::GetCacheSize

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 231 · function

```
int32 FConcertClientDataStore::GetCacheSize() const
```

AST · строки 231–235

```
233 Объявляет — FScopeLock ScopeLock(&CritSection);
234 Возвращает LocalCache.GetSize()
```

<a id="sym-143599"></a>

## UE::ConcertSyncTests::DatastoreTests::FConcertClientDataStoreTest::FConcertClientDataStoreTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 252 · function

```
UE::ConcertSyncTests::DatastoreTests::FConcertClientDataStoreTest::FConcertClientDataStoreTest(TSharedRef<IConcertClientSession> Session)
```

AST · строки 252–252

```
252 Инициализирует — : FConcertClientDataStore(MakeShared<FConcertSyncClientLiveSession>(MoveTemp(Session), EConcertSyncSessionFlags::None))
252 Пустое тело функции.
```

<a id="sym-143600"></a>

## UE::ConcertSyncTests::DatastoreTests::MakeConcertClientDataStoreForTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 260 · function

```
TSharedRef<IConcertClientDataStore> UE::ConcertSyncTests::DatastoreTests::MakeConcertClientDataStoreForTest(TSharedRef<IConcertClientSession> Session)
```

AST · строки 260–263

```
262 Возвращает MakeShared<FConcertClientDataStoreTest>(MoveTemp(Session))
```

<a id="sym-143601"></a>

## UE::ConcertSyncTests::DatastoreTests::GetConcertClientDataStoreCacheSize

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 266 · function

```
int32 UE::ConcertSyncTests::DatastoreTests::GetConcertClientDataStoreCacheSize(const IConcertClientDataStore & ClientStore)
```

AST · строки 266–271

```
269 Объявляет — const FConcertClientDataStoreTest& DataStoreClientTest = static_cast<const FConcertClientDataStoreTest&>(ClientStore);
270 Возвращает DataStoreClientTest.GetCacheSize()
```

<a id="sym-143602"></a>

## UE::ConcertSyncTests::DatastoreTests::GetConcertClientDataStoreCachedValue

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 274 · function

```
FConcertDataStoreValueConstPtr UE::ConcertSyncTests::DatastoreTests::GetConcertClientDataStoreCachedValue(const IConcertClientDataStore & ClientStore,const FName & Key,const FName & TypeName)
```

AST · строки 274–279

```
277 Объявляет — const FConcertClientDataStoreTest& DataStoreClientTest = static_cast<const FConcertClientDataStoreTest&>(ClientStore);
278 Возвращает DataStoreClientTest.GetCachedValue(Key, TypeName)
```

<a id="sym-143603"></a>

## UE::ConcertSyncTests::DatastoreTests::GetCompareExchangePayloadOptimizationThreshold

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.cpp, строка 282 · function

```
uint32 UE::ConcertSyncTests::DatastoreTests::GetCompareExchangePayloadOptimizationThreshold()
```

AST · строки 282–285

```
284 Возвращает ConcertDataStoreUtils::CompareExchangePayloadSizeOptimizationThreshold
```

<a id="sym-143604"></a>

## FConcertClientDataStore::FConcertClientDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 26 · prototype

```
FConcertClientDataStore::FConcertClientDataStore(TSharedRef<FConcertSyncClientLiveSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0144.md#sym-143586)

Комментарий исходника

```
Constructs a data store on the client side.
@param InSession The session owning this store and used to send requests and receive responses or events.
```

<a id="sym-143605"></a>

## FConcertClientDataStore::~FConcertClientDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 27 · prototype

```
FConcertClientDataStore::~FConcertClientDataStore()
```

[Разбор связанной реализации](symbols-0144.md#sym-143587)

<a id="sym-143606"></a>

## FConcertClientDataStore::InternalFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 31 · prototype

```
TFuture<FConcertDataStoreResult> FConcertClientDataStore::InternalFetchOrAdd(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Payload)
```

[Разбор связанной реализации](symbols-0144.md#sym-143588)

Комментарий исходника

```
Begin IConcertClientDataStore interface.
```

<a id="sym-143607"></a>

## FConcertClientDataStore::InternalFetchAs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 32 · prototype

```
TFuture<FConcertDataStoreResult> FConcertClientDataStore::InternalFetchAs(const FName & Key,const UScriptStruct * Type,const FName & TypeName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143590)

<a id="sym-143608"></a>

## FConcertClientDataStore::InternalCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 33 · prototype

```
TFuture<FConcertDataStoreResult> FConcertClientDataStore::InternalCompareExchange(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Expected,const void * Desired)
```

[Разбор связанной реализации](symbols-0144.md#sym-143591)

<a id="sym-143609"></a>

## FConcertClientDataStore::InternalRegisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 34 · prototype

```
void FConcertClientDataStore::InternalRegisterChangeNotificationHandler(const FName & Key,const FName & TypeName,const FChangeNotificationHandler & Handler,EConcertDataStoreChangeNotificationOptions Options)
```

[Разбор связанной реализации](symbols-0144.md#sym-143593)

<a id="sym-143610"></a>

## FConcertClientDataStore::InternalUnregisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 35 · prototype

```
void FConcertClientDataStore::InternalUnregisterChangeNotificationHandler(const FName & Key)
```

[Разбор связанной реализации](symbols-0144.md#sym-143594)

<a id="sym-143611"></a>

## FConcertClientDataStore::HandleResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 38 · prototype

```
FConcertDataStoreResult FConcertClientDataStore::HandleResponse(const FName & SentKey,const FName & SentValueTypeName,const FConcertSessionSerializedPayload & SentValue,const FConcertDataStore_Response & Response)
```

[Разбор связанной реализации](symbols-0144.md#sym-143596)

<a id="sym-143612"></a>

## FConcertClientDataStore::GetCachedValue

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 41 · prototype

```
FConcertDataStoreValueConstPtr FConcertClientDataStore::GetCachedValue(const FName & Key,const FName & TypeName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143597)

Комментарий исходника

```
Returns the data store cache, enabling derived classes to read it. Useful for testing purpose.
```

<a id="sym-143613"></a>

## FConcertClientDataStore::GetCacheSize

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 42 · prototype

```
int32 FConcertClientDataStore::GetCacheSize() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143598)

<a id="sym-143614"></a>

## FConcertClientDataStore::OnReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDataStore.h, строка 46 · prototype

```
void FConcertClientDataStore::OnReplicationEvent(const FConcertSessionContext & Context,const FConcertDataStore_ReplicateEvent & Event)
```

[Разбор связанной реализации](symbols-0144.md#sym-143595)

Комментарий исходника

```
Handle replication events sent by the Concert data store server.
```

<a id="sym-143615"></a>

## AConcertClientDesktopPresenceActor::AConcertClientDesktopPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 23 · function

```
AConcertClientDesktopPresenceActor::AConcertClientDesktopPresenceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–43

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в DesktopMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("Desktop"))
27 Вызывает AddOwnedComponent(DesktopMeshComponent)
28 Вызывает DesktopMeshComponent->SetMobility(EComponentMobility::Movable)
29 Вызывает DesktopMeshComponent->SetupAttachment(RootComponent)
31 Записывает в LaserPointer значение CreateDefaultSubobject<USplineMeshComponent>(TEXT("Pointer"))
32 Вызывает AddOwnedComponent(LaserPointer)
33 Вызывает LaserPointer->SetMobility(EComponentMobility::Movable)
34 Вызывает LaserPointer->SetupAttachment(RootComponent)
35 Вызывает LaserPointer->SetCollisionEnabled(ECollisionEnabled::NoCollision)
36 Вызывает LaserPointer->SetbNeverNeedsCookedCollisionData(true)
38 Записывает в LastEndPoint значение FVector::ZeroVector
39 Записывает в bIsLaserVisible значение true
41 Записывает в bLastKnownMovingCamera значение false
42 Записывает в bMovingCamera значение false
```

<a id="sym-143616"></a>

## AConcertClientDesktopPresenceActor::BeginDestroy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 45 · function

```
void AConcertClientDesktopPresenceActor::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Super::BeginDestroy()
```

<a id="sym-143617"></a>

## AConcertClientDesktopPresenceActor::SetPresenceColor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 50 · function

```
void AConcertClientDesktopPresenceActor::SetPresenceColor(const FLinearColor & InColor)
```

AST · строки 50–60

```
52 Объявляет — static const FName LaserColorParam(TEXT("UserColor"));
53 Объявляет — static const FName BodyColorParam(TEXT("Color"));
54 Объявляет — static const FName ColorParamName(TEXT("Color"));
56 Вызывает LaserMid->SetVectorParameterValue(LaserColorParam, InColor)
57 Вызывает LaserCoreMid->SetVectorParameterValue(LaserColorParam, InColor)
58 Вызывает PresenceMID->SetVectorParameterValue(BodyColorParam, InColor)
59 Вызывает TextMID->SetVectorParameterValue(ColorParamName, InColor)
```

<a id="sym-143618"></a>

## AConcertClientDesktopPresenceActor::InitPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 62 · function

```
void AConcertClientDesktopPresenceActor::InitPresence(const class UConcertAssetContainer & InAssetContainer,FName DeviceType)
```

AST · строки 62–79

```
64 Вызывает Super::InitPresence(InAssetContainer, DeviceType)
66 Объявляет — UMaterialInterface* PresenceMaterial = InAssetContainer.PresenceFadeMaterial;
68 Записывает в PresenceMID значение UMaterialInstanceDynamic::Create(PresenceMaterial, this)
69 Вызывает DesktopMeshComponent->SetMaterial(0, PresenceMID)
71 Объявляет — UMaterialInterface* LaserMaterial = InAssetContainer.LaserMaterial;
72 Записывает в LaserMid значение UMaterialInstanceDynamic::Create(LaserMaterial, this)
74 Объявляет — UMaterialInterface* LaserCoreMaterial = InAssetContainer.LaserCoreMaterial;
75 Записывает в LaserCoreMid значение UMaterialInstanceDynamic::Create(LaserCoreMaterial, this)
77 Вызывает LaserPointer->SetMaterial(0, LaserCoreMid)
78 Вызывает LaserPointer->SetMaterial(1, LaserMid)
```

<a id="sym-143619"></a>

## AConcertClientDesktopPresenceActor::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 81 · function

```
void AConcertClientDesktopPresenceActor::HandleEvent(const FStructOnScope & InEvent)
```

AST · строки 81–112

```
83 Если (InEvent.GetStruct() == FConcertClientDesktopPresenceUpdateEvent::StaticStruct())
85   Если (const FConcertClientDesktopPresenceUpdateEvent* Event = (const FConcertClientDesktopPresenceUpdateEvent*)InEvent.GetStructMemory())
87     Объявляет — const double TimestampSeconds = FPlatformTime::Seconds();
88     Объявляет — const double LocationUpdateFrequency = FConcertClientPresenceManager::GetLocationUpdateFrequency();
90     Объявляет — auto UpdateLastKnownLocation = [&TimestampSeconds, &LocationUpdateFrequency](TOptional<FConcertClientMovement>& MovementObject, const FVector& Position) { if (!MovementObject.IsSet()) { MovementObject = FConcertClientMovement(LocationUpdateFrequency, TimestampSeconds, Position); } else { MovementObject->UpdateLastKnownLocation(TimestampSeconds, Position); } };
102     Вызывает UpdateLastKnownLocation(LaserStartMovement, Event->TraceStart)
103     Вызывает UpdateLastKnownLocation(LaserEndMovement, Event->TraceEnd)
105     Записывает в bLastKnownMovingCamera значение Event->bMovingCamera
108 Иначе
110   Вызывает Super::HandleEvent(InEvent)
```

<a id="sym-143620"></a>

## AConcertClientDesktopPresenceActor::HandleEvent::__anon985d84840102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 91 · function

```
AConcertClientDesktopPresenceActor::HandleEvent::__anon985d84840102(TOptional<FConcertClientMovement>& MovementObject, const FVector& Position)
```

Лямбда AST · строки 91–100

```
90 Захват лямбды — [&TimestampSeconds, &LocationUpdateFrequency]
92 Если (!MovementObject.IsSet())
94   Записывает в MovementObject значение FConcertClientMovement(LocationUpdateFrequency, TimestampSeconds, Position)
96 Иначе
98   Вызывает MovementObject->UpdateLastKnownLocation(TimestampSeconds, Position)
```

<a id="sym-143621"></a>

## AConcertClientDesktopPresenceActor::SetLaserTimer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 114 · function

```
void AConcertClientDesktopPresenceActor::SetLaserTimer(FTimerManager & InTimerManager,bool bLaserShouldShow)
```

AST · строки 114–124

```
116 Если (bIsLaserVisible && !bLaserShouldShow && !InTimerManager.IsTimerActive(LaserTimerHandle))
118   Вызывает InTimerManager.SetTimer(LaserTimerHandle, this, &AConcertClientDesktopPresenceActor::HideLaser, 5.0f)
120 Иначе
120   Если (bLaserShouldShow)
122     Вызывает InTimerManager.ClearTimer(LaserTimerHandle)
```

<a id="sym-143622"></a>

## AConcertClientDesktopPresenceActor::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 126 · function

```
void AConcertClientDesktopPresenceActor::Tick(float DeltaSeconds)
```

AST с фрагментами · строки 126–177

```
128 Вызывает Super::Tick(DeltaSeconds)
130 Если (LaserStartMovement.IsSet() && LaserEndMovement.IsSet())
132   Объявляет — FVector LaserStartPosition;
133   Объявляет — FVector LaserEndPosition;
134   Вызывает LaserStartMovement->MoveSmooth(DeltaSeconds, LaserStartPosition)
135   Вызывает LaserEndMovement->MoveSmooth(DeltaSeconds, LaserEndPosition)
138   Объявляет — FTransform WorldToComponent = LaserPointer->GetComponentToWorld().Inverse();
140   Объявляет — FVector LocalTraceStart = WorldToComponent.TransformPosition(LaserStartPosition);
142   Записывает в LocalTraceStart.X значение 0
143   Объявляет — FVector LocalTraceEnd = WorldToComponent.TransformPosition(LaserEndPosition);
145   Объявляет — bool bLaserShouldShow = bMovingCamera || FVector::DistSquared(LastEndPoint, LaserEndPosition) > 5.0f;
147   Ветка препроцессора — #if WITH_EDITOR
148     Если (GEditor)
150       Объявляет — TSharedRef<FTimerManager> WorldTimerManager = GEditor->GetTimerManager();
151       Вызывает SetLaserTimer(*WorldTimerManager, bLaserShouldShow)
153     Фрагмент с неоднозначным синтаксисом — else
156   Объявляет — FTimerManager& WorldTimerManager = GetWorldTimerManager();
157   Вызывает SetLaserTimer(WorldTimerManager, bLaserShouldShow)
160   Если (!bIsLaserVisible && bLaserShouldShow)
162     Вызывает ShowLaser()
165   Записывает в LastEndPoint значение LaserEndPosition
167   Если (bMovingCamera != bLastKnownMovingCamera)
169     Записывает в bMovingCamera значение bLastKnownMovingCamera
170     Вызывает LaserPointer->SetStartAndEnd(LocalTraceStart, FVector(1, 0, 0), LocalTraceEnd, FVector(1, 0, 0))
172   Иначе
172     Если (!bMovingCamera)
174       Вызывает LaserPointer->SetStartAndEnd(LocalTraceStart, FVector(1, 0, 0), LocalTraceEnd, FVector(1, 0, 0))
```

<a id="sym-143623"></a>

## AConcertClientDesktopPresenceActor::HideLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 179 · function

```
void AConcertClientDesktopPresenceActor::HideLaser()
```

AST · строки 179–193

```
181 Записывает в bIsLaserVisible значение false
182 Вызывает LaserPointer->SetVisibility(false)
184 Если (LaserStartMovement.IsSet())
186   Вызывает LaserStartMovement.Reset()
189 Если (LaserEndMovement.IsSet())
191   Вызывает LaserEndMovement.Reset()
```

<a id="sym-143624"></a>

## AConcertClientDesktopPresenceActor::ShowLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientDesktopPresenceActor.cpp, строка 195 · function

```
void AConcertClientDesktopPresenceActor::ShowLaser()
```

AST · строки 195–199

```
197 Записывает в bIsLaserVisible значение true
198 Вызывает LaserPointer->SetVisibility(true)
```

<a id="sym-143625"></a>

## FConcertClientLiveTransactionAuthors::FConcertClientLiveTransactionAuthors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.cpp, строка 9 · function

```
FConcertClientLiveTransactionAuthors::FConcertClientLiveTransactionAuthors(TSharedRef<FConcertSyncClientLiveSession> InLiveSession)
```

AST · строки 9–13

```
10 Инициализирует — : LiveSession(MoveTemp(InLiveSession))
12 Вызывает ResolveLiveTransactionAuthors()
```

<a id="sym-143626"></a>

## FConcertClientLiveTransactionAuthors::~FConcertClientLiveTransactionAuthors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.cpp, строка 15 · function

```
FConcertClientLiveTransactionAuthors::~FConcertClientLiveTransactionAuthors()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-143627"></a>

## FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.cpp, строка 19 · function

```
void FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthors()
```

AST · строки 19–35

```
21 Вызывает OtherEndpointsWithLiveTransactionsMap.Reset()
23 Объявляет — TArray<int64> LiveTransactionEventIds;
24 Если (LiveSession->GetSessionDatabase().GetLiveTransactionEventIds(LiveTransactionEventIds))
26   Перебор — for (const int64 LiveTransactionEventId : LiveTransactionEventIds)
28     Объявляет — FConcertSyncTransactionActivity TransactionActivity;
29     Если (LiveSession->GetSessionDatabase().GetTransactionActivityForEvent(LiveTransactionEventId, TransactionActivity))
31       Вызывает AddLiveTransactionActivity(TransactionActivity.EndpointId, TransactionActivity.EventData.Transaction.ModifiedPackages)
```

<a id="sym-143628"></a>

## FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthorsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.cpp, строка 37 · function

```
void FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthorsForPackage(const FName & PackageName)
```

AST · строки 37–53

```
39 Вызывает OtherEndpointsWithLiveTransactionsMap.Remove(PackageName)
41 Объявляет — TArray<int64> LiveTransactionEventIds;
42 Если (LiveSession->GetSessionDatabase().GetLiveTransactionEventIdsForPackage(PackageName, LiveTransactionEventIds))
44   Перебор — for (const int64 LiveTransactionEventId : LiveTransactionEventIds)
46     Объявляет — FConcertSyncTransactionActivity TransactionActivity;
47     Если (LiveSession->GetSessionDatabase().GetTransactionActivityForEvent(LiveTransactionEventId, TransactionActivity))
49       Вызывает AddLiveTransactionActivity(TransactionActivity.EndpointId, TArrayView<const FName>(&PackageName, 1))
```

<a id="sym-143629"></a>

## FConcertClientLiveTransactionAuthors::AddLiveTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.cpp, строка 55 · function

```
void FConcertClientLiveTransactionAuthors::AddLiveTransactionActivity(const FGuid & EndpointId,TArrayView<const FName> ModifiedPackages)
```

AST · строки 55–111

```
58 Если (EndpointId == LiveSession->GetSession().GetSessionClientEndpointId())
60   Завершает вызов без значения
64 Объявляет — TArray<FName, TInlineAllocator<2>> PackagesToProcess;
65 Перебор — for (const FName& ModifiedPackage : ModifiedPackages)
67   Объявляет — const TArray<FGuid>* OtherEndpointsWithLiveTransactions = OtherEndpointsWithLiveTransactionsMap.Find(ModifiedPackage);
68   Если (!OtherEndpointsWithLiveTransactions || !OtherEndpointsWithLiveTransactions->Contains(EndpointId))
70     Вызывает PackagesToProcess.Add(ModifiedPackage)
73 Если (PackagesToProcess.Num() == 0)
75   Завершает вызов без значения
80 Объявляет — bool bClientIsConnected = false;
82 Объявляет — FConcertSessionClientInfo ConnectedClientInfo;
83 Записывает в bClientIsConnected значение LiveSession->GetSession().FindSessionClient(EndpointId, ConnectedClientInfo)
85 Если (!bClientIsConnected)
89   Объявляет — FConcertSyncEndpointData EndpointData;
90   Если (!LiveSession->GetSessionDatabase().GetEndpoint(EndpointId, EndpointData))
92     Завершает вызов без значения
94   Объявляет — const FConcertClientInfo& ThisClient = LiveSession->GetSession().GetLocalClientInfo();
95   Если (EndpointData.ClientInfo.UserName == ThisClient.UserName && EndpointData.ClientInfo.DeviceName == ThisClient.DeviceName && EndpointData.ClientInfo.PlatformName == ThisClient.PlatformName && EndpointData.ClientInfo.DisplayName == ThisClient.DisplayName )
101     Завершает вызов без значения
106 Перебор — for (const FName& PackageToProcess : PackagesToProcess)
108   Объявляет — TArray<FGuid>& OtherEndpointsWithLiveTransactions = OtherEndpointsWithLiveTransactionsMap.FindOrAdd(PackageToProcess);
109   Вызывает OtherEndpointsWithLiveTransactions.Add(EndpointId)
```

<a id="sym-143630"></a>

## FConcertClientLiveTransactionAuthors::IsPackageAuthoredByOtherClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.cpp, строка 113 · function

```
bool FConcertClientLiveTransactionAuthors::IsPackageAuthoredByOtherClients(const FName & PackageName,int32 * OutOtherClientsWithModifNum,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo,int32 OtherClientsWithModifMaxFetchNum) const
```

AST · строки 113–145

```
115 Объявляет — int32 OtherClientWithModifNum = 0;
117 Если (const TArray<FGuid>* OtherEndpointsWithLiveTransactions = OtherEndpointsWithLiveTransactionsMap.Find(PackageName))
119   Записывает в OtherClientWithModifNum значение OtherEndpointsWithLiveTransactions->Num()
122   Если (OutOtherClientsWithModifInfo && OtherClientsWithModifMaxFetchNum > 0 && OtherClientWithModifNum > 0)
124     Перебор — for (const FGuid& EndpointId : *OtherEndpointsWithLiveTransactions)
126       Объявляет — FConcertSyncEndpointData EndpointData;
127       Вызывает LiveSession->GetSessionDatabase().GetEndpoint(EndpointId, EndpointData)
128       Вызывает OutOtherClientsWithModifInfo->Emplace(MoveTemp(EndpointData.ClientInfo))
129       Если (--OtherClientsWithModifMaxFetchNum == 0)
131         Выходит из ближайшего цикла или switch — break;
138 Если (OutOtherClientsWithModifNum)
140   Записывает в *OutOtherClientsWithModifNum значение OtherClientWithModifNum
144 Возвращает OtherClientWithModifNum > 0
```

<a id="sym-143631"></a>

## FConcertClientLiveTransactionAuthors::FConcertClientLiveTransactionAuthors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.h, строка 60 · prototype

```
FConcertClientLiveTransactionAuthors::FConcertClientLiveTransactionAuthors(TSharedRef<FConcertSyncClientLiveSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0144.md#sym-143625)

Комментарий исходника

```
Constructor.
@param Session This local client session, used to identify this client against other clients connected to the session.
```

<a id="sym-143632"></a>

## FConcertClientLiveTransactionAuthors::~FConcertClientLiveTransactionAuthors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.h, строка 63 · prototype

```
FConcertClientLiveTransactionAuthors::~FConcertClientLiveTransactionAuthors()
```

[Разбор связанной реализации](symbols-0144.md#sym-143626)

Комментарий исходника

```
Destructor.
```

<a id="sym-143633"></a>

## FConcertClientLiveTransactionAuthors::AddLiveTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.h, строка 70 · prototype

```
void FConcertClientLiveTransactionAuthors::AddLiveTransactionActivity(const FGuid & EndpointId,TArrayView<const FName> ModifiedPackages)
```

[Разбор связанной реализации](symbols-0144.md#sym-143629)

Комментарий исходника

```
Adds live transaction activity
@param EndpointId The ID of the endpoint that made the transaction.
@param ModifiedPackages The packages that were modified by the transaction.
```

<a id="sym-143634"></a>

## FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthorsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.h, строка 75 · prototype

```
void FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthorsForPackage(const FName & PackageName)
```

[Разбор связанной реализации](symbols-0144.md#sym-143628)

Комментарий исходника

```
Gets all live transactions for the given package and processes the author of each transaction to see if they were made by other clients
```

<a id="sym-143635"></a>

## FConcertClientLiveTransactionAuthors::IsPackageAuthoredByOtherClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.h, строка 85 · prototype

```
bool FConcertClientLiveTransactionAuthors::IsPackageAuthoredByOtherClients(const FName & PackageName,int32 * OutOtherClientsWithModifNum=nullptr,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo=nullptr,int32 OtherClientsWithModifMaxFetchNum=0) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143630)

Комментарий исходника

```
Returns true if the specified packages has live transaction(s) from any other client(s) than the one corresponding
to the client session passed at construction and possibly returns information about the other clients.
@param[in] PackageName The package name.
@param[out] OutOtherClientsWithModifNum If not null, will contain how many other client(s) have modified the specified package.
@param[out] OutOtherClientsWithModifInfo If not null, will contain the other client who modified the packages, up to OtherClientsWithModifMaxFetchNum.
@param[in] OtherClientsWithModifMaxFetchNum The maximum number of client info to store in OutOtherClientsWithModifInfo if the latter is not null.
```

<a id="sym-143636"></a>

## FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLiveTransactionAuthors.h, строка 91 · prototype

```
void FConcertClientLiveTransactionAuthors::ResolveLiveTransactionAuthors()
```

[Разбор связанной реализации](symbols-0144.md#sym-143627)

Комментарий исходника

```
Gets all live transactions and processes the author of each transaction to see if they were made by other clients
```

<a id="sym-143637"></a>

## FConcertClientLocalDataStore::FConcertClientLocalDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLocalDataStore.cpp, строка 6 · function

```
FConcertClientLocalDataStore::FConcertClientLocalDataStore()
```

AST · строки 6–9

```
7 Инициализирует — : DataStore(MakeUnique<FConcertDataStore>())
8 Пустое тело функции.
```

<a id="sym-143638"></a>

## FConcertClientLocalDataStore::InternalFetch

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLocalDataStore.cpp, строка 11 · function

```
FConcertDataStoreResult FConcertClientLocalDataStore::InternalFetch(const FName & Key,const FName & TypeName) const
```

Возвращает результат DataStore->Fetch с аргументами Key, TypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает DataStore->Fetch(Key, TypeName)
```

<a id="sym-143639"></a>

## FConcertClientLocalDataStore::InternalStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLocalDataStore.cpp, строка 16 · function

```
FConcertDataStoreResult FConcertClientLocalDataStore::InternalStore(const FName & Key,const FName & Typename,const FConcertSessionSerializedPayload & Value)
```

Возвращает результат DataStore->Store с аргументами Key, Typename, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает DataStore->Store(Key, Typename, Value)
```

<a id="sym-143640"></a>

## FConcertClientLockManager::FConcertClientLockManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 17 · function

```
FConcertClientLockManager::FConcertClientLockManager(TSharedRef<FConcertSyncClientLiveSession> InLiveSession)
```

AST · строки 17–33

```
18 Инициализирует — : LiveSession(InLiveSession)
20 Ветка препроцессора — #if WITH_EDITOR
21   Если (GIsEditor)
24     Записывает в OkToSaveBackupDelegate значение FCoreUObjectDelegates::IsPackageOKToSaveDelegate
25     Вызывает FCoreUObjectDelegates::IsPackageOKToSaveDelegate.BindRaw(this, &FConcertClientLockManager::CanSavePackage)
28     Вызывает FEditorDelegates::OnAssetsCanDelete.AddRaw(this, &FConcertClientLockManager::CanDeleteAssets)
32 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertResourceLockEvent>(this, &FConcertClientLockManager::HandleResourceLockEvent)
```

<a id="sym-143641"></a>

## FConcertClientLockManager::~FConcertClientLockManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 35 · function

```
FConcertClientLockManager::~FConcertClientLockManager()
```

AST · строки 35–49

```
37 Ветка препроцессора — #if WITH_EDITOR
39   Если (OkToSaveBackupDelegate.IsBound())
41     Записывает в FCoreUObjectDelegates::IsPackageOKToSaveDelegate значение OkToSaveBackupDelegate
42     Вызывает OkToSaveBackupDelegate.Unbind()
45   Вызывает FEditorDelegates::OnAssetsCanDelete.RemoveAll(this)
48 Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertResourceLockEvent>(this)
```

<a id="sym-143642"></a>

## FConcertClientLockManager::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 51 · function

```
FGuid FConcertClientLockManager::GetWorkspaceLockId() const
```

AST · строки 51–54

```
53 Возвращает LiveSession->GetSession().GetSessionClientEndpointId()
```

<a id="sym-143643"></a>

## FConcertClientLockManager::GetResourceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 56 · function

```
FGuid FConcertClientLockManager::GetResourceLockId(const FName InResourceName) const
```

Возвращает результат LockedResources.FindRef с аргументами InResourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LockedResources.FindRef(InResourceName)
```

<a id="sym-143644"></a>

## FConcertClientLockManager::AreResourcesLockedBy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 61 · function

```
bool FConcertClientLockManager::AreResourcesLockedBy(TArrayView<const FName> ResourceNames,const FGuid & ClientId)
```

AST · строки 61–71

```
63 Перебор — for (const FName& ResourceName : ResourceNames)
65   Если (LockedResources.FindRef(ResourceName) != ClientId)
67     Возвращает false
70 Возвращает true
```

<a id="sym-143645"></a>

## FConcertClientLockManager::LockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 73 · function

```
TFuture<FConcertResourceLockResponse> FConcertClientLockManager::LockResources(TArray<FName> InResourceNames)
```

AST · строки 73–77

```
75 Объявляет — FConcertResourceLockRequest Request{ LiveSession->GetSession().GetSessionClientEndpointId(), MoveTemp(InResourceNames), EConcertResourceLockType::Lock };
76 Возвращает LiveSession->GetSession().SendCustomRequest<FConcertResourceLockRequest, FConcertResourceLockResponse>(Request, LiveSession->GetSession().GetSessionServerEndpointId())
```

<a id="sym-143646"></a>

## FConcertClientLockManager::UnlockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 79 · function

```
TFuture<FConcertResourceLockResponse> FConcertClientLockManager::UnlockResources(TArray<FName> InResourceNames)
```

AST · строки 79–83

```
81 Объявляет — FConcertResourceLockRequest Request{ LiveSession->GetSession().GetSessionClientEndpointId(), MoveTemp(InResourceNames), EConcertResourceLockType::Unlock };
82 Возвращает LiveSession->GetSession().SendCustomRequest<FConcertResourceLockRequest, FConcertResourceLockResponse>(Request, LiveSession->GetSession().GetSessionServerEndpointId())
```

<a id="sym-143647"></a>

## FConcertClientLockManager::SetLockedResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 85 · function

```
void FConcertClientLockManager::SetLockedResources(const TMap<FName,FGuid> & InLockedResources)
```

Выполняет присваивание LockedResources из InLockedResources. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в LockedResources значение InLockedResources
```

<a id="sym-143648"></a>

## FConcertClientLockManager::CanSavePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 90 · function

```
bool FConcertClientLockManager::CanSavePackage(UPackage * InPackage,const FString & InFilename,FOutputDevice * ErrorLog)
```

AST · строки 90–108

```
92 Если (!GEngine->IsAutosaving())
94   Объявляет — FGuid LockOwner = LockedResources.FindRef(InPackage->GetFName());
95   Если (LockOwner.IsValid() && LockOwner != GetWorkspaceLockId())
97     Вызывает ErrorLog->Log(TEXT("LogConcert"), ELogVerbosity::Warning, FString::Printf(TEXT("Package %s currently locked by another user."), *InPackage->GetFName().ToString()))
98     Возвращает false
101 Ветка препроцессора — #if WITH_EDITOR
102   Если (OkToSaveBackupDelegate.IsBound())
104     Возвращает OkToSaveBackupDelegate.Execute(InPackage, InFilename, ErrorLog)
107 Возвращает true
```

<a id="sym-143649"></a>

## FConcertClientLockManager::CanDeleteAssets

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 110 · function

```
void FConcertClientLockManager::CanDeleteAssets(const TArray<UObject * > & InAssetsToDelete,FCanDeleteAssetResult & CanDeleteResult)
```

AST · строки 110–124

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Перебор — for (UObject* Obj : InAssetsToDelete)
116     Объявляет — FGuid LockOwner = LockedResources.FindRef(Obj->GetOutermost()->GetFName());
117     Если (LockOwner.IsValid() && LockOwner != GetWorkspaceLockId())
119       Вызывает UE_LOGF(LogConcert, Warning, "Asset %ls can't be deleted because it is currently locked by another user.", *Obj->GetPathName())
120       Вызывает CanDeleteResult.Set(false)
```

<a id="sym-143650"></a>

## FConcertClientLockManager::HandleResourceLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.cpp, строка 126 · function

```
void FConcertClientLockManager::HandleResourceLockEvent(const FConcertSessionContext & Context,const FConcertResourceLockEvent & Event)
```

AST · строки 126–146

```
128 Выбор ветви — switch (Event.LockType)
130   Ветка EConcertResourceLockType::Lock
131     Перебор — for (const FName& ResourceName : Event.ResourceNames)
133       Записывает в LockedResources.FindOrAdd(ResourceName) значение Event.ClientId
135     Выходит из ближайшего цикла или switch — break;
136   Ветка EConcertResourceLockType::Unlock
137     Перебор — for (const FName& ResourceName : Event.ResourceNames)
139       Вызывает LockedResources.Remove(ResourceName)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка default
144     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-143651"></a>

## FConcertClientLockManager::FConcertClientLockManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 20 · prototype

```
FConcertClientLockManager::FConcertClientLockManager(TSharedRef<FConcertSyncClientLiveSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0144.md#sym-143640)

<a id="sym-143652"></a>

## FConcertClientLockManager::~FConcertClientLockManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 21 · prototype

```
FConcertClientLockManager::~FConcertClientLockManager()
```

[Разбор связанной реализации](symbols-0144.md#sym-143641)

<a id="sym-143653"></a>

## FConcertClientLockManager::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 26 · prototype

```
FGuid FConcertClientLockManager::GetWorkspaceLockId() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143642)

Комментарий исходника

```
@return the client id this workspace uses to lock resources.
```

<a id="sym-143654"></a>

## FConcertClientLockManager::GetResourceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 31 · prototype

```
FGuid FConcertClientLockManager::GetResourceLockId(const FName InResourceName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143643)

Комментарий исходника

```
@return a valid client id of the owner of this resource lock or an invalid id if unlocked
```

<a id="sym-143655"></a>

## FConcertClientLockManager::AreResourcesLockedBy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 40 · prototype

```
bool FConcertClientLockManager::AreResourcesLockedBy(TArrayView<const FName> ResourceNames,const FGuid & ClientId)
```

[Разбор связанной реализации](symbols-0144.md#sym-143644)

Комментарий исходника

```
Verify if resources are locked by a particular client
@param ResourceNames list of resources path to verify
@param ClientId the client id to verify
@return true if all resources in ResourceNames are locked by ClientId
@note passing an invalid client id will return true if all resources are unlocked
```

<a id="sym-143656"></a>

## FConcertClientLockManager::LockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 47 · prototype

```
TFuture<FConcertResourceLockResponse> FConcertClientLockManager::LockResources(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0144.md#sym-143645)

Комментарий исходника

```
Attempt to lock the given resource.
@note Passing force will always assign the lock to the given endpoint, even if currently locked by another.
@return True if the resource was locked (or already locked by the given endpoint), false otherwise.
```

<a id="sym-143657"></a>

## FConcertClientLockManager::UnlockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 54 · prototype

```
TFuture<FConcertResourceLockResponse> FConcertClientLockManager::UnlockResources(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0144.md#sym-143646)

Комментарий исходника

```
Attempt to unlock the given resource.
@note Passing force will always clear, even if currently locked by another endpoint.
@return True if the resource was unlocked, false otherwise.
```

<a id="sym-143658"></a>

## FConcertClientLockManager::SetLockedResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 59 · prototype

```
void FConcertClientLockManager::SetLockedResources(const TMap<FName,FGuid> & InLockedResources)
```

[Разбор связанной реализации](symbols-0144.md#sym-143647)

Комментарий исходника

```
Set the set of locked resources (resource ID -> endpoint ID).
```

<a id="sym-143659"></a>

## FConcertClientLockManager::CanSavePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 65 · prototype

```
bool FConcertClientLockManager::CanSavePackage(UPackage * InPackage,const FString & InFilename,FOutputDevice * ErrorLog)
```

[Разбор связанной реализации](symbols-0144.md#sym-143648)

Комментарий исходника

```
Called prior to saving a package to see whether the save should be allowed to proceed.
```

<a id="sym-143660"></a>

## FConcertClientLockManager::CanDeleteAssets

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 70 · prototype

```
void FConcertClientLockManager::CanDeleteAssets(const TArray<UObject * > & InAssetsToDelete,FCanDeleteAssetResult & CanDeleteResult)
```

[Разбор связанной реализации](symbols-0144.md#sym-143649)

Комментарий исходника

```
Called prior to deleting a package asset to see whether the delete should be allowed to proceed.
```

<a id="sym-143661"></a>

## FConcertClientLockManager::HandleResourceLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientLockManager.h, строка 75 · prototype

```
void FConcertClientLockManager::HandleResourceLockEvent(const FConcertSessionContext & Context,const FConcertResourceLockEvent & Event)
```

[Разбор связанной реализации](symbols-0144.md#sym-143650)

Комментарий исходника

```
Called to handle a resource being locked or unlocked by the server.
```

<a id="sym-143662"></a>

## FConcertClientMovement::FConcertClientMovement

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientMovement.cpp, строка 17 · function

```
FConcertClientMovement::FConcertClientMovement(double InUpdateFrequencyTimeSeconds,double InCurrentTimestamp,const FVector & InPosition)
```

AST · строки 17–29

```
18 Инициализирует — : PreviousPosition(InPosition) , PreviousOrientation(FQuat::Identity) , LastKnownPosition(InPosition) , LastKnownOrientation(FQuat::Identity) , CurrentPosition(InPosition) , CurrentOrientation(FQuat::Identity) , TimeSecondsSinceLastKnownUpdate(0.0) , LastKnownUpdateTimestampSeconds(InCurrentTimestamp) , UpdateFrequencyTimeSeconds(InUpdateFrequencyTimeSeconds) , bHasOrientation(false)
28 Пустое тело функции.
```

<a id="sym-143663"></a>

## FConcertClientMovement::FConcertClientMovement

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientMovement.cpp, строка 32 · function

```
FConcertClientMovement::FConcertClientMovement(double InUpdateFrequencyTimeSeconds,double InCurrentTimestamp,const FVector & InPosition,const FQuat & InOrientation)
```

AST · строки 32–44

```
33 Инициализирует — : PreviousPosition(InPosition) , PreviousOrientation(InOrientation) , LastKnownPosition(InPosition) , LastKnownOrientation(InOrientation) , CurrentPosition(InPosition) , CurrentOrientation(InOrientation) , TimeSecondsSinceLastKnownUpdate(0.0) , LastKnownUpdateTimestampSeconds(InCurrentTimestamp) , UpdateFrequencyTimeSeconds(InUpdateFrequencyTimeSeconds) , bHasOrientation(true)
43 Пустое тело функции.
```

<a id="sym-143664"></a>

## FConcertClientMovement::~FConcertClientMovement

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientMovement.cpp, строка 46 · function

```
FConcertClientMovement::~FConcertClientMovement()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-143665"></a>

## FConcertClientMovement::UpdateLastKnownLocation

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientMovement.cpp, строка 50 · function

```
void FConcertClientMovement::UpdateLastKnownLocation(double InUpdateTimestampSeconds,const FVector & InPosition,const FQuat * InOrientation)
```

AST · строки 50–69

```
52 Объявляет — float DeltaTimeSeconds = StaticCast<float>(InUpdateTimestampSeconds - LastKnownUpdateTimestampSeconds);
53 Вызывает check(DeltaTimeSeconds > 0.0)
56 Записывает в PreviousPosition значение CurrentPosition
59 Записывает в LastKnownPosition значение InPosition
61 Если (bHasOrientation && InOrientation)
63   Записывает в PreviousOrientation значение CurrentOrientation
64   Записывает в LastKnownOrientation значение *InOrientation
67 Записывает в TimeSecondsSinceLastKnownUpdate значение 0.0f
68 Записывает в LastKnownUpdateTimestampSeconds значение InUpdateTimestampSeconds
```

<a id="sym-143666"></a>

## FConcertClientMovement::MoveSmooth

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientMovement.cpp, строка 71 · function

```
void FConcertClientMovement::MoveSmooth(double InDeltaTimeSeconds,FVector & OutPosition,FQuat * OutOrientation)
```

AST · строки 71–95

```
73 Вызывает check(UpdateFrequencyTimeSeconds > 0.0f)
74 Вызывает check(InDeltaTimeSeconds > 0.0f)
82 Обновляет TimeSecondsSinceLastKnownUpdate операцией += с InDeltaTimeSeconds
85 Объявляет — float Tnorm = FMath::Clamp(TimeSecondsSinceLastKnownUpdate / UpdateFrequencyTimeSeconds, 0.0, 1.0);
87 Записывает в CurrentPosition значение FMath::Lerp(PreviousPosition, LastKnownPosition, Tnorm)
88 Записывает в OutPosition значение CurrentPosition
90 Если (bHasOrientation && OutOrientation)
92   Записывает в CurrentOrientation значение FMath::Lerp(PreviousOrientation, LastKnownOrientation, Tnorm)
93   Записывает в *OutOrientation значение CurrentOrientation
```

<a id="sym-143667"></a>

## FConcertClientObjectFactoryCache::Get

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 10 · function

```
FConcertClientObjectFactoryCache & FConcertClientObjectFactoryCache::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FConcertClientObjectFactoryCache Instance;
13 Возвращает Instance
```

<a id="sym-143668"></a>

## FConcertClientObjectFactoryCache::RegisterFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 16 · function

```
void FConcertClientObjectFactoryCache::RegisterFactory(const UConcertClientObjectFactory * Factory)
```

AST · строки 16–21

```
18 Вызывает checkf(!Factory->GetClass()->HasAnyClassFlags(CLASS_Abstract), TEXT("Factory '%s' is abstract and cannot be registered!"), *Factory->GetPathName())
19 Вызывает checkf(!Factories.Contains(Factory), TEXT("Factory '%s' was already registered!"), *Factory->GetPathName())
20 Вызывает Factories.Add(Factory)
```

<a id="sym-143669"></a>

## FConcertClientObjectFactoryCache::UnregisterFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 23 · function

```
void FConcertClientObjectFactoryCache::UnregisterFactory(const UConcertClientObjectFactory * Factory)
```

Передаёт управление Factories.Remove с аргументами Factory. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Factories.Remove(Factory)
```

<a id="sym-143670"></a>

## FConcertClientObjectFactoryCache::FindFactoryForClass

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 28 · function

```
const UConcertClientObjectFactory * FConcertClientObjectFactoryCache::FindFactoryForClass(const UClass * Class)
```

AST · строки 28–39

```
30 Перебор — for (const UConcertClientObjectFactory* Factory : Factories)
32   Если (Factory->SupportsClass(Class))
34     Возвращает Factory
38 Возвращает nullptr
```

<a id="sym-143671"></a>

## UConcertClientObjectFactory::PostInitProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 45 · function

```
void UConcertClientObjectFactory::PostInitProperties()
```

AST · строки 45–55

```
47 Вызывает Super::PostInitProperties()
49 Вызывает checkf(HasAnyFlags(RF_ClassDefaultObject), TEXT("Factories are assumed to be CDOs! If you need to support multiple instances of the same factory class then this code will need updating accordingly."))
51 Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
53   Вызывает FConcertClientObjectFactoryCache::Get().RegisterFactory(this)
```

<a id="sym-143672"></a>

## UConcertClientObjectFactory::BeginDestroy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 57 · function

```
void UConcertClientObjectFactory::BeginDestroy()
```

AST · строки 57–65

```
59 Вызывает Super::BeginDestroy()
61 Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
63   Вызывает FConcertClientObjectFactoryCache::Get().UnregisterFactory(this)
```

<a id="sym-143673"></a>

## UConcertClientObjectFactory::FindFactoryForClass

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientObjectFactory.cpp, строка 67 · function

```
const UConcertClientObjectFactory * UConcertClientObjectFactory::FindFactoryForClass(const UClass * Class)
```

AST · строки 67–70

```
69 Возвращает FConcertClientObjectFactoryCache::Get().FindFactoryForClass(Class)
```

<a id="sym-143674"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 32 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertClientPackageBridge)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-143675"></a>

## ConcertClientPackageBridgeUtil::ShouldIgnorePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 38 · function

```
bool ConcertClientPackageBridgeUtil::ShouldIgnorePackage(const UPackage * InPackage)
```

AST · строки 38–53

```
41 Если (!InPackage || InPackage == GetTransientPackage() || InPackage->HasAnyFlags(RF_Transient) || InPackage->HasAnyPackageFlags(PKG_CompiledIn))
43   Возвращает true
47 Если (!FPackageName::IsValidLongPackageName(InPackage->GetName()))
49   Возвращает true
52 Возвращает false
```

<a id="sym-143676"></a>

## FConcertClientPackageBridge::FConcertClientPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 57 · function

```
FConcertClientPackageBridge::FConcertClientPackageBridge()
```

AST · строки 57–87

```
58 Инициализирует — : bIgnoreLocalSave(false) , bIgnoreLocalDiscard(false)
61 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClientPackageBridge)
62 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает UPackage::PreSavePackageWithContextEvent.AddRaw(this, &FConcertClientPackageBridge::HandlePackagePreSave)
69   Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FConcertClientPackageBridge::HandlePackageSaved)
70   Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &FConcertClientPackageBridge::HandleAssetReload)
72   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConcertClientPackageBridge::OnEndFrame)
74   Если (GIsEditor)
77     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
78     Вызывает AssetRegistryModule.Get().OnInMemoryAssetCreated().AddRaw(this, &FConcertClientPackageBridge::HandleAssetAdded)
79     Вызывает AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddRaw(this, &FConcertClientPackageBridge::HandleAssetDeleted)
80     Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddRaw(this, &FConcertClientPackageBridge::HandleAssetRenamed)
83     Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
84     Вызывает LevelEditor.OnMapChanged().AddRaw(this, &FConcertClientPackageBridge::HandleMapChanged)
```

<a id="sym-143677"></a>

## FConcertClientPackageBridge::~FConcertClientPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 89 · function

```
FConcertClientPackageBridge::~FConcertClientPackageBridge()
```

AST · строки 89–119

```
91 Ветка препроцессора — #if WITH_EDITOR
93   Вызывает UPackage::PreSavePackageWithContextEvent.RemoveAll(this)
94   Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
95   Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
96   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
98   Если (GIsEditor)
101     Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
103       Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
104       Если (AssetRegistry)
106         Вызывает AssetRegistry->OnInMemoryAssetCreated().RemoveAll(this)
107         Вызывает AssetRegistry->OnInMemoryAssetDeleted().RemoveAll(this)
108         Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
113     Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
115       Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
```

<a id="sym-143678"></a>

## FConcertClientPackageBridge::OnLocalPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 121 · function

```
FOnConcertClientLocalPackageEvent & FConcertClientPackageBridge::OnLocalPackageEvent()
```

Границы Ctags · строки 121–124

```
123 Возвращает OnLocalPackageEventDelegate
```

<a id="sym-143679"></a>

## FConcertClientPackageBridge::OnLocalPackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 126 · function

```
FOnConcertClientLocalPackageDiscarded & FConcertClientPackageBridge::OnLocalPackageDiscarded()
```

Границы Ctags · строки 126–129

```
128 Возвращает OnLocalPackageDiscardedDelegate
```

<a id="sym-143680"></a>

## FConcertClientPackageBridge::GetIgnoreLocalSaveRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 131 · function

```
bool & FConcertClientPackageBridge::GetIgnoreLocalSaveRef()
```

Границы Ctags · строки 131–134

```
133 Возвращает bIgnoreLocalSave
```

<a id="sym-143681"></a>

## FConcertClientPackageBridge::GetIgnoreLocalDiscardRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 136 · function

```
bool & FConcertClientPackageBridge::GetIgnoreLocalDiscardRef()
```

Границы Ctags · строки 136–139

```
138 Возвращает bIgnoreLocalDiscard
```

<a id="sym-143682"></a>

## FConcertClientPackageBridge::HandlePackagePreSave

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 142 · function

```
void FConcertClientPackageBridge::HandlePackagePreSave(UPackage * Package,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 142–178

```
145 Если (ObjectSaveContext.IsProceduralSave())
147   Завершает вызов без значения
151 Если (bIgnoreLocalSave || ConcertClientPackageBridgeUtil::ShouldIgnorePackage(Package))
153   Завершает вызов без значения
157 Если (!OnLocalPackageEventDelegate.IsBound())
159   Завершает вызов без значения
162 Объявляет — UObject* Asset = Package->FindAssetInPackage();
164 Объявляет — FString PackageFilename;
165 Если (FPackageName::TryConvertLongPackageNameToFilename(Package->GetFName().ToString(), PackageFilename, Asset && Asset->IsA<UWorld>() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()))
167   Если (IFileManager::Get().FileExists(*PackageFilename))
169     Объявляет — FConcertPackageInfo PackageInfo = ConcertSyncClientUtil::FillPackageInfo(Package, Asset, EConcertPackageUpdateType::Saved);
170     Записывает в PackageInfo.bPreSave значение true
171     Записывает в PackageInfo.bAutoSave значение GEngine->IsAutosaving()
173     Вызывает OnLocalPackageEventDelegate.Broadcast(PackageInfo, PackageFilename)
177 Вызывает UE_LOGF(LogConcert, Verbose, "Asset Pre-Saved: %ls", *Package->GetName())
```

<a id="sym-143683"></a>

## FConcertClientPackageBridge::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 180 · function

```
void FConcertClientPackageBridge::OnEndFrame()
```

AST · строки 180–197

```
182 Если (PendingPackageInfos.Num() == 0)
184   Завершает вызов без значения
187 Вызывает UPackage::WaitForAsyncFileWrites()
188 Перебор — for (const FConcertPackageInfoTuple& PackageInfoTuple : PendingPackageInfos)
190   Объявляет — const FString& PackageFilename = PackageInfoTuple.Get<1>();
191   Если (IFileManager::Get().FileExists(*PackageFilename))
193     Вызывает OnLocalPackageEventDelegate.Broadcast(PackageInfoTuple.Get<0>(), PackageFilename)
196 Вызывает PendingPackageInfos.Reset()
```

<a id="sym-143684"></a>

## FConcertClientPackageBridge::HandlePackageSaved

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 199 · function

```
void FConcertClientPackageBridge::HandlePackageSaved(const FString & PackageFilename,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 199–231

```
202 Если (ObjectSaveContext.IsProceduralSave())
204   Завершает вызов без значения
208 Если (bIgnoreLocalSave || ConcertClientPackageBridgeUtil::ShouldIgnorePackage(Package))
210   Завершает вызов без значения
214 Если (!OnLocalPackageEventDelegate.IsBound())
216   Завершает вызов без значения
220 Объявляет — FName NewPackageName;
221 Вызывает PackagesBeingRenamed.RemoveAndCopyValue(Package->GetFName(), NewPackageName)
223 Объявляет — FConcertPackageInfo PackageInfo = ConcertSyncClientUtil::FillPackageInfo(Package, nullptr, NewPackageName.IsNone() ? EConcertPackageUpdateType::Saved : EConcertPackageUpdateType::Renamed);
224 Записывает в PackageInfo.NewPackageName значение NewPackageName
225 Записывает в PackageInfo.bPreSave значение false
226 Записывает в PackageInfo.bAutoSave значение GEngine->IsAutosaving()
227 Записывает в PackageInfo.bCanSkipHotReload значение CanSkipHotReload(PackageInfo)
228 Вызывает PendingPackageInfos.Add(FConcertPackageInfoTuple(MoveTemp(PackageInfo), PackageFilename))
230 Вызывает UE_LOGF(LogConcert, Verbose, "Asset Saved: %ls", *Package->GetName())
```

<a id="sym-143685"></a>

## FConcertClientPackageBridge::HandleAssetAdded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 233 · function

```
void FConcertClientPackageBridge::HandleAssetAdded(UObject * Object)
```

AST · строки 233–292

```
236 Если (!OnLocalPackageEventDelegate.IsBound())
238   Завершает вызов без значения
241 Объявляет — UPackage* Package = Object->GetOutermost();
244 Если (PackagesBeingRenamed.Contains(Package->GetFName()))
246   Завершает вызов без значения
251 Вызывает SCOPED_CONCERT_TRACE(FConcertClientPackageBridge_SavePackage)
252 Объявляет — FScopedIgnoreLocalSave IgnorePackageSaveScope(*this);
253 Объявляет — UObject* Asset = Package->FindAssetInPackage();
255 Объявляет — UWorld* World = Cast<UWorld>(Asset);
257 Объявляет — const FString PackageFilename = FPaths::ProjectIntermediateDir() / TEXT("Concert") / TEXT("Temp") / FGuid::NewGuid().ToString() + (Asset && Asset->IsA<UWorld>() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension());
258 Объявляет — uint32 PackageFlags = Package->GetPackageFlags();
259 Объявляет — FSavePackageArgs SaveArgs;
260 Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
261 Записывает в SaveArgs.Error значение GWarn
262 Записывает в SaveArgs.bWarnOfLongFilename значение false
264 Записывает в SaveArgs.SaveFlags значение SAVE_Async | SAVE_NoError | SAVE_KeepDirty | SAVE_FromAutosave
265 Если (UPackage::SavePackage(Package, World, *PackageFilename, SaveArgs))
267   Вызывает UPackage::WaitForAsyncFileWrites()
269   Вызывает Package->SetPackageFlagsTo(PackageFlags)
271   Если (IFileManager::Get().FileExists(*PackageFilename))
273     Объявляет — FConcertPackageInfo PackageInfo = ConcertSyncClientUtil::FillPackageInfo(Package, Asset, EConcertPackageUpdateType::Added);
274     Записывает в PackageInfo.bCanSkipHotReload значение CanSkipHotReload(PackageInfo)
275     Вызывает OnLocalPackageEventDelegate.Broadcast(PackageInfo, PackageFilename)
276     Вызывает IFileManager::Get().Delete(*PackageFilename)
279 Иначе
279   Если (Object->IsPackageExternal() && Package->HasAnyPackageFlags(PKG_NewlyCreated))
286     Вызывает Package->ClearPackageFlags(PKG_NewlyCreated)
287     Вызывает Package->MarkAsFullyLoaded()
291 Вызывает UE_LOGF(LogConcert, Verbose, "Asset Added: %ls", *Package->GetName())
```

<a id="sym-143686"></a>

## FConcertClientPackageBridge::HandleAssetDeleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 294 · function

```
void FConcertClientPackageBridge::HandleAssetDeleted(UObject * Object)
```

AST · строки 294–308

```
297 Если (!OnLocalPackageEventDelegate.IsBound())
299   Завершает вызов без значения
302 Объявляет — UPackage* Package = Object->GetOutermost();
304 Объявляет — const FConcertPackageInfo PackageInfo = ConcertSyncClientUtil::FillPackageInfo(Package, nullptr, EConcertPackageUpdateType::Deleted);
305 Вызывает OnLocalPackageEventDelegate.Broadcast(PackageInfo, FString())
307 Вызывает UE_LOGF(LogConcert, Verbose, "Asset Deleted: %ls", *Package->GetName())
```

<a id="sym-143687"></a>

## FConcertClientPackageBridge::HandleAssetRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 310 · function

```
void FConcertClientPackageBridge::HandleAssetRenamed(const FAssetData & Data,const FString & OldName)
```

AST · строки 310–321

```
317 Объявляет — const FName OldPackageName = *FPackageName::ObjectPathToPackageName(OldName);
318 Вызывает PackagesBeingRenamed.Add(OldPackageName, Data.PackageName)
320 Вызывает UE_LOGF(LogConcert, Verbose, "Asset Renamed: %ls -> %ls", *OldPackageName.ToString(), *Data.PackageName.ToString())
```

<a id="sym-143688"></a>

## FConcertClientPackageBridge::HandleAssetReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 323 · function

```
void FConcertClientPackageBridge::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 323–341

```
326 Если (!OnLocalPackageDiscardedDelegate.IsBound())
328   Завершает вызов без значения
331 Если (InPackageReloadPhase == EPackageReloadPhase::PrePackageLoad)
333   Объявляет — UPackage* Package = const_cast<UPackage*>(InPackageReloadedEvent->GetOldPackage());
334   Если (!ConcertClientPackageBridgeUtil::ShouldIgnorePackage(Package))
336     Вызывает OnLocalPackageDiscardedDelegate.Broadcast(Package)
338     Вызывает UE_LOGF(LogConcert, Verbose, "Asset Discarded: %ls", *Package->GetName())
```

<a id="sym-143689"></a>

## FConcertClientPackageBridge::HandleMapChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 343 · function

```
void FConcertClientPackageBridge::HandleMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

AST · строки 343–361

```
346 Если (!OnLocalPackageDiscardedDelegate.IsBound())
348   Завершает вызов без значения
351 Если (InMapChangeType == EMapChangeType::TearDownWorld)
353   Объявляет — UPackage* Package = InWorld->GetOutermost();
354   Если (!ConcertClientPackageBridgeUtil::ShouldIgnorePackage(Package))
356     Вызывает OnLocalPackageDiscardedDelegate.Broadcast(Package)
358     Вызывает UE_LOGF(LogConcert, Verbose, "Asset Discarded: %ls", *Package->GetName())
```

<a id="sym-143690"></a>

## FConcertClientPackageBridge::RegisterPackageHotReloadHint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 364 · function

```
void FConcertClientPackageBridge::RegisterPackageHotReloadHint(FName PackageReloadHintName,FPackageHotReloadHintDelegate FilterHandle)
```

AST · строки 364–369

```
366 Вызывает check(HotReloadHints.Find(PackageReloadHintName) == nullptr)
367 Вызывает check(FilterHandle.IsBound())
368 Записывает в HotReloadHints.Add(PackageReloadHintName) значение MoveTemp(FilterHandle)
```

<a id="sym-143691"></a>

## FConcertClientPackageBridge::CanSkipHotReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 371 · function

```
bool FConcertClientPackageBridge::CanSkipHotReload(const FConcertPackageInfo & PackageInfo) const
```

AST · строки 371–377

```
373 Возвращает Algo::AllOf(HotReloadHints, [&PackageInfo](const TPair<FName,FPackageHotReloadHintDelegate>& Item) { return Item.Value.Execute(PackageInfo); })
```

<a id="sym-143692"></a>

## FConcertClientPackageBridge::CanSkipHotReload::__anon4ac447d50102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 374 · function

```
FConcertClientPackageBridge::CanSkipHotReload::__anon4ac447d50102(const TPair<FName,FPackageHotReloadHintDelegate>& Item)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [&PackageInfo]
375 Возвращает Item.Value.Execute(PackageInfo)
```

<a id="sym-143693"></a>

## FConcertClientPackageBridge::UnregisterPackageHotReloadHint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 379 · function

```
void FConcertClientPackageBridge::UnregisterPackageHotReloadHint(FName PackageReloadHintName)
```

Передаёт управление HotReloadHints.FindAndRemoveChecked с аргументами PackageReloadHintName. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает HotReloadHints.FindAndRemoveChecked(PackageReloadHintName)
```

<a id="sym-143694"></a>

## FConcertClientPackageBridge::RegisterPackageFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 384 · function

```
void FConcertClientPackageBridge::RegisterPackageFilter(FName FilterName,FPackageFilterDelegate FilterHandle)
```

AST · строки 384–388

```
386 Вызывает check(PackageFilters.Find(FilterName) == nullptr)
387 Записывает в PackageFilters.Add(FilterName) значение MoveTemp(FilterHandle)
```

<a id="sym-143695"></a>

## FConcertClientPackageBridge::IsPackageFiltered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 390 · function

```
EPackageFilterResult FConcertClientPackageBridge::IsPackageFiltered(const FConcertPackageInfo & PackageInfo) const
```

AST · строки 390–404

```
392 Перебор — for (const auto& Item : PackageFilters)
394   Если (Item.Value.IsBound())
396     Объявляет — EPackageFilterResult Result = Item.Value.Execute(PackageInfo);
397     Если (Result != EPackageFilterResult::UseDefault)
399       Возвращает Result
403 Возвращает EPackageFilterResult::UseDefault
```

<a id="sym-143696"></a>

## FConcertClientPackageBridge::UnregisterPackageFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.cpp, строка 406 · function

```
void FConcertClientPackageBridge::UnregisterPackageFilter(FName FilterName)
```

Передаёт управление PackageFilters.FindAndRemoveChecked с аргументами FilterName. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает PackageFilters.FindAndRemoveChecked(FilterName)
```

<a id="sym-143697"></a>

## FConcertClientPackageBridge::FConcertClientPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 21 · prototype

```
FConcertClientPackageBridge::FConcertClientPackageBridge()
```

[Разбор связанной реализации](symbols-0144.md#sym-143676)

<a id="sym-143698"></a>

## FConcertClientPackageBridge::~FConcertClientPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 22 · prototype

```
FConcertClientPackageBridge::~FConcertClientPackageBridge()
```

[Разбор связанной реализации](symbols-0144.md#sym-143677)

<a id="sym-143699"></a>

## FConcertClientPackageBridge::OnLocalPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 25 · prototype

```
FOnConcertClientLocalPackageEvent & FConcertClientPackageBridge::OnLocalPackageEvent()
```

[Разбор связанной реализации](symbols-0144.md#sym-143678)

Комментарий исходника

```
~ IConcertClientPackageBridge interface
```

<a id="sym-143700"></a>

## FConcertClientPackageBridge::OnLocalPackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 26 · prototype

```
FOnConcertClientLocalPackageDiscarded & FConcertClientPackageBridge::OnLocalPackageDiscarded()
```

[Разбор связанной реализации](symbols-0144.md#sym-143679)

<a id="sym-143701"></a>

## FConcertClientPackageBridge::GetIgnoreLocalSaveRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 27 · prototype

```
bool & FConcertClientPackageBridge::GetIgnoreLocalSaveRef()
```

[Разбор связанной реализации](symbols-0144.md#sym-143680)

<a id="sym-143702"></a>

## FConcertClientPackageBridge::GetIgnoreLocalDiscardRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 28 · prototype

```
bool & FConcertClientPackageBridge::GetIgnoreLocalDiscardRef()
```

[Разбор связанной реализации](symbols-0144.md#sym-143681)

<a id="sym-143703"></a>

## FConcertClientPackageBridge::RegisterPackageHotReloadHint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 30 · prototype

```
void FConcertClientPackageBridge::RegisterPackageHotReloadHint(FName PackageReloadHintName,FPackageHotReloadHintDelegate FilterHandle)
```

[Разбор связанной реализации](symbols-0144.md#sym-143690)

<a id="sym-143704"></a>

## FConcertClientPackageBridge::CanSkipHotReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 31 · prototype

```
bool FConcertClientPackageBridge::CanSkipHotReload(const FConcertPackageInfo & PackageInfo) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143691)

<a id="sym-143705"></a>

## FConcertClientPackageBridge::UnregisterPackageHotReloadHint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 32 · prototype

```
void FConcertClientPackageBridge::UnregisterPackageHotReloadHint(FName PackageReloadHintName)
```

[Разбор связанной реализации](symbols-0144.md#sym-143693)

<a id="sym-143706"></a>

## FConcertClientPackageBridge::RegisterPackageFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 34 · prototype

```
void FConcertClientPackageBridge::RegisterPackageFilter(FName FilterName,FPackageFilterDelegate FilterHandle)
```

[Разбор связанной реализации](symbols-0144.md#sym-143694)

<a id="sym-143707"></a>

## FConcertClientPackageBridge::UnregisterPackageFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 35 · prototype

```
void FConcertClientPackageBridge::UnregisterPackageFilter(FName FilterName)
```

[Разбор связанной реализации](symbols-0144.md#sym-143696)

<a id="sym-143708"></a>

## FConcertClientPackageBridge::IsPackageFiltered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 36 · prototype

```
EPackageFilterResult FConcertClientPackageBridge::IsPackageFiltered(const FConcertPackageInfo & PackageInfo) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143695)

<a id="sym-143709"></a>

## FConcertClientPackageBridge::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 42 · prototype

```
void FConcertClientPackageBridge::OnEndFrame()
```

[Разбор связанной реализации](symbols-0144.md#sym-143683)

Комментарий исходника

```
Handle any deferred tasks that should be run on the game thread.
```

<a id="sym-143710"></a>

## FConcertClientPackageBridge::HandlePackagePreSave

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 45 · prototype

```
void FConcertClientPackageBridge::HandlePackagePreSave(UPackage * Package,FObjectPreSaveContext ObjectSavecontext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143682)

Комментарий исходника

```
Called prior to a package being saved to disk
```

<a id="sym-143711"></a>

## FConcertClientPackageBridge::HandlePackageSaved

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 48 · prototype

```
void FConcertClientPackageBridge::HandlePackageSaved(const FString & PackageFilename,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0144.md#sym-143684)

Комментарий исходника

```
Called after a package has been saved to disk
```

<a id="sym-143712"></a>

## FConcertClientPackageBridge::HandleAssetAdded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 51 · prototype

```
void FConcertClientPackageBridge::HandleAssetAdded(UObject * Object)
```

[Разбор связанной реализации](symbols-0144.md#sym-143685)

Комментарий исходника

```
Called when a new asset is added
```

<a id="sym-143713"></a>

## FConcertClientPackageBridge::HandleAssetDeleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 54 · prototype

```
void FConcertClientPackageBridge::HandleAssetDeleted(UObject * Object)
```

[Разбор связанной реализации](symbols-0144.md#sym-143686)

Комментарий исходника

```
Called when an existing asset is deleted
```

<a id="sym-143714"></a>

## FConcertClientPackageBridge::HandleAssetRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 57 · prototype

```
void FConcertClientPackageBridge::HandleAssetRenamed(const FAssetData & Data,const FString & OldName)
```

[Разбор связанной реализации](symbols-0144.md#sym-143687)

Комментарий исходника

```
Called when an existing asset is renamed
```

<a id="sym-143715"></a>

## FConcertClientPackageBridge::HandleAssetReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 60 · prototype

```
void FConcertClientPackageBridge::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143688)

Комментарий исходника

```
Called when an asset is hot-reloaded
```

<a id="sym-143716"></a>

## FConcertClientPackageBridge::HandleMapChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageBridge.h, строка 63 · prototype

```
void FConcertClientPackageBridge::HandleMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143689)

Комментарий исходника

```
Called when the editor map is changed
```

<a id="sym-143717"></a>

## ConcertClientPackageManagerUtil::RunPackageFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 44 · function

```
bool ConcertClientPackageManagerUtil::RunPackageFilters(const TArray<FPackageClassFilter> & InFilters,const FConcertPackageInfo & InPackageInfo)
```

AST · строки 44–65

```
46 Объявляет — bool bMatchFilter = false;
47 Объявляет — FString PackageName = InPackageInfo.PackageName.ToString();
48 Объявляет — UClass* AssetClass = LoadClass<UObject>(nullptr, *InPackageInfo.AssetClass);
49 Перебор — for (const FPackageClassFilter& PackageFilter : InFilters)
51   Объявляет — UClass* PackageAssetClass = PackageFilter.AssetClass.TryLoadClass<UObject>();
52   Если (!PackageAssetClass || (AssetClass && AssetClass->IsChildOf(PackageAssetClass)))
54     Перебор — for (const FString& ContentPath : PackageFilter.ContentPaths)
56       Если (PackageName.MatchesWildcard(ContentPath))
58         Записывает в bMatchFilter значение true
59         Выходит из ближайшего цикла или switch — break;
64 Возвращает bMatchFilter
```

<a id="sym-143718"></a>

## FConcertClientPackageManager::FConcertClientPackageManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 68 · function

```
FConcertClientPackageManager::FConcertClientPackageManager(const TSharedRef<FConcertSyncClientLiveSession> & InLiveSession,IConcertClientPackageBridge * InPackageBridge,TSharedPtr<IConcertFileSharingService> InFileSharingService,const FString & InClientRole)
```

AST · строки 68–106

```
74 Инициализирует — : LiveSession(InLiveSession) , PackageBridge(InPackageBridge) , bIgnorePackageDirtyEvent(false) , FileSharingService(MoveTemp(InFileSharingService))
80 Объявляет — using namespace UE::ConcertSyncClient;
82 Вызывает check(LiveSession->IsValidSession())
83 Вызывает check(EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnablePackages))
84 Вызывает check(PackageBridge)
86 Ветка препроцессора — #if WITH_EDITOR
87   Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldUsePackageSandbox))
90     Записывает в SandboxManager значение FConcertPackageSandbox::CreateOrLoad(*this, LiveSession.ToSharedRef(), InClientRole)
98   Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &FConcertClientPackageManager::HandlePackageDirtyStateChanged)
99   Вызывает PackageBridge->OnLocalPackageEvent().AddRaw(this, &FConcertClientPackageManager::HandleLocalPackageEvent)
101   Вызывает FEditorDelegates::OnDuplicateActorsBegin.AddRaw(this, &FConcertClientPackageManager::HandleDuplicateActorsBegin)
102   Вызывает FEditorDelegates::OnDuplicateActorsEnd.AddRaw(this, &FConcertClientPackageManager::HandleDuplicateActorsEnd)
105 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertPackageRejectedEvent>(this, &FConcertClientPackageManager::HandlePackageRejectedEvent)
```

<a id="sym-143719"></a>

## FConcertClientPackageManager::~FConcertClientPackageManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 108 · function

```
FConcertClientPackageManager::~FConcertClientPackageManager()
```

AST · строки 108–157

```
110 Ветка препроцессора — #if WITH_EDITOR
112   Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
113   Вызывает PackageBridge->OnLocalPackageEvent().RemoveAll(this)
115   Если (SandboxManager)
118     Вызывает SandboxManager.Reset()
120   Вызывает FEditorDelegates::OnDuplicateActorsBegin.RemoveAll(this)
121   Вызывает FEditorDelegates::OnDuplicateActorsEnd.RemoveAll(this)
124 Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertPackageRejectedEvent>(this)
127 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldUsePackageSandbox))
129   Перебор — for (const FName& DirtyPackageName : DirtyPackages)
131     Если (!PackagesPendingPurge.Contains(DirtyPackageName))
133       Вызывает PackagesPendingHotReload.Add(DirtyPackageName)
142 Объявляет — ULevel* PersistentLevel = ConcertSyncClientUtil::GetExternalPersistentWorld();
143 Если (PersistentLevel)
145   Объявляет — const FName PackageName = PersistentLevel->GetPackage()->GetFName();
146   Если (!PackagesPendingPurge.Contains(PackageName) && !PackagesPendingHotReload.Contains(PackageName))
148     Вызывает PackagesPendingHotReload.Add(PackageName)
152 Если (!IsEngineExitRequested())
155   Вызывает SynchronizeInMemoryPackages()
```

<a id="sym-143720"></a>

## PackageContainsExternalActors

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 159 · function

```
bool PackageContainsExternalActors(UPackage * InPackage)
```

AST · строки 159–172

```
161 Объявляет — bool bContainsExternalActors = false;
162 Вызывает ForEachObjectWithPackage( InPackage, [&bContainsExternalActors](UObject* InObject) mutable -> bool { if (InObject->IsPackageExternal()) { bContainsExternalActors = true; // Break from our loop. return false; } return true; })
171 Возвращает bContainsExternalActors
```

<a id="sym-143721"></a>

## PackageContainsExternalActors::__anon9fef5ac30102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 163 · function

```
PackageContainsExternalActors::__anon9fef5ac30102(UObject* InObject)
```

Лямбда AST · строки 163–170

```
163 Захват лямбды — [&bContainsExternalActors]
164 Если (InObject->IsPackageExternal())
165   Записывает в bContainsExternalActors значение true
167   Возвращает false
169 Возвращает true
```

<a id="sym-143722"></a>

## FConcertClientPackageManager::ShouldIgnorePackageDirtyEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 174 · function

```
bool FConcertClientPackageManager::ShouldIgnorePackageDirtyEvent(class UPackage * InPackage) const
```

AST · строки 174–182

```
176 Возвращает InPackage == GetTransientPackage() || PackageContainsExternalActors(InPackage) || InPackage->HasAnyFlags(RF_Transient) || InPackage->HasAnyPackageFlags(PKG_PlayInEditor | PKG_CompiledIn) // CompiledIn packages are not considered content for MU. (ex when changing some plugin settings like /Script/DisasterRecoveryClient) || bIgnorePackageDirtyEvent || (!PassesPackageFilters(InPackage))
```

<a id="sym-143723"></a>

## FConcertClientPackageManager::QueueDirtyPackagesForReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 184 · function

```
void FConcertClientPackageManager::QueueDirtyPackagesForReload()
```

AST · строки 184–209

```
186 Объявляет — TArray<UPackage*> DirtyPkgs;
187 Ветка препроцессора — #if WITH_EDITOR
189   Вызывает UEditorLoadingAndSavingUtils::GetDirtyMapPackages(DirtyPkgs)
191   Объявляет — UWorld* CurrentWorld = ConcertSyncClientUtil::GetCurrentWorld();
192   Объявляет — UPackage* WorldPackage = CurrentWorld ? CurrentWorld->GetOutermost() : nullptr;
193   Если (WorldPackage && WorldPackage->IsDirty() && (WorldPackage->HasAnyPackageFlags(PKG_PlayInEditor | PKG_InMemoryOnly) || WorldPackage->HasAnyFlags(RF_Transient) || WorldPackage->GetLoadedPath().GetPackageFName() != WorldPackage->GetFName()))
198     Вызывает DirtyPkgs.Remove(WorldPackage)
200   Вызывает UEditorLoadingAndSavingUtils::GetDirtyContentPackages(DirtyPkgs)
203 Перебор — for (UPackage* DirtyPkg : DirtyPkgs)
205   Объявляет — FName PackageName = DirtyPkg->GetFName();
206   Вызывает PackagesPendingHotReload.Add(PackageName)
207   Вызывает PackagesPendingPurge.Remove(PackageName)
```

<a id="sym-143724"></a>

## FConcertClientPackageManager::SynchronizeInMemoryPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 211 · function

```
void FConcertClientPackageManager::SynchronizeInMemoryPackages()
```

AST · строки 211–218

```
214 Объявляет — TGuardValue<bool> IgnoreDirtyEventScope(bIgnorePackageDirtyEvent, true);
215 Объявляет — IConcertClientPackageBridge::FScopedIgnoreLocalDiscard IgnorePackageDiscardScope(*PackageBridge);
216 Вызывает PurgePendingPackages()
217 Вызывает HotReloadPendingPackages()
```

<a id="sym-143725"></a>

## FConcertClientPackageManager::HandleDuplicateActorsBegin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 221 · function

```
void FConcertClientPackageManager::HandleDuplicateActorsBegin()
```

AST · строки 221–229

```
223 Объявляет — UWorld* CurrentWorld = ConcertSyncClientUtil::GetCurrentWorld();
224 Вызывает check(CurrentWorld)
226 Объявляет — ULevel* Level = CurrentWorld->GetCurrentLevel();
227 Записывает в bPromptWhenAddingToLevelBeforeCheckout значение Level->bPromptWhenAddingToLevelBeforeCheckout
228 Записывает в Level->bPromptWhenAddingToLevelBeforeCheckout значение false
```

<a id="sym-143726"></a>

## FConcertClientPackageManager::HandleDuplicateActorsEnd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 231 · function

```
void FConcertClientPackageManager::HandleDuplicateActorsEnd()
```

AST · строки 231–238

```
233 Объявляет — UWorld* CurrentWorld = ConcertSyncClientUtil::GetCurrentWorld();
234 Вызывает check(CurrentWorld)
236 Объявляет — ULevel* Level = CurrentWorld->GetCurrentLevel();
237 Записывает в Level->bPromptWhenAddingToLevelBeforeCheckout значение bPromptWhenAddingToLevelBeforeCheckout
```

<a id="sym-143727"></a>

## FConcertClientPackageManager::HandlePackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 241 · function

```
void FConcertClientPackageManager::HandlePackageDiscarded(UPackage * InPackage)
```

AST · строки 241–249

```
243 Объявляет — FConcertPackageUpdateEvent Event;
244 Записывает в Event.Package.Info.PackageName значение InPackage->GetFName()
245 Записывает в Event.Package.Info.PackageFileExtension значение UWorld::FindWorldInPackage(InPackage) ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()
246 Записывает в Event.Package.Info.PackageUpdateType значение EConcertPackageUpdateType::Dummy
247 Вызывает LiveSession->GetSessionDatabase().GetTransactionMaxEventId(Event.Package.Info.TransactionEventIdAtSave)
248 Вызывает LiveSession->GetSession().SendCustomEvent(Event, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-143728"></a>

## FConcertClientPackageManager::HandleRemotePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 251 · function

```
void FConcertClientPackageManager::HandleRemotePackage(const FGuid & InSourceEndpointId,const int64 InPackageEventId,const bool bApply)
```

AST · строки 251–268

```
254 Если (InSourceEndpointId == LiveSession->GetSession().GetSessionClientEndpointId())
256   Завершает вызов без значения
259 Если (!bApply)
261   Завершает вызов без значения
264 Вызывает LiveSession->GetSessionDatabase().GetPackageEvent(InPackageEventId, [this](FConcertSyncPackageEventData& PackageEvent) { ApplyPackageUpdate(PackageEvent.MetaData.PackageInfo, PackageEvent.PackageDataStream); })
```

<a id="sym-143729"></a>

## FConcertClientPackageManager::HandleRemotePackage::__anon9fef5ac30202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 265 · function

```
FConcertClientPackageManager::HandleRemotePackage::__anon9fef5ac30202(FConcertSyncPackageEventData& PackageEvent)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [this]
266 Вызывает ApplyPackageUpdate(PackageEvent.MetaData.PackageInfo, PackageEvent.PackageDataStream)
```

<a id="sym-143730"></a>

## FConcertClientPackageManager::ApplyAllHeadPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 270 · function

```
void FConcertClientPackageManager::ApplyAllHeadPackageData()
```

AST · строки 270–277

```
272 Вызывает LiveSession->GetSessionDatabase().EnumerateHeadRevisionPackageData([this](const FConcertPackageInfo& InPackageInfo, FConcertPackageDataStream& InPackageDataStream) { ApplyPackageUpdate(InPackageInfo, InPackageDataStream); return true; })
```

<a id="sym-143731"></a>

## FConcertClientPackageManager::ApplyAllHeadPackageData::__anon9fef5ac30302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 273 · function

```
FConcertClientPackageManager::ApplyAllHeadPackageData::__anon9fef5ac30302(const FConcertPackageInfo& InPackageInfo, FConcertPackageDataStream& InPackageDataStream)
```

Лямбда AST · строки 273–276

```
272 Захват лямбды — [this]
274 Вызывает ApplyPackageUpdate(InPackageInfo, InPackageDataStream)
275 Возвращает true
```

<a id="sym-143732"></a>

## FConcertClientPackageManager::PassesPackageFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 279 · function

```
bool FConcertClientPackageManager::PassesPackageFilters(UPackage * InPackage) const
```

AST · строки 279–283

```
281 Объявляет — FConcertPackageInfo DummyPackageInfo = ConcertSyncClientUtil::FillPackageInfo(InPackage, nullptr, EConcertPackageUpdateType::Saved);
282 Возвращает ApplyPackageFilters(DummyPackageInfo)
```

<a id="sym-143733"></a>

## FConcertClientPackageManager::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 285 · function

```
bool FConcertClientPackageManager::HasSessionChanges() const
```

AST · строки 285–294

```
287 Объявляет — bool bHasSessionChanges = false;
288 Вызывает LiveSession->GetSessionDatabase().EnumeratePackageNamesWithHeadRevision([&bHasSessionChanges](const FName PackageName) { bHasSessionChanges = true; return false; // Stop enumeration }, /*IgnorePersisted*/true)
293 Возвращает bHasSessionChanges
```

<a id="sym-143734"></a>

## FConcertClientPackageManager::HasSessionChanges::__anon9fef5ac30402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 289 · function

```
FConcertClientPackageManager::HasSessionChanges::__anon9fef5ac30402(const FName PackageName)
```

Лямбда AST · строки 289–292

```
288 Захват лямбды — [&bHasSessionChanges]
290 Записывает в bHasSessionChanges значение true
291 Возвращает false
```

<a id="sym-143735"></a>

## FConcertClientPackageManager::GetValidPackageSessionPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 296 · function

```
TOptional<FString> FConcertClientPackageManager::GetValidPackageSessionPath(FName PackageName) const
```

AST · строки 296–308

```
298 Ветка препроцессора — #if WITH_EDITOR
299   Объявляет — FString Filename;
300   Если (FPackageName::DoesPackageExist(PackageName.ToString(), &Filename))
302     Возвращает Filename
304   Возвращает GetDeletedPackagePath(PackageName)
305   Ветка препроцессора — #else
306     Возвращает {}
```

<a id="sym-143736"></a>

## FConcertClientPackageManager::GetDeletedPackagePath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 310 · function

```
TOptional<FString> FConcertClientPackageManager::GetDeletedPackagePath(FName PackageName) const
```

AST · строки 310–338

```
312 Ветка препроцессора — #if WITH_EDITOR
313   Вызывает check(SandboxManager.IsValid())
314   Объявляет — UE::ConcertSyncClient::IConcertSandbox* Sandbox = SandboxManager.Get();
315   Объявляет — auto ShouldPersistPackageWithExtension = [Sandbox](const FString& PackageName, const FString& Extension) -> TOptional<FString> { FString FullPath; if (FPackageName::TryConvertLongPackageNameToFilename(PackageName, FullPath, Extension)) { if (Sandbox->DeletedPackageExistsInNonSandbox(FullPath)) { return MoveTemp(FullPath); } } return {}; };
327   Объявляет — FString PackageNameAsString = PackageName.ToString();
328   Если (TOptional<FString> AsMap = ShouldPersistPackageWithExtension(PackageNameAsString, FPackageName::GetMapPackageExtension()))
330     Возвращает AsMap
332   Если (TOptional<FString> AsAsset = ShouldPersistPackageWithExtension(PackageNameAsString, FPackageName::GetAssetPackageExtension()))
334     Возвращает AsAsset
337 Возвращает {}
```

<a id="sym-143737"></a>

## FConcertClientPackageManager::GetDeletedPackagePath::__anon9fef5ac30502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 316 · function

```
TOptional<FString> FConcertClientPackageManager::GetDeletedPackagePath::__anon9fef5ac30502(const FString& PackageName, const FString& Extension)
```

Лямбда AST · строки 316–326

```
315 Захват лямбды — [Sandbox]
317 Объявляет — FString FullPath;
318 Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName, FullPath, Extension))
320   Если (Sandbox->DeletedPackageExistsInNonSandbox(FullPath))
322     Возвращает MoveTemp(FullPath)
325 Возвращает {}
```

<a id="sym-143738"></a>

## FConcertClientPackageManager::PersistSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 340 · function

```
FPersistResult FConcertClientPackageManager::PersistSessionChanges(FPersistParameters InParam)
```

AST · строки 340–358

```
342 Ветка препроцессора — #if WITH_EDITOR
343   Если (SandboxManager)
346     Объявляет — TArray<FString, TInlineAllocator<8>> FilesToPersist;
347     Перебор — for (const FName& PackageName : InParam.PackagesToPersist)
349       Если (TOptional<FString> ValidPath = GetValidPackageSessionPath(PackageName))
351         Вызывает FilesToPersist.Add(MoveTemp(ValidPath.GetValue()))
354     Возвращает SandboxManager->PersistSandbox(FilesToPersist, MoveTemp(InParam))
357 Возвращает {}
```

<a id="sym-143739"></a>

## FConcertClientPackageManager::ApplyPackageFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 360 · function

```
bool FConcertClientPackageManager::ApplyPackageFilters(const FConcertPackageInfo & InPackageInfo) const
```

AST · строки 360–381

```
364 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldUsePackageSandbox))
366   Объявляет — EPackageFilterResult Result = PackageBridge->IsPackageFiltered(InPackageInfo);
367   Если (Result != EPackageFilterResult::UseDefault)
369     Возвращает Result == EPackageFilterResult::Include ? true : false
372   Объявляет — const UConcertSyncConfig* SyncConfig = GetDefault<UConcertSyncConfig>();
374   Если (SyncConfig->ExcludePackageClassFilters.Num() > 0 && ConcertClientPackageManagerUtil::RunPackageFilters(SyncConfig->ExcludePackageClassFilters, InPackageInfo))
376     Возвращает false
380 Возвращает true
```

<a id="sym-143740"></a>

## FConcertClientPackageManager::ApplyPackageUpdate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 383 · function

```
void FConcertClientPackageManager::ApplyPackageUpdate(const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

AST · строки 383–405

```
385 Выбор ветви — switch (InPackageInfo.PackageUpdateType)
387   Ветка EConcertPackageUpdateType::Dummy
388   Ветка EConcertPackageUpdateType::Added
389   Ветка EConcertPackageUpdateType::Saved
390     Вызывает SavePackageFile(InPackageInfo, InPackageDataStream)
391     Выходит из ближайшего цикла или switch — break;
393   Ветка EConcertPackageUpdateType::Renamed
394     Вызывает DeletePackageFile(InPackageInfo)
395     Вызывает SavePackageFile(InPackageInfo, InPackageDataStream)
396     Выходит из ближайшего цикла или switch — break;
398   Ветка EConcertPackageUpdateType::Deleted
399     Вызывает DeletePackageFile(InPackageInfo)
400     Выходит из ближайшего цикла или switch — break;
402   Ветка default
403     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-143741"></a>

## FConcertClientPackageManager::HandlePackageRejectedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 407 · function

```
void FConcertClientPackageManager::HandlePackageRejectedEvent(const FConcertSessionContext & InEventContext,const FConcertPackageRejectedEvent & InEvent)
```

AST · строки 407–414

```
410 Вызывает LiveSession->GetSessionDatabase().GetPackageDataForRevision(InEvent.PackageName, [this](const FConcertPackageInfo& InPackageInfo, FConcertPackageDataStream& InPackageDataStream) { ApplyPackageUpdate(InPackageInfo, InPackageDataStream); })
```

<a id="sym-143742"></a>

## FConcertClientPackageManager::HandlePackageRejectedEvent::__anon9fef5ac30602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 411 · function

```
FConcertClientPackageManager::HandlePackageRejectedEvent::__anon9fef5ac30602(const FConcertPackageInfo& InPackageInfo, FConcertPackageDataStream& InPackageDataStream)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this]
412 Вызывает ApplyPackageUpdate(InPackageInfo, InPackageDataStream)
```

<a id="sym-143743"></a>

## FConcertClientPackageManager::HandlePackageDirtyStateChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 416 · function

```
void FConcertClientPackageManager::HandlePackageDirtyStateChanged(UPackage * InPackage)
```

AST · строки 416–433

```
418 Вызывает check(!InPackage->HasAnyFlags(RF_Transient) || InPackage != GetTransientPackage())
423 Если (InPackage->IsDirty() && !InPackage->HasAnyPackageFlags(PKG_CompiledIn | PKG_InMemoryOnly) && !FPackageName::IsTempPackage(InPackage->GetName()))
427   Вызывает DirtyPackages.Add(InPackage->GetFName())
429 Иначе
431   Вызывает DirtyPackages.Remove(InPackage->GetFName())
```

<a id="sym-143744"></a>

## FConcertClientPackageManager::AddPendingReloadForNewExternalMaps

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 435 · function

```
void FConcertClientPackageManager::AddPendingReloadForNewExternalMaps(const FConcertPackageInfo & PackageInfo,const FString & PackagePathname)
```

AST · строки 435–453

```
440 Объявляет — ULevel* PersistentLevel = ConcertSyncClientUtil::GetExternalPersistentWorld();
441 Если (PersistentLevel)
443   Объявляет — const FName PackageName = PersistentLevel->GetPackage()->GetFName();
444   Если (PackageName == PackageInfo.PackageName && !PackagesPendingPurge.Contains(PackageName) && !PackagesPendingHotReload.Contains(PackageName))
448     Вызывает UE_LOGF(LogConcert, Display, "Scheduling reloading for world partition persistent level %ls.", *PackagePathname)
450     Вызывает PackagesPendingHotReload.Add(PackageName)
```

<a id="sym-143745"></a>

## FConcertClientPackageManager::HandleLocalPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 455 · function

```
void FConcertClientPackageManager::HandleLocalPackageEvent(const FConcertPackageInfo & PackageInfo,const FString & PackagePathname)
```

AST · строки 455–554

```
458 Объявляет — const bool bIsValidPackageName = FPackageName::IsValidLongPackageName(PackageInfo.PackageName.ToString());
459 Если (!bIsValidPackageName)
461   Завершает вызов без значения
463 Если (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Saved)
465   Если (PackageInfo.bAutoSave && !EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldSendPackageAutoSaves))
467     Завершает вызов без значения
469   Иначе
469     Если (PackageInfo.bPreSave)
472       Объявляет — FConcertPackageInfo ExistingPackageInfo;
473       Если (!EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldSendPackagePristineState) || LiveSession->GetSessionDatabase().GetPackageInfoForRevision(PackageInfo.PackageName, ExistingPackageInfo))
475         Завершает вызов без значения
478       Иначе
478         Если (!EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableLiveSync) && EmittedPristinePackages.Contains(PackageInfo.PackageName))
480           Завершает вызов без значения
483   Вызывает AddPendingReloadForNewExternalMaps(PackageInfo, PackagePathname)
486 Если (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Added && EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldUsePackageSandbox))
489   Объявляет — FString DstPackagePathname;
490   Если (FPackageName::TryConvertLongPackageNameToFilename(PackageInfo.PackageName.ToString(), DstPackagePathname, PackageInfo.PackageFileExtension))
492     Если (IFileManager::Get().Copy(*DstPackagePathname, *PackagePathname) != ECopyResult::COPY_OK)
494       Вызывает UE_LOGF(LogConcert, Error, "Failed to copy package file '%ls' to the sandbox", *PackagePathname)
499 Если (PackageInfo.bPreSave && EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldSendPackagePristineState) && !EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableLiveSync))
501   Вызывает EmittedPristinePackages.Add(PackageInfo.PackageName)
505 Если (ApplyPackageFilters(PackageInfo))
507   Объявляет — FConcertPackageUpdateEvent PackageEvent;
508   Записывает в PackageEvent.TransmissionId значение FGuid::NewGuid()
509   Записывает в PackageEvent.Package.Info значение PackageInfo
512   Объявляет — int64 PackageFileSize = PackagePathname.IsEmpty() ? -1 : IFileManager::Get().FileSize(*PackagePathname);
513   Если (PackageFileSize > 0)
515     Если (CanExchangePackageDataAsByteArray(static_cast<uint64>(PackageFileSize)))
518       Если (!FFileHelper::LoadFileToArray(PackageEvent.Package.PackageData.Bytes, *PackagePathname))
520         Вызывает UE_LOGF(LogConcert, Error, "Failed to load file data '%ls' in memory", *PackagePathname)
521         Завершает вызов без значения
524     Иначе
524       Если (IsFileSharingEnabled())
527         Если (!FileSharingService->Publish(PackagePathname, PackageEvent.Package.FileId))
529           Вызывает UE_LOGF(LogConcert, Error, "Failed to share a copy of package file '%ls'", *PackagePathname)
530           Завершает вызов без значения
533       Иначе
536         Вызывает UE_LOGF(LogConcert, Error, "Failed to handle local package file '%ls'. The file is too big to be sent over the network.", *PackagePathname)
537         Вызывает OnConcertClientPackageTooLargeError().Broadcast(PackageEvent.Package.Info, PackageFileSize, FConcertPackage::GetMaxPackageDataSizeEmbeddableAsByteArray())
541   Вызывает LiveSession->GetSessionDatabase().GetTransactionMaxEventId(PackageEvent.Package.Info.TransactionEventIdAtSave)
542   Если (PackageEvent.Package.HasPackageData())
544     Объявляет — const FConcertPackageTransmissionStartEvent AnnouncementEvent{ PackageEvent.TransmissionId, PackageEvent.Package.Info, static_cast<uint64>(PackageFileSize) };
545     Вызывает LiveSession->GetSession().SendCustomEvent(AnnouncementEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
547   Вызывает LiveSession->GetSession().SendCustomEvent(PackageEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
550 Иначе
552   Вызывает PersistSessionChanges({MakeArrayView(&PackageInfo.PackageName, 1) })
```

<a id="sym-143746"></a>

## FConcertClientPackageManager::SavePackageFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 556 · function

```
void FConcertClientPackageManager::SavePackageFile(const FConcertPackageInfo & PackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

AST · строки 556–591

```
559 Вызывает check(!FPlatformProperties::RequiresCookedData())
561 Если (!InPackageDataStream.DataAr || InPackageDataStream.DataSize == 0)
565   Завершает вызов без значения
568 Вызывает SCOPED_CONCERT_TRACE(FConcertClientPackageManager_SavePackageFile)
569 Объявляет — FString PackageName = PackageInfo.PackageName.ToString();
570 Вызывает ConcertSyncClientUtil::FlushPackageLoading(PackageName)
573 Объявляет — FString PackageFilename;
574 Объявляет — bool bSuccess = FPackageName::TryConvertLongPackageNameToFilename(PackageName, PackageFilename, PackageInfo.PackageFileExtension);
575 Если (bSuccess)
578   Объявляет — TUniquePtr<FArchive> DstAr(IFileManager::Get().CreateFileWriter(*PackageFilename, FILEWRITE_EvenIfReadOnly));
579   Записывает в bSuccess значение DstAr && ConcertUtil::Copy(*DstAr, *InPackageDataStream.DataAr, InPackageDataStream.DataSize)
582 Если (bSuccess)
584   Если (!PackageInfo.bCanSkipHotReload)
587     Вызывает PackagesPendingHotReload.Add(PackageInfo.PackageName)
589   Вызывает PackagesPendingPurge.Remove(PackageInfo.PackageName)
```

<a id="sym-143747"></a>

## FConcertClientPackageManager::DeletePackageFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 593 · function

```
void FConcertClientPackageManager::DeletePackageFile(const FConcertPackageInfo & PackageInfo)
```

AST · строки 593–622

```
596 Вызывает check(!FPlatformProperties::RequiresCookedData())
598 Объявляет — FString PackageName = PackageInfo.PackageName.ToString();
599 Вызывает ConcertSyncClientUtil::FlushPackageLoading(PackageName)
602 Объявляет — FString PackageFilenameWildcard;
603 Объявляет — bool bSuccess = FPackageName::TryConvertLongPackageNameToFilename(PackageName, PackageFilenameWildcard, TEXT(".*"));
604 Если (bSuccess)
608   Объявляет — TArray<FString> FoundPackageFilenames;
609   Вызывает IFileManager::Get().FindFiles(FoundPackageFilenames, *PackageFilenameWildcard, /*Files*/true, /*Directories*/false)
610   Объявляет — const FString PackageDirectory = FPaths::GetPath(PackageFilenameWildcard);
611   Перебор — for (const FString& FoundPackageFilename : FoundPackageFilenames)
613     Обновляет bSuccess операцией |= с IFileManager::Get().Delete(*(PackageDirectory / FoundPackageFilename), false, true, true)
617 Если (bSuccess)
619   Вызывает PackagesPendingPurge.Add(PackageInfo.PackageName)
620   Вызывает PackagesPendingHotReload.Remove(PackageInfo.PackageName)
```

<a id="sym-143748"></a>

## FConcertClientPackageManager::IsReloadingPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 624 · function

```
bool FConcertClientPackageManager::IsReloadingPackage(FName PackageName) const
```

AST · строки 624–631

```
626 Если (bHotReloading)
628   Возвращает Algo::Find(PackagesPendingHotReload,PackageName) != nullptr
630 Возвращает false
```

<a id="sym-143749"></a>

## FConcertClientPackageManager::CanHotReloadOrPurge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 633 · function

```
bool FConcertClientPackageManager::CanHotReloadOrPurge() const
```

AST · строки 633–637

```
635 Объявляет — const bool bIsSuspended = LiveSession->GetSession().GetSendReceiveState() != EConcertSendReceiveState::Default;
636 Возвращает ConcertSyncClientUtil::CanPerformBlockingAction() && !bIsSuspended
```

<a id="sym-143750"></a>

## FConcertClientPackageManager::HotReloadPendingPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 639 · function

```
void FConcertClientPackageManager::HotReloadPendingPackages()
```

AST · строки 639–652

```
641 Вызывает SCOPED_CONCERT_TRACE(FConcertClientPackageManager_HotReloadPendingPackages)
642 Если (CanHotReloadOrPurge() && PackagesPendingHotReload.Num() > 0)
644   Объявляет — TGuardValue<bool> HotReloadGuard(bHotReloading, true);
645   Если (!LiveSession->GetSessionDatabase().HasWritePackageTasksCompleted())
647     Вызывает LiveSession->GetSessionDatabase().FlushAsynchronousTasks()
649   Вызывает ConcertSyncClientUtil::HotReloadPackages(PackagesPendingHotReload)
650   Вызывает PackagesPendingHotReload.Reset()
```

<a id="sym-143751"></a>

## FConcertClientPackageManager::PurgePendingPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 654 · function

```
void FConcertClientPackageManager::PurgePendingPackages()
```

AST · строки 654–662

```
656 Вызывает SCOPED_CONCERT_TRACE(FConcertClientPackageManager_PurgePendingPackages)
657 Если (CanHotReloadOrPurge() && PackagesPendingPurge.Num() > 0)
659   Вызывает ConcertSyncClientUtil::PurgePackages(PackagesPendingPurge)
660   Вызывает PackagesPendingPurge.Reset()
```

<a id="sym-143752"></a>

## FConcertClientPackageManager::IsFileSharingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 664 · function

```
bool FConcertClientPackageManager::IsFileSharingEnabled() const
```

AST · строки 664–667

```
666 Возвращает FileSharingService && FileSharingService->IsEnabled() && EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableFileSharing)
```

<a id="sym-143753"></a>

## FConcertClientPackageManager::CanExchangePackageDataAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.cpp, строка 669 · function

```
bool FConcertClientPackageManager::CanExchangePackageDataAsByteArray(int64 PackageDataSize) const
```

AST · строки 669–677

```
671 Если (IsFileSharingEnabled())
673   Возвращает FConcertPackage::ShouldEmbedPackageDataAsByteArray(PackageDataSize)
676 Возвращает FConcertPackage::CanEmbedPackageDataAsByteArray(PackageDataSize)
```

<a id="sym-143754"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConcertClientPackageTooLargeError,const FConcertPackageInfo &,int64,int64)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientPackageTooLargeError,const FConcertPackageInfo &,int64,int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-143755"></a>

## FConcertClientPackageManager::FConcertClientPackageManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 45 · prototype

```
FConcertClientPackageManager::FConcertClientPackageManager(const TSharedRef<FConcertSyncClientLiveSession> & InLiveSession,IConcertClientPackageBridge * InPackageBridge,TSharedPtr<IConcertFileSharingService> InFileSharingService,const FString & InClientRole)
```

[Разбор связанной реализации](symbols-0144.md#sym-143718)

Комментарий исходника

```
Construct the package manager for the specified session.
@param InLiveSession The session for which the package manager will be used.
@param InPackageBridge The package bridge (used by the package manager to register itself for package events)
@param InFileSharingService Optional service (can be null) used by the client to exchange very large packages with the server.
@param InClientRole Role of the client. Used by sandbox system to generate lock reason text.
```

<a id="sym-143756"></a>

## FConcertClientPackageManager::~FConcertClientPackageManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 51 · prototype

```
FConcertClientPackageManager::~FConcertClientPackageManager()
```

[Разбор связанной реализации](symbols-0144.md#sym-143719)

<a id="sym-143757"></a>

## FConcertClientPackageManager::ShouldIgnorePackageDirtyEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 57 · prototype

```
bool FConcertClientPackageManager::ShouldIgnorePackageDirtyEvent(class UPackage * InPackage) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143722)

Комментарий исходника

```
Verify if a package dirty event should be ignored, mainly for the purpose of locking
@return true if dirty even should be ignored for InPackage
```

<a id="sym-143758"></a>

## FConcertClientPackageManager::QueueDirtyPackagesForReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 62 · prototype

```
void FConcertClientPackageManager::QueueDirtyPackagesForReload()
```

[Разбор связанной реализации](symbols-0144.md#sym-143723)

Комментарий исходника

```
Discard dirty packages changes by queuing them for hot reload
```

<a id="sym-143759"></a>

## FConcertClientPackageManager::SynchronizeInMemoryPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 67 · prototype

```
void FConcertClientPackageManager::SynchronizeInMemoryPackages()
```

[Разбор связанной реализации](symbols-0144.md#sym-143724)

Комментарий исходника

```
Synchronize any pending updates to in-memory packages (hot-reloads or purges) to keep them up-to-date with the on-disk state.
```

<a id="sym-143760"></a>

## FConcertClientPackageManager::HandlePackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 72 · prototype

```
void FConcertClientPackageManager::HandlePackageDiscarded(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0144.md#sym-143727)

Комментарий исходника

```
Called to handle a local package having its changes discarded.
```

<a id="sym-143761"></a>

## FConcertClientPackageManager::HandleRemotePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 77 · prototype

```
void FConcertClientPackageManager::HandleRemotePackage(const FGuid & InSourceEndpointId,const int64 InPackageEventId,const bool bApply)
```

[Разбор связанной реализации](symbols-0144.md#sym-143728)

Комментарий исходника

```
Called to handle a remote package being received.
```

<a id="sym-143762"></a>

## FConcertClientPackageManager::ApplyAllHeadPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 82 · prototype

```
void FConcertClientPackageManager::ApplyAllHeadPackageData()
```

[Разбор связанной реализации](symbols-0144.md#sym-143730)

Комментарий исходника

```
Called to apply the head revision data for all packages.
```

<a id="sym-143763"></a>

## FConcertClientPackageManager::PassesPackageFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 89 · prototype

```
bool FConcertClientPackageManager::PassesPackageFilters(UPackage * InPackage) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143732)

Комментарий исходника

```
Run Package filters
@param InPackage The package to run the filters on
@return true if the package passes the filters (Is not filtered out)
```

<a id="sym-143764"></a>

## FConcertClientPackageManager::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 95 · prototype

```
bool FConcertClientPackageManager::HasSessionChanges() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143733)

Комментарий исходника

```
Tell if package changes happened during this session.
@return True if the session contains package changes.
```

<a id="sym-143765"></a>

## FConcertClientPackageManager::GetValidPackageSessionPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 100 · prototype

```
TOptional<FString> FConcertClientPackageManager::GetValidPackageSessionPath(FName PackageName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143735)

Комментарий исходника

```
Returns the full path to the package if it is valid.
```

<a id="sym-143766"></a>

## FConcertClientPackageManager::PersistSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 105 · prototype

```
FPersistResult FConcertClientPackageManager::PersistSessionChanges(FPersistParameters InParam)
```

[Разбор связанной реализации](symbols-0144.md#sym-143738)

Комментарий исходника

```
Persist the session changes from the package name list and prepare it for source control submission.
```

<a id="sym-143767"></a>

## FConcertClientPackageManager::OnConcertClientPackageTooLargeError

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 110 · function

```
FOnConcertClientPackageTooLargeError & FConcertClientPackageManager::OnConcertClientPackageTooLargeError()
```

Границы Ctags · строки 110–110

```
110 Возвращает OnPackageTooLargeErrorDelegate
```

<a id="sym-143768"></a>

## FConcertClientPackageManager::IsReloadingPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 115 · prototype

```
bool FConcertClientPackageManager::IsReloadingPackage(FName PackageName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143748)

Комментарий исходника

```
Returns true if the named package is participating in a package reload.
```

<a id="sym-143769"></a>

## FConcertClientPackageManager::EnqueueHotReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 118 · function

```
void FConcertClientPackageManager::EnqueueHotReload(FName InPackageName)
```

Передаёт управление PackagesPendingHotReload.Add с аргументами InPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает PackagesPendingHotReload.Add(InPackageName)
```

<a id="sym-143770"></a>

## FConcertClientPackageManager::EnqueuePurge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 120 · function

```
void FConcertClientPackageManager::EnqueuePurge(FName InPackageName)
```

Передаёт управление PackagesPendingPurge.Add с аргументами InPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает PackagesPendingPurge.Add(InPackageName)
```

<a id="sym-143771"></a>

## FConcertClientPackageManager::IsFileSharingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 126 · prototype

```
bool FConcertClientPackageManager::IsFileSharingEnabled() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143752)

Комментарий исходника

```
Is file sharing enabled.
```

<a id="sym-143772"></a>

## FConcertClientPackageManager::GetDeletedPackagePath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 131 · prototype

```
TOptional<FString> FConcertClientPackageManager::GetDeletedPackagePath(FName PackageName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143736)

Комментарий исходника

```
Returns a full path for given package name if it was deleted and exists on the non-sandbox area.
```

<a id="sym-143773"></a>

## FConcertClientPackageManager::ApplyPackageFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 137 · prototype

```
bool FConcertClientPackageManager::ApplyPackageFilters(const FConcertPackageInfo & InPackageInfo) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143739)

Комментарий исходника

```
Apply the package filters on the package info
@return true if the package info passes the filter.
```

<a id="sym-143774"></a>

## FConcertClientPackageManager::ApplyPackageUpdate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 142 · prototype

```
void FConcertClientPackageManager::ApplyPackageUpdate(const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

[Разбор связанной реализации](symbols-0144.md#sym-143740)

Комментарий исходника

```
Apply the data in the given package to disk and update the in-memory state.
```

<a id="sym-143775"></a>

## FConcertClientPackageManager::HandlePackageRejectedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 147 · prototype

```
void FConcertClientPackageManager::HandlePackageRejectedEvent(const FConcertSessionContext & InEventContext,const FConcertPackageRejectedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143741)

Комментарий исходника

```
Handle a rejected package event, those are sent by the server when a package update is refused.
```

<a id="sym-143776"></a>

## FConcertClientPackageManager::HandlePackageDirtyStateChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 153 · prototype

```
void FConcertClientPackageManager::HandlePackageDirtyStateChanged(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0144.md#sym-143743)

Комментарий исходника

```
Called when the dirty state of a package changed.
Used to track currently dirty packages for hot-reload when discarding the manager.
```

<a id="sym-143777"></a>

## FConcertClientPackageManager::HandleLocalPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 158 · prototype

```
void FConcertClientPackageManager::HandleLocalPackageEvent(const FConcertPackageInfo & PackageInfo,const FString & PackagePathname)
```

[Разбор связанной реализации](symbols-0144.md#sym-143745)

Комментарий исходника

```
Called to handle a local package event.
```

<a id="sym-143778"></a>

## FConcertClientPackageManager::HandleDuplicateActorsBegin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 164 · prototype

```
void FConcertClientPackageManager::HandleDuplicateActorsBegin()
```

[Разбор связанной реализации](symbols-0144.md#sym-143725)

Комментарий исходника

```
Handle begin event when a duplicate actor is added to the level.
```

<a id="sym-143779"></a>

## FConcertClientPackageManager::HandleDuplicateActorsEnd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 169 · prototype

```
void FConcertClientPackageManager::HandleDuplicateActorsEnd()
```

[Разбор связанной реализации](symbols-0144.md#sym-143726)

Комментарий исходника

```
Handle end event when a duplicate actor is added to the level.
```

<a id="sym-143780"></a>

## FConcertClientPackageManager::SavePackageFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 175 · prototype

```
void FConcertClientPackageManager::SavePackageFile(const FConcertPackageInfo & PackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

[Разбор связанной реализации](symbols-0144.md#sym-143746)

Комментарий исходника

```
Utility to save new package data to disk, and also queue if for hot-reload.
```

<a id="sym-143781"></a>

## FConcertClientPackageManager::DeletePackageFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 180 · prototype

```
void FConcertClientPackageManager::DeletePackageFile(const FConcertPackageInfo & PackageInfo)
```

[Разбор связанной реализации](symbols-0144.md#sym-143747)

Комментарий исходника

```
Utility to remove existing package data from disk, and also queue if for purging.
```

<a id="sym-143782"></a>

## FConcertClientPackageManager::CanHotReloadOrPurge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 186 · prototype

```
bool FConcertClientPackageManager::CanHotReloadOrPurge() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143749)

Комментарий исходника

```
Can we currently perform content hot-reloads or purges?
True if we are neither suspended nor unable to perform a blocking action, false otherwise.
```

<a id="sym-143783"></a>

## FConcertClientPackageManager::HotReloadPendingPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 191 · prototype

```
void FConcertClientPackageManager::HotReloadPendingPackages()
```

[Разбор связанной реализации](symbols-0144.md#sym-143750)

Комментарий исходника

```
Hot-reload any pending in-memory packages to keep them up-to-date with the on-disk state.
```

<a id="sym-143784"></a>

## FConcertClientPackageManager::PurgePendingPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 196 · prototype

```
void FConcertClientPackageManager::PurgePendingPackages()
```

[Разбор связанной реализации](symbols-0144.md#sym-143751)

Комментарий исходника

```
Purge any pending in-memory packages to keep them up-to-date with the on-disk state.
```

<a id="sym-143785"></a>

## FConcertClientPackageManager::CanExchangePackageDataAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 201 · prototype

```
bool FConcertClientPackageManager::CanExchangePackageDataAsByteArray(int64 PackageDataSize) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143753)

Комментарий исходника

```
Whether the package data is small enough to be exchanged using a single TArray<> data structure.
```

<a id="sym-143786"></a>

## FConcertClientPackageManager::AddPendingReloadForNewExternalMaps

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPackageManager.h, строка 206 · prototype

```
void FConcertClientPackageManager::AddPendingReloadForNewExternalMaps(const FConcertPackageInfo & PackageInfo,const FString & PackagePathname)
```

[Разбор связанной реализации](symbols-0144.md#sym-143744)

Комментарий исходника

```
World partition nodes need to perform a map reload on initial save but only after all actors have been saved.
```

<a id="sym-143787"></a>

## AConcertClientPresenceActor::AConcertClientPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 31 · function

```
AConcertClientPresenceActor::AConcertClientPresenceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–61

```
32 Инициализирует — : Super(ObjectInitializer)
35 Вызывает UpdateVisibleInGameState()
39 Объявляет — USceneComponent* SceneRootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
40 Вызывает AddOwnedComponent(SceneRootComponent)
41 Вызывает SetRootComponent(SceneRootComponent)
42 Вызывает SceneRootComponent->SetMobility(EComponentMobility::Movable)
44 Записывает в PresenceMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("Presence"))
45 Вызывает AddOwnedComponent(PresenceMeshComponent)
46 Вызывает PresenceMeshComponent->SetupAttachment(RootComponent)
47 Вызывает PresenceMeshComponent->SetMobility(EComponentMobility::Movable)
49 Записывает в PresenceTextComponent значение CreateDefaultSubobject<UTextRenderComponent>(TEXT("Name"))
50 Вызывает AddOwnedComponent(PresenceTextComponent)
51 Вызывает PresenceTextComponent->SetupAttachment(RootComponent)
52 Вызывает PresenceTextComponent->SetMobility(EComponentMobility::Movable)
53 Вызывает PresenceTextComponent->SetHorizontalAlignment(EHTA_Center)
54 Вызывает PresenceTextComponent->AddRelativeLocation(FVector(0.0f, 0.0f, 30.0f))
57 Записывает в PrimaryActorTick.bCanEverTick значение true
58 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
59 Вызывает SetActorTickEnabled(true)
60 Вызывает SetActorTickInterval(0.0333f)
```

<a id="sym-143788"></a>

## AConcertClientPresenceActor::ShouldTickIfViewportsOnly

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 63 · function

```
bool AConcertClientPresenceActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-143789"></a>

## AConcertClientPresenceActor::UpdateVisibleInGameState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 68 · function

```
void AConcertClientPresenceActor::UpdateVisibleInGameState()
```

AST · строки 68–82

```
70 Объявляет — EShowPresenceInGame PresenceInGame = GetDefault<UConcertSyncConfig>()->ShowPresenceInGame;
71 Записывает в bIsEditorOnlyActor значение CVarEnablePresenceInGame.GetValueOnAnyThread() == 0
73 Если (bIsEditorOnlyActor && GIsEditor && (PresenceInGame == EShowPresenceInGame::VisibleInGameOnlyEditor || PresenceInGame == EShowPresenceInGame::VisibleInGameAlways))
76   Записывает в bIsEditorOnlyActor значение false
78 Иначе
78   Если (!GIsEditor && bIsEditorOnlyActor && PresenceInGame == EShowPresenceInGame::VisibleInGameAlways)
80     Записывает в bIsEditorOnlyActor значение false
```

<a id="sym-143790"></a>

## AConcertClientPresenceActor::IsEditorOnly

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 84 · function

```
bool AConcertClientPresenceActor::IsEditorOnly() const
```

AST · строки 84–87

```
86 Возвращает bIsEditorOnlyActor
```

<a id="sym-143791"></a>

## AConcertClientPresenceActor::SetPresenceName

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 89 · function

```
void AConcertClientPresenceActor::SetPresenceName(const FString & InName)
```

AST · строки 89–95

```
91 Если (PresenceTextComponent != nullptr)
93   Вызывает PresenceTextComponent->SetText(FText::FromString(InName))
```

<a id="sym-143792"></a>

## AConcertClientPresenceActor::SetPresenceColor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 97 · function

```
void AConcertClientPresenceActor::SetPresenceColor(const FLinearColor & InColor)
```

AST · строки 97–112

```
99 Объявляет — static const FName ColorParamName(TEXT("Color"));
101 Объявляет — UMaterialInstanceDynamic* PresenceMaterialInstance = PresenceMID;
102 Если (PresenceMaterialInstance != nullptr)
104   Вызывает PresenceMaterialInstance->SetVectorParameterValue(ColorParamName, InColor)
107 Объявляет — UMaterialInstanceDynamic* PresenceTextMaterialInstance = TextMID;
108 Если (PresenceTextMaterialInstance != nullptr)
110   Вызывает PresenceTextMaterialInstance->SetVectorParameterValue(ColorParamName, InColor)
```

<a id="sym-143793"></a>

## AConcertClientPresenceActor::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 114 · function

```
void AConcertClientPresenceActor::HandleEvent(const FStructOnScope & InEvent)
```

AST · строки 114–131

```
116 Если (InEvent.GetStruct() == FConcertClientPresenceDataUpdateEvent::StaticStruct())
118   Если (const FConcertClientPresenceDataUpdateEvent* Event = (const FConcertClientPresenceDataUpdateEvent*)InEvent.GetStructMemory())
120     Объявляет — double TimestampSeconds = FPlatformTime::Seconds();
121     Если (!PresenceMovement.IsSet())
123       Записывает в PresenceMovement значение FConcertClientMovement(FConcertClientPresenceManager::GetLocationUpdateFrequency(), TimestampSeconds, Event->Position, Event->Orientation)
125     Иначе
127       Вызывает PresenceMovement->UpdateLastKnownLocation(TimestampSeconds, Event->Position, &Event->Orientation)
```

<a id="sym-143794"></a>

## AConcertClientPresenceActor::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 133 · function

```
void AConcertClientPresenceActor::Tick(float DeltaSeconds)
```

AST · строки 133–152

```
135 Если (PresenceMovement.IsSet())
137   Объявляет — FQuat Orientation;
138   Объявляет — FVector Position;
139   Вызывает PresenceMovement->MoveSmooth(DeltaSeconds, Position, &Orientation)
141   Объявляет — FTransform PresenceTransform(Orientation, Position);
142   Вызывает SetActorTransform(PresenceTransform)
144   Если (PresenceTextComponent != nullptr)
149     Вызывает PresenceTextComponent->SetWorldRotation(FRotator::ZeroRotator)
```

<a id="sym-143795"></a>

## AConcertClientPresenceActor::InitPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceActor.cpp, строка 154 · function

```
void AConcertClientPresenceActor::InitPresence(const UConcertAssetContainer & InAssetContainer,FName DeviceType)
```

AST · строки 154–176

```
156 Записывает в PresenceDeviceType значение DeviceType
157 Объявляет — UStaticMesh* PresenceMesh = InAssetContainer.GenericDesktopMesh;
159 Если (PresenceMeshComponent->GetStaticMesh() == nullptr)
161   Вызывает PresenceMeshComponent->SetStaticMesh(PresenceMesh)
163 Вызывает PresenceMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
164 Записывает в PresenceMeshComponent->bSelectable значение false
165 Вызывает PresenceMeshComponent->SetCastShadow(false)
167 Объявляет — UMaterialInterface* PresenceMaterial = InAssetContainer.PresenceMaterial;
169 Записывает в PresenceMID значение UMaterialInstanceDynamic::Create(PresenceMaterial, GetTransientPackage())
172 Объявляет — UMaterialInterface* TextMaterial = InAssetContainer.TextMaterial;
174 Записывает в TextMID значение UMaterialInstanceDynamic::Create(TextMaterial, GetTransientPackage())
175 Вызывает PresenceTextComponent->SetMaterial(0, TextMID)
```

<a id="sym-143796"></a>

## ConcertClientPresenceManagerUtil::ShowPresenceInPIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 55 · function

```
bool ConcertClientPresenceManagerUtil::ShowPresenceInPIE(const bool InIsPIE)
```

AST · строки 55–58

```
57 Возвращает !InIsPIE || GetDefault<UConcertSyncConfig>()->bShowPresenceInPIE
```

<a id="sym-143797"></a>

## FConcertClientPresenceStateEntry::FConcertClientPresenceStateEntry

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 67 · function

```
FConcertClientPresenceStateEntry::FConcertClientPresenceStateEntry(TSharedRef<FConcertClientPresenceEventBase> InPresenceEvent)
```

AST · строки 67–71

```
68 Инициализирует — : PresenceEvent(MoveTemp(InPresenceEvent)) , bSyncPending(true)
70 Пустое тело функции.
```

<a id="sym-143798"></a>

## FConcertClientPresenceState::FConcertClientPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 73 · function

```
FConcertClientPresenceState::FConcertClientPresenceState()
```

AST · строки 73–79

```
74 Инициализирует — : bIsConnected(true) , EditorPlayMode(EEditorPlayMode::None) , bVisible(true) , VRDevice(NAME_None)
78 Пустое тело функции.
```

<a id="sym-143799"></a>

## FConcertClientPresencePersistentState::FConcertClientPresencePersistentState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 81 · function

```
FConcertClientPresencePersistentState::FConcertClientPresencePersistentState()
```

AST · строки 81–85

```
82 Инициализирует — : bVisible(true) , bPropagateToAll(false)
84 Пустое тело функции.
```

<a id="sym-143800"></a>

## FConcertClientPresenceManager::FConcertClientPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 87 · function

```
FConcertClientPresenceManager::FConcertClientPresenceManager(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 87–104

```
88 Инициализирует — : Session(InSession) , CurrentAvatarMode(nullptr) , AssetContainer(nullptr) , bIsPresenceEnabled(true)
94 Записывает в AssetContainer значение LoadObject<UConcertAssetContainer>(nullptr, FConcertClientPresenceManager::AssetContainerPath)
95 Вызывает checkf(AssetContainer, TEXT("Failed to load UConcertAssetContainer (%s). See log for reason."), FConcertClientPresenceManager::AssetContainerPath)
98 Записывает в PresenceModeFactory значение MakeShared<FConcertClientDefaultPresenceModeFactory>(this)
100 Записывает в PreviousEndFrameTime значение FPlatformTime::Seconds()
101 Записывает в SecondsSinceLastLocationUpdate значение ConcertClientPresenceManagerUtil::LocationUpdateFrequencySeconds
103 Вызывает Register()
```

<a id="sym-143801"></a>

## FConcertClientPresenceManager::~FConcertClientPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 106 · function

```
FConcertClientPresenceManager::~FConcertClientPresenceManager()
```

AST · строки 106–110

```
108 Вызывает Unregister()
109 Вызывает ClearAllPresenceState()
```

<a id="sym-143802"></a>

## FConcertClientPresenceManager::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 112 · function

```
void FConcertClientPresenceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 112–134

```
115 Вызывает Collector.AddReferencedObject(AssetContainer)
118 Если (PresenceModeFactory)
120   Вызывает PresenceModeFactory->AddReferencedObjects(Collector)
124 Если (CurrentAvatarMode)
126   Вызывает CurrentAvatarMode->AddReferencedObjects(Collector)
130 Перебор — for (auto& Pair : OthersAvatarClasses)
132   Вызывает Collector.AddReferencedObject(Pair.Value)
```

<a id="sym-143803"></a>

## FConcertClientPresenceManager::GetAssetContainer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 136 · function

```
const UConcertAssetContainer & FConcertClientPresenceManager::GetAssetContainer() const
```

Границы Ctags · строки 136–139

```
138 Возвращает *AssetContainer
```

<a id="sym-143804"></a>

## FConcertClientPresenceManager::IsPresenceVisible

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 141 · function

```
bool FConcertClientPresenceManager::IsPresenceVisible(const FConcertClientPresenceState & InPresenceState) const
```

AST · строки 141–144

```
143 Возвращает InPresenceState.bVisible && IsPIEPresenceEnabled(InPresenceState) && !IsInGame()
```

<a id="sym-143805"></a>

## FConcertClientPresenceManager::IsPresenceVisible

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 146 · function

```
bool FConcertClientPresenceManager::IsPresenceVisible(const FGuid & InEndpointId) const
```

AST · строки 146–150

```
148 Объявляет — const FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId);
149 Возвращает PresenceState && IsPresenceVisible(*PresenceState)
```

<a id="sym-143806"></a>

## FConcertClientPresenceManager::IsPIEPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 152 · function

```
bool FConcertClientPresenceManager::IsPIEPresenceEnabled(const FConcertClientPresenceState & InPresenceState) const
```

Возвращает результат ConcertClientPresenceManagerUtil::ShowPresenceInPIE с аргументами InPresenceState.EditorPlayMode == EEditorPlayMode::PIE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает ConcertClientPresenceManagerUtil::ShowPresenceInPIE(InPresenceState.EditorPlayMode == EEditorPlayMode::PIE)
```

<a id="sym-143807"></a>

## FConcertClientPresenceManager::UpdatePresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 158 · function

```
void FConcertClientPresenceManager::UpdatePresence(AConcertClientPresenceActor * InPresenceActor,const PresenceUpdateEventType & InEvent)
```

AST · строки 158–167

```
160 Если (InPresenceActor)
162   Если (PresenceActorClass* PresenceActor = Cast<PresenceActorClass>(InPresenceActor))
164     Вызывает PresenceActor->HandleEvent(InEvent)
```

<a id="sym-143808"></a>

## FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 170 · function

```
void FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent(const FConcertSessionContext & InSessionContext,const PresenceUpdateEventType & InEvent)
```

AST · строки 170–182

```
172 Если (!ShouldProcessPresenceEvent(InSessionContext, PresenceUpdateEventType::StaticStruct(), InEvent))
174   Вызывает UE_LOGF(LogConcert, VeryVerbose, "Dropping presence update event for '%ls' (index %d) as it arrived out-of-order", *InSessionContext.SourceEndpointId.ToString(), InEvent.TransactionUpdateIndex)
175   Завершает вызов без значения
178 Объявляет — TSharedRef<PresenceUpdateEventType> EventRef = MakeShared<PresenceUpdateEventType>(InEvent);
179 Объявляет — FConcertClientPresenceStateEntry StateEntry(MoveTemp(EventRef));
180 Объявляет — FConcertClientPresenceState& PresenceState = EnsurePresenceState(InSessionContext.SourceEndpointId);
181 Вызывает PresenceState.EventStateMap.Emplace(PresenceUpdateEventType::StaticStruct(), MoveTemp(StateEntry))
```

<a id="sym-143809"></a>

## FConcertClientPresenceManager::Register

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 184 · function

```
void FConcertClientPresenceManager::Register()
```

AST · строки 184–198

```
186 Вызывает Session->RegisterCustomEventHandler<FConcertClientPresenceVisibilityUpdateEvent>(this, &FConcertClientPresenceManager::HandleConcertClientPresenceVisibilityUpdateEvent)
187 Вызывает Session->RegisterCustomEventHandler<FConcertClientPresenceInVREvent>(this, &FConcertClientPresenceManager::HandleConcertClientPresenceInVREvent)
188 Вызывает Session->RegisterCustomEventHandler<FConcertClientPresenceDataUpdateEvent>(this, &FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent<FConcertClientPresenceDataUpdateEvent>)
189 Вызывает Session->RegisterCustomEventHandler<FConcertClientDesktopPresenceUpdateEvent>(this, &FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent<FConcertClientDesktopPresenceUpdateEvent>)
190 Вызывает Session->RegisterCustomEventHandler<FConcertClientVRPresenceUpdateEvent>(this, &FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent<FConcertClientVRPresenceUpdateEvent>)
191 Вызывает Session->RegisterCustomEventHandler<FConcertPlaySessionEvent>(this, &FConcertClientPresenceManager::HandleConcertPlaySessionEvent)
194 Вызывает Session->OnSessionClientChanged().AddRaw(this, &FConcertClientPresenceManager::OnSessionClientChanged)
197 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConcertClientPresenceManager::OnEndFrame)
```

<a id="sym-143810"></a>

## FConcertClientPresenceManager::Unregister

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 200 · function

```
void FConcertClientPresenceManager::Unregister()
```

AST · строки 200–212

```
202 Вызывает Session->OnSessionClientChanged().RemoveAll(this)
204 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
206 Вызывает Session->UnregisterCustomEventHandler<FConcertClientPresenceVisibilityUpdateEvent>(this)
207 Вызывает Session->UnregisterCustomEventHandler<FConcertClientPresenceInVREvent>(this)
208 Вызывает Session->UnregisterCustomEventHandler<FConcertClientPresenceDataUpdateEvent>(this)
209 Вызывает Session->UnregisterCustomEventHandler<FConcertClientDesktopPresenceUpdateEvent>(this)
210 Вызывает Session->UnregisterCustomEventHandler<FConcertClientVRPresenceUpdateEvent>(this)
211 Вызывает Session->UnregisterCustomEventHandler<FConcertPlaySessionEvent>(this)
```

<a id="sym-143811"></a>

## FConcertClientPresenceManager::GetWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 214 · function

```
UWorld * FConcertClientPresenceManager::GetWorld(bool bIgnorePIE) const
```

AST · строки 214–231

```
217 Если (GIsEditor)
219   Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
220   Если (!bIgnorePIE && PIEWorldContext)
222     Возвращает PIEWorldContext->World()
224   Возвращает GEditor->GetEditorWorldContext().World()
226 Иначе
226   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
228     Возвращает GameEngine->GetGameWorld()
230 Возвращает nullptr
```

<a id="sym-143812"></a>

## FConcertClientPresenceManager::GetPerspectiveViewport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 233 · function

```
FLevelEditorViewportClient * FConcertClientPresenceManager::GetPerspectiveViewport() const
```

AST · строки 233–238

```
235 Возвращает (GCurrentLevelEditingViewportClient && GCurrentLevelEditingViewportClient->IsPerspective()) ? GCurrentLevelEditingViewportClient : nullptr
```

<a id="sym-143813"></a>

## FConcertClientPresenceManager::SetPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 240 · function

```
void FConcertClientPresenceManager::SetPresenceModeFactory(TSharedRef<IConcertClientPresenceModeFactory> InFactory)
```

AST · строки 240–244

```
242 Записывает в PresenceModeFactory значение InFactory
243 Вызывает CurrentAvatarMode.Reset()
```

<a id="sym-143814"></a>

## FConcertClientPresenceManager::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 246 · function

```
void FConcertClientPresenceManager::OnEndFrame()
```

AST · строки 246–282

```
248 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
250 Объявляет — double DeltaTime = CurrentTime - PreviousEndFrameTime;
251 Обновляет SecondsSinceLastLocationUpdate операцией += с DeltaTime
254 Если (SecondsSinceLastLocationUpdate >= ConcertClientPresenceManagerUtil::LocationUpdateFrequencySeconds && !IsInGame() && CVarEmitPresence.GetValueOnAnyThread() > 0)
257   Если (PresenceModeFactory->ShouldResetPresenceMode())
259     Вызывает CurrentAvatarMode.Reset()
263   Если (!CurrentAvatarMode)
265     Записывает в CurrentAvatarMode значение PresenceModeFactory->CreatePresenceMode()
266     Вызывает SendPresenceInVREvent()
270   Если (CurrentAvatarMode)
272     Вызывает CurrentAvatarMode->SendEvents(*Session)
275   Записывает в SecondsSinceLastLocationUpdate значение 0.0
278 Записывает в PreviousEndFrameTime значение CurrentTime
281 Вызывает SynchronizePresenceState()
```

<a id="sym-143815"></a>

## FConcertClientPresenceManager::GetCachedPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 284 · function

```
const TSharedPtr<FConcertClientPresenceDataUpdateEvent> FConcertClientPresenceManager::GetCachedPresenceState(const FConcertClientPresenceState & InPresenceState) const
```

AST · строки 284–293

```
286 Объявляет — const FConcertClientPresenceStateEntry* StateItem = InPresenceState.EventStateMap.Find(FConcertClientPresenceDataUpdateEvent::StaticStruct());
287 Если (StateItem)
289   Возвращает StaticCastSharedRef<FConcertClientPresenceDataUpdateEvent>(StateItem->PresenceEvent)
292 Возвращает nullptr
```

<a id="sym-143816"></a>

## FConcertClientPresenceManager::GetCachedPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 295 · function

```
const TSharedPtr<FConcertClientPresenceDataUpdateEvent> FConcertClientPresenceManager::GetCachedPresenceState(const FGuid & InEndpointId) const
```

AST · строки 295–299

```
297 Объявляет — const FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId);
298 Возвращает PresenceState ? GetCachedPresenceState(*PresenceState) : nullptr
```

<a id="sym-143817"></a>

## FConcertClientPresenceManager::SynchronizePresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 301 · function

```
void FConcertClientPresenceManager::SynchronizePresenceState()
```

AST · строки 301–375

```
303 Объявляет — const FName ActiveWorldPathName = *GetWorld()->GetPathName();
306 Цикл — for (auto It = PresenceStateMap.CreateIterator(); It; ++It)
308   Объявляет — const FGuid& RemoteEndpointId = It.Key();
309   Объявляет — FConcertClientPresenceState& PresenceState = It.Value();
312   Объявляет — FName EventWorldPathName;
313   Объявляет — const TSharedPtr<FConcertClientPresenceDataUpdateEvent> PresenceUpdateEvent = GetCachedPresenceState(PresenceState);
314   Записывает в EventWorldPathName значение PresenceUpdateEvent.IsValid() ? PresenceUpdateEvent->WorldPath : TEXT("")
316   Объявляет — const bool bInCurrentWorld = !ActiveWorldPathName.IsNone() && ActiveWorldPathName == EventWorldPathName;
318   Объявляет — const bool bShowPresence = bIsPresenceEnabled && bInCurrentWorld && PresenceState.bIsConnected && IsPresenceVisible(PresenceState) && (CVarDisplayPresence.GetValueOnAnyThread() > 0);
319   Если (bShowPresence)
321     Объявляет — FConcertSessionClientInfo ClientSessionInfo;
322     Вызывает Session->FindSessionClient(RemoteEndpointId, ClientSessionInfo)
324     Если (!PresenceState.PresenceActor.IsValid())
326       Записывает в PresenceState.PresenceActor значение CreatePresenceActor(ClientSessionInfo.ClientInfo, PresenceState.VRDevice)
328     Иначе
328       Если ((PresenceState.VRDevice.IsNone() && PresenceState.PresenceActor->GetClass()->GetPathName() != ClientSessionInfo.ClientInfo.DesktopAvatarActorClass) // Not in VR and Desktop Avatar changed? || (!PresenceState.VRDevice.IsNone() && PresenceState.PresenceActor->GetClass()->GetPathName() != ClientSessionInfo.ClientInfo.VRAvatarActorClass))
331         Вызывает ClearPresenceActor(RemoteEndpointId)
332         Записывает в PresenceState.PresenceActor значение CreatePresenceActor(ClientSessionInfo.ClientInfo, PresenceState.VRDevice)
335     Если (PresenceState.PresenceActor.IsValid())
337       Объявляет — AConcertClientPresenceActor* PresenceActor = PresenceState.PresenceActor.Get();
339       Цикл — for (auto StateIt = PresenceState.EventStateMap.CreateIterator(); StateIt; ++StateIt)
341         Объявляет — const UScriptStruct* EventKey = StateIt.Key();
342         Объявляет — FConcertClientPresenceStateEntry& EventItem = StateIt.Value();
344         Если (EventItem.bSyncPending)
346           Объявляет — FStructOnScope Event(EventKey, (uint8*)&EventItem.PresenceEvent.Get());
347           Вызывает PresenceActor->HandleEvent(Event)
348           Записывает в EventItem.bSyncPending значение false
352       Если (ClientSessionInfo.ClientInfo.DisplayName != PresenceState.DisplayName)
354         Записывает в PresenceState.DisplayName значение ClientSessionInfo.ClientInfo.DisplayName
355         Вызывает PresenceActor->SetPresenceName(PresenceState.DisplayName)
358       Если (ClientSessionInfo.ClientInfo.AvatarColor != PresenceState.AvatarColor)
360         Записывает в PresenceState.AvatarColor значение ClientSessionInfo.ClientInfo.AvatarColor
361         Вызывает PresenceActor->SetPresenceColor(PresenceState.AvatarColor)
365   Иначе
367     Вызывает ClearPresenceActor(RemoteEndpointId)
370   Если (!PresenceState.bIsConnected)
372     Вызывает It.RemoveCurrent()
```

<a id="sym-143818"></a>

## FConcertClientPresenceManager::ShouldProcessPresenceEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 377 · function

```
bool FConcertClientPresenceManager::ShouldProcessPresenceEvent(const FConcertSessionContext & InSessionContext,const UStruct * InEventType,const FConcertClientPresenceEventBase & InEvent) const
```

AST · строки 377–401

```
379 Вызывает check(InEventType)
381 Объявляет — const FName EventId = *FString::Printf(TEXT("PresenceManager.%s.EndpointId:%s"), *InEventType->GetFName().ToString(), *InSessionContext.SourceEndpointId.ToString());
383 Объявляет — FConcertScratchpadPtr SenderScratchpad = Session->GetClientScratchpad(InSessionContext.SourceEndpointId);
384 Если (SenderScratchpad.IsValid())
387   Если (uint32* EventUpdateIndexPtr = Session->GetScratchpad()->GetValue<uint32>(EventId))
389     Объявляет — uint32& EventUpdateIndex = *EventUpdateIndexPtr;
390     Объявляет — const bool bShouldProcess = InEvent.TransactionUpdateIndex >= EventUpdateIndex + 1;
391     Записывает в EventUpdateIndex значение InEvent.TransactionUpdateIndex
392     Возвращает bShouldProcess
396   Вызывает SenderScratchpad->SetValue<uint32>(EventId, InEvent.TransactionUpdateIndex)
397   Возвращает true
400 Возвращает true
```

<a id="sym-143819"></a>

## FConcertClientPresenceManager::CreatePresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 403 · function

```
AConcertClientPresenceActor * FConcertClientPresenceManager::CreatePresenceActor(const FConcertClientInfo & InClientInfo,FName VRDevice)
```

AST · строки 403–414

```
405 Объявляет — AConcertClientPresenceActor* PresenceActor = SpawnPresenceActor(InClientInfo, VRDevice);
407 Если (PresenceActor)
409   Вызывает PresenceActor->SetPresenceName(InClientInfo.DisplayName)
410   Вызывает PresenceActor->SetPresenceColor(InClientInfo.AvatarColor)
413 Возвращает PresenceActor
```

<a id="sym-143820"></a>

## FConcertClientPresenceManager::SpawnPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 416 · function

```
AConcertClientPresenceActor * FConcertClientPresenceManager::SpawnPresenceActor(const FConcertClientInfo & InClientInfo,FName VRDevice)
```

AST · строки 416–487

```
418 Вызывает check(AssetContainer)
420 Объявляет — UWorld* World = GetWorld();
421 Если (!World)
423   Вызывает UE_LOGF(LogConcert, Warning, "No world active. Presence will not be displayed")
424   Возвращает nullptr
428 Объявляет — UClass* PresenceActorClass = nullptr;
429 Если (!VRDevice.IsNone())
431   Объявляет — auto& AvatarClass = OthersAvatarClasses.FindOrAdd(InClientInfo.VRAvatarActorClass, nullptr);
432   Если (!AvatarClass && !InClientInfo.VRAvatarActorClass.IsEmpty())
434     Записывает в AvatarClass значение LoadObject<UClass>(nullptr, *InClientInfo.VRAvatarActorClass)
436   Записывает в PresenceActorClass значение AvatarClass
438 Иначе
440   Объявляет — auto& AvatarClass = OthersAvatarClasses.FindOrAdd(InClientInfo.DesktopAvatarActorClass, nullptr);
441   Если (!AvatarClass && !InClientInfo.DesktopAvatarActorClass.IsEmpty())
443     Записывает в AvatarClass значение LoadObject<UClass>(nullptr, *InClientInfo.DesktopAvatarActorClass)
445   Записывает в PresenceActorClass значение AvatarClass
448 Если (!PresenceActorClass)
450   Вызывает UE_LOGF(LogConcert, Warning, "Failed to load presence actor class '%ls'. Presence will not be displayed", !VRDevice.IsNone() ? *InClientInfo.VRAvatarActorClass : *InClientInfo.DesktopAvatarActorClass)
451   Возвращает nullptr
454 Объявляет — AConcertClientPresenceActor* PresenceActor = nullptr;
456 Объявляет — const bool bWasWorldPackageDirty = World->GetOutermost()->IsDirty();
458 Объявляет — FActorSpawnParameters ActorSpawnParameters;
459 Записывает в ActorSpawnParameters.Name значение MakeUniqueObjectName(World, PresenceActorClass, PresenceActorClass->GetFName())
460 Записывает в ActorSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
461 Записывает в ActorSpawnParameters.ObjectFlags значение EObjectFlags::RF_DuplicateTransient
462 Записывает в ActorSpawnParameters.bDeferConstruction значение true
464 Записывает в PresenceActor значение World->SpawnActor<AConcertClientPresenceActor>(PresenceActorClass, ActorSpawnParameters)
467 Если (!bWasWorldPackageDirty)
469   Вызывает World->GetOutermost()->SetDirtyFlag(false)
473 Если (!PresenceActor)
475   Вызывает UE_LOGF(LogConcert, Warning, "Failed to spawn presence actor of class '%ls'. Presence will not be displayed", !VRDevice.IsNone() ? *InClientInfo.VRAvatarActorClass : *InClientInfo.DesktopAvatarActorClass)
476   Возвращает nullptr
480 Вызывает PresenceActor->InitPresence(*AssetContainer, VRDevice)
482 Объявляет — FEditorScriptExecutionGuard UCSGuard;
483 Вызывает PresenceActor->FinishSpawning(FTransform(), true)
486 Возвращает PresenceActor
```

<a id="sym-143821"></a>

## FConcertClientPresenceManager::ClearPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 489 · function

```
void FConcertClientPresenceManager::ClearPresenceActor(const FGuid & InEndpointId)
```

AST · строки 489–497

```
491 Объявляет — FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId);
492 Если (PresenceState)
494   Вызывает DestroyPresenceActor(PresenceState->PresenceActor)
495   Вызывает PresenceState->PresenceActor.Reset()
```

<a id="sym-143822"></a>

## FConcertClientPresenceManager::DestroyPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 499 · function

```
void FConcertClientPresenceManager::DestroyPresenceActor(TWeakObjectPtr<AConcertClientPresenceActor> InPresenceActor)
```

AST · строки 499–516

```
501 Если (AConcertClientPresenceActor* PresenceActor = InPresenceActor.Get())
503   Объявляет — UWorld* World = PresenceActor->GetWorld();
504   Объявляет — const bool bWasWorldPackageDirty = World->GetOutermost()->IsDirty();
506   Объявляет — const bool bNetForce = false;
507   Объявляет — const bool bShouldModifyLevel = false;
508   Вызывает World->DestroyActor(PresenceActor, bNetForce, bShouldModifyLevel)
511   Если (!bWasWorldPackageDirty)
513     Вызывает World->GetOutermost()->SetDirtyFlag(false)
```

<a id="sym-143823"></a>

## FConcertClientPresenceManager::ClearAllPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 518 · function

```
void FConcertClientPresenceManager::ClearAllPresenceState()
```

AST · строки 518–525

```
520 Перебор — for (auto& Elem : PresenceStateMap)
522   Вызывает DestroyPresenceActor(Elem.Value.PresenceActor)
524 Вызывает PresenceStateMap.Empty()
```

<a id="sym-143824"></a>

## FConcertClientPresenceManager::HandleConcertClientPresenceVisibilityUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 527 · function

```
void FConcertClientPresenceManager::HandleConcertClientPresenceVisibilityUpdateEvent(const FConcertSessionContext & InSessionContext,const FConcertClientPresenceVisibilityUpdateEvent & InEvent)
```

Передаёт управление SetPresenceVisibility с аргументами InEvent.ModifiedEndpointId, InEvent.bVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает SetPresenceVisibility(InEvent.ModifiedEndpointId, InEvent.bVisibility)
```

<a id="sym-143825"></a>

## FConcertClientPresenceManager::HandleConcertPlaySessionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 532 · function

```
void FConcertClientPresenceManager::HandleConcertPlaySessionEvent(const FConcertSessionContext & InSessionContext,const FConcertPlaySessionEvent & InEvent)
```

AST · строки 532–548

```
534 Объявляет — bool bPlaying = (InEvent.EventType == EConcertPlaySessionEventType::BeginPlay || InEvent.EventType == EConcertPlaySessionEventType::SwitchPlay);
538 Объявляет — FConcertClientPresenceState& PresenceState = EnsurePresenceState(InEvent.PlayEndpointId);
540 Если (bPlaying)
542   Записывает в PresenceState.EditorPlayMode значение InEvent.bIsSimulating ? EEditorPlayMode::SIE : EEditorPlayMode::PIE
544 Иначе
546   Записывает в PresenceState.EditorPlayMode значение EEditorPlayMode::None
```

<a id="sym-143826"></a>

## FConcertClientPresenceManager::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 550 · function

```
void FConcertClientPresenceManager::OnSessionClientChanged(IConcertClientSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

AST · строки 550–574

```
552 Если (InClientStatus == EConcertClientStatus::Connected || InClientStatus == EConcertClientStatus::Updated)
555   Если (FConcertClientPresencePersistentState* PresencePersistentState = PresencePersistentStateMap.Find(InClientInfo.ClientInfo.DisplayName))
557     Вызывает SetPresenceVisibility(InClientInfo.ClientEndpointId, PresencePersistentState->bVisible, PresencePersistentState->bPropagateToAll)
560   Если (!IsInGame())
563     Вызывает SendPresenceInVREvent(&InClientInfo.ClientEndpointId)
566 Иначе
566   Если (InClientStatus == EConcertClientStatus::Disconnected)
569     Если (FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InClientInfo.ClientEndpointId))
571       Записывает в PresenceState->bIsConnected значение false
```

<a id="sym-143827"></a>

## FConcertClientPresenceManager::SendPresenceInVREvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 576 · function

```
void FConcertClientPresenceManager::SendPresenceInVREvent(const FGuid * InEndpointId)
```

AST · строки 576–589

```
578 Объявляет — FConcertClientPresenceInVREvent Event;
579 Записывает в Event.VRDevice значение CurrentAvatarMode ? CurrentAvatarMode->GetVRDeviceType() : FName()
581 Если (InEndpointId)
583   Вызывает Session->SendCustomEvent(Event, *InEndpointId, EConcertMessageFlags::ReliableOrdered)
585 Иначе
587   Вызывает Session->SendCustomEvent(Event, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-143828"></a>

## FConcertClientPresenceManager::HandleConcertClientPresenceInVREvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 591 · function

```
void FConcertClientPresenceManager::HandleConcertClientPresenceInVREvent(const FConcertSessionContext & InSessionContext,const FConcertClientPresenceInVREvent & InEvent)
```

Передаёт управление UpdatePresenceAvatar с аргументами InSessionContext.SourceEndpointId, InEvent.VRDevice. Сам вызов записан как отдельная инструкция.

AST · строки 591–594

```
593 Вызывает UpdatePresenceAvatar(InSessionContext.SourceEndpointId, InEvent.VRDevice)
```

<a id="sym-143829"></a>

## FConcertClientPresenceManager::UpdatePresenceAvatar

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 596 · function

```
void FConcertClientPresenceManager::UpdatePresenceAvatar(const FGuid & InEndpointId,FName VRDevice)
```

AST · строки 596–606

```
598 Объявляет — FConcertClientPresenceState& PresenceState = EnsurePresenceState(InEndpointId);
599 Записывает в PresenceState.VRDevice значение VRDevice
601 Если (PresenceState.PresenceActor.IsValid())
604   Вызывает ClearPresenceActor(InEndpointId)
```

<a id="sym-143830"></a>

## FConcertClientPresenceManager::SetPresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 608 · function

```
void FConcertClientPresenceManager::SetPresenceVisibility(const FGuid & InEndpointId,bool bVisibility,bool bPropagateToAll)
```

AST · строки 608–621

```
610 Объявляет — FConcertClientPresenceState& PresenceState = EnsurePresenceState(InEndpointId);
611 Записывает в PresenceState.bVisible значение bVisibility
613 Если (bPropagateToAll)
615   Объявляет — FConcertClientPresenceVisibilityUpdateEvent VisibilityUpdateEvent;
616   Записывает в VisibilityUpdateEvent.ModifiedEndpointId значение InEndpointId
617   Записывает в VisibilityUpdateEvent.bVisibility значение bVisibility
619   Вызывает Session->SendCustomEvent(VisibilityUpdateEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-143831"></a>

## FConcertClientPresenceManager::IsInGame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 623 · function

```
bool FConcertClientPresenceManager::IsInGame() const
```

Возвращает результат применения оператора ! к GIsEditor.

AST · строки 623–626

```
625 Возвращает !GIsEditor
```

<a id="sym-143832"></a>

## FConcertClientPresenceManager::IsInPIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 628 · function

```
bool FConcertClientPresenceManager::IsInPIE() const
```

AST · строки 628–631

```
630 Возвращает GEditor && GEditor->PlayWorld && !GEditor->bIsSimulatingInEditor
```

<a id="sym-143833"></a>

## FConcertClientPresenceManager::IsInSIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 633 · function

```
bool FConcertClientPresenceManager::IsInSIE() const
```

AST · строки 633–636

```
635 Возвращает GEditor && GEditor->PlayWorld && GEditor->bIsSimulatingInEditor
```

<a id="sym-143834"></a>

## FConcertClientPresenceManager::SetPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 638 · function

```
void FConcertClientPresenceManager::SetPresenceEnabled(const bool bIsEnabled)
```

Выполняет присваивание bIsPresenceEnabled из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 638–641

```
640 Записывает в bIsPresenceEnabled значение bIsEnabled
```

<a id="sym-143835"></a>

## FConcertClientPresenceManager::SetPresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 643 · function

```
void FConcertClientPresenceManager::SetPresenceVisibility(const FString & InDisplayName,bool bVisibility,bool bPropagateToAll)
```

AST · строки 643–673

```
645 Объявляет — FConcertClientPresencePersistentState& PresencePersistentState = PresencePersistentStateMap.FindOrAdd(InDisplayName);
646 Записывает в PresencePersistentState.bVisible значение bVisibility
647 Записывает в PresencePersistentState.bPropagateToAll значение bPropagateToAll
649 Объявляет — TArray<FGuid, TInlineAllocator<2>> MatchingEndpointIds;
650 Перебор — for (const auto& PresenceStatePair : PresenceStateMap)
652   Если (PresenceStatePair.Value.DisplayName == InDisplayName)
654     Вызывает MatchingEndpointIds.Add(PresenceStatePair.Key)
658 Перебор — for (const FGuid& MatchingEndpointId : MatchingEndpointIds)
660   Вызывает SetPresenceVisibility(MatchingEndpointId, bVisibility, bPropagateToAll)
665 Если (bPropagateToAll && Session->GetLocalClientInfo().DisplayName == InDisplayName)
667   Объявляет — FConcertClientPresenceVisibilityUpdateEvent VisibilityUpdateEvent;
668   Записывает в VisibilityUpdateEvent.ModifiedEndpointId значение Session->GetSessionClientEndpointId()
669   Записывает в VisibilityUpdateEvent.bVisibility значение bVisibility
671   Вызывает Session->SendCustomEvent(VisibilityUpdateEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-143836"></a>

## FConcertClientPresenceManager::GetPresenceTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 675 · function

```
FTransform FConcertClientPresenceManager::GetPresenceTransform(const FGuid & EndpointId) const
```

AST · строки 675–686

```
677 Если (CurrentAvatarMode && EndpointId == Session->GetSessionClientEndpointId())
679   Возвращает CurrentAvatarMode->GetTransform()
681 Если (const TSharedPtr<FConcertClientPresenceDataUpdateEvent> OtherClientState = GetCachedPresenceState(EndpointId))
683   Возвращает FTransform(OtherClientState->Orientation, OtherClientState->Position)
685 Возвращает FTransform::Identity
```

<a id="sym-143837"></a>

## FConcertClientPresenceManager::TogglePresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 688 · function

```
void FConcertClientPresenceManager::TogglePresenceVisibility(const FGuid & InEndpointId,bool bPropagateToAll)
```

AST · строки 688–694

```
690 Если (const FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId))
692   Вызывает SetPresenceVisibility(InEndpointId, !PresenceState->bVisible, bPropagateToAll)
```

<a id="sym-143838"></a>

## FConcertClientPresenceManager::EnsurePresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 696 · function

```
FConcertClientPresenceState & FConcertClientPresenceManager::EnsurePresenceState(const FGuid & InEndpointId)
```

Границы Ctags · строки 696–713

```
698 Объявляет — FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId);
699 Если (!PresenceState)
701   Записывает в PresenceState значение &PresenceStateMap.Add(InEndpointId)
703   Объявляет — FConcertSessionClientInfo ClientSessionInfo;
704   Если (Session->FindSessionClient(InEndpointId, ClientSessionInfo))
706     Записывает в PresenceState->DisplayName значение ClientSessionInfo.ClientInfo.DisplayName
707     Записывает в PresenceState->AvatarColor значение ClientSessionInfo.ClientInfo.AvatarColor
710   Вызывает PresencePersistentStateMap.FindOrAdd(PresenceState->DisplayName)
712 Возвращает *PresenceState
```

<a id="sym-143839"></a>

## FConcertClientPresenceManager::GetPresenceClientActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 715 · function

```
void FConcertClientPresenceManager::GetPresenceClientActions(const FConcertSessionClientInfo & InClientInfo,TArray<FConcertActionDefinition> & OutActionDefs)
```

AST · строки 715–740

```
718 Если (InClientInfo.ClientEndpointId != Session->GetSessionClientEndpointId())
720   Объявляет — FConcertSessionClientInfo Unused;
721   Если (!Session->FindSessionClient(InClientInfo.ClientEndpointId, Unused))
723     Завершает вызов без значения
727 Объявляет — FConcertActionDefinition& JumpToPresenceDef = OutActionDefs.AddDefaulted_GetRef();
728 Записывает в JumpToPresenceDef.IsEnabled значение MakeAttributeSP(this, &FConcertClientPresenceManager::IsJumpToPresenceEnabled, InClientInfo.ClientEndpointId)
729 Записывает в JumpToPresenceDef.Text значение FEditorFontGlyphs::Map_Marker
730 Записывает в JumpToPresenceDef.ToolTipText значение LOCTEXT("JumpToPresenceToolTip", "Jump to the presence location of this client")
731 Вызывает JumpToPresenceDef.OnExecute.BindSP(this, &FConcertClientPresenceManager::OnJumpToPresence, InClientInfo.ClientEndpointId, FTransform::Identity)
732 Записывает в JumpToPresenceDef.IconStyle значение TEXT("Concert.JumpToLocation")
734 Объявляет — FConcertActionDefinition& ShowHidePresenceDef = OutActionDefs.AddDefaulted_GetRef();
735 Записывает в ShowHidePresenceDef.IsEnabled значение MakeAttributeSP(this, &FConcertClientPresenceManager::IsShowHidePresenceEnabled, InClientInfo.ClientEndpointId)
736 Записывает в ShowHidePresenceDef.Text значение MakeAttributeSP(this, &FConcertClientPresenceManager::GetShowHidePresenceText, InClientInfo.ClientEndpointId)
737 Записывает в ShowHidePresenceDef.ToolTipText значение MakeAttributeSP(this, &FConcertClientPresenceManager::GetShowHidePresenceToolTip, InClientInfo.ClientEndpointId)
738 Вызывает ShowHidePresenceDef.OnExecute.BindSP(this, &FConcertClientPresenceManager::OnShowHidePresence, InClientInfo.ClientEndpointId)
739 Записывает в ShowHidePresenceDef.IconStyle значение MakeAttributeSP(this, &FConcertClientPresenceManager::GetShowHidePresenceIconStyle, InClientInfo.ClientEndpointId)
```

<a id="sym-143840"></a>

## FConcertClientPresenceManager::IsJumpToPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 742 · function

```
bool FConcertClientPresenceManager::IsJumpToPresenceEnabled(FGuid InEndpointId) const
```

AST · строки 742–769

```
745 Если (InEndpointId == Session->GetSessionClientEndpointId())
747   Возвращает false
751 Если (!GetPerspectiveViewport() || IVREditorModule::Get().GetVRModeBase())
753   Возвращает false
757 Если (const FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId))
759   Объявляет — const TSharedPtr<FConcertClientPresenceDataUpdateEvent> CachedPresenceState = GetCachedPresenceState(*PresenceState);
760   Если (CachedPresenceState.IsValid())
764     Возвращает *GetWorld(/*bIgnorePIE=*/true)->GetPathName() == CachedPresenceState->WorldPath
768 Возвращает false
```

<a id="sym-143841"></a>

## FConcertClientPresenceManager::GetLocationUpdateFrequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 771 · function

```
double FConcertClientPresenceManager::GetLocationUpdateFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 771–774

```
773 Возвращает ConcertClientPresenceManagerUtil::LocationUpdateFrequencySeconds
```

<a id="sym-143842"></a>

## FConcertClientPresenceManager::InitiateJumpToPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 776 · function

```
void FConcertClientPresenceManager::InitiateJumpToPresence(const FGuid & InEndpointId,const FTransform & InTransformOffset)
```

Передаёт управление OnJumpToPresence с аргументами InEndpointId, InTransformOffset. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает OnJumpToPresence(InEndpointId, InTransformOffset)
```

<a id="sym-143843"></a>

## FConcertClientPresenceManager::OnJumpToPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 781 · function

```
void FConcertClientPresenceManager::OnJumpToPresence(FGuid InEndpointId,FTransform InTransformOffset)
```

AST · строки 781–829

```
783 Объявляет — const TSharedPtr<FConcertClientPresenceDataUpdateEvent> OtherClientState = GetCachedPresenceState(InEndpointId);
784 Если (OtherClientState.IsValid())
786   Объявляет — FQuat JumpRotation = InTransformOffset.GetRotation() * OtherClientState->Orientation;
787   Объявляет — FRotator OtherClientRotation(JumpRotation.Rotator());
789   Объявляет — FVector JumpPosition = OtherClientState->Position + InTransformOffset.GetLocation();
792   Если (OtherClientState->PresenceType == EPresenceModeType::VRMode || IVREditorModule::Get().GetVRModeBase())
794     Записывает в OtherClientRotation.Pitch значение 0.0f
795     Записывает в OtherClientRotation.Roll значение 0.0f
798   Если (IsInPIE())
800     Вызывает check(GEditor->PlayWorld)
803     Если (APlayerController* PC = GEditor->PlayWorld->GetFirstPlayerController())
805       Вызывает PC->ClientSetLocation(JumpPosition, OtherClientRotation)
808   Иначе
810     Если (FLevelEditorViewportClient* PerspectiveViewport = GetPerspectiveViewport())
812       Если (UVREditorModeBase* VRMode = IVREditorModule::Get().GetVRModeBase())
814         Объявляет — const FTransform HeadTransform = VRMode->GetHeadTransform();
815         Объявляет — const FTransform RoomTransform = VRMode->GetRoomTransform();
816         Обновляет JumpPosition операцией -= с HeadTransform.GetLocation() - RoomTransform.GetLocation()
817         Обновляет OtherClientRotation.Yaw операцией -= с (HeadTransform.Rotator().Yaw - RoomTransform.Rotator().Yaw)
820       Вызывает PerspectiveViewport->SetViewLocation(JumpPosition)
821       Вызывает PerspectiveViewport->SetViewRotation(OtherClientRotation)
823     Иначе
825       Вызывает UE_LOGF(LogConcert, Log, "Unable to find a perspective viewport to jump presence.")
```

<a id="sym-143844"></a>

## FConcertClientPresenceManager::IsShowHidePresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 831 · function

```
bool FConcertClientPresenceManager::IsShowHidePresenceEnabled(FGuid InEndpointId) const
```

AST · строки 831–841

```
834 Если (InEndpointId == Session->GetSessionClientEndpointId())
836   Возвращает false
839 Объявляет — const FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId);
840 Возвращает PresenceState && IsPIEPresenceEnabled(*PresenceState)
```

<a id="sym-143845"></a>

## FConcertClientPresenceManager::GetShowHidePresenceText

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 843 · function

```
FText FConcertClientPresenceManager::GetShowHidePresenceText(FGuid InEndpointId) const
```

AST · строки 843–848

```
845 Возвращает IsPresenceVisible(InEndpointId) ? FEditorFontGlyphs::Eye : FEditorFontGlyphs::Eye_Slash
```

<a id="sym-143846"></a>

## FConcertClientPresenceManager::GetShowHidePresenceIconStyle

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 850 · function

```
FName FConcertClientPresenceManager::GetShowHidePresenceIconStyle(FGuid InEndpointId) const
```

AST · строки 850–855

```
852 Возвращает IsPresenceVisible(InEndpointId) ? TEXT("Concert.ShowPresence") // Eye open icon. : TEXT("Concert.HidePresence")
```

<a id="sym-143847"></a>

## FConcertClientPresenceManager::GetShowHidePresenceToolTip

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 857 · function

```
FText FConcertClientPresenceManager::GetShowHidePresenceToolTip(FGuid InEndpointId) const
```

AST · строки 857–862

```
859 Возвращает IsPresenceVisible(InEndpointId) ? LOCTEXT("HidePresenceToolTip", "Hide the presence for this client\nHold Ctrl to propagate this visibility change to all connected clients.") : LOCTEXT("ShowPresenceToolTip", "Show the presence for this client\nHold Ctrl to propagate this visibility change to all connected clients.")
```

<a id="sym-143848"></a>

## FConcertClientPresenceManager::OnShowHidePresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 864 · function

```
void FConcertClientPresenceManager::OnShowHidePresence(FGuid InEndpointId)
```

AST · строки 864–868

```
866 Объявляет — const bool bPropagateToAll = FSlateApplication::Get().GetModifierKeys().IsControlDown();
867 Вызывает TogglePresenceVisibility(InEndpointId, bPropagateToAll)
```

<a id="sym-143849"></a>

## FConcertClientPresenceManager::GetPresenceWorldPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 870 · function

```
FString FConcertClientPresenceManager::GetPresenceWorldPath(const FGuid & InEndpointId,EEditorPlayMode & OutEditorPlayMode) const
```

AST · строки 870–910

```
872 Объявляет — FString WorldPath;
873 Записывает в OutEditorPlayMode значение EEditorPlayMode::None
876 Если (InEndpointId == Session->GetSessionClientEndpointId())
878   Если (IsInPIE())
880     Записывает в OutEditorPlayMode значение EEditorPlayMode::PIE
882   Иначе
882     Если (IsInSIE())
884       Записывает в OutEditorPlayMode значение EEditorPlayMode::SIE
891   Если (UWorld* CurrentWorld = GetWorld(/*bIgnorePIE=*/true))
893     Записывает в WorldPath значение CurrentWorld->GetPathName()
896 Иначе
899   Если (const FConcertClientPresenceState* PresenceState = PresenceStateMap.Find(InEndpointId))
901     Объявляет — const TSharedPtr<FConcertClientPresenceDataUpdateEvent> CachedPresenceState = GetCachedPresenceState(*PresenceState);
902     Если (CachedPresenceState.IsValid())
904       Записывает в OutEditorPlayMode значение PresenceState->EditorPlayMode
905       Записывает в WorldPath значение CachedPresenceState->WorldPath.ToString()
909 Возвращает WorldPath
```

<a id="sym-143850"></a>

## FConcertClientDefaultPresenceModeFactory::FConcertClientDefaultPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 912 · function

```
FConcertClientDefaultPresenceModeFactory::FConcertClientDefaultPresenceModeFactory(FConcertClientPresenceManager * InManager)
```

AST · строки 912–923

```
913 Инициализирует — : Manager(InManager) , VRDeviceType(NAME_None) , bShouldResetPresenceMode(true)
918 Вызывает IVREditorModule::Get().OnVREditingModeEnter().AddRaw(this, &FConcertClientDefaultPresenceModeFactory::OnVREditingModeEnter)
919 Вызывает IVREditorModule::Get().OnVREditingModeExit().AddRaw(this, &FConcertClientDefaultPresenceModeFactory::OnVREditingModeExit)
922 Вызывает QueryVRDeviceType()
```

<a id="sym-143851"></a>

## FConcertClientDefaultPresenceModeFactory::~FConcertClientDefaultPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 925 · function

```
FConcertClientDefaultPresenceModeFactory::~FConcertClientDefaultPresenceModeFactory()
```

AST · строки 925–929

```
927 Вызывает IVREditorModule::Get().OnVREditingModeEnter().RemoveAll(this)
928 Вызывает IVREditorModule::Get().OnVREditingModeExit().RemoveAll(this)
```

<a id="sym-143852"></a>

## FConcertClientDefaultPresenceModeFactory::ShouldResetPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 931 · function

```
bool FConcertClientDefaultPresenceModeFactory::ShouldResetPresenceMode() const
```

AST · строки 931–934

```
933 Возвращает bShouldResetPresenceMode
```

<a id="sym-143853"></a>

## FConcertClientDefaultPresenceModeFactory::CreatePresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 936 · function

```
TUniquePtr<IConcertClientBasePresenceMode> FConcertClientDefaultPresenceModeFactory::CreatePresenceMode()
```

AST · строки 936–947

```
938 Записывает в bShouldResetPresenceMode значение false
939 Если (!VRDeviceType.IsNone())
941   Возвращает MakeUnique<FConcertClientVRPresenceMode>(Manager, VRDeviceType)
943 Иначе
945   Возвращает MakeUnique<FConcertClientDesktopPresenceMode>(Manager)
```

<a id="sym-143854"></a>

## FConcertClientDefaultPresenceModeFactory::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 949 · function

```
void FConcertClientDefaultPresenceModeFactory::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 949–952

```
950 Пустое тело функции.
```

<a id="sym-143855"></a>

## FConcertClientDefaultPresenceModeFactory::OnVREditingModeEnter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 954 · function

```
void FConcertClientDefaultPresenceModeFactory::OnVREditingModeEnter()
```

AST · строки 954–958

```
956 Вызывает QueryVRDeviceType()
957 Записывает в bShouldResetPresenceMode значение true
```

<a id="sym-143856"></a>

## FConcertClientDefaultPresenceModeFactory::OnVREditingModeExit

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 960 · function

```
void FConcertClientDefaultPresenceModeFactory::OnVREditingModeExit()
```

AST · строки 960–964

```
962 Записывает в VRDeviceType значение NAME_None
963 Записывает в bShouldResetPresenceMode значение true
```

<a id="sym-143857"></a>

## FConcertClientDefaultPresenceModeFactory::QueryVRDeviceType

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 966 · function

```
void FConcertClientDefaultPresenceModeFactory::QueryVRDeviceType()
```

AST · строки 966–986

```
968 Если (UVREditorModeBase* VRModeBase = IVREditorModule::Get().GetVRModeBase())
970   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
975   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
982 Иначе
984   Записывает в VRDeviceType значение NAME_None
```

<a id="sym-143858"></a>

## FConcertClientPresenceManager::GetLocationUpdateFrequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.cpp, строка 990 · function

```
double FConcertClientPresenceManager::GetLocationUpdateFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

AST · строки 990–993

```
992 Возвращает ConcertClientPresenceManagerUtil::LocationUpdateFrequencySeconds
```

<a id="sym-143859"></a>

## FConcertClientPresenceStateEntry::FConcertClientPresenceStateEntry

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 26 · prototype

```
FConcertClientPresenceStateEntry::FConcertClientPresenceStateEntry(TSharedRef<FConcertClientPresenceEventBase> InPresenceEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143797)

<a id="sym-143860"></a>

## FConcertClientPresenceState::FConcertClientPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 38 · prototype

```
FConcertClientPresenceState::FConcertClientPresenceState()
```

[Разбор связанной реализации](symbols-0144.md#sym-143798)

<a id="sym-143861"></a>

## FConcertClientPresencePersistentState::FConcertClientPresencePersistentState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 68 · prototype

```
FConcertClientPresencePersistentState::FConcertClientPresencePersistentState()
```

[Разбор связанной реализации](symbols-0144.md#sym-143799)

<a id="sym-143862"></a>

## FConcertClientPresenceManager::FConcertClientPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 80 · prototype

```
FConcertClientPresenceManager::FConcertClientPresenceManager(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0144.md#sym-143800)

<a id="sym-143863"></a>

## FConcertClientPresenceManager::~FConcertClientPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 81 · prototype

```
FConcertClientPresenceManager::~FConcertClientPresenceManager()
```

[Разбор связанной реализации](symbols-0144.md#sym-143801)

<a id="sym-143864"></a>

## FConcertClientPresenceManager::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 84 · prototype

```
void FConcertClientPresenceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0144.md#sym-143802)

Комментарий исходника

```
~ FGCObject interfaces
```

<a id="sym-143865"></a>

## FConcertClientPresenceManager::GetReferencerName

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 85 · function

```
FString FConcertClientPresenceManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FConcertClientPresenceManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает TEXT("FConcertClientPresenceManager")
```

<a id="sym-143866"></a>

## FConcertClientPresenceManager::GetAssetContainer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 91 · prototype

```
const class UConcertAssetContainer & FConcertClientPresenceManager::GetAssetContainer() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143803)

Комментарий исходника

```
Gets the container for all the assets of Concert clients.
```

<a id="sym-143867"></a>

## FConcertClientPresenceManager::IsInGame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 94 · prototype

```
bool FConcertClientPresenceManager::IsInGame() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143831)

Комментарий исходника

```
Returns true if current session is in Game (i.e. !GIsEditor)
```

<a id="sym-143868"></a>

## FConcertClientPresenceManager::IsInPIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 97 · prototype

```
bool FConcertClientPresenceManager::IsInPIE() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143832)

Комментарий исходника

```
Returns true if current session is in PIE
```

<a id="sym-143869"></a>

## FConcertClientPresenceManager::IsInSIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 100 · prototype

```
bool FConcertClientPresenceManager::IsInSIE() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143833)

Комментарий исходника

```
Returns true if current session is in SIE
```

<a id="sym-143870"></a>

## FConcertClientPresenceManager::GetWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 107 · prototype

```
UWorld * FConcertClientPresenceManager::GetWorld(bool bIgnorePIE=false) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143811)

Комментарий исходника

```
Get the current world
@param bIgnorePIE if bIgnorePIE is true will still return the editor world even if an PIE world exists.
@return the current world
```

<a id="sym-143871"></a>

## FConcertClientPresenceManager::GetPerspectiveViewport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 110 · prototype

```
FLevelEditorViewportClient * FConcertClientPresenceManager::GetPerspectiveViewport() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143812)

Комментарий исходника

```
Get the active perspective viewport
```

<a id="sym-143872"></a>

## FConcertClientPresenceManager::SetPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 113 · prototype

```
void FConcertClientPresenceManager::SetPresenceModeFactory(TSharedRef<IConcertClientPresenceModeFactory> InFactory)
```

[Разбор связанной реализации](symbols-0144.md#sym-143813)

Комментарий исходника

```
Set the presence mode factory.
```

<a id="sym-143873"></a>

## FConcertClientPresenceManager::SetPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 116 · prototype

```
void FConcertClientPresenceManager::SetPresenceEnabled(const bool bIsEnabled=true)
```

[Разбор связанной реализации](symbols-0144.md#sym-143834)

Комментарий исходника

```
Set whether presence is currently enabled and should be shown (unless hidden by other settings)
```

<a id="sym-143874"></a>

## FConcertClientPresenceManager::SetPresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 119 · prototype

```
void FConcertClientPresenceManager::SetPresenceVisibility(const FString & InDisplayName,bool bVisibility,bool bPropagateToAll=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143835)

Комментарий исходника

```
Set presence visibility by name
```

<a id="sym-143875"></a>

## FConcertClientPresenceManager::SetPresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 122 · prototype

```
void FConcertClientPresenceManager::SetPresenceVisibility(const FGuid & EndpointId,bool bVisibility,bool bPropagateToAll=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143830)

Комментарий исходника

```
Set Presence visibility by client id.
```

<a id="sym-143876"></a>

## FConcertClientPresenceManager::GetPresenceTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 125 · prototype

```
FTransform FConcertClientPresenceManager::GetPresenceTransform(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143836)

Комментарий исходника

```
Get the presence transform
```

<a id="sym-143877"></a>

## FConcertClientPresenceManager::InitiateJumpToPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 128 · prototype

```
void FConcertClientPresenceManager::InitiateJumpToPresence(const FGuid & InEndpointId,const FTransform & InTransformOffset=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0144.md#sym-143842)

Комментарий исходника

```
Jump (teleport) to another presence
```

<a id="sym-143878"></a>

## FConcertClientPresenceManager::GetLocationUpdateFrequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 131 · prototype

```
double FConcertClientPresenceManager::GetLocationUpdateFrequency()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0144.md#sym-143841) · [вариант 2](symbols-0144.md#sym-143858)

Комментарий исходника

```
Get location update frequency
```

<a id="sym-143879"></a>

## FConcertClientPresenceManager::GetPresenceWorldPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 144 · prototype

```
FString FConcertClientPresenceManager::GetPresenceWorldPath(const FGuid & InEndpointId,EEditorPlayMode & OutEditorPlayMode) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143849)

Комментарий исходника

```
Returns the path to the UWorld object opened in the editor of the specified client endpoint.
The information may be unavailable if the client was disconnected, the information hasn't replicated yet
or the code was not compiled as part of the UE Editor. This function always returns the editor context world
path, never the PIE/SIE context world path (which contains a UEDPIE_%d_ decoration embedded) even if the user
is in PIE or SIE. For example, the PIE/SIE context world path would look like '/Game/UEDPIE_10_FooMap.FooMap'
while the editor context world returned by this function looks like '/Game/FooMap.FooMap'.
@param[in] EndpointId The end point of a clients connected to the session (local or remote).
@param[out] OutEditorPlayMode Indicates if the client corresponding to the end point is in PIE, SIE or simply editing.
@return The path to the world being opened in the specified end point editor or an empty string if the information is not available.
```

<a id="sym-143880"></a>

## FConcertClientPresenceManager::GetPresenceClientActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 151 · prototype

```
void FConcertClientPresenceManager::GetPresenceClientActions(const FConcertSessionClientInfo & InClientInfo,TArray<FConcertActionDefinition> & OutActions)
```

[Разбор связанной реализации](symbols-0144.md#sym-143839)

Комментарий исходника

```
Returns presence action specific that can be performed with the specified client, like jumping to this client presence.
@param InClientInfo The client for which the actions must be defined.
@param OutActions The available action for this client.
```

<a id="sym-143881"></a>

## FConcertClientPresenceManager::Register

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 156 · prototype

```
void FConcertClientPresenceManager::Register()
```

[Разбор связанной реализации](symbols-0144.md#sym-143809)

Комментарий исходника

```
Register event and delegate handlers
```

<a id="sym-143882"></a>

## FConcertClientPresenceManager::Unregister

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 159 · prototype

```
void FConcertClientPresenceManager::Unregister()
```

[Разбор связанной реализации](symbols-0144.md#sym-143810)

Комментарий исходника

```
Unregister event and delegate handlers
```

<a id="sym-143883"></a>

## FConcertClientPresenceManager::IsPresenceVisible

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 162 · prototype

```
bool FConcertClientPresenceManager::IsPresenceVisible(const FConcertClientPresenceState & InPresenceState) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143804)

Комментарий исходника

```
Is presence visible for the given state?
```

<a id="sym-143884"></a>

## FConcertClientPresenceManager::IsPIEPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 165 · prototype

```
bool FConcertClientPresenceManager::IsPIEPresenceEnabled(const FConcertClientPresenceState & InPresenceState) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143806)

Комментарий исходника

```
Return if PIE presence is potentially visible for a state.
```

<a id="sym-143885"></a>

## FConcertClientPresenceManager::IsPresenceVisible

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 168 · prototype

```
bool FConcertClientPresenceManager::IsPresenceVisible(const FGuid & InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143805)

Комментарий исходника

```
Is presence visible for the given endpoint id?
```

<a id="sym-143886"></a>

## FConcertClientPresenceManager::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 171 · prototype

```
void FConcertClientPresenceManager::OnEndFrame()
```

[Разбор связанной реализации](symbols-0144.md#sym-143814)

Комментарий исходника

```
Handles end-of-frame updates
```

<a id="sym-143887"></a>

## FConcertClientPresenceManager::SynchronizePresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 174 · prototype

```
void FConcertClientPresenceManager::SynchronizePresenceState()
```

[Разбор связанной реализации](symbols-0144.md#sym-143817)

Комментарий исходника

```
Synchronize presence state
```

<a id="sym-143888"></a>

## FConcertClientPresenceManager::GetCachedPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 177 · prototype

```
const TSharedPtr<FConcertClientPresenceDataUpdateEvent> FConcertClientPresenceManager::GetCachedPresenceState(const FConcertClientPresenceState & InPresenceState) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143815)

Комментарий исходника

```
Get cached presence state for given endpoint id
```

<a id="sym-143889"></a>

## FConcertClientPresenceManager::GetCachedPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 180 · prototype

```
const TSharedPtr<FConcertClientPresenceDataUpdateEvent> FConcertClientPresenceManager::GetCachedPresenceState(const FGuid & InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143816)

Комментарий исходника

```
Get cached presence state for given endpoint id
```

<a id="sym-143890"></a>

## FConcertClientPresenceManager::UpdatePresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 184 · prototype

```
void FConcertClientPresenceManager::UpdatePresence(AConcertClientPresenceActor * InPresenceActor,const PresenceUpdateEventType & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143807)

Комментарий исходника

```
Update existing presence with event data
```

<a id="sym-143891"></a>

## FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 188 · prototype

```
void FConcertClientPresenceManager::HandleConcertClientPresenceUpdateEvent(const FConcertSessionContext & InSessionContext,const PresenceUpdateEventType & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143808)

Комментарий исходника

```
Handle a presence data update from another client session
```

<a id="sym-143892"></a>

## FConcertClientPresenceManager::HandleConcertClientPresenceVisibilityUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 191 · prototype

```
void FConcertClientPresenceManager::HandleConcertClientPresenceVisibilityUpdateEvent(const FConcertSessionContext & InSessionContext,const FConcertClientPresenceVisibilityUpdateEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143824)

Комментарий исходника

```
Handle a presence visibility update from another client session
```

<a id="sym-143893"></a>

## FConcertClientPresenceManager::ShouldProcessPresenceEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 194 · prototype

```
bool FConcertClientPresenceManager::ShouldProcessPresenceEvent(const FConcertSessionContext & InSessionContext,const UStruct * InEventType,const FConcertClientPresenceEventBase & InEvent) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143818)

Комментарий исходника

```
Returns true if presence event was not received out-of-order
```

<a id="sym-143894"></a>

## FConcertClientPresenceManager::CreatePresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 197 · prototype

```
AConcertClientPresenceActor * FConcertClientPresenceManager::CreatePresenceActor(const FConcertClientInfo & InClientInfo,FName VRDevice)
```

[Разбор связанной реализации](symbols-0144.md#sym-143819)

Комментарий исходника

```
Create a new presence actor
```

<a id="sym-143895"></a>

## FConcertClientPresenceManager::SpawnPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 200 · prototype

```
AConcertClientPresenceActor * FConcertClientPresenceManager::SpawnPresenceActor(const FConcertClientInfo & InClientInfo,FName VRDevice)
```

[Разбор связанной реализации](symbols-0144.md#sym-143820)

Комментарий исходника

```
Spawn a presence actor
```

<a id="sym-143896"></a>

## FConcertClientPresenceManager::ClearPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 203 · prototype

```
void FConcertClientPresenceManager::ClearPresenceActor(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0144.md#sym-143821)

Комментарий исходника

```
Clear presence
```

<a id="sym-143897"></a>

## FConcertClientPresenceManager::DestroyPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 206 · prototype

```
void FConcertClientPresenceManager::DestroyPresenceActor(TWeakObjectPtr<AConcertClientPresenceActor> PresenceActor)
```

[Разбор связанной реализации](symbols-0144.md#sym-143822)

Комментарий исходника

```
Destroy a presence
```

<a id="sym-143898"></a>

## FConcertClientPresenceManager::ClearAllPresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 209 · prototype

```
void FConcertClientPresenceManager::ClearAllPresenceState()
```

[Разбор связанной реализации](symbols-0144.md#sym-143823)

Комментарий исходника

```
Clear all presence
```

<a id="sym-143899"></a>

## FConcertClientPresenceManager::HandleConcertPlaySessionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 212 · prototype

```
void FConcertClientPresenceManager::HandleConcertPlaySessionEvent(const FConcertSessionContext & InSessionContext,const FConcertPlaySessionEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143825)

Комментарий исходника

```
Handle a play session update from another client session
```

<a id="sym-143900"></a>

## FConcertClientPresenceManager::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 215 · prototype

```
void FConcertClientPresenceManager::OnSessionClientChanged(IConcertClientSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

[Разбор связанной реализации](symbols-0144.md#sym-143826)

Комментарий исходника

```
Handle a client session disconnect
```

<a id="sym-143901"></a>

## FConcertClientPresenceManager::SendPresenceInVREvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 218 · prototype

```
void FConcertClientPresenceManager::SendPresenceInVREvent(const FGuid * InEndpointId=nullptr)
```

[Разбор связанной реализации](symbols-0144.md#sym-143827)

Комментарий исходника

```
Notifies other clients to update avatar for this client
```

<a id="sym-143902"></a>

## FConcertClientPresenceManager::HandleConcertClientPresenceInVREvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 221 · prototype

```
void FConcertClientPresenceManager::HandleConcertClientPresenceInVREvent(const FConcertSessionContext & InSessionContext,const FConcertClientPresenceInVREvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143828)

Комментарий исходника

```
Handle a presence in VR update from another client session
```

<a id="sym-143903"></a>

## FConcertClientPresenceManager::UpdatePresenceAvatar

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 224 · prototype

```
void FConcertClientPresenceManager::UpdatePresenceAvatar(const FGuid & InEndpointId,FName VRDevice)
```

[Разбор связанной реализации](symbols-0144.md#sym-143829)

Комментарий исходника

```
Updates presence avatar for remote client by invalidating current presence actor
```

<a id="sym-143904"></a>

## FConcertClientPresenceManager::TogglePresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 227 · prototype

```
void FConcertClientPresenceManager::TogglePresenceVisibility(const FGuid & InEndpointId,bool bPropagateToAll=false)
```

[Разбор связанной реализации](symbols-0144.md#sym-143837)

Комментарий исходника

```
Toggle presence visibility
```

<a id="sym-143905"></a>

## FConcertClientPresenceManager::EnsurePresenceState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 230 · prototype

```
FConcertClientPresenceState & FConcertClientPresenceManager::EnsurePresenceState(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0144.md#sym-143838)

Комментарий исходника

```
Ensure presence state info for client session
```

<a id="sym-143906"></a>

## FConcertClientPresenceManager::IsJumpToPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 233 · prototype

```
bool FConcertClientPresenceManager::IsJumpToPresenceEnabled(FGuid InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143840)

Комментарий исходника

```
Is the jump-to button enabled for the given endpoint?
```

<a id="sym-143907"></a>

## FConcertClientPresenceManager::OnJumpToPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 236 · prototype

```
void FConcertClientPresenceManager::OnJumpToPresence(FGuid InEndpointId,FTransform InTransformOffset)
```

[Разбор связанной реализации](symbols-0144.md#sym-143843)

Комментарий исходника

```
Handle the show/hide button being clicked for the given endpoint
```

<a id="sym-143908"></a>

## FConcertClientPresenceManager::IsShowHidePresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 239 · prototype

```
bool FConcertClientPresenceManager::IsShowHidePresenceEnabled(FGuid InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143844)

Комментарий исходника

```
Is the show/hide button enabled for the given endpoint?
```

<a id="sym-143909"></a>

## FConcertClientPresenceManager::GetShowHidePresenceText

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 242 · prototype

```
FText FConcertClientPresenceManager::GetShowHidePresenceText(FGuid InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143845)

Комментарий исходника

```
Get the correct show/hide text for the given endpoint
```

<a id="sym-143910"></a>

## FConcertClientPresenceManager::GetShowHidePresenceIconStyle

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 245 · prototype

```
FName FConcertClientPresenceManager::GetShowHidePresenceIconStyle(FGuid InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143846)

Комментарий исходника

```
Get the correct show/hide icon style for the given endpoint
```

<a id="sym-143911"></a>

## FConcertClientPresenceManager::GetShowHidePresenceToolTip

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 248 · prototype

```
FText FConcertClientPresenceManager::GetShowHidePresenceToolTip(FGuid InEndpointId) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143847)

Комментарий исходника

```
Get the correct show/hide tooltip for the given endpoint
```

<a id="sym-143912"></a>

## FConcertClientPresenceManager::OnShowHidePresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 251 · prototype

```
void FConcertClientPresenceManager::OnShowHidePresence(FGuid InEndpointId)
```

[Разбор связанной реализации](symbols-0144.md#sym-143848)

Комментарий исходника

```
Handle the show/hide button being clicked for the given endpoint
```

<a id="sym-143913"></a>

## FConcertClientDefaultPresenceModeFactory::FConcertClientDefaultPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 293 · prototype

```
FConcertClientDefaultPresenceModeFactory::FConcertClientDefaultPresenceModeFactory(FConcertClientPresenceManager * InManager)
```

[Разбор связанной реализации](symbols-0144.md#sym-143850)

<a id="sym-143914"></a>

## FConcertClientDefaultPresenceModeFactory::~FConcertClientDefaultPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 294 · prototype

```
FConcertClientDefaultPresenceModeFactory::~FConcertClientDefaultPresenceModeFactory()
```

[Разбор связанной реализации](symbols-0144.md#sym-143851)

<a id="sym-143915"></a>

## FConcertClientDefaultPresenceModeFactory::ShouldResetPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 296 · prototype

```
bool FConcertClientDefaultPresenceModeFactory::ShouldResetPresenceMode() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143852)

<a id="sym-143916"></a>

## FConcertClientDefaultPresenceModeFactory::CreatePresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 297 · prototype

```
TUniquePtr<IConcertClientBasePresenceMode> FConcertClientDefaultPresenceModeFactory::CreatePresenceMode()
```

[Разбор связанной реализации](symbols-0144.md#sym-143853)

<a id="sym-143917"></a>

## FConcertClientDefaultPresenceModeFactory::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 298 · prototype

```
void FConcertClientDefaultPresenceModeFactory::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0144.md#sym-143854)

<a id="sym-143918"></a>

## FConcertClientDefaultPresenceModeFactory::OnVREditingModeEnter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 301 · prototype

```
void FConcertClientDefaultPresenceModeFactory::OnVREditingModeEnter()
```

[Разбор связанной реализации](symbols-0144.md#sym-143855)

Комментарий исходника

```
Handle entering VR
```

<a id="sym-143919"></a>

## FConcertClientDefaultPresenceModeFactory::OnVREditingModeExit

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 304 · prototype

```
void FConcertClientDefaultPresenceModeFactory::OnVREditingModeExit()
```

[Разбор связанной реализации](symbols-0144.md#sym-143856)

Комментарий исходника

```
Handle exiting VR
```

<a id="sym-143920"></a>

## FConcertClientDefaultPresenceModeFactory::QueryVRDeviceType

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 307 · prototype

```
void FConcertClientDefaultPresenceModeFactory::QueryVRDeviceType()
```

[Разбор связанной реализации](symbols-0144.md#sym-143857)

Комментарий исходника

```
Determine new value for VRDeviceType based on current mode
```

<a id="sym-143921"></a>

## FConcertClientPresenceManager::GetLocationUpdateFrequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceManager.h, строка 324 · prototype

```
double FConcertClientPresenceManager::GetLocationUpdateFrequency()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0144.md#sym-143841) · [вариант 2](symbols-0144.md#sym-143858)

<a id="sym-143922"></a>

## FConcertClientBasePresenceMode::SetUpdateIndex

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 39 · function

```
void FConcertClientBasePresenceMode::SetUpdateIndex(IConcertClientSession & Session,const FName & InEventName,FConcertClientPresenceEventBase & OutEvent)
```

AST · строки 39–54

```
41 Объявляет — const FName EventId = *FString::Printf(TEXT("PresenceManager.%s.EndpointId:%s"), *InEventName.ToString(), *Session.GetSessionClientEndpointId().ToString());
43 Записывает в OutEvent.TransactionUpdateIndex значение 0
45 Если (uint32* PresenceUpdateIndexPtr = Session.GetScratchpad()->GetValue<uint32>(EventId))
47   Объявляет — uint32& PresenceUpdateIndex = *PresenceUpdateIndexPtr;
48   Записывает в OutEvent.TransactionUpdateIndex значение PresenceUpdateIndex++
50 Иначе
52   Вызывает Session.GetScratchpad()->SetValue<uint32>(EventId, OutEvent.TransactionUpdateIndex)
```

<a id="sym-143923"></a>

## FConcertClientBasePresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 56 · function

```
void FConcertClientBasePresenceMode::SendEvents(IConcertClientSession & Session)
```

AST · строки 56–81

```
58 Вызывает check(ParentManager)
60 Объявляет — UWorld* World = ParentManager->GetWorld();
61 Если (!World)
63   Завершает вызов без значения
66 Объявляет — const FTransform PresenceHeadTransform = GetTransform();
68 Объявляет — EEditorPlayMode EditorPlayModePlaceholder;
69 Объявляет — FConcertClientPresenceDataUpdateEvent PresenceDataUpdatedEvent;
70 Записывает в PresenceDataUpdatedEvent.WorldPath значение *ParentManager->GetPresenceWorldPath(Session.GetSessionClientEndpointId(), EditorPlayModePlaceholder)
71 Записывает в PresenceDataUpdatedEvent.Position значение PresenceHeadTransform.GetLocation()
72 Записывает в PresenceDataUpdatedEvent.Orientation значение PresenceHeadTransform.GetRotation()
73 Если (!ParentManager->IsInPIE() && IVREditorModule::Get().GetVRModeBase())
75   Записывает в PresenceDataUpdatedEvent.PresenceType значение EPresenceModeType::VRMode
78 Вызывает SetUpdateIndex(Session, FConcertClientPresenceDataUpdateEvent::StaticStruct()->GetFName(), PresenceDataUpdatedEvent)
80 Вызывает Session.SendCustomEvent(PresenceDataUpdatedEvent, Session.GetSessionClientEndpointIds(), EConcertMessageFlags::None)
```

<a id="sym-143924"></a>

## FConcertClientBasePresenceMode::GetTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 83 · function

```
FTransform FConcertClientBasePresenceMode::GetTransform()
```

AST · строки 83–118

```
85 Вызывает check(ParentManager)
87 Объявляет — FTransform NewHeadTransform = FTransform::Identity;
89 Если (ParentManager->IsInPIE())
91   Вызывает check(GEditor->PlayWorld)
94   Если (APlayerController* PC = GEditor->PlayWorld->GetFirstPlayerController())
96     Объявляет — FVector PCLocation = FVector::ZeroVector;
97     Объявляет — FRotator PCRotation = FRotator::ZeroRotator;
98     Вызывает PC->GetPlayerViewPoint(PCLocation, PCRotation)
99     Записывает в NewHeadTransform значение FTransform(PCRotation, PCLocation)
102 Иначе
102   Если (UVREditorModeBase* VRMode = IVREditorModule::Get().GetVRModeBase())
104     Записывает в NewHeadTransform значение VRMode->GetHeadTransform()
106   Иначе
106     Если (FLevelEditorViewportClient* PerspectiveViewport = ParentManager->GetPerspectiveViewport())
109       Записывает в NewHeadTransform значение FTransform(PerspectiveViewport->GetViewRotation(), PerspectiveViewport->GetViewLocation())
111     Иначе
113       Записывает в NewHeadTransform значение LastHeadTransform
116 Записывает в LastHeadTransform значение NewHeadTransform
117 Возвращает LastHeadTransform
```

<a id="sym-143925"></a>

## FConcertClientDesktopPresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 120 · function

```
void FConcertClientDesktopPresenceMode::SendEvents(IConcertClientSession & Session)
```

AST · строки 120–202

```
122 Вызывает FConcertClientBasePresenceMode::SendEvents(Session)
125 Если (!ParentManager->IsInPIE() && !IVREditorModule::Get().GetVRModeBase())
127   Объявляет — FLevelEditorViewportClient* ActiveViewportClient = ParentManager->GetPerspectiveViewport();
128   Если (ActiveViewportClient && ActiveViewportClient->Viewport && ActiveViewportClient->Viewport->GetSizeXY().GetMin() > 0)
130     Объявляет — FIntPoint CurrentCursorLocation;
131     Вызывает ActiveViewportClient->Viewport->GetMousePos(CurrentCursorLocation)
133     Если (CurrentCursorLocation != CachedDesktopCursorLocation)
135       Записывает в CachedDesktopCursorLocation значение CurrentCursorLocation
137       Объявляет — FConcertClientDesktopPresenceUpdateEvent Event;
138       Записывает в Event.bMovingCamera значение false
139       Объявляет — FViewportCursorLocation CursorWorldLocation = ActiveViewportClient->GetCursorWorldLocationFromMousePos();
140       Объявляет — FVector LineCheckStart = CursorWorldLocation.GetOrigin();
141       Объявляет — FVector LineCheckEnd = CursorWorldLocation.GetOrigin() + CursorWorldLocation.GetDirection() * HALF_WORLD_MAX;
143       Записывает в Event.TraceStart значение LineCheckStart
144       Записывает в Event.TraceEnd значение LineCheckEnd
147       Если (ActiveViewportClient->IsMovingCamera())
149         Записывает в Event.TraceEnd значение GEditor->ClickLocation
150         Записывает в Event.bMovingCamera значение true
152       Иначе
152         Если (!ActiveViewportClient->IsTracking())
154           Объявляет — FVector HitProxyTrace = LineCheckEnd;
155           Объявляет — FVector LineTrace = LineCheckEnd;
156           Объявляет — HHitProxy* Proxy = ActiveViewportClient->Viewport->GetHitProxy(CursorWorldLocation.GetCursorPos().X, CursorWorldLocation.GetCursorPos().Y);
157           Объявляет — HActor* ActorProxy = HitProxyCast<HActor>(Proxy);
158           Если (ActorProxy && ActorProxy->Actor)
160             Объявляет — FVector Normal = (LineCheckEnd - LineCheckStart).GetSafeNormal();
162             Объявляет — FVector ActorLocation = ActorProxy->Actor->GetActorLocation();
163             Объявляет — FVector IntersectPoint = FMath::LinePlaneIntersection(LineCheckStart, LineCheckEnd, ActorLocation, Normal);
164             Записывает в HitProxyTrace значение IntersectPoint
168           Объявляет — FHitResult Result;
169           Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(DestopPresenceCursorTrace), true);
170           Объявляет — bool bSuccess = ActiveViewportClient->GetWorld()->LineTraceSingleByChannel(Result, LineCheckStart, LineCheckEnd, ECC_Visibility, TraceParams);
171           Если (bSuccess)
173             Записывает в LineTrace значение Result.ImpactPoint
178           Если ((ActorProxy && Result.GetHitObjectHandle() == ActorProxy->Actor) || FVector::DistSquared(LineCheckStart, LineTrace) < FVector::DistSquared(LineCheckStart, HitProxyTrace))
180             Записывает в Event.TraceEnd значение LineTrace
182           Иначе
186             Записывает в Event.TraceEnd значение LineTrace
190         Иначе
193           Записывает в Event.TraceEnd значение ActiveViewportClient->GetModeTools()->PivotLocation
196       Вызывает SetUpdateIndex(Session, FConcertClientDesktopPresenceUpdateEvent::StaticStruct()->GetFName(), Event)
198       Вызывает Session.SendCustomEvent(Event, Session.GetSessionClientEndpointIds(), EConcertMessageFlags::None)
```

<a id="sym-143926"></a>

## FConcertClientVRPresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 204 · function

```
void FConcertClientVRPresenceMode::SendEvents(IConcertClientSession & Session)
```

AST · строки 204–280

```
206 Вызывает check(ParentManager)
208 Вызывает FConcertClientBasePresenceMode::SendEvents(Session)
210 Объявляет — UWorld* World = ParentManager->GetWorld();
211 Если (!World)
213   Завершает вызов без значения
217 Если (ParentManager->IsInPIE() || IVREditorModule::Get().GetVRModeBase())
219   Объявляет — const FTransform PresenceRoomTransform = GetRoomTransform();
222   Объявляет — int32 PlayerIndex = 0;
223   Если (ParentManager->IsInPIE())
225     Вызывает check(GEditor->PlayWorld)
226     Если (ULocalPlayer* LocalPlayer = GEditor->PlayWorld->GetFirstLocalPlayerFromController())
228       Записывает в PlayerIndex значение LocalPlayer->GetControllerId()
233   Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
234   Объявляет — auto GetControllerTransform = [PlayerIndex, World, PresenceRoomTransform, &MotionControllers](const FName MotionSource) -> FTransform { FTransform MotionControllerToWorld = FTransform::Identity; for (IMotionController* MotionController : MotionControllers) { FRotator MotionControllerOrientation; FVector MotionControllerPosition; if (MotionController && MotionController->GetControllerOrientationAndPosition(PlayerIndex, MotionSource, MotionControllerOrientation, MotionControllerPosition, World->GetWorldSettings()->WorldToMeters)) { MotionControllerToWorld = FTransform(MotionControllerOrientation, MotionControllerPosition) * PresenceRoomTransform; break; } } return MotionControllerToWorld; };
250   Объявляет — FTransform LeftMotionControllerTransform = GetControllerTransform(IMotionController::LeftHandSourceId);
251   Объявляет — FTransform RightMotionControllerTransform = GetControllerTransform(IMotionController::RightHandSourceId);
253   Объявляет — FConcertClientVRPresenceUpdateEvent Event;
254   Записывает в Event.LeftMotionControllerOrientation значение LeftMotionControllerTransform.GetRotation()
255   Записывает в Event.LeftMotionControllerPosition значение LeftMotionControllerTransform.GetLocation()
256   Записывает в Event.RightMotionControllerOrientation значение RightMotionControllerTransform.GetRotation()
257   Записывает в Event.RightMotionControllerPosition значение RightMotionControllerTransform.GetLocation()
260   Если (UVREditorModeBase* VRMode = IVREditorModule::Get().GetVRModeBase())
262     Цикл — for (int32 HandIndex = 0; HandIndex < 2; ++HandIndex)
264       Объявляет — const EControllerHand Hand = (HandIndex == 0) ? EControllerHand::Left : EControllerHand::Right;
268       Объявляет — FVector LaserStart, LaserEnd;
269       Если (VRMode->GetLaserForHand(Hand, LaserStart, LaserEnd))
271         Записывает в Event.Lasers[HandIndex] значение FConcertLaserData(LaserStart, LaserEnd)
276   Вызывает SetUpdateIndex(Session, FConcertClientDesktopPresenceUpdateEvent::StaticStruct()->GetFName(), Event)
278   Вызывает Session.SendCustomEvent(Event, Session.GetSessionClientEndpointIds(), EConcertMessageFlags::None)
```

<a id="sym-143927"></a>

## FConcertClientVRPresenceMode::SendEvents::__anon8b8a64560102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 235 · function

```
FTransform FConcertClientVRPresenceMode::SendEvents::__anon8b8a64560102(const FName MotionSource)
```

Лямбда AST · строки 235–248

```
234 Захват лямбды — [PlayerIndex, World, PresenceRoomTransform, &MotionControllers]
236 Объявляет — FTransform MotionControllerToWorld = FTransform::Identity;
237 Перебор — for (IMotionController* MotionController : MotionControllers)
239   Объявляет — FRotator MotionControllerOrientation;
240   Объявляет — FVector MotionControllerPosition;
241   Если (MotionController && MotionController->GetControllerOrientationAndPosition(PlayerIndex, MotionSource, MotionControllerOrientation, MotionControllerPosition, World->GetWorldSettings()->WorldToMeters))
243     Записывает в MotionControllerToWorld значение FTransform(MotionControllerOrientation, MotionControllerPosition) * PresenceRoomTransform
244     Выходит из ближайшего цикла или switch — break;
247 Возвращает MotionControllerToWorld
```

<a id="sym-143928"></a>

## FConcertClientVRPresenceMode::GetRoomTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.cpp, строка 282 · function

```
FTransform FConcertClientVRPresenceMode::GetRoomTransform()
```

AST · строки 282–314

```
284 Вызывает check(ParentManager)
286 Объявляет — FTransform NewRoomTransform = FTransform::Identity;
288 Если (ParentManager->IsInPIE())
290   Вызывает check(GEditor->PlayWorld)
293   Если (APlayerController* PC = GEditor->PlayWorld->GetFirstPlayerController())
295     Записывает в NewRoomTransform значение FTransform(PC->GetPawn()->GetActorRotation(), PC->GetPawn()->GetActorLocation())
298 Иначе
298   Если (UVREditorModeBase* VRMode = IVREditorModule::Get().GetVRModeBase())
300     Записывает в NewRoomTransform значение VRMode->GetRoomTransform()
302   Иначе
302     Если (FLevelEditorViewportClient* PerspectiveViewport = ParentManager->GetPerspectiveViewport())
305       Записывает в NewRoomTransform значение FTransform(PerspectiveViewport->GetViewRotation(), PerspectiveViewport->GetViewLocation())
307     Иначе
309       Записывает в NewRoomTransform значение LastRoomTransform
312 Записывает в LastRoomTransform значение NewRoomTransform
313 Возвращает LastRoomTransform
```

<a id="sym-143929"></a>

## FConcertClientBasePresenceMode::FConcertClientBasePresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 24 · function

```
FConcertClientBasePresenceMode::FConcertClientBasePresenceMode(class FConcertClientPresenceManager * InManager,FName InVRDeviceType)
```

AST · строки 24–28

```
25 Инициализирует — : LastHeadTransform(FTransform::Identity) , ParentManager(InManager) , VRDeviceType(InVRDeviceType)
28 Пустое тело функции.
```

<a id="sym-143930"></a>

## FConcertClientBasePresenceMode::~FConcertClientBasePresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 29 · prototype

```
FConcertClientBasePresenceMode::~FConcertClientBasePresenceMode()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143931"></a>

## FConcertClientBasePresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 32 · prototype

```
void FConcertClientBasePresenceMode::SendEvents(IConcertClientSession & Session)
```

[Разбор связанной реализации](symbols-0144.md#sym-143923)

Комментарий исходника

```
IConcertClientBasePresenceMode implementation
```

<a id="sym-143932"></a>

## FConcertClientBasePresenceMode::GetTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 33 · prototype

```
FTransform FConcertClientBasePresenceMode::GetTransform()
```

[Разбор связанной реализации](symbols-0144.md#sym-143924)

<a id="sym-143933"></a>

## FConcertClientBasePresenceMode::GetVRDeviceType

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 34 · function

```
FName FConcertClientBasePresenceMode::GetVRDeviceType() const
```

AST · строки 34–37

```
36 Возвращает VRDeviceType
```

<a id="sym-143934"></a>

## FConcertClientBasePresenceMode::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 38 · function

```
void FConcertClientBasePresenceMode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-143935"></a>

## FConcertClientBasePresenceMode::SetUpdateIndex

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 42 · prototype

```
void FConcertClientBasePresenceMode::SetUpdateIndex(IConcertClientSession & Session,const FName & InEventName,FConcertClientPresenceEventBase & OutEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143922)

Комментарий исходника

```
Set event update index on an event, used for out-of-order event handling
```

<a id="sym-143936"></a>

## FConcertClientBasePresenceMode::GetManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 44 · function

```
class:FConcertClientPresenceManager * FConcertClientBasePresenceMode::GetManager() const
```

AST · строки 44–47

```
46 Возвращает ParentManager
```

<a id="sym-143937"></a>

## FConcertClientDesktopPresenceMode::FConcertClientDesktopPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 62 · function

```
FConcertClientDesktopPresenceMode::FConcertClientDesktopPresenceMode(class FConcertClientPresenceManager * InManager)
```

AST · строки 62–63

```
63 Инициализирует — : FConcertClientBasePresenceMode(InManager, NAME_None)
63 Пустое тело функции.
```

<a id="sym-143938"></a>

## FConcertClientDesktopPresenceMode::~FConcertClientDesktopPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 64 · prototype

```
FConcertClientDesktopPresenceMode::~FConcertClientDesktopPresenceMode()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143939"></a>

## FConcertClientDesktopPresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 67 · prototype

```
void FConcertClientDesktopPresenceMode::SendEvents(IConcertClientSession & Session)
```

[Разбор связанной реализации](symbols-0144.md#sym-143925)

Комментарий исходника

```
Send events for this presence mode
```

<a id="sym-143940"></a>

## FConcertClientVRPresenceMode::FConcertClientVRPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 77 · function

```
FConcertClientVRPresenceMode::FConcertClientVRPresenceMode(class FConcertClientPresenceManager * InManager,FName InVRDeviceType)
```

AST · строки 77–79

```
78 Инициализирует — : FConcertClientBasePresenceMode(InManager, MoveTemp(InVRDeviceType)) , LastRoomTransform(FTransform::Identity)
79 Пустое тело функции.
```

<a id="sym-143941"></a>

## FConcertClientVRPresenceMode::~FConcertClientVRPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 80 · prototype

```
FConcertClientVRPresenceMode::~FConcertClientVRPresenceMode()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-143942"></a>

## FConcertClientVRPresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 83 · prototype

```
void FConcertClientVRPresenceMode::SendEvents(IConcertClientSession & Session)
```

[Разбор связанной реализации](symbols-0144.md#sym-143926)

Комментарий исходника

```
Send events for this presence mode
```

<a id="sym-143943"></a>

## FConcertClientVRPresenceMode::GetRoomTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientPresenceMode.h, строка 87 · prototype

```
FTransform FConcertClientVRPresenceMode::GetRoomTransform()
```

[Разбор связанной реализации](symbols-0144.md#sym-143928)

Комментарий исходника

```
Get the current room transformation
```

<a id="sym-143944"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogConcertSequencerSync,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-143945"></a>

## FConcertClientSequencerStateEventPacer::ShouldIncludeMessageForSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 91 · function

```
bool FConcertClientSequencerStateEventPacer::ShouldIncludeMessageForSend(FConcertClientSequencerManager::EPlaybackMode Mode)
```

AST · строки 91–98

```
93 Если (CVarEnableUndefinedSequencerMessages.GetValueOnAnyThread() == 0 && Mode == FConcertClientSequencerManager::EPlaybackMode::Undefined)
95   Возвращает false
97 Возвращает true
```

<a id="sym-143946"></a>

## FConcertClientSequencerStateEventPacer::Reset

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 100 · function

```
void FConcertClientSequencerStateEventPacer::Reset()
```

AST · строки 100–104

```
102 Записывает в bIsFirstEvent значение true
103 Вызывает CurrentStateEvent.Reset()
```

<a id="sym-143947"></a>

## FConcertClientSequencerStateEventPacer::AddStateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 106 · function

```
void FConcertClientSequencerStateEventPacer::AddStateEvent(TSharedPtr<IConcertClientSession> & Session,FConcertSequencerStateEvent InEvent,FConcertClientSequencerManager::EPlaybackMode Mode)
```

AST · строки 106–122

```
108 Если (!ShouldIncludeMessageForSend(Mode))
110   Завершает вызов без значения
113 Объявляет — bool bShouldForceSend = bIsFirstEvent || !IsPacingEnabled();
114 Если (!bShouldForceSend && InEvent.State.bLoopMode && CurrentStateEvent)
117   Записывает в bShouldForceSend значение InEvent.State.Time.AsSeconds() < CurrentStateEvent->State.Time.AsSeconds()
119 Вызывает CheckForContinuationOfPlay(InEvent)
120 Записывает в CurrentStateEvent значение MoveTemp(InEvent)
121 Вызывает Tick(Session, bShouldForceSend)
```

<a id="sym-143948"></a>

## FConcertClientSequencerStateEventPacer::CheckForContinuationOfPlay

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 124 · function

```
void FConcertClientSequencerStateEventPacer::CheckForContinuationOfPlay(const FConcertSequencerStateEvent & InEvent)
```

AST · строки 124–136

```
126 Если (CurrentStateEvent)
128   Объявляет — const FConcertSequencerState& Current = CurrentStateEvent->State;
129   Объявляет — const FConcertSequencerState& Updated = InEvent.State;
130   Записывает в bIsAContinuationOfPlay значение Current.PlayerStatus == EConcertMovieScenePlayerStatus::Playing && Updated.PlayerStatus == EConcertMovieScenePlayerStatus::Playing && Updated.PlaybackRange == Current.PlaybackRange && Updated.PlaybackSpeed == Current.PlaybackSpeed && Updated.SequenceObjectPath == Current.SequenceObjectPath
```

<a id="sym-143949"></a>

## FConcertClientSequencerStateEventPacer::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 138 · function

```
void FConcertClientSequencerStateEventPacer::Tick(TSharedPtr<IConcertClientSession> & Session,bool bForceSend=false)
```

AST · строки 138–158

```
140 Если (CurrentStateEvent)
142   Объявляет — double CurrentTime = FPlatformTime::Seconds();
143   Объявляет — const double DeltaTime = CurrentTime - LastSendTime;
144   Если (bForceSend || DeltaTime > CVarSequencerStatePacingDuration.GetValueOnGameThread())
146     Объявляет — bool bShouldSendReliably = bForceSend && IsPacingEnabled();
147     Объявляет — EConcertMessageFlags Flags = bShouldSendReliably || CVarSendStateEventsAsUnreliable.GetValueOnAnyThread() == 0 ? EConcertMessageFlags::ReliableOrdered : EConcertMessageFlags::None;
148     Если (bForceSend || !bIsAContinuationOfPlay)
150       Вызывает Session->SendCustomEvent(*CurrentStateEvent, Session->GetSessionServerEndpointId(), Flags)
151       Записывает в LastSendTime значение CurrentTime
152       Вызывает CurrentStateEvent.Reset()
153       Записывает в bIsFirstEvent значение false
154       Записывает в bIsAContinuationOfPlay значение false
```

<a id="sym-143950"></a>

## FConcertClientSequencerStateEventPacer::IsPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 160 · function

```
bool FConcertClientSequencerStateEventPacer::IsPacingEnabled() const
```

AST · строки 160–163

```
162 Возвращает !bIsPacingSuspended && CVarSequencerStatePacingEnabled.GetValueOnAnyThread()
```

<a id="sym-143951"></a>

## FConcertClientSequencerStateEventPacer::SetPacingSuspended

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 165 · function

```
void FConcertClientSequencerStateEventPacer::SetPacingSuspended(bool bInPacingSuspended)
```

Выполняет присваивание bIsPacingSuspended из bInPacingSuspended. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в bIsPacingSuspended значение bInPacingSuspended
```

<a id="sym-143952"></a>

## FConcertClientSequencePreloader::OnPreloadEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 183 · prototype

```
void FConcertClientSequencePreloader::OnPreloadEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadRequest & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144006)

<a id="sym-143953"></a>

## FConcertClientSequencePreloader::OnRegister

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 185 · function

```
void FConcertClientSequencePreloader::OnRegister(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 185–190

```
187 Записывает в WeakSession значение InSession
189 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerPreloadRequest>(this, &FConcertClientSequencePreloader::OnPreloadEvent)
```

<a id="sym-143954"></a>

## FConcertClientSequencePreloader::OnUnregister

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 192 · function

```
void FConcertClientSequencePreloader::OnUnregister(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 192–205

```
194 Вызывает PreloadPendingSequences.Empty()
195 Вызывает PreloadedSequences.Empty()
198 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
200   Вызывает check(Session == InSession)
201   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerPreloadRequest>(this)
204 Вызывает WeakSession.Reset()
```

<a id="sym-143955"></a>

## FConcertClientSequencePreloader::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 207 · function

```
void FConcertClientSequencePreloader::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами PreloadedSequences. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Collector.AddReferencedObjects(PreloadedSequences)
```

<a id="sym-143956"></a>

## FConcertClientSequencerManager::FConcertClientSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 223 · function

```
FConcertClientSequencerManager::FConcertClientSequencerManager(IConcertSyncClient * InOwnerSyncClient)
```

AST · строки 223–240

```
224 Инициализирует — : OwnerSyncClient(InOwnerSyncClient) , Preloader(MakeShared<FConcertClientSequencePreloader>())
227 Вызывает check(OwnerSyncClient)
229 Записывает в bRespondingToTransportEvent значение false
231 Если (GIsEditor)
233   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
234   Записывает в OnSequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FConcertClientSequencerManager::OnSequencerCreated) )
239 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &FConcertClientSequencerManager::HandleAssetReload)
```

<a id="sym-143957"></a>

## UE::Private::ConcertClientSequencerManager::IsPendingTakePath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 246 · function

```
bool UE::Private::ConcertClientSequencerManager::IsPendingTakePath(const FString & InSequencePath)
```

Результат определяет оператор == для левого операнда InSequencePath и правого операнда PendingTakePath.

AST · строки 246–249

```
248 Возвращает InSequencePath == PendingTakePath
```

<a id="sym-143958"></a>

## FConcertClientSequencerManager::~FConcertClientSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 252 · function

```
FConcertClientSequencerManager::~FConcertClientSequencerManager()
```

AST · строки 252–275

```
254 Если (GIsEditor)
256   Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
257   Если (SequencerModulePtr)
259     Вызывает SequencerModulePtr->UnregisterOnSequencerCreated(OnSequencerCreatedHandle)
263 Вызывает SetActiveWorkspace(nullptr)
265 Перебор — for (FOpenSequencerData& OpenSequencer : OpenSequencers)
267   Объявляет — TSharedPtr<ISequencer> Sequencer = OpenSequencer.WeakSequencer.Pin();
268   Если (Sequencer.IsValid())
270     Вызывает Sequencer->OnGlobalTimeChanged().Remove(OpenSequencer.OnGlobalTimeChangedHandle)
271     Вызывает Sequencer->OnCloseEvent().Remove(OpenSequencer.OnCloseEventHandle)
274 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
```

<a id="sym-143959"></a>

## FConcertClientSequencerManager::OnSequencerCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 277 · function

```
void FConcertClientSequencerManager::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

AST · строки 277–348

```
280 Объявляет — UMovieSceneSequence* Sequence = InSequencer->GetRootMovieSceneSequence();
281 Вызывает check(Sequence != nullptr)
283 Объявляет — const FString SequenceObjectPath = Sequence->GetPathName();
285 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "OnSequencerCreated: %ls", *SequenceObjectPath)
287 Если (!SequencerStates.Contains(*SequenceObjectPath))
289   Объявляет — FConcertSequencerState NewState;
290   Записывает в NewState.Time значение InSequencer->GetGlobalTime()
291   Вызывает SequencerStates.Add(*SequenceObjectPath, NewState)
294 Объявляет — FConcertSequencerState& SequencerState = SequencerStates.FindOrAdd(*SequenceObjectPath);
297 Объявляет — FOpenSequencerData OpenSequencer;
298 Записывает в OpenSequencer.WeakSequencer значение TWeakPtr<ISequencer>(InSequencer)
299 Записывает в OpenSequencer.PlaybackMode значение EPlaybackMode::Undefined
300 Записывает в OpenSequencer.OnGlobalTimeChangedHandle значение InSequencer->OnGlobalTimeChanged().AddRaw(this, &FConcertClientSequencerManager::OnSequencerTimeChanged, OpenSequencer.WeakSequencer)
301 Записывает в OpenSequencer.OnCloseEventHandle значение InSequencer->OnCloseEvent().AddRaw(this, &FConcertClientSequencerManager::OnSequencerClosed)
302 Записывает в OpenSequencer.StateEventPacer значение MakePimpl<FConcertClientSequencerStateEventPacer>()
303 Объявляет — int32 OpenIndex = OpenSequencers.Add(MoveTemp(OpenSequencer));
310 Вызывает InSequencer->SetGlobalTime(SequencerState.Time.ConvertTo(InSequencer->GetRootTickResolution()))
312 Записывает в OpenSequencers[OpenIndex].PlaybackMode значение EPlaybackMode::Undefined
315 Если (!bRespondingToTransportEvent && IsSequencerRemoteOpenEnabled())
317   Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
319     Если (CanSendSequencerEvent(SequenceObjectPath))
321       Объявляет — FConcertSequencerOpenEvent OpenEvent;
322       Записывает в OpenEvent.SequenceObjectPath значение SequenceObjectPath
324       Если (UE::Private::ConcertClientSequencerManager::IsPendingTakePath(SequenceObjectPath))
329         Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(Sequence);
331         Объявляет — FConcertSyncRemapObjectPath RemapperDelegate;
332         Вызывает RemapperDelegate.BindLambda([](FString& InPath) { if (UE::Private::ConcertClientSequencerManager::IsPendingTakePath(InPath)) { InPath = TEXT("/Engine/Transient.__PendingLevelSequence__"); } })
339         Объявляет — FConcertSyncObjectWriter SyncObjectWriter(nullptr, LevelSequence, OpenEvent.TakeData.Bytes, true, false, RemapperDelegate);
340         Вызывает SyncObjectWriter.SetSerializeNestedObjects(true)
341         Вызывает SyncObjectWriter.SerializeObject(LevelSequence)
343       Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    Sending OpenEvent: %ls", *OpenEvent.SequenceObjectPath)
344       Вызывает Session->SendCustomEvent(OpenEvent, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-143960"></a>

## FConcertClientSequencerManager::OnSequencerCreated::__anona505c4220102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 333 · function

```
FConcertClientSequencerManager::OnSequencerCreated::__anona505c4220102(FString& InPath)
```

Лямбда AST · строки 333–338

```
332 Захват лямбды — []
334 Если (UE::Private::ConcertClientSequencerManager::IsPendingTakePath(InPath))
336   Записывает в InPath значение TEXT("/Engine/Transient.__PendingLevelSequence__")
```

<a id="sym-143961"></a>

## FConcertClientSequencerManager::GatherRootSequencersByState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 351 · function

```
TArray<FConcertClientSequencerManager::FOpenSequencerData *,TInlineAllocator<1>> FConcertClientSequencerManager::GatherRootSequencersByState(const FString & InSequenceObjectPath)
```

AST · строки 351–365

```
353 Объявляет — TArray<FOpenSequencerData*, TInlineAllocator<1>> OutSequencers;
354 Перебор — for (FOpenSequencerData& Entry : OpenSequencers)
356   Объявляет — TSharedPtr<ISequencer> Sequencer = Entry.WeakSequencer.Pin();
357   Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
359   Если (Sequence && (Sequence->GetPathName() == InSequenceObjectPath || IsUnrelatedSequencerTimelineSyncEnabled()))
361     Вызывает OutSequencers.Add(&Entry)
364 Возвращает OutSequencers
```

<a id="sym-143962"></a>

## FConcertClientSequencerManager::SetActiveWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 367 · function

```
void FConcertClientSequencerManager::SetActiveWorkspace(TSharedPtr<FConcertClientWorkspace> InWorkspace)
```

AST · строки 367–380

```
369 Если (TSharedPtr<FConcertClientWorkspace> SharedWorkspace = Workspace.Pin())
371   Вызывает SharedWorkspace->OnWorkspaceEndFrameCompleted().RemoveAll(this)
374 Записывает в Workspace значение InWorkspace
376 Если (InWorkspace.IsValid())
378   Вызывает InWorkspace->OnWorkspaceEndFrameCompleted().AddRaw(this, &FConcertClientSequencerManager::OnWorkspaceEndFrameCompleted)
```

<a id="sym-143963"></a>

## FConcertClientSequencerManager::GetLatencyCompensationMs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 382 · function

```
float FConcertClientSequencerManager::GetLatencyCompensationMs() const
```

AST · строки 382–388

```
384 Объявляет — IConcertClientRef ConcertClient = OwnerSyncClient->GetConcertClient();
385 Возвращает ConcertClient->IsConfigured() ? ConcertClient->GetConfiguration()->ClientSettings.LatencyCompensationMs : 0.0f
```

<a id="sym-143964"></a>

## FConcertClientSequencerManager::ShouldObjectBeTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 390 · function

```
ETransactionFilterResult FConcertClientSequencerManager::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs)
```

AST · строки 390–403

```
392 Объявляет — const bool bShouldCheckOutermost = CVarAllowAllTransactionsOnLevelSequences.GetValueOnAnyThread();
393 Если (bShouldCheckOutermost)
395   Объявляет — UObject* Outermost = IsValid(FilterArgs.ObjectToFilter) ? FilterArgs.ObjectToFilter->GetOutermostObject() : nullptr;
396   Если (WeakSession.IsValid() && Outermost && Outermost->IsA<ULevelSequence>() && !Outermost->HasAnyFlags(RF_Transient))
398     Возвращает ETransactionFilterResult::IncludeObject
402 Возвращает ETransactionFilterResult::UseDefault
```

<a id="sym-143965"></a>

## FConcertClientSequencerManager::Register

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 405 · function

```
void FConcertClientSequencerManager::Register(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 405–426

```
408 Записывает в WeakSession значение InSession
411 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerStateEvent>(this, &FConcertClientSequencerManager::OnTransportEvent)
412 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerCloseEvent>(this, &FConcertClientSequencerManager::OnCloseEvent)
413 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerOpenEvent>(this, &FConcertClientSequencerManager::OnOpenEvent)
414 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerStateSyncEvent>(this, &FConcertClientSequencerManager::OnStateSyncEvent)
415 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerTimeAdjustmentEvent>(this, &FConcertClientSequencerManager::OnTimeAdjustmentEvent)
417 Если (GIsEditor)
419   Если (IConcertClientTransactionBridge* TransactionBridge = OwnerSyncClient->GetTransactionBridge())
421     Вызывает TransactionBridge->RegisterTransactionFilter(TEXT("ConcertSequencerLS"), FOnFilterTransactionDelegate::CreateRaw(this, &FConcertClientSequencerManager::ShouldObjectBeTransacted))
425 Вызывает Preloader->OnRegister(InSession)
```

<a id="sym-143966"></a>

## FConcertClientSequencerManager::Unregister

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 428 · function

```
void FConcertClientSequencerManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 428–479

```
431 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
433   Вызывает check(Session == InSession)
435   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerStateEvent>(this)
436   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerCloseEvent>(this)
437   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerOpenEvent>(this)
438   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerStateSyncEvent>(this)
439   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerTimeAdjustmentEvent>(this)
440   Вызывает Session->UnregisterCustomEventHandler<FConcertSequencerPreloadRequest>(this)
442   Если (GEditor)
444     Если (IConcertClientTransactionBridge* TransactionBridge = OwnerSyncClient->GetTransactionBridge())
446       Вызывает TransactionBridge->UnregisterTransactionFilter(TEXT("ConcertSequencerLS"))
449     Объявляет — TArray<UMovieSceneSequence*> Sequences;
450     Перебор — for (FOpenSequencerData& OpenSequencer : OpenSequencers)
452       Объявляет — TSharedPtr<ISequencer> Sequencer = OpenSequencer.WeakSequencer.Pin();
453       Если (Sequencer.IsValid() && Sequencer->GetRootMovieSceneSequence())
455         Вызывает Sequences.Add(Sequencer->GetRootMovieSceneSequence())
459     Перебор — for (UMovieSceneSequence* MovieSequence : Sequences)
461       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(MovieSequence)
466 Перебор — for (TTuple<FName, TObjectPtr<ALevelSequenceActor>>& Item : SequencePlayers)
468   Объявляет — ALevelSequenceActor* LevelSequenceActor = Item.Value;
469   Если (LevelSequenceActor)
471     Вызывает DestroyPlayer(LevelSequenceActor)
475 Вызывает SequencePlayers.Reset()
476 Вызывает WeakSession.Reset()
478 Вызывает Preloader->OnUnregister(InSession)
```

<a id="sym-143967"></a>

## SetConsoleVariableRespectingPriority

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 481 · function

```
void SetConsoleVariableRespectingPriority(IConsoleVariable * AsVariable,bool bValue)
```

AST · строки 481–485

```
483 Объявляет — EConsoleVariableFlags Flags = (EConsoleVariableFlags)( AsVariable->GetFlags() & ECVF_SetByMask );
484 Вызывает AsVariable->Set( bValue ? 1 : 0, Flags )
```

<a id="sym-143968"></a>

## SetConsoleVariableRespectingPriority

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 487 · function

```
void SetConsoleVariableRespectingPriority(IConsoleVariable * AsVariable,float InValue)
```

AST · строки 487–491

```
489 Объявляет — EConsoleVariableFlags Flags = (EConsoleVariableFlags)( AsVariable->GetFlags() & ECVF_SetByMask );
490 Вызывает AsVariable->Set( InValue, Flags )
```

<a id="sym-143969"></a>

## FConcertClientSequencerManager::IsSequencerPlaybackSyncEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 493 · function

```
bool FConcertClientSequencerManager::IsSequencerPlaybackSyncEnabled() const
```

AST · строки 493–496

```
495 Возвращает CVarEnablePlaybackSync.GetValueOnAnyThread() > 0
```

<a id="sym-143970"></a>

## FConcertClientSequencerManager::SetSequencerPlaybackSync

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 498 · function

```
void FConcertClientSequencerManager::SetSequencerPlaybackSync(bool bEnable)
```

AST · строки 498–501

```
500 Вызывает SetConsoleVariableRespectingPriority(CVarEnablePlaybackSync->AsVariable(), bEnable)
```

<a id="sym-143971"></a>

## FConcertClientSequencerManager::IsUnrelatedSequencerTimelineSyncEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 503 · function

```
bool FConcertClientSequencerManager::IsUnrelatedSequencerTimelineSyncEnabled() const
```

AST · строки 503–506

```
505 Возвращает CVarEnableUnrelatedTimelineSync.GetValueOnAnyThread() > 0
```

<a id="sym-143972"></a>

## FConcertClientSequencerManager::SetUnrelatedSequencerTimelineSync

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 508 · function

```
void FConcertClientSequencerManager::SetUnrelatedSequencerTimelineSync(bool bEnable)
```

AST · строки 508–511

```
510 Вызывает SetConsoleVariableRespectingPriority(CVarEnableUnrelatedTimelineSync->AsVariable(), bEnable)
```

<a id="sym-143973"></a>

## FConcertClientSequencerManager::IsSequencerRemoteOpenEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 513 · function

```
bool FConcertClientSequencerManager::IsSequencerRemoteOpenEnabled() const
```

AST · строки 513–516

```
515 Возвращает CVarEnableRemoteSequencerOpen.GetValueOnAnyThread() > 0
```

<a id="sym-143974"></a>

## FConcertClientSequencerManager::IsSequencerRemoteCloseEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 518 · function

```
bool FConcertClientSequencerManager::IsSequencerRemoteCloseEnabled() const
```

AST · строки 518–521

```
520 Возвращает CVarEnableRemoteSequencerClose.GetValueOnAnyThread() > 0
```

<a id="sym-143975"></a>

## FConcertClientSequencerManager::IsSequencerPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 523 · function

```
bool FConcertClientSequencerManager::IsSequencerPacingEnabled() const
```

Возвращает результат CVarSequencerStatePacingEnabled.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает CVarSequencerStatePacingEnabled.GetValueOnAnyThread()
```

<a id="sym-143976"></a>

## FConcertClientSequencerManager::SequencerPacingDuration

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 528 · function

```
float FConcertClientSequencerManager::SequencerPacingDuration() const
```

Возвращает результат CVarSequencerStatePacingDuration.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает CVarSequencerStatePacingDuration.GetValueOnAnyThread()
```

<a id="sym-143977"></a>

## FConcertClientSequencerManager::SetSequencerRemoteOpen

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 533 · function

```
void FConcertClientSequencerManager::SetSequencerRemoteOpen(bool bEnable)
```

AST · строки 533–536

```
535 Вызывает SetConsoleVariableRespectingPriority(CVarEnableRemoteSequencerOpen->AsVariable(), bEnable)
```

<a id="sym-143978"></a>

## FConcertClientSequencerManager::SetSequencerRemoteClose

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 538 · function

```
void FConcertClientSequencerManager::SetSequencerRemoteClose(bool bEnable)
```

AST · строки 538–541

```
540 Вызывает SetConsoleVariableRespectingPriority(CVarEnableRemoteSequencerClose->AsVariable(), bEnable)
```

<a id="sym-143979"></a>

## FConcertClientSequencerManager::SetSequencerPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 543 · function

```
void FConcertClientSequencerManager::SetSequencerPacingEnabled(bool bEnable)
```

AST · строки 543–546

```
545 Вызывает SetConsoleVariableRespectingPriority(CVarSequencerStatePacingEnabled->AsVariable(), bEnable)
```

<a id="sym-143980"></a>

## FConcertClientSequencerManager::SetSequencerPacingDuration

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 548 · function

```
void FConcertClientSequencerManager::SetSequencerPacingDuration(float Duration)
```

AST · строки 548–551

```
550 Вызывает SetConsoleVariableRespectingPriority(CVarSequencerStatePacingDuration->AsVariable(), Duration)
```

<a id="sym-143981"></a>

## FConcertClientSequencerManager::SuspendSequencerPacing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 553 · function

```
void FConcertClientSequencerManager::SuspendSequencerPacing()
```

Передаёт управление FConcertClientSequencerStateEventPacer::SetPacingSuspended с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает FConcertClientSequencerStateEventPacer::SetPacingSuspended(true)
```

<a id="sym-143982"></a>

## FConcertClientSequencerManager::ResumeSequencerPacing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 558 · function

```
void FConcertClientSequencerManager::ResumeSequencerPacing()
```

Передаёт управление FConcertClientSequencerStateEventPacer::SetPacingSuspended с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает FConcertClientSequencerStateEventPacer::SetPacingSuspended(false)
```

<a id="sym-143983"></a>

## FConcertClientSequencerManager::ShouldAlwaysCloseGameSequencerPlayer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 563 · function

```
bool FConcertClientSequencerManager::ShouldAlwaysCloseGameSequencerPlayer() const
```

AST · строки 563–566

```
565 Возвращает CVarAlwaysCloseGamePlayerOnCloseEvent.GetValueOnAnyThread() > 0
```

<a id="sym-143984"></a>

## UE::Private::ConcertClientSequencerManager::ApplyPlayRangeToPlayer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 571 · function

```
void UE::Private::ConcertClientSequencerManager::ApplyPlayRangeToPlayer(ULevelSequencePlayer * Player,const FFrameNumberRange & PlayRange)
```

AST · строки 571–620

```
573 Вызывает check(Player)
575 Объявляет — const bool bLowerBoundClosed = PlayRange.GetLowerBound().IsClosed();
576 Объявляет — const bool bUpperBoundClosed = PlayRange.GetUpperBound().IsClosed();
578 Если (!ensureMsgf(bLowerBoundClosed, TEXT("PlayRange lower bound is open, which is not supported.")))
580   Завершает вызов без значения
583 Если (!Player->GetSequence() || !Player->GetSequence()->GetMovieScene())
585   Вызывает UE_LOGF(LogConcertSequencerSync, Warning, "ApplyPlayRangeToPlayer (%ls): Missing sequence or scene", *Player->GetSequenceName())
587   Завершает вызов без значения
591 Объявляет — UMovieScene* MovieScene = Player->GetSequence()->GetMovieScene();
592 Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
593 Объявляет — const FFrameRate PlayerRate = Player->GetFrameRate();
595 Объявляет — const FFrameNumber NewStartFrame = ConvertFrameTime( UE::MovieScene::DiscreteInclusiveLower(PlayRange), TickRate, PlayerRate).FloorToFrame();
598 Объявляет — int32 NewDuration;
599 Если (bUpperBoundClosed)
601   Объявляет — const FFrameNumber NewEndFrame = ConvertFrameTime( UE::MovieScene::DiscreteExclusiveUpper(PlayRange), TickRate, PlayerRate).FloorToFrame();
604   Записывает в NewDuration значение (NewEndFrame - NewStartFrame).Value
606 Иначе
608   Записывает в NewDuration значение TNumericLimits<int32>::Max() - 1
611 Объявляет — const int32 CurrentDuration = Player->GetFrameDuration();
612 Объявляет — const FFrameNumber CurrentStartFrame = Player->GetStartTime().Time.GetFrame();
613 Если (CurrentDuration != NewDuration || CurrentStartFrame != NewStartFrame)
615   Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "SetFrameRange (%ls): Start %d, duration %d (was %d, %d)", *Player->GetSequenceName(), NewStartFrame.Value, NewDuration, CurrentStartFrame.Value, CurrentDuration)
618   Вызывает Player->SetFrameRange(NewStartFrame.Value, NewDuration)
```

<a id="sym-143985"></a>

## UE::Private::ConcertClientSequencerManager::IsLoopingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 622 · function

```
bool UE::Private::ConcertClientSequencerManager::IsLoopingEnabled(TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 622–636

```
624 Вызывает check(InSequencer)
626 Если (USequencerSettings* Settings = InSequencer->GetSequencerSettings())
628   Объявляет — ESequencerLoopMode LoopMode = Settings->GetLoopMode();
629   Если (LoopMode == SLM_Loop || LoopMode == SLM_LoopSelectionRange)
631     Возвращает true
635 Возвращает false
```

<a id="sym-143986"></a>

## UE::Private::ConcertClientSequencerManager::GetPlaybackSettings

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 638 · function

```
FMovieSceneSequencePlaybackSettings UE::Private::ConcertClientSequencerManager::GetPlaybackSettings(bool bInLoopMode)
```

AST · строки 638–653

```
640 Объявляет — FMovieSceneSequencePlaybackSettings PlaybackSettings;
645 Записывает в PlaybackSettings.bPauseAtEnd значение true
647 Если (bInLoopMode && CVarEnableLoopingOnPlayer.GetValueOnAnyThread() > 0)
650   Записывает в PlaybackSettings.LoopCount.Value значение -1
652 Возвращает PlaybackSettings
```

<a id="sym-143987"></a>

## FConcertClientSequencerManager::OnSequencerClosed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 658 · function

```
void FConcertClientSequencerManager::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

AST · строки 658–709

```
660 Объявляет — const UMovieSceneSequence* Sequence = InSequencer->GetRootMovieSceneSequence();
661 Объявляет — const FString SequenceObjectPath = (Sequence != nullptr) ? Sequence->GetPathName() : FString();
663 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "OnSequencerClosed: %ls", (!SequenceObjectPath.IsEmpty()) ? *SequenceObjectPath : TEXT("<NO SEQUENCE>"))
667 Объявляет — int Index = 0;
668 Цикл — for (; Index < OpenSequencers.Num(); ++Index)
670   Если (OpenSequencers[Index].WeakSequencer.HasSameObject(&InSequencer.Get()))
672     Выходит из ближайшего цикла или switch — break;
676 Если (Index >= OpenSequencers.Num())
678   Завершает вызов без значения
681 Объявляет — FOpenSequencerData& ClosingSequencer = OpenSequencers[Index];
683 Если (Sequence)
686   Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
689     Если (CanSendSequencerEvent(SequenceObjectPath))
691       Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    Sending CloseEvent: %ls", *SequenceObjectPath)
693       Объявляет — FConcertSequencerCloseEvent CloseEvent;
694       Записывает в CloseEvent.bControllerClose значение ClosingSequencer.PlaybackMode == EPlaybackMode::Controller
695       Записывает в CloseEvent.SequenceObjectPath значение SequenceObjectPath
696       Вызывает ClosingSequencer.StateEventPacer->Tick(Session, true /*bForceSend*/)
697       Вызывает Session->SendCustomEvent(CloseEvent, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
700   Иначе
702     Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "    Removing Sequencer state for sequence: %ls", *SequenceObjectPath)
703     Вызывает SequencerStates.Remove(*SequenceObjectPath)
708 Вызывает OpenSequencers.RemoveAtSwap(Index)
```

<a id="sym-143988"></a>

## FConcertClientSequencerManager::OnStateSyncEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 711 · function

```
void FConcertClientSequencerManager::OnStateSyncEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerStateSyncEvent & InEvent)
```

AST · строки 711–753

```
713 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Event Received - StateSync: Syncing %d Sequencer states", InEvent.SequencerStates.Num())
715 Перебор — for (const auto& State : InEvent.SequencerStates)
717   Объявляет — FConcertSequencerState& SequencerState = SequencerStates.FindOrAdd(*State.SequenceObjectPath);
718   Записывает в SequencerState значение State
720   Объявляет — const TArray<FOpenSequencerData*, TInlineAllocator<1>> OpenSequencersForObject = GatherRootSequencersByState(SequencerState.SequenceObjectPath);
725   Объявляет — bool bFoundSequencerForObject = false;
727   Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "    Syncing %d Sequencers for sequence %ls", OpenSequencersForObject.Num(), *SequencerState.SequenceObjectPath)
728   Перебор — for (FOpenSequencerData* OpenSequencer : OpenSequencersForObject)
730     Объявляет — TSharedPtr<ISequencer> Sequencer = OpenSequencer->WeakSequencer.Pin();
731     Если (Sequencer.IsValid() && IsSequencerPlaybackSyncEnabled())
733       Вызывает Sequencer->SetGlobalTime(SequencerState.Time.ConvertTo(Sequencer->GetRootTickResolution()))
734       Вызывает Sequencer->SetPlaybackStatus((EMovieScenePlayerStatus::Type)SequencerState.PlayerStatus)
735       Вызывает Sequencer->SetPlaybackSpeed(SequencerState.PlaybackSpeed)
737       Объявляет — const UMovieSceneSequence* Sequence = Sequencer->GetRootMovieSceneSequence();
738       Если (Sequence && (Sequence->GetPathName() == SequencerState.SequenceObjectPath))
740         Записывает в bFoundSequencerForObject значение true
745   Если (!bFoundSequencerForObject)
747     Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "    No existing Sequencer with sequence %ls open. Will open and sync a new one at end of frame.", *SequencerState.SequenceObjectPath)
748     Объявляет — FConcertSequencerOpenEvent OpenEvent{SequencerState.SequenceObjectPath, SequencerState.TakeData};
749     Вызывает PendingSequenceOpenEvents.Add(MoveTemp(OpenEvent))
750     Вызывает PendingSequencerEvents.Add(SequencerState)
```

<a id="sym-143989"></a>

## FConcertClientSequencerManager::OnSequencerTimeChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 755 · function

```
void FConcertClientSequencerManager::OnSequencerTimeChanged(TWeakPtr<ISequencer> InSequencer)
```

AST · строки 755–815

```
757 Если (bRespondingToTransportEvent)
759   Завершает вызов без значения
762 Объявляет — TGuardValue<bool> ReentrancyGuard(bRespondingToTransportEvent, true);
764 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.Pin();
765 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
767 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
768 Если (Session.IsValid() && Sequence && IsSequencerPlaybackSyncEnabled())
770   Если (!CanSendSequencerEvent(Sequence->GetPathName()))
772     Завершает вызов без значения
776   Объявляет — FConcertSequencerState& SequencerState = SequencerStates.FindOrAdd(*Sequence->GetPathName());
778   Объявляет — FOpenSequencerData* OpenSequencer = Algo::FindBy(OpenSequencers, InSequencer, &FOpenSequencerData::WeakSequencer);
779   Вызывает check(OpenSequencer)
782   Если (OpenSequencer->PlaybackMode == EPlaybackMode::Controller || OpenSequencer->PlaybackMode == EPlaybackMode::Undefined)
784     Объявляет — FConcertSequencerStateEvent SequencerStateEvent;
785     Записывает в SequencerStateEvent.State.SequenceObjectPath значение Sequence->GetPathName()
786     Записывает в SequencerStateEvent.State.Time значение Sequencer->GetGlobalTime()
787     Записывает в SequencerStateEvent.State.PlayerStatus значение (EConcertMovieScenePlayerStatus)Sequencer->GetPlaybackStatus()
788     Записывает в SequencerStateEvent.State.PlaybackSpeed значение Sequencer->GetPlaybackSpeed()
790     Записывает в SequencerStateEvent.State.bLoopMode значение UE::Private::ConcertClientSequencerManager::IsLoopingEnabled(Sequencer)
792     Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
793     Вызывает check(MovieScene)
794     Записывает в SequencerStateEvent.State.PlaybackRange значение MovieScene->GetPlaybackRange()
795     Записывает в SequencerState значение SequencerStateEvent.State
798     Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Sending StateEvent: %ls, at frame: %d", *SequencerStateEvent.State.SequenceObjectPath, SequencerStateEvent.State.Time.Time.FrameNumber.Value)
801     Вызывает OpenSequencer->StateEventPacer->AddStateEvent(Session, SequencerStateEvent, OpenSequencer->PlaybackMode)
804     Если (SequencerStateEvent.State.PlayerStatus == EConcertMovieScenePlayerStatus::Playing)
806       Записывает в OpenSequencer->PlaybackMode значение EPlaybackMode::Controller
808     Иначе
810       Вызывает OpenSequencer->StateEventPacer->Reset()
811       Записывает в OpenSequencer->PlaybackMode значение EPlaybackMode::Undefined
```

<a id="sym-143990"></a>

## FConcertClientSequencerManager::OnCloseEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 817 · function

```
void FConcertClientSequencerManager::OnCloseEvent(const FConcertSessionContext &,const FConcertSequencerCloseEvent & InEvent)
```

AST · строки 817–821

```
819 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Event Received - Close: %ls. Deferring until end of frame.", *InEvent.SequenceObjectPath)
820 Вызывает PendingSequenceCloseEvents.Add(InEvent)
```

<a id="sym-143991"></a>

## FConcertClientSequencerManager::OnOpenEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 823 · function

```
void FConcertClientSequencerManager::OnOpenEvent(const FConcertSessionContext &,const FConcertSequencerOpenEvent & InEvent)
```

AST · строки 823–827

```
825 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Event Received - Open: %ls. Deferring until end of frame.", *InEvent.SequenceObjectPath)
826 Вызывает PendingSequenceOpenEvents.Add(InEvent)
```

<a id="sym-143992"></a>

## FConcertClientSequencerManager::HandleAssetReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 829 · function

```
void FConcertClientSequencerManager::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 829–854

```
831 Если (InPackageReloadPhase != EPackageReloadPhase::PostPackageFixup)
833   Завершает вызов без значения
836 Перебор — for (TTuple<FName, TObjectPtr<ALevelSequenceActor>>& Item : SequencePlayers)
838   Объявляет — ALevelSequenceActor* LevelSequenceActor = Item.Value;
841   Если (LevelSequenceActor)
843     Объявляет — const UPackage* PackageReloaded = InPackageReloadedEvent->GetNewPackage();
844     Объявляет — ULevelSequence* LevelSequence = LevelSequenceActor->GetSequence();
845     Если (LevelSequence && LevelSequence->GetPackage() == PackageReloaded)
847       Объявляет — FString AssetPathName = LevelSequence->GetPathName();
848       Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Rebuild required for LevelSequence %ls", *Item.Key.ToString())
849       Объявляет — TTuple<FName,FString> Pending(Item.Key,AssetPathName);
850       Вызывает PendingDestroy.Emplace(MoveTemp(Pending))
```

<a id="sym-143993"></a>

## FConcertClientSequencerManager::ApplyCloseEventToPlayers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 856 · function

```
void FConcertClientSequencerManager::ApplyCloseEventToPlayers(const FConcertSequencerCloseEvent & CloseEvent)
```

AST · строки 856–884

```
858 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    Closing sequence players: %ls, is from controller: %d", *CloseEvent.SequenceObjectPath, CloseEvent.bControllerClose)
860 Объявляет — TObjectPtr<ALevelSequenceActor>* Player = SequencePlayers.Find(*CloseEvent.SequenceObjectPath);
861 Если (!Player)
863   Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "        No open players to close for sequence %ls", *CloseEvent.SequenceObjectPath)
864   Завершает вызов без значения
867 Объявляет — ALevelSequenceActor* LevelSequenceActor = *Player;
869 Если (CloseEvent.bControllerClose && LevelSequenceActor && LevelSequenceActor->GetSequencePlayer())
871   Вызывает LevelSequenceActor->GetSequencePlayer()->Stop()
874 Если (!CanClose(CloseEvent))
876   Завершает вызов без значения
879 Вызывает DestroyPlayer(LevelSequenceActor)
882 Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "    Removing sequence player for sequence: %ls", *CloseEvent.SequenceObjectPath)
883 Вызывает SequencePlayers.Remove(*CloseEvent.SequenceObjectPath)
```

<a id="sym-143994"></a>

## FConcertClientSequencerManager::ApplyCloseEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 886 · function

```
void FConcertClientSequencerManager::ApplyCloseEvent(const FConcertSequencerCloseEvent & CloseEvent)
```

AST · строки 886–934

```
888 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Handling Event - Close: %ls", *CloseEvent.SequenceObjectPath)
890 Объявляет — FConcertSequencerState* SequencerState = SequencerStates.Find(*CloseEvent.SequenceObjectPath);
891 Если (SequencerState)
893   Объявляет — const TArray<FOpenSequencerData*, TInlineAllocator<1>> OpenSequencersForObject = GatherRootSequencersByState(SequencerState->SequenceObjectPath);
896   Если (CloseEvent.bControllerClose)
898     Записывает в SequencerState->PlayerStatus значение EConcertMovieScenePlayerStatus::Stopped
899     Перебор — for (FOpenSequencerData* OpenSequencer : OpenSequencersForObject)
901       Записывает в OpenSequencer->PlaybackMode значение EPlaybackMode::Undefined
902       Объявляет — TSharedPtr<ISequencer> Sequencer = OpenSequencer->WeakSequencer.Pin();
903       Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
907   Если (GEditor && IsSequencerRemoteCloseEnabled())
909     Перебор — for (FOpenSequencerData* OpenSequencer : OpenSequencersForObject)
911       Объявляет — TSharedPtr<ISequencer> Sequencer = OpenSequencer->WeakSequencer.Pin();
912       Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
917       Если (Sequence && (Sequence->GetPathName() == CloseEvent.SequenceObjectPath))
919         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(Sequence)
926   Если (CloseEvent.EditorsWithSequencerOpened == 0)
928     Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "    Removing Sequencer state for sequence: %ls", *CloseEvent.SequenceObjectPath)
929     Вызывает SequencerStates.Remove(*CloseEvent.SequenceObjectPath)
933 Вызывает ApplyCloseEventToPlayers(CloseEvent)
```

<a id="sym-143995"></a>

## FConcertClientSequencerManager::ApplyOpenEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 936 · function

```
void FConcertClientSequencerManager::ApplyOpenEvent(const FConcertSequencerOpenEvent & InOpenEvent)
```

AST · строки 936–999

```
938 Объявляет — TGuardValue<bool> ReentrancyGuard(bRespondingToTransportEvent, true);
939 Объявляет — FString SequenceObjectPath = InOpenEvent.SequenceObjectPath;
940 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Handling Event - Open: %ls", *SequenceObjectPath)
942 Объявляет — bool bDidOpen = false;
943 Ветка препроцессора — #if WITH_EDITOR
944   Если (IsSequencerRemoteOpenEnabled() && GIsEditor)
946     Если (!UE::Private::ConcertClientSequencerManager::IsPendingTakePath(SequenceObjectPath))
949       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SequenceObjectPath)
952     Записывает в bDidOpen значение true
956 Если (!GIsEditor && CVarEnableSequencePlayer.GetValueOnAnyThread() > 0)
958   Вызывает CreateNewSequencePlayerIfNotExists(*SequenceObjectPath)
959   Записывает в bDidOpen значение true
962 Если (GIsEditor && bDidOpen && UE::Private::ConcertClientSequencerManager::IsPendingTakePath(SequenceObjectPath))
964   Если (ULevelSequence* PendingLevelSequence = FindObject<ULevelSequence>(nullptr, *UE::Private::ConcertClientSequencerManager::PendingTakePath))
968     Объявляет — FConcertSyncEncounteredMissingObject MissingObjectDelegate;
969     Вызывает MissingObjectDelegate.BindLambda([](const FStringView MissingObject) { UE_LOGF(LogConcertSequencerSync, Display, "Missing Object %ls when loading PendingTake", *FString(MissingObject)); })
974     Если (InOpenEvent.TakeData.Bytes.Num() > 0)
976       Объявляет — FConcertSyncWorldRemapper Remapper( TEXT("/Engine/Transient.__PendingLevelSequence__"), PendingLevelSequence->GetPathName());
978       Объявляет — FConcertSyncObjectReader Reader(nullptr, MoveTemp(Remapper), nullptr, PendingLevelSequence, InOpenEvent.TakeData.Bytes, MissingObjectDelegate);
980       Вызывает Reader.SetSerializeNestedObjects(true)
981       Вызывает Reader.SerializeObject(PendingLevelSequence)
983     Иначе
985       Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Missing take data on pending take.")
988     Ветка препроцессора — #if WITH_EDITOR
993       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(PendingLevelSequence)
996     Вызывает PendingLevelSequence->GetPackage()->SetDirtyFlag(false)
```

<a id="sym-143996"></a>

## FConcertClientSequencerManager::ApplyOpenEvent::__anona505c4220202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 970 · function

```
FConcertClientSequencerManager::ApplyOpenEvent::__anona505c4220202(const FStringView MissingObject)
```

Лямбда AST · строки 970–972

```
969 Захват лямбды — []
971 Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Missing Object %ls when loading PendingTake", *FString(MissingObject))
```

<a id="sym-143997"></a>

## FConcertClientSequencerManager::CreateNewSequencePlayerIfNotExists

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1001 · function

```
void FConcertClientSequencerManager::CreateNewSequencePlayerIfNotExists(const FString & SequenceObjectPath)
```

AST · строки 1001–1034

```
1003 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "CreateNewSequencePlayerIfNotExists: %ls", *SequenceObjectPath)
1005 Если (SequencePlayers.Contains(*SequenceObjectPath))
1007   Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    Sequence player already exists for sequence %ls", *SequenceObjectPath)
1008   Завершает вызов без значения
1011 Объявляет — UWorld* CurrentWorld = nullptr;
1012 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
1014   Записывает в CurrentWorld значение GameEngine->GetGameWorld()
1016 Вызывает check(CurrentWorld)
1019 Объявляет — ULevelSequence* Sequence = LoadObject<ULevelSequence>(nullptr, *SequenceObjectPath);
1020 Если (!Sequence)
1022   Вызывает UE_LOGF(LogConcertSequencerSync, Warning, "    Failed to load level sequence while creating new sequence player: %ls", *SequenceObjectPath)
1023   Завершает вызов без значения
1026 Объявляет — FMovieSceneSequencePlaybackSettings PlaybackSettings = UE::Private::ConcertClientSequencerManager::GetPlaybackSettings(false);
1029 Объявляет — ALevelSequenceActor* LevelSequenceActor = nullptr;
1030 Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(CurrentWorld->PersistentLevel, Sequence, PlaybackSettings, LevelSequenceActor);
1031 Вызывает check(Player)
1033 Вызывает SequencePlayers.Add(*SequenceObjectPath, {LevelSequenceActor})
```

<a id="sym-143998"></a>

## FConcertClientSequencerManager::CanClose

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1036 · function

```
bool FConcertClientSequencerManager::CanClose(const FConcertSequencerCloseEvent & InEvent) const
```

AST · строки 1036–1041

```
1038 Объявляет — const bool bShouldClose = ShouldAlwaysCloseGameSequencerPlayer();
1040 Возвращает InEvent.EditorsWithSequencerOpened == 0 || bShouldClose
```

<a id="sym-143999"></a>

## FConcertClientSequencerManager::DestroyPlayer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1043 · function

```
void FConcertClientSequencerManager::DestroyPlayer(ALevelSequenceActor * LevelSequenceActor)
```

AST · строки 1043–1053

```
1045 Если (LevelSequenceActor && LevelSequenceActor->GetSequencePlayer())
1047   Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "Destroying LevelSequenceActor: %ls", *LevelSequenceActor->GetPathName())
1048   Вызывает LevelSequenceActor->GetSequencePlayer()->Stop()
1050   Вызывает LevelSequenceActor->SetSequence(nullptr)
1051   Вызывает LevelSequenceActor->Destroy(false, false)
```

<a id="sym-144000"></a>

## FConcertClientSequencerManager::OnTransportEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1055 · function

```
void FConcertClientSequencerManager::OnTransportEvent(const FConcertSessionContext &,const FConcertSequencerStateEvent & InEvent)
```

Передаёт управление PendingSequencerEvents.Add с аргументами InEvent.State. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1058

```
1057 Вызывает PendingSequencerEvents.Add(InEvent.State)
```

