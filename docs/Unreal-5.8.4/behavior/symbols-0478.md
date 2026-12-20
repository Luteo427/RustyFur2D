# Записи 477001–478000

[По модулям](README.md) · [Предыдущий том](symbols-0477.md) · [Следующий том](symbols-0479.md)

<a id="sym-477001"></a>

## FUdpMessageProcessor::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 802 · prototype

```
void FUdpMessageProcessor::Stop()
```

[Разбор связанной реализации](symbols-0477.md#sym-476898)

<a id="sym-477002"></a>

## FUdpMessageProcessor::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 803 · function

```
void FUdpMessageProcessor::Exit()
```

AST · строки 803–803

```
803 Пустое тело функции.
```

<a id="sym-477003"></a>

## FUdpMessageProcessor::AcknowledgeReceipt

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 814 · prototype

```
void FUdpMessageProcessor::AcknowledgeReceipt(int32 MessageId,const FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476902)

Комментарий исходника

```
Acknowledges receipt of a message.

@param MessageId The identifier of the message to acknowledge.
@param NodeInfo Details for the node to send the acknowledgment to.
@todo gmp: batch multiple of these into a single message
```

<a id="sym-477004"></a>

## FUdpMessageProcessor::CalculateWaitTime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 821 · prototype

```
FTimespan FUdpMessageProcessor::CalculateWaitTime() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476903)

Комментарий исходника

```
Calculates the time span that the thread should wait for work.

@return Wait time.
```

<a id="sym-477005"></a>

## FUdpMessageProcessor::ConsumeInboundSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 824 · prototype

```
void FUdpMessageProcessor::ConsumeInboundSegments()
```

[Разбор связанной реализации](symbols-0477.md#sym-476904)

Комментарий исходника

```
Consumes all inbound segments.
```

<a id="sym-477006"></a>

## FUdpMessageProcessor::ConsumeOutboundMessages

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 827 · prototype

```
void FUdpMessageProcessor::ConsumeOutboundMessages()
```

[Разбор связанной реализации](symbols-0477.md#sym-476910)

Комментарий исходника

```
Consumes all outbound messages.
```

<a id="sym-477007"></a>

## FUdpMessageProcessor::FilterSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 837 · prototype

```
bool FUdpMessageProcessor::FilterSegment(const FUdpMessageSegment::FHeader & Header,const FIPv4Endpoint & Sender)
```

[Разбор связанной реализации](symbols-0477.md#sym-476911)

Комментарий исходника

```
Filters the specified message segment.

@param Header The segment header.
@param Data The segment data.
@param Sender The segment sender.
@return true if the segment passed the filter, false otherwise.
```

<a id="sym-477008"></a>

## FUdpMessageProcessor::ProcessAbortSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 845 · prototype

```
void FUdpMessageProcessor::ProcessAbortSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476912)

Комментарий исходника

```
Processes an Abort segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477009"></a>

## FUdpMessageProcessor::ProcessAcknowledgeSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 853 · prototype

```
void FUdpMessageProcessor::ProcessAcknowledgeSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476913)

Комментарий исходника

```
Processes an Acknowledgement segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477010"></a>

## FUdpMessageProcessor::ProcessAcknowledgeSegmentsSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 861 · prototype

```
void FUdpMessageProcessor::ProcessAcknowledgeSegmentsSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476914)

Комментарий исходника

```
Processes an AcknowledgmentSegments segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477011"></a>

## FUdpMessageProcessor::ProcessByeSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 869 · prototype

```
void FUdpMessageProcessor::ProcessByeSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476915)

Комментарий исходника

```
Processes a Bye segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477012"></a>

## FUdpMessageProcessor::ProcessDataSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 877 · prototype

```
void FUdpMessageProcessor::ProcessDataSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476916)

Комментарий исходника

```
Processes a Ping segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477013"></a>

## FUdpMessageProcessor::ProcessHelloSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 885 · prototype

```
void FUdpMessageProcessor::ProcessHelloSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476917)

Комментарий исходника

```
Processes a Hello segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477014"></a>

## FUdpMessageProcessor::ProcessPingSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 893 · prototype

```
void FUdpMessageProcessor::ProcessPingSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476918)

Комментарий исходника

```
Processes a Ping segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477015"></a>

## FUdpMessageProcessor::ProcessPongSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 901 · prototype

```
void FUdpMessageProcessor::ProcessPongSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476919)

Комментарий исходника

```
Processes a Pong segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477016"></a>

## FUdpMessageProcessor::ProcessRetransmitSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 909 · prototype

```
void FUdpMessageProcessor::ProcessRetransmitSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476920)

Комментарий исходника

```
Processes a Retransmit segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477017"></a>

## FUdpMessageProcessor::ProcessTimeoutSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 917 · prototype

```
void FUdpMessageProcessor::ProcessTimeoutSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476921)

Комментарий исходника

```
Processes a Timeout segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477018"></a>

## FUdpMessageProcessor::ProcessMeshSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 925 · prototype

```
void FUdpMessageProcessor::ProcessMeshSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476933)

Комментарий исходника

```
Processes a Mesh segment.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
```

<a id="sym-477019"></a>

## FUdpMessageProcessor::ProcessUnknownSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 934 · prototype

```
void FUdpMessageProcessor::ProcessUnknownSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo,uint8 SegmentType)
```

[Разбор связанной реализации](symbols-0477.md#sym-476922)

Комментарий исходника

```
Processes an unknown segment type.

@param Segment The segment to process.
@param NodeInfo Details for the node that sent the segment.
@param SegmentType The segment type.
```

<a id="sym-477020"></a>

## FUdpMessageProcessor::TryDeliverMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 942 · prototype

```
void FUdpMessageProcessor::TryDeliverMessage(const TSharedPtr<FUdpReassembledMessage> & ReassembledMessage,FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476925)

Комментарий исходника

```
Try to deliver the message to the transport layer.

@param ReassembledMessage The message to deliver.
@param NodeInfo Details of the node that sent the message.
```

<a id="sym-477021"></a>

## FUdpMessageProcessor::LookupAndCacheMessageType

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 947 · prototype

```
bool FUdpMessageProcessor::LookupAndCacheMessageType(TSharedPtr<FUdpReassembledMessage> & ReassembledMessage)
```

Комментарий исходника

```
Lookup the reassembled message type and try to determine the source struct type.
```

<a id="sym-477022"></a>

## FUdpMessageProcessor::RemoveKnownNode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 954 · prototype

```
void FUdpMessageProcessor::RemoveKnownNode(const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-0477.md#sym-476926)

Комментарий исходника

```
Removes the specified node from the list of known remote endpoints.

@param NodeId The identifier of the node to remove.
```

<a id="sym-477023"></a>

## FUdpMessageProcessor::UpdateKnownNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 958 · prototype

```
void FUdpMessageProcessor::UpdateKnownNodes()
```

[Разбор связанной реализации](symbols-0477.md#sym-476934)

Комментарий исходника

```
Updates all known remote nodes.
```

<a id="sym-477024"></a>

## FUdpMessageProcessor::UpdateSegmenters

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 966 · prototype

```
int32 FUdpMessageProcessor::UpdateSegmenters(FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476942)

Комментарий исходника

```
Updates all segmenters of the specified node.

@param NodeInfo Details for the node to update.
@return The actual number of bytes written or -1 if error
```

<a id="sym-477025"></a>

## FUdpMessageProcessor::UpdateReassemblers

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 974 · prototype

```
bool FUdpMessageProcessor::UpdateReassemblers(FNodeInfo & NodeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476943)

Комментарий исходника

```
Updates all reassemblers of the specified node.

@param NodeInfo Details for the node to update.
@return true if the update was successful
```

<a id="sym-477026"></a>

## FUdpMessageProcessor::UpdateNodesPerVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 977 · prototype

```
void FUdpMessageProcessor::UpdateNodesPerVersion()
```

[Разбор связанной реализации](symbols-0477.md#sym-476944)

Комментарий исходника

```
Updates nodes per protocol version map
```

<a id="sym-477027"></a>

## FUdpMessageProcessor::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 984 · prototype

```
void FUdpMessageProcessor::Tick()
```

[Разбор связанной реализации](symbols-0477.md#sym-476901)

<a id="sym-477028"></a>

## FUdpMessageProcessor::GetKnownNodesAsSnapshot

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1003 · function

```
TArray<FShallowNodeInfo> FUdpMessageProcessor::GetKnownNodesAsSnapshot()
```

AST · строки 1003–1018

```
1005 Объявляет — TArray<FShallowNodeInfo> Result;
1006 Перебор — for (auto& KnownNodePair : KnownNodes)
1008   Объявляет — FNodeInfo& NodeInfo = KnownNodePair.Value;
1009   Вызывает Result.Add( { NodeInfo.Endpoint, NodeInfo.LastSegmentReceivedTime, NodeInfo.NodeId, NodeInfo.ProtocolVersion })
1017 Возвращает Result
```

<a id="sym-477029"></a>

## FUdpMessageProcessor::DrainQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1028 · prototype

```
TOptional<FSentSegmentInfoArray> FUdpMessageProcessor::DrainQueue(FNodeInfo & NodeInfo,FNodeInfo::FWorkQueue & WorkQueue,int64 DrainCount,const bool bDrainOverflow)
```

[Разбор связанной реализации](symbols-0477.md#sym-476939)

Комментарий исходника

```
Drain a given send queue to the drain limit specified on the parameter listed. Also drain the overflow bucket if requested. Overflow
may occasionally fill from pending acks or work queue overflowing.
```

<a id="sym-477030"></a>

## FUdpMessageProcessor::RequeueWork

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1034 · prototype

```
int32 FUdpMessageProcessor::RequeueWork(FNodeInfo & NodeInfo,FNodeInfo::FWorkQueue & WorkQueue,const FSentSegmentInfoArray & ProcessedMessages)
```

[Разбор связанной реализации](symbols-0477.md#sym-476940)

Комментарий исходника

```
Refill the given queue with new work based on the processed messages. They will be put back in the queue to be processed later
in the next round to ensure fairness in the sending of data.
```

<a id="sym-477031"></a>

## FUdpMessageProcessor::ProcessQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1040 · prototype

```
bool FUdpMessageProcessor::ProcessQueue(FNodeInfo & NodeInfo,FNodeInfo::FWorkQueue & WorkQueue,int64 DrainLimit,int32 & BytesSent,bool bShouldDrainOverflowQueue=false)
```

[Разбор связанной реализации](symbols-0477.md#sym-476941)

Комментарий исходника

```
Process a given queue.  This calls into DrainQueue and RequeueWork repeatedly until we reach the drain limit which is the minimum
value of of send capacity.  For example, if DrainLimit is 0 then we work until the send capacity is 0.
```

<a id="sym-477032"></a>

## FUdpMessageProcessor::SendKnownNodesToKnownNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1043 · prototype

```
void FUdpMessageProcessor::SendKnownNodesToKnownNodes()
```

[Разбор связанной реализации](symbols-0477.md#sym-476932)

Комментарий исходника

```
Send our list of known nodes to the known nodes.
```

<a id="sym-477033"></a>

## FUdpMessageProcessor::CanSendKnownNodesToKnownNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1046 · prototype

```
bool FUdpMessageProcessor::CanSendKnownNodesToKnownNodes() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476931)

Комментарий исходника

```
Do we support sending known nodes to our known nodes.
```

<a id="sym-477034"></a>

## FUdpMessageProcessor::StartThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1049 · prototype

```
void FUdpMessageProcessor::StartThread()
```

[Разбор связанной реализации](symbols-0477.md#sym-476884)

Комментарий исходника

```
Start the message processor thread.
```

<a id="sym-477035"></a>

## FUdpMessageProcessor::OnPluginLoadingPhaseComplete

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1052 · prototype

```
void FUdpMessageProcessor::OnPluginLoadingPhaseComplete(ELoadingPhase::Type LoadingPhase,bool bPhaseSuccessful)
```

[Разбор связанной реализации](symbols-0477.md#sym-476885)

Комментарий исходника

```
Delegate invoke when plugin phase has been completed.
```

<a id="sym-477036"></a>

## FUdpMessageProcessor::HandleSocketError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1055 · prototype

```
void FUdpMessageProcessor::HandleSocketError(const TCHAR * ErrorReference,const FNodeInfo & NodeInfo) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476930)

Комментарий исходника

```
Handles a communication error to a particular endpoint.
```

<a id="sym-477037"></a>

## FUdpMessageProcessor::MoreToSend

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1058 · prototype

```
bool FUdpMessageProcessor::MoreToSend()
```

[Разбор связанной реализации](symbols-0477.md#sym-476929)

Комментарий исходника

```
Checks all known nodes to see if any have both segmenters and send windows ready to transmit.
```

<a id="sym-477038"></a>

## FUdpMessageProcessor::AssignNextMessageId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1061 · prototype

```
int32 FUdpMessageProcessor::AssignNextMessageId()
```

[Разбор связанной реализации](symbols-0477.md#sym-476905)

Комментарий исходника

```
Increments and returns the running message ID, bounding it to be non-negative.
```

<a id="sym-477039"></a>

## FUdpMessageProcessor::ConsumeOneOutboundMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 1064 · prototype

```
void FUdpMessageProcessor::ConsumeOneOutboundMessage(const FOutboundMessage & OutboundMessage)
```

[Разбор связанной реализации](symbols-0477.md#sym-476906)

Комментарий исходника

```
Consume an Outbound Message for processing.
```

<a id="sym-477040"></a>

## UE::UdpMessaging::Private::GetMessagingStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 85 · function

```
INetworkMessagingExtension * UE::UdpMessaging::Private::GetMessagingStatistics()
```

AST с фрагментами · строки 85–111

```
87 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
88 Если (IsInGameThread())
90   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
92     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
95 Иначе
97   Вызывает ModularFeatures.LockModularFeatureList()
98   Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
103   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
105     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
109 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
110 Возвращает nullptr
```

<a id="sym-477041"></a>

## UE::UdpMessaging::Private::Register

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 114 · prototype

```
FDelegateHandle UE::UdpMessaging::Private::Register(TStatLogger *)
```

[Разбор связанной реализации](symbols-0478.md#sym-477052)

<a id="sym-477042"></a>

## UE::UdpMessaging::Private::Unregister

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 117 · prototype

```
void UE::UdpMessaging::Private::Unregister(TStatLogger *)
```

[Разбор связанной реализации](symbols-0478.md#sym-477053)

<a id="sym-477043"></a>

## UE::UdpMessaging::Private::GetOutputName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 120 · prototype

```
FString UE::UdpMessaging::Private::GetOutputName(TStatLogger *)
```

Реализация для этой записи пока не установлена.

<a id="sym-477044"></a>

## UE::UdpMessaging::Private::GetHeader

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 123 · prototype

```
FString UE::UdpMessaging::Private::GetHeader(TStatLogger *)
```

Реализация для этой записи пока не установлена.

<a id="sym-477045"></a>

## UE::UdpMessaging::Private::LogOne

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 126 · prototype

```
FString UE::UdpMessaging::Private::LogOne(const TStatType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-477046"></a>

## FUdpMessageProcessorLoggerTyped::FUdpMessageProcessorLoggerTyped

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 133 · function

```
FUdpMessageProcessorLoggerTyped::FUdpMessageProcessorLoggerTyped(const FIPv4Endpoint & Endpoint)
```

AST · строки 133–138

```
135 Вызывает UE::UdpMessaging::Private::Register(this)
136 Записывает в TickHandler значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FUdpMessageProcessorLoggerTyped<TStatType>::GameTick))
137 Вызывает StartLogging(Endpoint)
```

<a id="sym-477047"></a>

## FUdpMessageProcessorLoggerTyped::~FUdpMessageProcessorLoggerTyped

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 140 · function

```
FUdpMessageProcessorLoggerTyped::~FUdpMessageProcessorLoggerTyped()
```

AST · строки 140–147

```
142 Вызывает UE::UdpMessaging::Private::Unregister(this)
143 Вызывает FTSTicker::RemoveTicker(TickHandler)
144 Вызывает GameTick(0)
146 Вызывает Flush()
```

<a id="sym-477048"></a>

## FUdpMessageProcessorLoggerTyped::Flush

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 149 · function

```
void FUdpMessageProcessorLoggerTyped::Flush()
```

AST · строки 149–155

```
151 Если (CSVArchive.IsValid())
153   Вызывает CSVArchive->Flush()
```

<a id="sym-477049"></a>

## FUdpMessageProcessorLoggerTyped::StartLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 157 · function

```
void FUdpMessageProcessorLoggerTyped::StartLogging(const FIPv4Endpoint & Endpoint)
```

AST · строки 157–184

```
159 Объявляет — FString InstanceName = FApp::GetInstanceName();
160 Объявляет — FString EndpointStr = Endpoint.ToString().Replace(TEXT("."), TEXT("_")).Replace(TEXT(":"), TEXT("p"));
161 Объявляет — const FString Filename = FString::Printf(TEXT("%s-%s-%s-%s.csv"),*InstanceName, *EndpointStr, *UE::UdpMessaging::Private::GetOutputName(this), *FDateTime::Now().ToString());
162 Объявляет — const FString DestDir = FPaths::ProjectLogDir() / TEXT("UdpMessaging");
163 Объявляет — const FString FullPath = DestDir / Filename;
165 Если (!IFileManager::Get().MakeDirectory(*DestDir, true))
167   Вызывает UE_LOGF(LogUdpMessaging, Warning, "Error creating log directory: %ls", *DestDir)
170 Записывает в CSVArchive значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FullPath, EFileWrite::FILEWRITE_AllowRead))
171 Если (CSVArchive)
173   Объявляет — UTF8CHAR UTF8BOM[] = { (UTF8CHAR)0xEF, (UTF8CHAR)0xBB, (UTF8CHAR)0xBF };
174   Вызывает CSVArchive->Serialize(&UTF8BOM, UE_ARRAY_COUNT(UTF8BOM) * sizeof(UTF8CHAR))
177 Объявляет — FString CSVHeader = TEXT("Time,") + UE::UdpMessaging::Private::GetHeader(this);
178 Обновляет CSVHeader операцией += с LINE_TERMINATOR
179 Если (CSVArchive.IsValid())
181   Объявляет — FTCHARToUTF8 CSVHeaderUTF8(*CSVHeader);
182   Вызывает CSVArchive->Serialize((UTF8CHAR*)CSVHeaderUTF8.Get(), CSVHeaderUTF8.Length() * sizeof(UTF8CHAR))
```

<a id="sym-477050"></a>

## FUdpMessageProcessorLoggerTyped::StatUpdated

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 186 · function

```
void FUdpMessageProcessorLoggerTyped::StatUpdated(TStatType Stats)
```

AST · строки 186–190

```
188 Объявляет — FWrappedType WrappedType{FDateTime::Now(), MoveTemp(Stats)};
189 Вызывает AsyncStatQueue.Enqueue(MoveTemp(WrappedType))
```

<a id="sym-477051"></a>

## FUdpMessageProcessorLoggerTyped::GameTick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 198 · function

```
bool FUdpMessageProcessorLoggerTyped::GameTick(float DeltaTime)
```

AST · строки 198–225

```
200 Если (!CSVArchive.IsValid())
202   Возвращает true
205 Объявляет — FWrappedType Wrapped;
206 Цикл с условием — while (AsyncStatQueue.Dequeue(Wrapped))
208   Если (!Wrapped.StatData.bComplete && !Wrapped.StatData.bTraced)
210     Переходит к следующей итерации — continue;
212   Если (UE::UdpMessaging::Private::bLogOnlyTracedObjects > 0 && !Wrapped.StatData.bTraced)
214     Переходит к следующей итерации — continue;
217   Объявляет — FString CSVRow = Wrapped.EventTime.ToString() + TEXT(",") + UE::UdpMessaging::Private::LogOne(Wrapped.StatData);
218   Обновляет CSVRow операцией += с LINE_TERMINATOR
220   Объявляет — FTCHARToUTF8 CSVRowUTF8(*CSVRow);
221   Вызывает CSVArchive->Serialize((UTF8CHAR*)CSVRowUTF8.Get(), CSVRowUTF8.Length() * sizeof(UTF8CHAR))
224 Возвращает true
```

<a id="sym-477052"></a>

## UE::UdpMessaging::Private::Register

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 236 · function

```
FDelegateHandle UE::UdpMessaging::Private::Register(TStatLogger *)
```

AST · строки 236–239

```
238 Возвращает {}
```

<a id="sym-477053"></a>

## UE::UdpMessaging::Private::Unregister

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 242 · function

```
void UE::UdpMessaging::Private::Unregister(TStatLogger *)
```

AST · строки 242–244

```
243 Пустое тело функции.
```

<a id="sym-477054"></a>

## UE::UdpMessaging::Private::Register

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 248 · function

```
FDelegateHandle UE::UdpMessaging::Private::Register(FUdpMessageProcessorLoggerTyped<FOutboundTransferStatistics> * Logger)
```

AST · строки 248–255

```
250 Если (INetworkMessagingExtension* Statistics = GetMessagingStatistics())
252   Возвращает Statistics->OnOutboundTransferUpdatedFromThread().AddRaw(Logger, &FUdpMessageProcessorLoggerTyped<FOutboundTransferStatistics>::StatUpdated)
254 Возвращает {}
```

<a id="sym-477055"></a>

## UE::UdpMessaging::Private::Register

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 258 · function

```
FDelegateHandle UE::UdpMessaging::Private::Register(FUdpMessageProcessorLoggerTyped<FInboundTransferStatistics> * Logger)
```

AST · строки 258–265

```
260 Если (INetworkMessagingExtension* Statistics = GetMessagingStatistics())
262   Возвращает Statistics->OnInboundTransferUpdatedFromThread().AddRaw(Logger, &FUdpMessageProcessorLoggerTyped<FInboundTransferStatistics>::StatUpdated)
264 Возвращает {}
```

<a id="sym-477056"></a>

## UE::UdpMessaging::Private::Unregister

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 268 · function

```
void UE::UdpMessaging::Private::Unregister(FUdpMessageProcessorLoggerTyped<FOutboundTransferStatistics> * Logger)
```

AST · строки 268–274

```
270 Если (INetworkMessagingExtension* Statistics = GetMessagingStatistics())
272   Вызывает Statistics->OnOutboundTransferUpdatedFromThread().RemoveAll(Logger)
```

<a id="sym-477057"></a>

## UE::UdpMessaging::Private::Unregister

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 278 · function

```
void UE::UdpMessaging::Private::Unregister(FUdpMessageProcessorLoggerTyped<FInboundTransferStatistics> * Logger)
```

AST · строки 278–284

```
280 Если (INetworkMessagingExtension* Statistics = GetMessagingStatistics())
282   Вызывает Statistics->OnInboundTransferUpdatedFromThread().RemoveAll(Logger)
```

<a id="sym-477058"></a>

## UE::UdpMessaging::Private::GetOutputName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 287 · function

```
FString UE::UdpMessaging::Private::GetOutputName(FUdpMessageProcessorLoggerTyped<FInboundSegmentStat> * Logger)
```

Возвращает результат TEXT с аргументами "InboundSegmentStat". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает TEXT("InboundSegmentStat")
```

<a id="sym-477059"></a>

## UE::UdpMessaging::Private::GetOutputName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 293 · function

```
FString UE::UdpMessaging::Private::GetOutputName(FUdpMessageProcessorLoggerTyped<FNodeInfoStats> * Logger)
```

Возвращает результат TEXT с аргументами "NodeInfo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает TEXT("NodeInfo")
```

<a id="sym-477060"></a>

## UE::UdpMessaging::Private::GetOutputName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 299 · function

```
FString UE::UdpMessaging::Private::GetOutputName(FUdpMessageProcessorLoggerTyped<FOutboundTransferStatistics> * Logger)
```

Возвращает результат TEXT с аргументами "Outbound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает TEXT("Outbound")
```

<a id="sym-477061"></a>

## UE::UdpMessaging::Private::GetOutputName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 305 · function

```
FString UE::UdpMessaging::Private::GetOutputName(FUdpMessageProcessorLoggerTyped<FInboundTransferStatistics> * Logger)
```

Возвращает результат TEXT с аргументами "Inbound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает TEXT("Inbound")
```

<a id="sym-477062"></a>

## UE::UdpMessaging::Private::GetHeader

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 311 · function

```
FString UE::UdpMessaging::Private::GetHeader(FUdpMessageProcessorLoggerTyped<FInboundSegmentStat> * Logger)
```

AST · строки 311–321

```
313 Объявляет — TStringBuilder<512> Builder;
315 Вызывает Builder.Append(TEXT("InEndpoint,"))
316 Вызывает Builder.Append(TEXT("NodeId,"))
317 Вызывает Builder.Append(TEXT("SegmentType,"))
318 Вызывает Builder.Append(TEXT("Filtered,"))
319 Вызывает Builder.Append(TEXT("Size"))
320 Возвращает Builder.ToString()
```

<a id="sym-477063"></a>

## UE::UdpMessaging::Private::GetHeader

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 324 · function

```
FString UE::UdpMessaging::Private::GetHeader(FUdpMessageProcessorLoggerTyped<FOutboundTransferStatistics> * Logger)
```

AST · строки 324–335

```
326 Объявляет — TStringBuilder<512> Builder;
327 Вызывает Builder.Append(TEXT("DestinationId,"))
328 Вызывает Builder.Append(TEXT("MessageId,"))
329 Вызывает Builder.Append(TEXT("BytesToSend,"))
330 Вызывает Builder.Append(TEXT("BytesSent,"))
331 Вызывает Builder.Append(TEXT("BytesAcknowledged,"))
332 Вызывает Builder.Append(TEXT("bIsReliable,"))
333 Вызывает Builder.Append(TEXT("bComplete"))
334 Возвращает Builder.ToString()
```

<a id="sym-477064"></a>

## UE::UdpMessaging::Private::GetHeader

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 338 · function

```
FString UE::UdpMessaging::Private::GetHeader(FUdpMessageProcessorLoggerTyped<FInboundTransferStatistics> * Logger)
```

AST · строки 338–348

```
340 Объявляет — TStringBuilder<512> Builder;
341 Вызывает Builder.Append(TEXT("OriginId,"))
342 Вызывает Builder.Append(TEXT("MessageId,"))
343 Вызывает Builder.Append(TEXT("BytesToReceive,"))
344 Вызывает Builder.Append(TEXT("BytesReceived,"))
345 Вызывает Builder.Append(TEXT("bWasReliablySent,"))
346 Вызывает Builder.Append(TEXT("bComplete"))
347 Возвращает Builder.ToString()
```

<a id="sym-477065"></a>

## UE::UdpMessaging::Private::GetHeader

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 351 · function

```
FString UE::UdpMessaging::Private::GetHeader(FUdpMessageProcessorLoggerTyped<FNodeInfoStats> * Logger)
```

AST · строки 351–359

```
353 Объявляет — TStringBuilder<512> Builder;
354 Вызывает Builder.Append(TEXT("Endpoint,"))
355 Вызывает Builder.Append(TEXT("LastSegmentReceivedTime,"))
356 Вызывает Builder.Append(TEXT("NodeId,"))
357 Вызывает Builder.Append(TEXT("ProtocolVersion"))
358 Возвращает Builder.ToString()
```

<a id="sym-477066"></a>

## UE::UdpMessaging::Private::LogOne

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 362 · function

```
FString UE::UdpMessaging::Private::LogOne(const FInboundSegmentStat & Stat)
```

AST · строки 362–426

```
364 Объявляет — TStringBuilder<512> Builder;
365 Вызывает Builder.Append(Stat.InEndpoint.ToString())
366 Вызывает Builder.Append(TEXT(","))
367 Вызывает Builder.Append(Stat.NodeId.ToString())
368 Вызывает Builder.Append(TEXT(","))
370 Выбор ветви — switch (Stat.SegmentType)
372   Ветка EUdpMessageSegments::Abort
373     Вызывает Builder.Append(TEXT("Abort"))
374     Выходит из ближайшего цикла или switch — break;
376   Ветка EUdpMessageSegments::Acknowledge
377     Вызывает Builder.Append(TEXT("Ack"))
378     Выходит из ближайшего цикла или switch — break;
380   Ветка EUdpMessageSegments::AcknowledgeSegments
381     Вызывает Builder.Append(TEXT("AckSegments"))
382     Выходит из ближайшего цикла или switch — break;
384   Ветка EUdpMessageSegments::Bye
385     Вызывает Builder.Append( TEXT("Bye"))
386     Выходит из ближайшего цикла или switch — break;
388   Ветка EUdpMessageSegments::Data
389     Вызывает Builder.Append( TEXT("Data") )
390     Выходит из ближайшего цикла или switch — break;
392   Ветка EUdpMessageSegments::Hello
393     Вызывает Builder.Append(TEXT("Hello"))
394     Выходит из ближайшего цикла или switch — break;
396   Ветка EUdpMessageSegments::Ping
397     Вызывает Builder.Append(TEXT("Ping"))
398     Выходит из ближайшего цикла или switch — break;
400   Ветка EUdpMessageSegments::Pong
401     Вызывает Builder.Append(TEXT("Pong"))
402     Выходит из ближайшего цикла или switch — break;
404   Ветка EUdpMessageSegments::Retransmit
405     Вызывает Builder.Append(TEXT("Retransmit"))
406     Выходит из ближайшего цикла или switch — break;
408   Ветка EUdpMessageSegments::Timeout
409     Вызывает Builder.Append(TEXT("Timeout"))
410     Выходит из ближайшего цикла или switch — break;
412   Ветка EUdpMessageSegments::Mesh
413     Вызывает Builder.Append(TEXT("Mesh"))
414     Выходит из ближайшего цикла или switch — break;
416   Ветка default
417     Вызывает Builder.Append(TEXT("Unknown"))
418 Операция — ;
420 Вызывает Builder.Append(TEXT(","))
421 Вызывает Builder.Append(FString::FromInt(Stat.bFiltered))
422 Вызывает Builder.Append(TEXT(","))
423 Вызывает Builder.Append(FString::FromInt(Stat.Size))
424 Возвращает Builder.ToString()
```

<a id="sym-477067"></a>

## UE::UdpMessaging::Private::LogOne

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 429 · function

```
FString UE::UdpMessaging::Private::LogOne(const FNodeInfoStats & Stat)
```

AST · строки 429–440

```
431 Объявляет — TStringBuilder<512> Builder;
432 Вызывает Builder.Append(Stat.Endpoint.ToString())
433 Вызывает Builder.Append(TEXT(","))
434 Вызывает Builder.Appendf(TEXT("%s"), *Stat.LastSegmentReceivedTime.EstimatedLocalDateTime().ToString())
435 Вызывает Builder.Append(TEXT(","))
436 Вызывает Builder.Append(Stat.NodeId.ToString())
437 Вызывает Builder.Append(TEXT(","))
438 Вызывает Builder.Append(FString::FromInt(Stat.ProtocolVersion))
439 Возвращает Builder.ToString()
```

<a id="sym-477068"></a>

## UE::UdpMessaging::Private::LogOne

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 443 · function

```
FString UE::UdpMessaging::Private::LogOne(const FOutboundTransferStatistics & Stat)
```

AST · строки 443–460

```
445 Объявляет — TStringBuilder<512> Builder;
446 Вызывает Builder.Append(Stat.DestinationId.ToString())
447 Вызывает Builder.Append(TEXT(","))
448 Вызывает Builder.Append(FString::FromInt(Stat.MessageId))
449 Вызывает Builder.Append(TEXT(","))
450 Вызывает Builder.Append(FString::FromInt(Stat.BytesToSend))
451 Вызывает Builder.Append(TEXT(","))
452 Вызывает Builder.Append(FString::FromInt(Stat.BytesSent))
453 Вызывает Builder.Append(TEXT(","))
454 Вызывает Builder.Append(FString::FromInt(Stat.BytesAcknowledged))
455 Вызывает Builder.Append(TEXT(","))
456 Вызывает Builder.Append(FString::FromInt(Stat.bIsReliable))
457 Вызывает Builder.Append(TEXT(","))
458 Вызывает Builder.Append(FString::FromInt(Stat.bComplete))
459 Возвращает Builder.ToString()
```

<a id="sym-477069"></a>

## UE::UdpMessaging::Private::LogOne

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 463 · function

```
FString UE::UdpMessaging::Private::LogOne(const FInboundTransferStatistics & Stat)
```

AST · строки 463–478

```
465 Объявляет — TStringBuilder<512> Builder;
466 Вызывает Builder.Append(Stat.OriginId.ToString())
467 Вызывает Builder.Append(TEXT(","))
468 Вызывает Builder.Append(FString::FromInt(Stat.MessageId))
469 Вызывает Builder.Append(TEXT(","))
470 Вызывает Builder.Append(FString::FromInt(Stat.BytesToReceive))
471 Вызывает Builder.Append(TEXT(","))
472 Вызывает Builder.Append(FString::FromInt(Stat.BytesReceived))
473 Вызывает Builder.Append(TEXT(","))
474 Вызывает Builder.Append(FString::FromInt(Stat.bWasReliablySent))
475 Вызывает Builder.Append(TEXT(","))
476 Вызывает Builder.Append(FString::FromInt(Stat.bComplete))
477 Возвращает Builder.ToString()
```

<a id="sym-477070"></a>

## UE::UdpMessaging::Private::EnableLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 482 · function

```
void UE::UdpMessaging::Private::EnableLogging()
```

AST · строки 482–489

```
484 Цикл — for (TMap<FIPv4Endpoint, FUdpMessageProcessorLogger*>::TIterator It(Loggers); It; ++It)
486   Вызывает UE_LOGF(LogUdpMessaging, Display, "Starting logging for %ls.", *(It->Key.ToString()))
487   Вызывает It->Value->StartLogging()
```

<a id="sym-477071"></a>

## UE::UdpMessaging::Private::DisableLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 491 · function

```
void UE::UdpMessaging::Private::DisableLogging()
```

AST · строки 491–498

```
493 Цикл — for (TMap<FIPv4Endpoint, FUdpMessageProcessorLogger*>::TIterator It(Loggers); It; ++It)
495   Вызывает UE_LOGF(LogUdpMessaging, Display, "Stopping logging for %ls.", *(It->Key.ToString()))
496   Вызывает It->Value->StopLogging()
```

<a id="sym-477072"></a>

## UE::UdpMessaging::Private::KnownEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 500 · function

```
void UE::UdpMessaging::Private::KnownEndpoints()
```

AST · строки 500–507

```
502 Цикл — for (TMap<FIPv4Endpoint, FUdpMessageProcessorLogger*>::TIterator It(Loggers); It; ++It)
504   Вызывает UE_LOGF(LogUdpMessaging, Display, "Dumping known nodes for %ls.", *(It->Key.ToString()))
505   Вызывает It->Value->DumpKnownNodeInfo()
```

<a id="sym-477073"></a>

## FUdpMessageLoggingImpl::FUdpMessageLoggingImpl

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 521 · function

```
FUdpMessageLoggingImpl::FUdpMessageLoggingImpl(const FIPv4Endpoint & Endpoint,FUdpMessageProcessor * InProcessor)
```

AST · строки 521–528

```
522 Инициализирует — : Inbound(Endpoint) , Outbound(Endpoint) , NodeInfo(Endpoint) , InboundSegmentStat(Endpoint) , Processor(InProcessor)
527 Пустое тело функции.
```

<a id="sym-477074"></a>

## FUdpMessageLoggingImpl::~FUdpMessageLoggingImpl

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 530 · function

```
FUdpMessageLoggingImpl::~FUdpMessageLoggingImpl()
```

AST · строки 530–535

```
532 Вызывает Processor->SetEnableMessageDelegates(false)
534 Вызывает Processor->OnInboundSegmentReceived_UdpMessageProcessorThread().RemoveAll(this)
```

<a id="sym-477075"></a>

## FUdpMessageLoggingImpl::AttachToProcessor

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 537 · function

```
void FUdpMessageLoggingImpl::AttachToProcessor()
```

AST · строки 537–542

```
539 Вызывает Processor->OnInboundSegmentReceived_UdpMessageProcessorThread().AddRaw(this, &FUdpMessageLoggingImpl::InboundMessage)
541 Вызывает Processor->SetEnableMessageDelegates(true)
```

<a id="sym-477076"></a>

## FUdpMessageLoggingImpl::InboundMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 544 · function

```
void FUdpMessageLoggingImpl::InboundMessage(const FUdpMessageProcessor::FInboundSegment & InMessage,const FGuid & NodeId,EUdpMessageSegments SegmentType,bool bFiltered)
```

AST · строки 544–554

```
546 Объявляет — FInboundSegmentStat Stat = { InMessage.Sender, NodeId, SegmentType, bFiltered, InMessage.Data ? InMessage.Data->TotalSize() : 0 };
553 Вызывает InboundSegmentStat.StatUpdated(MoveTemp(Stat))
```

<a id="sym-477077"></a>

## FUdpMessageProcessorLogger::FUdpMessageProcessorLogger

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 564 · function

```
FUdpMessageProcessorLogger::FUdpMessageProcessorLogger(FIPv4Endpoint InEndpoint,uint16 PortNo,FUdpMessageProcessor * InProcessor)
```

AST · строки 564–571

```
565 Инициализирует — : Processor(InProcessor)
567 Записывает в Endpoint значение MoveTemp(InEndpoint)
568 Записывает в Endpoint.Port значение PortNo
570 Вызывает UE::UdpMessaging::Private::Loggers.Add(Endpoint, this)
```

<a id="sym-477078"></a>

## FUdpMessageProcessorLogger::~FUdpMessageProcessorLogger

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 573 · function

```
FUdpMessageProcessorLogger::~FUdpMessageProcessorLogger()
```

Передаёт управление UE::UdpMessaging::Private::Loggers.Remove с аргументами Endpoint. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает UE::UdpMessaging::Private::Loggers.Remove(Endpoint)
```

<a id="sym-477079"></a>

## FUdpMessageProcessorLogger::StartLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 578 · function

```
void FUdpMessageProcessorLogger::StartLogging()
```

AST · строки 578–591

```
580 Если (!Impl)
582   Записывает в Impl значение MakeUnique<FUdpMessageLoggingImpl>(Endpoint, Processor)
584   Вызывает DumpKnownNodeInfo()
586   Вызывает Impl->NodeInfo.Flush()
589   Вызывает Impl->AttachToProcessor()
```

<a id="sym-477080"></a>

## FUdpMessageProcessorLogger::StopLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 593 · function

```
void FUdpMessageProcessorLogger::StopLogging()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает Impl.Reset()
```

<a id="sym-477081"></a>

## FUdpMessageProcessorLogger::IsLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 598 · function

```
bool FUdpMessageProcessorLogger::IsLogging() const
```

Возвращает результат Impl.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает Impl.IsValid()
```

<a id="sym-477082"></a>

## FUdpMessageProcessorLogger::DumpKnownNodeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 603 · function

```
void FUdpMessageProcessorLogger::DumpKnownNodeInfo()
```

AST · строки 603–629

```
605 Объявляет — auto SnapshotStats = [this](FUdpMessageProcessorLoggerTyped<FNodeInfoStats> & NodeInfo) { TArray<FUdpMessageProcessor::FShallowNodeInfo> Snapshot = Processor->GetKnownNodesAsSnapshot(); for (const FUdpMessageProcessor::FShallowNodeInfo& Value : Snapshot) { FNodeInfoStats Stat; Stat.NodeId = Value.NodeId; Stat.Endpoint = Value.Endpoint; Stat.LastSegmentReceivedTime = Value.LastSegmentReceivedTime; Stat.ProtocolVersion = Value.ProtocolVersion; NodeInfo.StatUpdated(MoveTemp(Stat)); } };
620 Если (Impl.IsValid())
622   Вызывает SnapshotStats(Impl->NodeInfo)
624 Иначе
626   Объявляет — FUdpMessageProcessorLoggerTyped<FNodeInfoStats> NodeInfo(Endpoint);
627   Вызывает SnapshotStats(NodeInfo)
```

<a id="sym-477083"></a>

## FUdpMessageProcessorLogger::DumpKnownNodeInfo::__anon00c956940102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.cpp, строка 606 · function

```
FUdpMessageProcessorLogger::DumpKnownNodeInfo::__anon00c956940102(FUdpMessageProcessorLoggerTyped<FNodeInfoStats> & NodeInfo)
```

Лямбда AST · строки 606–618

```
605 Захват лямбды — [this]
607 Объявляет — TArray<FUdpMessageProcessor::FShallowNodeInfo> Snapshot = Processor->GetKnownNodesAsSnapshot();
608 Перебор — for (const FUdpMessageProcessor::FShallowNodeInfo& Value : Snapshot)
610   Объявляет — FNodeInfoStats Stat;
611   Записывает в Stat.NodeId значение Value.NodeId
612   Записывает в Stat.Endpoint значение Value.Endpoint
613   Записывает в Stat.LastSegmentReceivedTime значение Value.LastSegmentReceivedTime
614   Записывает в Stat.ProtocolVersion значение Value.ProtocolVersion
616   Вызывает NodeInfo.StatUpdated(MoveTemp(Stat))
```

<a id="sym-477084"></a>

## FUdpMessageProcessorLogger::FUdpMessageProcessorLogger

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.h, строка 13 · prototype

```
FUdpMessageProcessorLogger::FUdpMessageProcessorLogger(FIPv4Endpoint InEndpoint,uint16 PortNo,FUdpMessageProcessor * InProcessor)
```

[Разбор связанной реализации](symbols-0478.md#sym-477077)

<a id="sym-477085"></a>

## FUdpMessageProcessorLogger::~FUdpMessageProcessorLogger

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.h, строка 14 · prototype

```
FUdpMessageProcessorLogger::~FUdpMessageProcessorLogger()
```

[Разбор связанной реализации](symbols-0478.md#sym-477078)

<a id="sym-477086"></a>

## FUdpMessageProcessorLogger::StartLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.h, строка 17 · prototype

```
void FUdpMessageProcessorLogger::StartLogging()
```

[Разбор связанной реализации](symbols-0478.md#sym-477079)

Комментарий исходника

```
Start enhanced logging for UdpMessageProcessor
```

<a id="sym-477087"></a>

## FUdpMessageProcessorLogger::StopLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.h, строка 20 · prototype

```
void FUdpMessageProcessorLogger::StopLogging()
```

[Разбор связанной реализации](symbols-0478.md#sym-477080)

Комментарий исходника

```
Stop enhanced logging for UdpMessageProcessor
```

<a id="sym-477088"></a>

## FUdpMessageProcessorLogger::IsLogging

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.h, строка 23 · prototype

```
bool FUdpMessageProcessorLogger::IsLogging() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477081)

Комментарий исходника

```
Report the current logging state.
```

<a id="sym-477089"></a>

## FUdpMessageProcessorLogger::DumpKnownNodeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessorLogger.h, строка 26 · prototype

```
void FUdpMessageProcessorLogger::DumpKnownNodeInfo()
```

[Разбор связанной реализации](symbols-0478.md#sym-477082)

Комментарий исходника

```
Dump a report of the current known nodes from the system.
```

<a id="sym-477090"></a>

## FUdpMessageResequencer::FUdpMessageResequencer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 16 · function

```
FUdpMessageResequencer::FUdpMessageResequencer()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-477091"></a>

## FUdpMessageResequencer::FUdpMessageResequencer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 23 · function

```
FUdpMessageResequencer::FUdpMessageResequencer(uint16 InWindowSize)
```

AST · строки 23–25

```
24 Инициализирует — : NextSequence(1)
25 Пустое тело функции.
```

<a id="sym-477092"></a>

## FUdpMessageResequencer::GetNextSequence

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 34 · function

```
uint64 FUdpMessageResequencer::GetNextSequence() const
```

AST · строки 34–37

```
36 Возвращает NextSequence
```

<a id="sym-477093"></a>

## FUdpMessageResequencer::Pop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 44 · function

```
bool FUdpMessageResequencer::Pop(TSharedPtr<FUdpReassembledMessage,ESPMode::ThreadSafe> & OutMessage)
```

AST · строки 44–55

```
46 Если (MessageHeap.HeapTop()->GetSequence() != NextSequence)
48   Возвращает false
51 Вызывает MessageHeap.HeapPop(OutMessage, FSequenceComparer())
52 Операция — NextSequence++
54 Возвращает true
```

<a id="sym-477094"></a>

## FUdpMessageResequencer::Resequence

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 63 · function

```
bool FUdpMessageResequencer::Resequence(const TSharedPtr<FUdpReassembledMessage,ESPMode::ThreadSafe> & Message)
```

AST · строки 63–68

```
65 Вызывает MessageHeap.HeapPush(Message, FSequenceComparer())
67 Возвращает (Message->GetSequence() == NextSequence)
```

<a id="sym-477095"></a>

## FUdpMessageResequencer::Reset

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 71 · function

```
void FUdpMessageResequencer::Reset()
```

AST · строки 71–75

```
73 Вызывает MessageHeap.Reset()
74 Записывает в NextSequence значение 1
```

<a id="sym-477096"></a>

## FUdpMessageResequencer::FSequenceComparer::operator ()

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageResequencer.h, строка 82 · function

```
bool FUdpMessageResequencer::FSequenceComparer::operator ()(const TSharedPtr<FUdpReassembledMessage,ESPMode::ThreadSafe> & A,const TSharedPtr<FUdpReassembledMessage,ESPMode::ThreadSafe> & B) const
```

AST · строки 82–85

```
84 Возвращает A->GetSequence() < B->GetSequence()
```

<a id="sym-477097"></a>

## FUdpMessageSegmenter::FUdpMessageSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 12 · function

```
FUdpMessageSegmenter::FUdpMessageSegmenter(const TSharedRef<FUdpSerializedMessage> & InSerializedMessage,uint16 InSegmentSize)
```

AST · строки 12–20

```
16 Инициализирует — : SegmentSize(InSegmentSize) , SerializedMessage(InSerializedMessage)
19 Вызывает check(InSegmentSize > GetDataSegmentHeaderSize())
```

<a id="sym-477098"></a>

## FUdpMessageSegmenter::~FUdpMessageSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 23 · function

```
FUdpMessageSegmenter::~FUdpMessageSegmenter()
```

AST · строки 23–29

```
25 Если (MessageReader != nullptr)
27   Операция — delete MessageReader
```

<a id="sym-477099"></a>

## FUdpMessageSegmenter::GetMessageSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 35 · function

```
int64 FUdpMessageSegmenter::GetMessageSize() const
```

AST · строки 35–43

```
37 Если (MessageReader == nullptr)
39   Возвращает 0
42 Возвращает MessageReader->TotalSize()
```

<a id="sym-477100"></a>

## FUdpMessageSegmenter::GetNextPendingSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 46 · function

```
bool FUdpMessageSegmenter::GetNextPendingSegment(TArray<uint8> & OutData,uint32 & OutSegment) const
```

AST · строки 46–77

```
48 Если (MessageReader == nullptr)
50   Возвращает false
53 Если (TConstSetBitIterator<> It(PendingSendSegments, EarliestUnackedSegmentId); It)
55   Записывает в OutSegment значение It.GetIndex()
57   Объявляет — uint64 SegmentOffset = static_cast<uint64>(OutSegment) * GetSegmentPayloadSize();
58   Объявляет — uint64 ActualSegmentSize = MessageReader->TotalSize() - SegmentOffset;
60   Если (ActualSegmentSize > GetSegmentPayloadSize())
62     Записывает в ActualSegmentSize значение GetSegmentPayloadSize()
65   Вызывает OutData.Reset(ActualSegmentSize)
66   Вызывает OutData.AddUninitialized(ActualSegmentSize)
68   Вызывает MessageReader->Seek(SegmentOffset)
69   Вызывает MessageReader->Serialize(OutData.GetData(), ActualSegmentSize)
73   Возвращает true
76 Возвращает false
```

<a id="sym-477101"></a>

## FUdpMessageSegmenter::GetPendingSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 80 · function

```
bool FUdpMessageSegmenter::GetPendingSegment(uint32 InSegment,TArray<uint8> & OutData) const
```

AST · строки 80–108

```
82 Если (MessageReader == nullptr)
84   Возвращает false
88 Если (InSegment < (uint32)PendingSendSegments.Num() && PendingSendSegments[InSegment])
90   Объявляет — uint64 SegmentOffset = static_cast<uint64>(InSegment) * GetSegmentPayloadSize();
91   Объявляет — uint64 ActualSegmentSize = MessageReader->TotalSize() - SegmentOffset;
93   Если (ActualSegmentSize > GetSegmentPayloadSize())
95     Записывает в ActualSegmentSize значение GetSegmentPayloadSize()
98   Вызывает OutData.Reset(ActualSegmentSize)
99   Вызывает OutData.AddUninitialized(ActualSegmentSize)
101   Вызывает MessageReader->Seek(SegmentOffset)
102   Вызывает MessageReader->Serialize(OutData.GetData(), ActualSegmentSize)
104   Возвращает true
107 Возвращает false
```

<a id="sym-477102"></a>

## FUdpMessageSegmenter::TryInitialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 111 · function

```
bool FUdpMessageSegmenter::TryInitialize()
```

AST · строки 111–138

```
113 Если (!ensureMsgf(!IsInitialized(), TEXT("Tried to initialize an already initialized segmenter")))
115   Возвращает false
118 Если (SerializedMessage->GetState() != EUdpSerializedMessageState::Complete)
120   Возвращает false
123 Записывает в MessageReader значение SerializedMessage->CreateReader()
124 Записывает в PendingSendSegmentsCount значение (MessageReader->TotalSize() + GetSegmentPayloadSize() - 1) / GetSegmentPayloadSize()
125 Вызывает PendingSendSegments.Init(true, PendingSendSegmentsCount)
126 Если (EnumHasAnyFlags(GetMessageFlags(), EMessageFlags::Reliable))
128   Вызывает AcknowledgeSegments.Init(false, PendingSendSegmentsCount)
130 Иначе
133   Вызывает AcknowledgeSegments.Init(false, 0)
135 Записывает в AcknowledgeSegmentsCount значение 0
137 Возвращает true
```

<a id="sym-477103"></a>

## FUdpMessageSegmenter::IsMessageSerializationDone

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 141 · function

```
bool FUdpMessageSegmenter::IsMessageSerializationDone() const
```

AST · строки 141–144

```
143 Возвращает SerializedMessage == nullptr || SerializedMessage->GetState() != EUdpSerializedMessageState::Incomplete
```

<a id="sym-477104"></a>

## FUdpMessageSegmenter::IsInvalid

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 147 · function

```
bool FUdpMessageSegmenter::IsInvalid() const
```

AST · строки 147–150

```
149 Возвращает (SerializedMessage->GetState() == EUdpSerializedMessageState::Invalid)
```

<a id="sym-477105"></a>

## FUdpMessageSegmenter::GetProtocolVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 153 · function

```
uint8 FUdpMessageSegmenter::GetProtocolVersion() const
```

Возвращает результат SerializedMessage->GetProtocolVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает SerializedMessage->GetProtocolVersion()
```

<a id="sym-477106"></a>

## FUdpMessageSegmenter::GetMessageFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 159 · function

```
EMessageFlags FUdpMessageSegmenter::GetMessageFlags() const
```

Возвращает результат SerializedMessage->GetFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает SerializedMessage->GetFlags()
```

<a id="sym-477107"></a>

## FUdpMessageSegmenter::MarkAsSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 164 · function

```
void FUdpMessageSegmenter::MarkAsSent(uint32 SegmentId)
```

AST · строки 164–172

```
166 Если (SegmentId < (uint32)PendingSendSegments.Num() && PendingSendSegments[SegmentId])
168   Операция — --PendingSendSegmentsCount
169   Записывает в PendingSendSegments[SegmentId] значение false
170   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Marking segment %d of %d as sent (%d outstanding)", SegmentId+1, PendingSendSegments.Num(), PendingSendSegmentsCount)
```

<a id="sym-477108"></a>

## FUdpMessageSegmenter::MarkAsSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 174 · function

```
void FUdpMessageSegmenter::MarkAsSent(const TArray<uint32> & Segments)
```

AST · строки 174–180

```
176 Перебор — for (uint32 Segment : Segments)
178   Вызывает MarkAsSent(Segment)
```

<a id="sym-477109"></a>

## FUdpMessageSegmenter::MarkAsAcknowledged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 182 · function

```
void FUdpMessageSegmenter::MarkAsAcknowledged(uint32 Segment)
```

AST · строки 182–206

```
186 Если (Segment < (uint32)AcknowledgeSegments.Num() && !AcknowledgeSegments[Segment])
188   Операция — ++AcknowledgeSegmentsCount
189   Записывает в AcknowledgeSegments[Segment] значение true
190   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Marked segment %d of %d as acknowledged (%d outstanding)", Segment + 1, AcknowledgeSegments.Num(), AcknowledgeSegments.Num() - AcknowledgeSegmentsCount)
192   Если (Segment == EarliestUnackedSegmentId)
194     Объявляет — const int32 NextUnackedId = AcknowledgeSegments.FindFrom(false, EarliestUnackedSegmentId);
195     Записывает в EarliestUnackedSegmentId значение (NextUnackedId == INDEX_NONE) ? AcknowledgeSegments.Num() : NextUnackedId
200 Если (Segment < (uint32)PendingSendSegments.Num() && PendingSendSegments[Segment])
202   Операция — --PendingSendSegmentsCount
203   Записывает в PendingSendSegments[Segment] значение false
204   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Received acknowledgment for segment %d that was queued or requeued for transmission. Will skip send", Segment + 1)
```

<a id="sym-477110"></a>

## FUdpMessageSegmenter::MarkAsAcknowledged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 208 · function

```
void FUdpMessageSegmenter::MarkAsAcknowledged(const TArray<uint32> & Segments)
```

AST · строки 208–217

```
210 Если (ensure(EnumHasAnyFlags(GetMessageFlags(), EMessageFlags::Reliable)))
212   Перебор — for (const auto& Segment : Segments)
214     Вызывает MarkAsAcknowledged(Segment)
```

<a id="sym-477111"></a>

## FUdpMessageSegmenter::MarkForRetransmission

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 219 · function

```
void FUdpMessageSegmenter::MarkForRetransmission(uint32 SegmentId)
```

AST · строки 219–234

```
221 Если (SegmentId < (uint32)PendingSendSegments.Num() && !PendingSendSegments[SegmentId])
223   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Marking segment %d of %d for retransmission", SegmentId+1, PendingSendSegments.Num())
225   Операция — ++PendingSendSegmentsCount
226   Записывает в PendingSendSegments[SegmentId] значение true
228   Вызывает RetransmittedSegments.Add(SegmentId)
229   Операция — ++RetransmitCount
```

<a id="sym-477112"></a>

## FUdpMessageSegmenter::MarkForRetransmission

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 236 · function

```
void FUdpMessageSegmenter::MarkForRetransmission(const TArray<uint16> & Segments)
```

AST · строки 236–242

```
238 Перебор — for (uint16 Segment : Segments)
240   Вызывает MarkForRetransmission(Segment)
```

<a id="sym-477113"></a>

## FUdpMessageSegmenter::MarkForRetransmission

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 247 · function

```
void FUdpMessageSegmenter::MarkForRetransmission()
```

AST · строки 247–268

```
249 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Marking all %d segments for retransmission", PendingSendSegments.Num())
251 Цикл — for (TBitArray<>::FConstIterator BIt(AcknowledgeSegments, EarliestUnackedSegmentId); BIt; ++BIt)
253   Объявляет — const bool bAcknowledged = BIt.GetValue();
254   Объявляет — const int32 SegmentId = BIt.GetIndex();
255   Если (!bAcknowledged && !PendingSendSegments[SegmentId])
257     Вызывает RetransmittedSegments.Add(SegmentId)
258     Операция — ++RetransmitCount
263 Вызывает PendingSendSegments.Init(true, PendingSendSegments.Num())
264 Записывает в PendingSendSegmentsCount значение PendingSendSegments.Num()
```

<a id="sym-477114"></a>

## FUdpMessageSegmenter::WasRetransmitted

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 270 · function

```
bool FUdpMessageSegmenter::WasRetransmitted(uint32 SegmentId) const
```

AST · строки 270–278

```
272 Если (RetransmitCount == 0)
274   Возвращает false
277 Возвращает RetransmittedSegments.Contains(SegmentId)
```

<a id="sym-477115"></a>

## FUdpMessageSegmenter::EmitPostInitializeTraceEvents

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.cpp, строка 281 · function

```
void FUdpMessageSegmenter::EmitPostInitializeTraceEvents(uint16 InSenderTraceId,uint16 InRecipientTraceId,int32 InMessageId)
```

AST · строки 281–317

```
283 Объявляет — const TVariant<FName, FTopLevelAssetPath> TypeInfo( TInPlaceType<FTopLevelAssetPath>(), SerializedMessage->GetTraceMetadata().TypeInfo);
286 Вызывает TRACE_UDPMESSAGING_MESSAGE_TYPEINFO( InSenderTraceId, InRecipientTraceId, InMessageId, TypeInfo )
293 Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( SerializedMessage->GetTraceMetadata().SerializationStartTime.Cycles, InSenderTraceId, InRecipientTraceId, InMessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::BeginSerialize )
301 Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( SerializedMessage->GetTraceMetadata().SerializationEndTime.Cycles, InSenderTraceId, InRecipientTraceId, InMessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::EndSerialize )
309 Вызывает TRACE_UDPMESSAGING_MESSAGE_SUMMARY( InSenderTraceId, InRecipientTraceId, InMessageId, GetMessageSize(), GetSegmentCount(), GetMessageFlags() )
```

<a id="sym-477116"></a>

## FUdpMessageSegmenter::FUdpMessageSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 37 · prototype

```
FUdpMessageSegmenter::FUdpMessageSegmenter(const TSharedRef<FUdpSerializedMessage> & InSerializedMessage,uint16 InSegmentSize)
```

[Разбор связанной реализации](symbols-0478.md#sym-477097)

Комментарий исходника

```
Creates and initializes a new message segmenter.

Segment size includes UdpMessaging headers (\see GetDataSegmentHeaderSize),
but not UDP/IP headers.

@param InMessage The serialized message to segment.
@param InSegmentSize The target total segment size to divide messages into.
```

<a id="sym-477117"></a>

## FUdpMessageSegmenter::~FUdpMessageSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 43 · prototype

```
FUdpMessageSegmenter::~FUdpMessageSegmenter()
```

[Разбор связанной реализации](symbols-0478.md#sym-477098)

Комментарий исходника

```
Destructor.
```

<a id="sym-477118"></a>

## FUdpMessageSegmenter::GetMessageSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 52 · prototype

```
int64 FUdpMessageSegmenter::GetMessageSize() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477099)

Комментарий исходника

```
Gets the total size of the message in bytes.

@return Message size.
```

<a id="sym-477119"></a>

## FUdpMessageSegmenter::GetNextPendingSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 61 · prototype

```
bool FUdpMessageSegmenter::GetNextPendingSegment(TArray<uint8> & OutData,uint32 & OutSegment) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477100)

Комментарий исходника

```
Gets the next pending segment.

@param OutData Will hold the segment data.
@param OutSegment Will hold the segment number.
@return true if a segment was returned, false if there are no more pending segments.
```

<a id="sym-477120"></a>

## FUdpMessageSegmenter::GetPendingSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 70 · prototype

```
bool FUdpMessageSegmenter::GetPendingSegment(uint32 InSegment,TArray<uint8> & OutData) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477101)

Комментарий исходника

```
Gets the pending segment at.

@param InSegment the segment number we are requesting the data for.
@param OutData Will hold the segment data.
@return true if a segment was returned, false if that segment is no longer pending or the segment number is invalid.
```

<a id="sym-477121"></a>

## FUdpMessageSegmenter::GetPendingSendSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 77 · function

```
const TBitArray<> & FUdpMessageSegmenter::GetPendingSendSegments() const
```

Границы Ctags · строки 77–80

```
79 Возвращает PendingSendSegments
```

<a id="sym-477122"></a>

## FUdpMessageSegmenter::GetPendingSendSegmentsCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 87 · function

```
uint32 FUdpMessageSegmenter::GetPendingSendSegmentsCount() const
```

AST · строки 87–90

```
89 Возвращает PendingSendSegmentsCount
```

<a id="sym-477123"></a>

## FUdpMessageSegmenter::GetAcknowledgedSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 96 · function

```
const TBitArray<> & FUdpMessageSegmenter::GetAcknowledgedSegments() const
```

Границы Ctags · строки 96–99

```
98 Возвращает AcknowledgeSegments
```

<a id="sym-477124"></a>

## FUdpMessageSegmenter::GetAcknowledgedSegmentsCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 106 · function

```
uint32 FUdpMessageSegmenter::GetAcknowledgedSegmentsCount() const
```

AST · строки 106–109

```
108 Возвращает AcknowledgeSegmentsCount
```

<a id="sym-477125"></a>

## FUdpMessageSegmenter::GetSegmentCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 116 · function

```
uint32 FUdpMessageSegmenter::GetSegmentCount() const
```

Возвращает результат PendingSendSegments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает PendingSendSegments.Num()
```

<a id="sym-477126"></a>

## FUdpMessageSegmenter::GetTotalSegmentSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 126 · function

```
uint16 FUdpMessageSegmenter::GetTotalSegmentSize() const
```

AST · строки 126–129

```
128 Возвращает SegmentSize
```

<a id="sym-477127"></a>

## FUdpMessageSegmenter::GetDataSegmentHeaderSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 136 · function

```
uint16 FUdpMessageSegmenter::GetDataSegmentHeaderSize()
```

AST · строки 136–140

```
138 Возвращает FUdpMessageSegment::FHeader::SerializedBytes + FUdpMessageSegment::FDataChunk::FixedSerializedBytes
```

<a id="sym-477128"></a>

## FUdpMessageSegmenter::GetSegmentPayloadSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 147 · function

```
uint16 FUdpMessageSegmenter::GetSegmentPayloadSize() const
```

AST · строки 147–150

```
149 Возвращает SegmentSize - GetDataSegmentHeaderSize()
```

<a id="sym-477129"></a>

## FUdpMessageSegmenter::TryInitialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 157 · prototype

```
bool FUdpMessageSegmenter::TryInitialize()
```

[Разбор связанной реализации](symbols-0478.md#sym-477102)

Комментарий исходника

```
Attempt to initialize an uninitialized segmenter.

@return true if the segmenter was uninitialized and serialization is complete, false otherwise.
```

<a id="sym-477130"></a>

## FUdpMessageSegmenter::IsSendingComplete

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 164 · function

```
bool FUdpMessageSegmenter::IsSendingComplete() const
```

AST · строки 164–167

```
166 Возвращает (PendingSendSegmentsCount == 0)
```

<a id="sym-477131"></a>

## FUdpMessageSegmenter::AreAcknowledgementsComplete

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 174 · function

```
bool FUdpMessageSegmenter::AreAcknowledgementsComplete() const
```

AST · строки 174–177

```
176 Возвращает (AcknowledgeSegmentsCount == AcknowledgeSegments.Num())
```

<a id="sym-477132"></a>

## FUdpMessageSegmenter::IsInitialized

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 184 · function

```
bool FUdpMessageSegmenter::IsInitialized() const
```

AST · строки 184–187

```
186 Возвращает (MessageReader != nullptr)
```

<a id="sym-477133"></a>

## FUdpMessageSegmenter::IsInvalid

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 194 · prototype

```
bool FUdpMessageSegmenter::IsInvalid() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477104)

Комментарий исходника

```
Checks whether this segmenter is invalid.

@return true if the segmenter is invalid, false otherwise.
```

<a id="sym-477134"></a>

## FUdpMessageSegmenter::GetProtocolVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 197 · prototype

```
uint8 FUdpMessageSegmenter::GetProtocolVersion() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477105)

Комментарий исходника

```
Return the Protocol Version for this segmenter.
```

<a id="sym-477135"></a>

## FUdpMessageSegmenter::GetMessageFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 200 · prototype

```
EMessageFlags FUdpMessageSegmenter::GetMessageFlags() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477106)

Комментарий исходника

```
@return the message flags.
```

<a id="sym-477136"></a>

## FUdpMessageSegmenter::MarkAsSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 207 · prototype

```
void FUdpMessageSegmenter::MarkAsSent(uint32 SegmentId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477107)

Комментарий исходника

```
Marks the given segment id as sent.

@param Segment id.
```

<a id="sym-477137"></a>

## FUdpMessageSegmenter::MarkAsSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 214 · prototype

```
void FUdpMessageSegmenter::MarkAsSent(const TArray<uint32> & Segments)
```

[Разбор связанной реализации](symbols-0478.md#sym-477108)

Комментарий исходника

```
Marks the specified segments as sent

@param Segments The acknowledged segments.
```

<a id="sym-477138"></a>

## FUdpMessageSegmenter::MarkAsAcknowledged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 221 · prototype

```
void FUdpMessageSegmenter::MarkAsAcknowledged(uint32 SegmentId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477109)

Комментарий исходника

```
Marks the given segment id as acknowledged.

@param Segment id.
```

<a id="sym-477139"></a>

## FUdpMessageSegmenter::MarkAsAcknowledged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 228 · prototype

```
void FUdpMessageSegmenter::MarkAsAcknowledged(const TArray<uint32> & Segments)
```

[Разбор связанной реализации](symbols-0478.md#sym-477110)

Комментарий исходника

```
Marks the specified segments as acknowledged.

@param Segments The acknowledged segments.
```

<a id="sym-477140"></a>

## FUdpMessageSegmenter::MarkForRetransmission

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 233 · prototype

```
void FUdpMessageSegmenter::MarkForRetransmission()
```

[Разбор связанной реализации](symbols-0478.md#sym-477113)

Комментарий исходника

```
Marks the entire message for retransmission. This does not reset acknowledgements as we only need an acknowledgment for a segement once
```

<a id="sym-477141"></a>

## FUdpMessageSegmenter::MarkForRetransmission

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 238 · prototype

```
void FUdpMessageSegmenter::MarkForRetransmission(uint32 SegmentId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477111)

Комментарий исходника

```
Marks a given segment id for retransmission
```

<a id="sym-477142"></a>

## FUdpMessageSegmenter::MarkForRetransmission

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 246 · prototype

```
void FUdpMessageSegmenter::MarkForRetransmission(const TArray<uint16> & Segments)
```

[Разбор связанной реализации](symbols-0478.md#sym-477112)

Комментарий исходника

```
Marks the specified segments for retransmission.

@param Segments The data segments to retransmit.
@note this function is kept for legacy reasons to be used with FRetransmitChunk which still encodes its segment count on uint16. FRetransmitChunk aren't used in protocol 12 and newer.
```

<a id="sym-477143"></a>

## FUdpMessageSegmenter::WasRetransmitted

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 249 · prototype

```
bool FUdpMessageSegmenter::WasRetransmitted(uint32 SegmentId) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477114)

Комментарий исходника

```
Return whether a segment has been retransmitted.
```

<a id="sym-477144"></a>

## FUdpMessageSegmenter::IsMessageSerializationDone

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 259 · prototype

```
bool FUdpMessageSegmenter::IsMessageSerializationDone() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477103)

Комментарий исходника

```
Checks whether the serialization of the message to segment and send completed. The serialization may be performing asynchronously and can may succeed or fail. The message cannot be segmented
and sent until it was serialized sucessfully.
@return true if the message is serialization is done, false if it still serializing.
@see TryInitialize()
@see IsInvalid()
@see IsInitialized()
```

<a id="sym-477145"></a>

## FUdpMessageSegmenter::EmitPostInitializeTraceEvents

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageSegmenter.h, строка 263 · prototype

```
void FUdpMessageSegmenter::EmitPostInitializeTraceEvents(uint16 InSenderTraceId,uint16 InRecipientTraceId,int32 InMessageId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477115)

Комментарий исходника

```
Once serialization completes, the processor passes in context we use to record facts about this message.
```

<a id="sym-477146"></a>

## UE::UdpMessageTransport::Private::FDenyList::FDenyList

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 58 · function

```
UE::UdpMessageTransport::Private::FDenyList::FDenyList()
```

AST · строки 58–62

```
58 Инициализирует — : ClearDenyList(TEXT("MessageBus.UDP.ClearDenyList"), TEXT("Clear the UDP socket deny list."), FConsoleCommandDelegate::CreateRaw(this, &FDenyList::DoClearDenyCandidateList))
61 Пустое тело функции.
```

<a id="sym-477147"></a>

## UE::UdpMessageTransport::Private::FDenyList::DoClearDenyCandidateList

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 64 · function

```
void UE::UdpMessageTransport::Private::FDenyList::DoClearDenyCandidateList()
```

AST · строки 64–68

```
66 Объявляет — FScopeLock DenyListLock(&DenyListCS);
67 Вызывает DenyCandidateList.Reset()
```

<a id="sym-477148"></a>

## UE::UdpMessageTransport::Private::FDenyList::ShouldAllowEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 70 · function

```
bool UE::UdpMessageTransport::Private::FDenyList::ShouldAllowEndpoint(const FGuid & EndpointNodeId) const
```

AST · строки 70–79

```
72 Объявляет — FScopeLock DenyListLock(&DenyListCS);
73 Объявляет — const FDenyCandidate* DenyCandidate = DenyCandidateList.Find(EndpointNodeId);
74 Если (DenyCandidate && DenyCandidate->EndpointFailureCount > CVarMaxRetriesForBadEndpoint.GetValueOnAnyThread())
76   Возвращает false
78 Возвращает true
```

<a id="sym-477149"></a>

## UE::UdpMessageTransport::Private::FDenyList::HandleEndpointError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 81 · function

```
void UE::UdpMessageTransport::Private::FDenyList::HandleEndpointError(const FGuid & EndpointId)
```

AST · строки 81–95

```
83 Объявляет — FScopeLock DenyListLock(&DenyListCS);
84 Объявляет — FDenyCandidate& DenyCandidate = DenyCandidateList.FindOrAdd(EndpointId);
85 Объявляет — FDateTime CurrentTime = FDateTime::UtcNow();
86 Если ((CurrentTime - DenyCandidate.LastFailTime).GetSeconds() < CVarBadEndpointPeriod.GetValueOnAnyThread())
88   Операция — DenyCandidate.EndpointFailureCount++
90 Иначе
92   Записывает в DenyCandidate.EndpointFailureCount значение 0
94 Записывает в DenyCandidate.LastFailTime значение CurrentTime
```

<a id="sym-477150"></a>

## FUdpMessageTransport::FUdpMessageTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 110 · function

```
FUdpMessageTransport::FUdpMessageTransport(const FIPv4Endpoint & InUnicastEndpoint,const FIPv4Endpoint & InMulticastEndpoint,TArray<FIPv4Endpoint> InStaticEndpoints,TArray<FString> InExcludedEndpointsAsString,uint8 InMulticastTtl)
```

AST · строки 110–126

```
111 Инициализирует — : MessageProcessor(nullptr) , MulticastEndpoint(InMulticastEndpoint) , MulticastReceiver(nullptr) , MulticastSocket(nullptr) , MulticastTtl(InMulticastTtl) , SocketSubsystem(ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)) , TransportHandler(nullptr) , UnicastEndpoint(InUnicastEndpoint) #if PLATFORM_DESKTOP , UnicastReceiver(nullptr) , UnicastSocket(nullptr) #endif , StaticEndpoints(MoveTemp(InStaticEndpoints)) , ExcludedEndpoints(MoveTemp(InExcludedEndpointsAsString))
125 Пустое тело функции.
```

<a id="sym-477151"></a>

## FUdpMessageTransport::~FUdpMessageTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 129 · function

```
FUdpMessageTransport::~FUdpMessageTransport()
```

Передаёт управление StopTransport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает StopTransport()
```

<a id="sym-477152"></a>

## FUdpMessageTransport::OnAppPreExit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 134 · function

```
void FUdpMessageTransport::OnAppPreExit()
```

AST · строки 134–146

```
136 Если (MessageProcessor)
138   Ветка препроцессора — #if PLATFORM_DESKTOP
139     Если (MessageLogger)
141       Вызывает MessageLogger->StopLogging()
144   Вызывает MessageProcessor->WaitAsyncTaskCompletion()
```

<a id="sym-477153"></a>

## FUdpMessageTransport::AddStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 148 · function

```
void FUdpMessageTransport::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 148–158

```
150 Объявляет — bool bAlreadyInSet = false;
151 Вызывает StaticEndpoints.Add(InEndpoint, &bAlreadyInSet)
152 Если (MessageProcessor && !bAlreadyInSet)
154   Вызывает MessageProcessor->AddStaticEndpoint(InEndpoint)
156 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Added StaticEndpoint at %ls", *InEndpoint.ToString())
```

<a id="sym-477154"></a>

## FUdpMessageTransport::RemoveStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 161 · function

```
void FUdpMessageTransport::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 161–169

```
163 Объявляет — int32 NbRemoved = StaticEndpoints.Remove(InEndpoint);
164 Если (MessageProcessor && NbRemoved > 0)
166   Вызывает MessageProcessor->RemoveStaticEndpoint(InEndpoint)
168 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Removed StaticEndpoint at %ls", *InEndpoint.ToString())
```

<a id="sym-477155"></a>

## FUdpMessageTransport::GetDebugName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 174 · function

```
FName FUdpMessageTransport::GetDebugName() const
```

AST · строки 174–177

```
176 Возвращает "UdpMessageTransport"
```

<a id="sym-477156"></a>

## FUdpMessageTransport::GetKnownEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 179 · function

```
TArray<FIPv4Endpoint> FUdpMessageTransport::GetKnownEndpoints() const
```

AST · строки 179–186

```
181 Если (MessageProcessor)
183   Возвращает MessageProcessor->GetKnownEndpoints()
185 Возвращает {}
```

<a id="sym-477157"></a>

## FUdpMessageTransport::GetLatestStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 188 · function

```
FMessageTransportStatistics FUdpMessageTransport::GetLatestStatistics(FGuid NodeId) const
```

AST · строки 188–195

```
190 Если (MessageProcessor)
192   Возвращает MessageProcessor->GetStats(NodeId)
194 Возвращает {}
```

<a id="sym-477158"></a>

## FUdpMessageTransport::GetListeningAddresses

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 197 · function

```
TArray<FIPv4Endpoint> FUdpMessageTransport::GetListeningAddresses() const
```

AST · строки 197–209

```
199 Объявляет — TArray<FIPv4Endpoint> Listeners;
200 Ветка препроцессора — #if PLATFORM_DESKTOP
201   Вызывает Listeners.Add(UnicastEndpoint)
204 Ветка препроцессора — #if PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP
205   Вызывает Listeners.Add(MulticastEndpoint)
208 Возвращает Listeners
```

<a id="sym-477159"></a>

## UE::UdpMessaging::Private::DoJoinMulticastGroup

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 214 · function

```
void UE::UdpMessaging::Private::DoJoinMulticastGroup(const TSharedRef<FInternetAddr> & MulticastAddr,const TSharedPtr<FInternetAddr> & IpAddr,FSocket * MulticastSocket)
```

AST · строки 214–231

```
216 Если (!IpAddr.IsValid())
218   Завершает вызов без значения
220 Объявляет — const bool bJoinedGroup = MulticastSocket->JoinMulticastGroup(*MulticastAddr, *IpAddr);
221 Если (bJoinedGroup)
223   Вызывает UE_LOGF(LogUdpMessaging, Display, "Added local interface '%ls' to multicast group '%ls'", *IpAddr->ToString(false), *MulticastAddr->ToString(true))
226 Иначе
228   Вызывает UE_LOGF(LogUdpMessaging, Warning, "Failed to join multicast group '%ls' on detected local interface '%ls'", *MulticastAddr->ToString(true), *IpAddr->ToString(false))
```

<a id="sym-477160"></a>

## UE::UdpMessaging::Private::JoinedToGroup

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 233 · function

```
void UE::UdpMessaging::Private::JoinedToGroup(const FIPv4Endpoint & UnicastEndpoint,const FIPv4Endpoint & MulticastEndpoint,FSocket * MulticastSocket)
```

AST · строки 233–267

```
235 Ветка препроцессора — #if PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP
236   Объявляет — TSharedRef<FInternetAddr> MulticastAddr = MulticastEndpoint.ToInternetAddr();
237   Если (UnicastEndpoint.Address == FIPv4Address::Any)
239     Объявляет — TArray<TSharedPtr<FInternetAddr>> LocalAdapterAddresses;
240     Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(LocalAdapterAddresses)
242     Объявляет — const bool bShouldBindToLocalHostAddr = LocalAdapterAddresses.Num() == 0;
245     Объявляет — TSharedRef<FInternetAddr> Loopback = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
246     Вызывает Loopback->SetLoopbackAddress()
247     Вызывает LocalAdapterAddresses.Add(Loopback.ToSharedPtr())
250     Перебор — for (const TSharedPtr<FInternetAddr>& LocalIp : LocalAdapterAddresses)
252       Вызывает DoJoinMulticastGroup(MulticastAddr, LocalIp, MulticastSocket)
255     Если (bShouldBindToLocalHostAddr)
257       Объявляет — bool bCanBindAll = false;
258       Вызывает DoJoinMulticastGroup(MulticastAddr, ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll), MulticastSocket)
261   Иначе
263     Объявляет — TSharedRef<FInternetAddr> UnicastAddr = UnicastEndpoint.ToInternetAddr();
264     Вызывает DoJoinMulticastGroup(MulticastAddr, UnicastAddr , MulticastSocket)
```

<a id="sym-477161"></a>

## FUdpMessageTransport::StartTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 271 · function

```
bool FUdpMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

AST с фрагментами · строки 271–389

```
273 Объявляет — const UUdpMessagingSettings* CurrentSettings = GetDefault<UUdpMessagingSettings>();
276 Записывает в TransportHandler значение &Handler
278 Ветка препроцессора — #if PLATFORM_DESKTOP
280   Записывает в UnicastSocket значение FUdpSocketBuilder(TEXT("UdpMessageUnicastSocket")) .AsNonBlocking() .BoundToEndpoint(UnicastEndpoint) .WithMulticastLoopback() .WithMulticastTtl(MulticastTtl) // since this socket is also used to send to multicast addresses .WithReceiveBufferSize(UDP_MESSAGING_RECEIVE_BUFFER_SIZE)
287   Если (UnicastSocket == nullptr)
289     Вызывает UE_LOGF(LogUdpMessaging, Error, "StartTransport failed to create unicast socket on %ls", *UnicastEndpoint.ToString())
290     Возвращает false
292   Иначе
294     Объявляет — int32 PortNo = UnicastSocket->GetPortNo();
295     Вызывает UE_LOGF(LogUdpMessaging, Display, "Unicast socket bound to '%ls:%d'.", *UnicastEndpoint.Address.ToString(), PortNo)
300 Записывает в MulticastSocket значение FUdpSocketBuilder(TEXT("UdpMessageMulticastSocket")) .AsNonBlocking() .AsReusable()
303 Ветка препроцессора — #if PLATFORM_WINDOWS
310   Фрагмент с неоднозначным синтаксисом — .BoundToAddress(UnicastEndpoint.Address) #endif .BoundToPort(MulticastEndpoint.Port) #if
313   Вызывает PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP .WithMulticastLoopback() .WithMulticastTtl(MulticastTtl) .WithMulticastInterface(UnicastEndpoint.Address) #endif .WithReceiveBufferSize(UDP_MESSAGING_RECEIVE_BUFFER_SIZE)
320   Если (MulticastSocket != nullptr)
322     Вызывает UE::UdpMessaging::Private::JoinedToGroup(UnicastEndpoint, MulticastEndpoint, MulticastSocket)
324   Иначе
326     Вызывает UE_LOGF(LogUdpMessaging, Warning, "StartTransport failed to create multicast socket on %ls, joined to %ls with TTL %i", *UnicastEndpoint.ToString(), *MulticastEndpoint.ToString(), MulticastTtl)
328     Ветка препроцессора — #if !PLATFORM_DESKTOP
329       Возвращает false
335   Объявляет — FTimespan ThreadWaitTime = FTimespan::FromMilliseconds(100);
337   Ветка препроцессора — #if PLATFORM_DESKTOP
338     Записывает в MessageProcessor значение new FUdpMessageProcessor(*UnicastSocket, FGuid::NewGuid(), MulticastEndpoint)
339     Ветка препроцессора — #else
340       Вызывает check(MulticastSocket)
341       Записывает в MessageProcessor значение new FUdpMessageProcessor(*MulticastSocket, FGuid::NewGuid(), MulticastEndpoint)
344   Если (CurrentSettings->MaxConcurrentDeserializationTasks > 1)
346     Вызывает UE_LOGF(LogUdpMessaging, Display, "Using asynchronous task graph for message deserialization.")
347     Записывает в DeserializationTasks значение MakeUnique<UE::Tasks::FTaskConcurrencyLimiter>(CurrentSettings->MaxConcurrentDeserializationTasks)
351   Перебор — for (const FIPv4Endpoint& Endpoint : StaticEndpoints)
353     Вызывает MessageProcessor->AddStaticEndpoint(Endpoint)
356   Вызывает MessageProcessor->OnMessageReassembled().BindRaw(this, &FUdpMessageTransport::HandleProcessorMessageReassembled)
357   Вызывает MessageProcessor->OnNodeDiscovered().BindRaw(this, &FUdpMessageTransport::HandleProcessorNodeDiscovered)
358   Вызывает MessageProcessor->OnNodeLost().BindRaw(this, &FUdpMessageTransport::HandleProcessorNodeLost)
359   Вызывает MessageProcessor->OnError().BindRaw(this, &FUdpMessageTransport::HandleProcessorError)
360   Вызывает MessageProcessor->OnErrorSendingToEndpoint_UdpMessageProcessorThread().BindRaw(this, &FUdpMessageTransport::HandleEndpointCommunicationError)
361   Вызывает MessageProcessor->OnCanAcceptEndpoint_UdpMessageProcessorThread().BindRaw(this, &FUdpMessageTransport::HandleProcessorEndpointCheck)
362   Вызывает MessageProcessor->SetShareKnownNodesState(CurrentSettings->bShareKnownNodesWithActiveConnections)
365   Если (MulticastSocket != nullptr)
367     Записывает в MulticastReceiver значение new FUdpSocketReceiver(MulticastSocket, ThreadWaitTime, TEXT("UdpMessageMulticastReceiver"))
368     Вызывает MulticastReceiver->OnDataReceived().BindRaw(this, &FUdpMessageTransport::HandleMulticastSocketDataReceived)
369     Вызывает MulticastReceiver->SetMaxReadBufferSize(65535)
370     Вызывает MulticastReceiver->Start()
372   Иначе
374     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Multicast socket was null so there is no multicast receiver.")
377   Ветка препроцессора — #if PLATFORM_DESKTOP
378     Записывает в UnicastReceiver значение new FUdpSocketReceiver(UnicastSocket, ThreadWaitTime, TEXT("UdpMessageUnicastReceiver"))
380     Вызывает UnicastReceiver->OnDataReceived().BindRaw(this, &FUdpMessageTransport::HandleSocketDataReceived)
381     Вызывает UnicastReceiver->SetMaxReadBufferSize(65535)
382     Вызывает UnicastReceiver->Start()
384     Записывает в MessageLogger значение MakeUnique<FUdpMessageProcessorLogger>(UnicastEndpoint, UnicastSocket ? UnicastSocket->GetPortNo() : 0, MessageProcessor)
387   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Started Transport")
388   Возвращает true
```

<a id="sym-477162"></a>

## FUdpMessageTransport::StopTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 392 · function

```
void FUdpMessageTransport::StopTransport()
```

AST · строки 392–435

```
394 Вызывает StopAutoRepairRoutine()
397 Операция — delete MulticastReceiver
398 Записывает в MulticastReceiver значение nullptr
400 Ветка препроцессора — #if PLATFORM_DESKTOP
401   Операция — delete UnicastReceiver
402   Записывает в UnicastReceiver значение nullptr
405 Операция — delete MessageProcessor
406 Записывает в MessageProcessor значение nullptr
409 Если (MulticastSocket != nullptr)
411   Вызывает SocketSubsystem->DestroySocket(MulticastSocket)
412   Записывает в MulticastSocket значение nullptr
415 Ветка препроцессора — #if PLATFORM_DESKTOP
416   Если (UnicastSocket != nullptr)
418     Вызывает SocketSubsystem->DestroySocket(UnicastSocket)
419     Записывает в UnicastSocket значение nullptr
426 Если (DeserializationTasks)
428   Вызывает DeserializationTasks->Wait()
429   Вызывает DeserializationTasks.Reset()
432 Записывает в TransportHandler значение nullptr
433 Вызывает ErrorFuture.Reset()
434 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Stopped Transport")
```

<a id="sym-477163"></a>

## FUdpMessageTransport::TransportMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 438 · function

```
bool FUdpMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

AST · строки 438–459

```
440 Если (MessageProcessor == nullptr)
442   Возвращает false
445 Если (Context->GetRecipients().Num() > UDP_MESSAGING_MAX_RECIPIENTS)
447   Возвращает false
450 Ветка препроцессора — #if !NO_LOGGING
451   Если (UE_GET_LOG_VERBOSITY(LogUdpMessaging) >= ELogVerbosity::Verbose)
453     Объявляет — FString RecipientStr = FString::JoinBy(Recipients, TEXT("+"), [](const FGuid& Guid) { return Guid.ToString(); });
454     Вызывает UE_LOGF(LogUdpMessaging, Verbose, "TransportMessage %ls from %ls to %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString(), *RecipientStr)
458 Возвращает MessageProcessor->EnqueueOutboundMessage(Context, Recipients)
```

<a id="sym-477164"></a>

## FUdpMessageTransport::TransportMessage::__anon895c02210102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 453 · function

```
FUdpMessageTransport::TransportMessage::__anon895c02210102(const FGuid& Guid)
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — []
453 Возвращает Guid.ToString()
```

<a id="sym-477165"></a>

## FUdpMessageTransport::HandleProcessorMessageReassembled

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 465 · function

```
void FUdpMessageTransport::HandleProcessorMessageReassembled(FUdpReassembledMessageSharedPtr ReassembledMessagePtr,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const FGuid & NodeId)
```

AST · строки 465–514

```
467 Объявляет — TSharedRef<FUdpDeserializedMessage, ESPMode::ThreadSafe> DeserializedMessage = MakeShared<FUdpDeserializedMessage, ESPMode::ThreadSafe>(Attachment);
469 Объявляет — auto DeserializeReassembledMessage = [DeserializedMessage = MoveTemp(DeserializedMessage), TransportHandler = this->TransportHandler, ReassembledMessagePtr = MoveTemp(ReassembledMessagePtr), NodeId](uint32 Slot) { const FUdpReassembledMessage& ReassembledMessage = *ReassembledMessagePtr.Get(); TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), ReassembledMessage.GetTraceMetadata().SenderShortId, ReassembledMessage.GetTraceMetadata().RecipientShortId, ReassembledMessage.GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::BeginDeserialize ); if (DeserializedMessage->Deserialize(ReassembledMessage)) { TransportHandler->ReceiveTransportMessage(DeserializedMessage, NodeId); } else { TWeakObjectPtr<UScriptStruct> TypeInfo = ReassembledMessagePtr->GetMessageTypeInfo(); FString TypeInfoStr = TypeInfo.IsValid() ? TypeInfo->GetName() : TEXT("UNKNOWN TYPE"); UE_LOGF(LogUdpMessaging, Verbose, "Failed to deserialize message of type %ls from %ls", *TypeInfoStr, *NodeId.ToString()); } // We always mark the message as delivered even if we can't deserialize it. There may be some messages that can't be deserialized because of missing type information. ReassembledMessagePtr->MarkDelivered(); TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), ReassembledMessage.GetTraceMetadata().SenderShortId, ReassembledMessage.GetTraceMetadata().RecipientShortId, ReassembledMessage.GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Delivered ); };
504 Если (DeserializationTasks)
507   Вызывает DeserializationTasks->Push(UE_SOURCE_LOCATION, MoveTemp(DeserializeReassembledMessage))
509 Иначе
512   Вызывает DeserializeReassembledMessage(0)
```

<a id="sym-477166"></a>

## FUdpMessageTransport::HandleProcessorMessageReassembled::__anon895c02210202

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 470 · function

```
FUdpMessageTransport::HandleProcessorMessageReassembled::__anon895c02210202(uint32 Slot)
```

Лямбда AST · строки 470–502

```
469 Захват лямбды — [DeserializedMessage = MoveTemp(DeserializedMessage), TransportHandler = this->TransportHandler, ReassembledMessagePtr = MoveTemp(ReassembledMessagePtr), NodeId]
471 Объявляет — const FUdpReassembledMessage& ReassembledMessage = *ReassembledMessagePtr.Get();
473 Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), ReassembledMessage.GetTraceMetadata().SenderShortId, ReassembledMessage.GetTraceMetadata().RecipientShortId, ReassembledMessage.GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::BeginDeserialize )
481 Если (DeserializedMessage->Deserialize(ReassembledMessage))
483   Вызывает TransportHandler->ReceiveTransportMessage(DeserializedMessage, NodeId)
485 Иначе
487   Объявляет — TWeakObjectPtr<UScriptStruct> TypeInfo = ReassembledMessagePtr->GetMessageTypeInfo();
488   Объявляет — FString TypeInfoStr = TypeInfo.IsValid() ? TypeInfo->GetName() : TEXT("UNKNOWN TYPE");
489   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Failed to deserialize message of type %ls from %ls", *TypeInfoStr, *NodeId.ToString())
493 Вызывает ReassembledMessagePtr->MarkDelivered()
495 Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), ReassembledMessage.GetTraceMetadata().SenderShortId, ReassembledMessage.GetTraceMetadata().RecipientShortId, ReassembledMessage.GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Delivered )
```

<a id="sym-477167"></a>

## FUdpMessageTransport::HandleProcessorNodeDiscovered

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 517 · function

```
void FUdpMessageTransport::HandleProcessorNodeDiscovered(const FGuid & DiscoveredNodeId)
```

Передаёт управление TransportHandler->DiscoverTransportNode с аргументами DiscoveredNodeId. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает TransportHandler->DiscoverTransportNode(DiscoveredNodeId)
```

<a id="sym-477168"></a>

## FUdpMessageTransport::HandleProcessorNodeLost

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 523 · function

```
void FUdpMessageTransport::HandleProcessorNodeLost(const FGuid & LostNodeId)
```

Передаёт управление TransportHandler->ForgetTransportNode с аргументами LostNodeId. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает TransportHandler->ForgetTransportNode(LostNodeId)
```

<a id="sym-477169"></a>

## UE::UdpMessageTransport::Private::TokenizeStringAddress

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 530 · function

```
TArray<FString> UE::UdpMessageTransport::Private::TokenizeStringAddress(const FString & Address)
```

AST · строки 530–559

```
532 Объявляет — TArray<FString> Tokens;
533 Объявляет — bool bIsValid = Address.ParseIntoArray(Tokens, TEXT("."), false /*CullEmpty*/) == 4;
534 Если (bIsValid)
536   Перебор — for (const FString& Token : Tokens)
538     Если (!FCString::IsNumeric(*Token))
541       Цикл — for (int32 Index = 0; Index < Token.Len(); ++Index)
543         Объявляет — const TCHAR& Character = Token[Index];
544         Если (!(FChar::IsDigit(Character) || Character == '*' || Character == '?'))
546           Записывает в bIsValid значение false
547           Выходит из ближайшего цикла или switch — break;
551       Если (!bIsValid)
553         Выходит из ближайшего цикла или switch — break;
558 Возвращает Tokens
```

<a id="sym-477170"></a>

## UE::UdpMessageTransport::Private::MatchesIPv4Address

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 561 · function

```
bool UE::UdpMessageTransport::Private::MatchesIPv4Address(const FString & SourceAddress,const FIPv4Address & TargetAddress)
```

AST · строки 561–582

```
563 Объявляет — FString TargetAsString = TargetAddress.ToString();
564 Объявляет — TArray<FString> SourceTokenized = TokenizeStringAddress(SourceAddress);
565 Объявляет — TArray<FString> TargetTokenized = TokenizeStringAddress(TargetAsString);
566 Если (SourceTokenized.Num() == 4 && SourceTokenized.Num() == TargetTokenized.Num())
568   Цикл — for (int32 TokenIndex = 0; TokenIndex < 4; ++TokenIndex)
570     Объявляет — const FString& Source = SourceTokenized[TokenIndex];
571     Объявляет — const FString& Target = TargetTokenized[TokenIndex];
572     Если (!Target.MatchesWildcard(Source))
574       Возвращает false
579   Возвращает true
581 Возвращает true
```

<a id="sym-477171"></a>

## UE::UdpMessageTransport::Private::GetPortNumber

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 584 · function

```
int32 UE::UdpMessageTransport::Private::GetPortNumber(const FString & InPortAsString)
```

AST · строки 584–591

```
586 Если (InPortAsString.IsNumeric())
588   Возвращает FCString::Atoi(*InPortAsString)
590 Возвращает -1
```

<a id="sym-477172"></a>

## FUdpMessageTransport::MatchesEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 596 · function

```
bool FUdpMessageTransport::MatchesEndpoint(const FString & SourceEndpoint,const FIPv4Endpoint & TargetEndpoint)
```

AST · строки 596–614

```
598 Объявляет — using namespace UE::UdpMessageTransport::Private;
599 Если (SourceEndpoint.IsEmpty())
601   Возвращает false
604 Объявляет — TArray<FString> IpPortTokens;
605 Объявляет — const int32 Items = SourceEndpoint.ParseIntoArray(IpPortTokens, TEXT(":"));
606 Если (Items <= 0)
608   Возвращает false
611 Объявляет — const int32 Port = Items == 1 ? 0 : GetPortNumber(IpPortTokens[1]);
612 Возвращает (Port == 0 || Port == TargetEndpoint.Port) && MatchesIPv4Address(IpPortTokens[0], TargetEndpoint.Address)
```

<a id="sym-477173"></a>

## FUdpMessageTransport::HandleProcessorEndpointCheck

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 616 · function

```
bool FUdpMessageTransport::HandleProcessorEndpointCheck(const FGuid & EndpointNodeId,const FIPv4Endpoint & SenderEndpoint)
```

AST · строки 616–634

```
618 Если (CVarEndpointDenyListEnabled.GetValueOnAnyThread())
620   Если (!UE::UdpMessageTransport::Private::GlobalDenyCandidateTable.ShouldAllowEndpoint(EndpointNodeId))
622     Возвращает false
626 Перебор — for (const FString& Endpoint : ExcludedEndpoints)
628   Если (MatchesEndpoint(Endpoint, SenderEndpoint))
630     Возвращает false
633 Возвращает true
```

<a id="sym-477174"></a>

## FUdpMessageTransport::HandleEndpointCommunicationError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 636 · function

```
void FUdpMessageTransport::HandleEndpointCommunicationError(const FGuid & EndpointId,const FIPv4Endpoint &)
```

Передаёт управление UE::UdpMessageTransport::Private::GlobalDenyCandidateTable.HandleEndpointError с аргументами EndpointId. Сам вызов записан как отдельная инструкция.

AST · строки 636–639

```
638 Вызывает UE::UdpMessageTransport::Private::GlobalDenyCandidateTable.HandleEndpointError(EndpointId)
```

<a id="sym-477175"></a>

## FUdpMessageTransport::HandleProcessorError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 641 · function

```
void FUdpMessageTransport::HandleProcessorError()
```

AST · строки 641–671

```
643 Если (!ErrorFuture.IsValid())
647   Объявляет — TWeakPtr<FUdpMessageTransport, ESPMode::ThreadSafe> WeakTransportPtr = AsShared();
648   Записывает в ErrorFuture значение Async(EAsyncExecution::TaskGraphMainThread, [WeakTransport = WeakTransportPtr]() { // Bail out early if the UObject system is not initialized (e.g. at shutdown), since we // won't be able to access the settings CDO even if the transport still exists. if (!UObjectInitialized()) { return; } if (TSharedPtr<FUdpMessageTransport, ESPMode::ThreadSafe> Transport = WeakTransport.Pin()) { const UUdpMessagingSettings* Settings = GetDefault<UUdpMessagingSettings>(); if (Settings->bAutoRepair) { Transport->StartAutoRepairRoutine(Settings->AutoRepairAttemptLimit); } else { UE_LOGF(LogUdpMessaging, Error, "UDP messaging encountered an error. Please restart the service for proper functionality"); } } })
```

<a id="sym-477176"></a>

## FUdpMessageTransport::HandleProcessorError::__anon895c02210302

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 649 · function

```
FUdpMessageTransport::HandleProcessorError::__anon895c02210302()
```

Лямбда AST · строки 649–669

```
648 Захват лямбды — [WeakTransport = WeakTransportPtr]
652 Если (!UObjectInitialized())
654   Завершает вызов без значения
657 Если (TSharedPtr<FUdpMessageTransport, ESPMode::ThreadSafe> Transport = WeakTransport.Pin())
659   Объявляет — const UUdpMessagingSettings* Settings = GetDefault<UUdpMessagingSettings>();
660   Если (Settings->bAutoRepair)
662     Вызывает Transport->StartAutoRepairRoutine(Settings->AutoRepairAttemptLimit)
664   Иначе
666     Вызывает UE_LOGF(LogUdpMessaging, Error, "UDP messaging encountered an error. Please restart the service for proper functionality")
```

<a id="sym-477177"></a>

## FUdpMessageTransport::StartAutoRepairRoutine

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 674 · function

```
void FUdpMessageTransport::StartAutoRepairRoutine(uint32 MaxRetryAttempt)
```

AST · строки 674–705

```
676 Вызывает StopAutoRepairRoutine()
678 Объявляет — TWeakPtr<FUdpMessageTransport, ESPMode::ThreadSafe> WeakTransportPtr = AsShared();
679 Объявляет — FTimespan CheckDelay(0, 0, 1);
680 Объявляет — uint32 CheckNumber = 1;
681 Записывает в AutoRepairHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakTransport = WeakTransportPtr, LastTime = FDateTime::UtcNow(), CheckDelay, CheckNumber, MaxRetryAttempt](float DeltaTime) mutable { QUICK_SCOPE_CYCLE_COUNTER(STAT_FUdpMessageTransport_AutoRepair); bool bContinue = true; FDateTime UtcNow = FDateTime::UtcNow(); if (LastTime + (CheckDelay * CheckNumber) <= UtcNow) { if (auto Transport = WeakTransport.Pin()) { // if the restart fail, continue the routine if we are still under the retry attempt limit bContinue = !Transport->RestartTransport(); bContinue = bContinue && CheckNumber <= MaxRetryAttempt; } // if we do not have a valid transport also stop the routine else { bContinue = false; } ++CheckNumber; LastTime = UtcNow; } return bContinue; }), 1.0f)
704 Вызывает UE_LOGF(LogUdpMessaging, Warning, "UDP messaging encountered an error. Auto repair routine started for reinitialization")
```

<a id="sym-477178"></a>

## FUdpMessageTransport::StartAutoRepairRoutine::__anon895c02210402

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 682 · function

```
FUdpMessageTransport::StartAutoRepairRoutine::__anon895c02210402(float DeltaTime)
```

Лямбда AST · строки 682–703

```
681 Захват лямбды — [WeakTransport = WeakTransportPtr, LastTime = FDateTime::UtcNow(), CheckDelay, CheckNumber, MaxRetryAttempt]
683 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FUdpMessageTransport_AutoRepair)
684 Объявляет — bool bContinue = true;
685 Объявляет — FDateTime UtcNow = FDateTime::UtcNow();
686 Если (LastTime + (CheckDelay * CheckNumber) <= UtcNow)
688   Если (auto Transport = WeakTransport.Pin())
691     Записывает в bContinue значение !Transport->RestartTransport()
692     Записывает в bContinue значение bContinue && CheckNumber <= MaxRetryAttempt
695   Иначе
697     Записывает в bContinue значение false
699   Операция — ++CheckNumber
700   Записывает в LastTime значение UtcNow
702 Возвращает bContinue
```

<a id="sym-477179"></a>

## FUdpMessageTransport::StopAutoRepairRoutine

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 708 · function

```
void FUdpMessageTransport::StopAutoRepairRoutine()
```

AST · строки 708–714

```
710 Если (AutoRepairHandle.IsValid())
712   Вызывает FTSTicker::RemoveTicker(AutoRepairHandle)
```

<a id="sym-477180"></a>

## FUdpMessageTransport::RestartTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 717 · function

```
bool FUdpMessageTransport::RestartTransport()
```

AST · строки 717–722

```
719 Объявляет — IMessageTransportHandler* Handler = TransportHandler;
720 Вызывает StopTransport()
721 Возвращает StartTransport(*Handler)
```

<a id="sym-477181"></a>

## FUdpMessageTransport::HandleMulticastSocketDataReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 724 · function

```
void FUdpMessageTransport::HandleMulticastSocketDataReceived(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & Sender)
```

AST · строки 724–730

```
726 Если (MessageProcessor != nullptr)
728   Вызывает MessageProcessor->EnqueueInboundSegment(Data, Sender)
```

<a id="sym-477182"></a>

## FUdpMessageTransport::HandleSocketDataReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.cpp, строка 733 · function

```
void FUdpMessageTransport::HandleSocketDataReceived(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & Sender)
```

AST · строки 733–739

```
735 Если (MessageProcessor != nullptr)
737   Вызывает MessageProcessor->EnqueueInboundSegment(Data, Sender)
```

<a id="sym-477183"></a>

## FUdpMessageTransport::FUdpMessageTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 54 · prototype

```
FUdpMessageTransport::FUdpMessageTransport(const FIPv4Endpoint & InLocalEndpoint,const FIPv4Endpoint & InMulticastEndpoint,TArray<FIPv4Endpoint> InStaticEndpoints,TArray<FString> InExcludedEndpointsAsString,uint8 InMulticastTtl)
```

[Разбор связанной реализации](symbols-0478.md#sym-477150)

Комментарий исходника

```
Creates and initializes a new instance.

@param InLocalEndpoint The local IP endpoint to receive messages on.
@param InMulticastEndpoint The multicast group endpoint to transport messages to.
@param InStaticEndpoints array of endpoints to include in communication
@param InExcludedEndpoints array of string formatted endpoints to exclude in communication.
@param InMulticastTtl The multicast time-to-live.
```

<a id="sym-477184"></a>

## FUdpMessageTransport::~FUdpMessageTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 61 · prototype

```
FUdpMessageTransport::~FUdpMessageTransport()
```

[Разбор связанной реализации](symbols-0478.md#sym-477151)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-477185"></a>

## FUdpMessageTransport::OnAppPreExit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 64 · prototype

```
void FUdpMessageTransport::OnAppPreExit()
```

[Разбор связанной реализации](symbols-0478.md#sym-477152)

Комментарий исходника

```
Notifies the transport that the application is about to exit.
```

<a id="sym-477186"></a>

## FUdpMessageTransport::MatchesEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 70 · prototype

```
bool FUdpMessageTransport::MatchesEndpoint(const FString & SourceEndpoint,const FIPv4Endpoint & TargetEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477172)

Комментарий исходника

```
Helper method to detect if a given target endpoint matches the wildcard deliminted source endpoint. The source endpoint should be in
 IPv4 format.  A.B.C.D:<OptionalPortNumber>.  Wildcard characters are allowed.
```

<a id="sym-477187"></a>

## FUdpMessageTransport::AddStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 77 · prototype

```
void FUdpMessageTransport::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477153)

Комментарий исходника

```
Add a static endpoint to the transport
@param InEndpoint the endpoint to add
```

<a id="sym-477188"></a>

## FUdpMessageTransport::RemoveStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 83 · prototype

```
void FUdpMessageTransport::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477154)

Комментарий исходника

```
Remove a static endpoint from the transport
@param InEndpoint the endpoint to remove
```

<a id="sym-477189"></a>

## FUdpMessageTransport::GetDebugName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 86 · prototype

```
FName FUdpMessageTransport::GetDebugName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477155)

Комментарий исходника

```
~ IMessageTransport interface
```

<a id="sym-477190"></a>

## FUdpMessageTransport::StartTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 87 · prototype

```
bool FUdpMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477161)

<a id="sym-477191"></a>

## FUdpMessageTransport::StopTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 88 · prototype

```
void FUdpMessageTransport::StopTransport()
```

[Разбор связанной реализации](symbols-0478.md#sym-477162)

<a id="sym-477192"></a>

## FUdpMessageTransport::TransportMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 89 · prototype

```
bool FUdpMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

[Разбор связанной реализации](symbols-0478.md#sym-477163)

<a id="sym-477193"></a>

## FUdpMessageTransport::GetListeningAddresses

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 94 · prototype

```
TArray<FIPv4Endpoint> FUdpMessageTransport::GetListeningAddresses() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477158)

Комментарий исходника

```
Get the IPv4Endpoint listening addresses.
```

<a id="sym-477194"></a>

## FUdpMessageTransport::GetKnownEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 100 · prototype

```
TArray<FIPv4Endpoint> FUdpMessageTransport::GetKnownEndpoints() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477156)

Комментарий исходника

```
Get the known endpoints that are in active communication with the UDP transport. This is information
known by the processor.
```

<a id="sym-477195"></a>

## FUdpMessageTransport::GetLatestStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 105 · prototype

```
FMessageTransportStatistics FUdpMessageTransport::GetLatestStatistics(FGuid NodeId) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477157)

Комментарий исходника

```
Retrieve the latest network statistics for the given node.
```

<a id="sym-477196"></a>

## FUdpMessageTransport::HandleProcessorMessageReassembled

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 110 · prototype

```
void FUdpMessageTransport::HandleProcessorMessageReassembled(FUdpReassembledMessageSharedPtr ReassembledMessagePtr,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477165)

Комментарий исходника

```
Handles received transport messages.
```

<a id="sym-477197"></a>

## FUdpMessageTransport::HandleProcessorNodeDiscovered

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 113 · prototype

```
void FUdpMessageTransport::HandleProcessorNodeDiscovered(const FGuid & DiscoveredNodeId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477167)

Комментарий исходника

```
Handles discovered transport endpoints.
```

<a id="sym-477198"></a>

## FUdpMessageTransport::HandleProcessorNodeLost

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 116 · prototype

```
void FUdpMessageTransport::HandleProcessorNodeLost(const FGuid & LostNodeId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477168)

Комментарий исходника

```
Handles lost transport endpoints.
```

<a id="sym-477199"></a>

## FUdpMessageTransport::HandleProcessorError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 119 · prototype

```
void FUdpMessageTransport::HandleProcessorError()
```

[Разбор связанной реализации](symbols-0478.md#sym-477175)

<a id="sym-477200"></a>

## FUdpMessageTransport::HandleProcessorEndpointCheck

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 122 · prototype

```
bool FUdpMessageTransport::HandleProcessorEndpointCheck(const FGuid & EndpointNodeId,const FIPv4Endpoint & SenderIpAddress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477173)

Комментарий исходника

```
Returns true if we can add this endpoint to the list of nodes we communicate with.
```

<a id="sym-477201"></a>

## FUdpMessageTransport::HandleEndpointCommunicationError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 125 · prototype

```
void FUdpMessageTransport::HandleEndpointCommunicationError(const FGuid & EndpointId,const FIPv4Endpoint & EndpointIdAddress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477174)

Комментарий исходника

```
Handle endpoint communication error.
```

<a id="sym-477202"></a>

## FUdpMessageTransport::StartAutoRepairRoutine

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 128 · prototype

```
void FUdpMessageTransport::StartAutoRepairRoutine(uint32 MaxRetryAttempt)
```

[Разбор связанной реализации](symbols-0478.md#sym-477177)

Комментарий исходника

```
Launches a routine that attempts to restart the transport.
```

<a id="sym-477203"></a>

## FUdpMessageTransport::StopAutoRepairRoutine

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 131 · prototype

```
void FUdpMessageTransport::StopAutoRepairRoutine()
```

[Разбор связанной реализации](symbols-0478.md#sym-477179)

Комментарий исходника

```
Halts any currently running transport restart routine.
```

<a id="sym-477204"></a>

## FUdpMessageTransport::RestartTransport

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 137 · prototype

```
bool FUdpMessageTransport::RestartTransport()
```

[Разбор связанной реализации](symbols-0478.md#sym-477180)

Комментарий исходника

```
Restart the transport using the same Transport handler.
@return true if the restart was successful
```

<a id="sym-477205"></a>

## FUdpMessageTransport::HandleSocketDataReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 140 · prototype

```
void FUdpMessageTransport::HandleSocketDataReceived(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & Sender)
```

[Разбор связанной реализации](symbols-0478.md#sym-477182)

Комментарий исходника

```
Handles received socket data.
```

<a id="sym-477206"></a>

## FUdpMessageTransport::HandleMulticastSocketDataReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 143 · prototype

```
void FUdpMessageTransport::HandleMulticastSocketDataReceived(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & Sender)
```

[Разбор связанной реализации](symbols-0478.md#sym-477181)

Комментарий исходника

```
Handles received socket data for multicast receiver.
```

<a id="sym-477207"></a>

## FUdpMessageTransport::DoClearDenyCandidateList

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageTransport.h, строка 147 · prototype

```
void FUdpMessageTransport::DoClearDenyCandidateList()
```

Комментарий исходника

```
Clear the deny list
```

<a id="sym-477208"></a>

## FUdpReassembledMessage::FUdpReassembledMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 37 · function

```
FUdpReassembledMessage::FUdpReassembledMessage(uint8 InProtocolVersion,EMessageFlags InFlags,int64 MessageSize,uint32 SegmentCount,uint64 InSequence,const FIPv4Endpoint & InSender)
```

AST · строки 37–70

```
38 Инициализирует — : ProtocolVersion(InProtocolVersion) , MessageFlags(InFlags) , PendingSegmentsCount(SegmentCount) , ReceivedBytes(0) , DeliveryStatus(EDeliveryStatus::NotDelivered) , RetransmitRequestsCount(0) , Sender(InSender) , Sequence(InSequence)
49 Если (MessageSize > static_cast<int64>(TNumericLimits<int32>::Max()) || MessageSize <= 0)
51   Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpReassembledMessage: Invalid MessageSize, marking message malformed. Message=%ls, MessageSize=%lli", *Describe(), MessageSize)
53   Записывает в bIsMalformed значение true
55 Если (SegmentCount > static_cast<uint32>(TNumericLimits<int32>::Max()) || SegmentCount == 0)
57   Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpReassembledMessage: Invalid SegmentCount, marking message malformed. Message=%ls, SegmentCount=%u", *Describe(), SegmentCount)
59   Записывает в bIsMalformed значение true
65 Если (!IsMalformed())
67   Записывает в PendingSegments значение TBitArray<>(true, SegmentCount)
68   Вызывает Data.AddUninitialized(MessageSize)
```

<a id="sym-477209"></a>

## FUdpReassembledMessage::~FUdpReassembledMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 72 · prototype

```
FUdpReassembledMessage::~FUdpReassembledMessage()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477210"></a>

## FUdpReassembledMessage::GetProtocolVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 81 · function

```
uint8 FUdpReassembledMessage::GetProtocolVersion() const
```

AST · строки 81–84

```
83 Возвращает ProtocolVersion
```

<a id="sym-477211"></a>

## FUdpReassembledMessage::GetFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 91 · function

```
EMessageFlags FUdpReassembledMessage::GetFlags() const
```

AST · строки 91–94

```
93 Возвращает MessageFlags
```

<a id="sym-477212"></a>

## FUdpReassembledMessage::GetData

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 101 · function

```
const TArray<uint8> & FUdpReassembledMessage::GetData() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Data
```

<a id="sym-477213"></a>

## FUdpReassembledMessage::GetLastSegmentTime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 111 · function

```
FUdpMessagingTime FUdpReassembledMessage::GetLastSegmentTime() const
```

AST · строки 111–114

```
113 Возвращает LastSegmentTime
```

<a id="sym-477214"></a>

## FUdpReassembledMessage::GetPendingSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 121 · function

```
TArray<uint16> FUdpReassembledMessage::GetPendingSegments() const
```

AST · строки 121–134

```
123 Объявляет — TArray<uint16> Result;
125 Если (PendingSegmentsCount > 0)
127   Цикл — for (TConstSetBitIterator<> It(PendingSegments); It; ++It)
129     Вызывает Result.Add(It.GetIndex())
133 Возвращает Result
```

<a id="sym-477215"></a>

## FUdpReassembledMessage::GetTotalSegmentsCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 142 · function

```
uint32 FUdpReassembledMessage::GetTotalSegmentsCount() const
```

Возвращает результат PendingSegments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает PendingSegments.Num()
```

<a id="sym-477216"></a>

## FUdpReassembledMessage::GetPendingSegmentsCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 152 · function

```
uint32 FUdpReassembledMessage::GetPendingSegmentsCount() const
```

AST · строки 152–155

```
154 Возвращает PendingSegmentsCount
```

<a id="sym-477217"></a>

## FUdpReassembledMessage::GetRetransmitRequestsCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 162 · function

```
int32 FUdpReassembledMessage::GetRetransmitRequestsCount() const
```

AST · строки 162–165

```
164 Возвращает RetransmitRequestsCount
```

<a id="sym-477218"></a>

## FUdpReassembledMessage::GetSequence

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 172 · function

```
uint64 FUdpReassembledMessage::GetSequence() const
```

AST · строки 172–175

```
174 Возвращает Sequence
```

<a id="sym-477219"></a>

## FUdpReassembledMessage::IsComplete

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 182 · function

```
bool FUdpReassembledMessage::IsComplete() const
```

AST · строки 182–185

```
184 Возвращает (PendingSegmentsCount == 0)
```

<a id="sym-477220"></a>

## FUdpReassembledMessage::IsInitialized

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 192 · function

```
bool FUdpReassembledMessage::IsInitialized() const
```

AST · строки 192–195

```
194 Возвращает (Data.Num() > 0)
```

<a id="sym-477221"></a>

## FUdpReassembledMessage::NumPendingAcknowledgements

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 200 · function

```
int32 FUdpReassembledMessage::NumPendingAcknowledgements() const
```

Возвращает результат PendingAcknowledgments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает PendingAcknowledgments.Num()
```

<a id="sym-477222"></a>

## FUdpReassembledMessage::GetLastAckTime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 208 · function

```
FUdpMessagingTime FUdpReassembledMessage::GetLastAckTime() const
```

AST · строки 208–211

```
210 Возвращает LastAckTime
```

<a id="sym-477223"></a>

## FUdpReassembledMessage::TakePendingAcknowledgments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 218 · function

```
TArray<uint32> FUdpReassembledMessage::TakePendingAcknowledgments(int32 MaxAckNum,FUdpMessagingTime CurrentTime)
```

AST · строки 218–235

```
220 Вызывает check(MaxAckNum > 0)
222 Записывает в LastAckTime значение CurrentTime
224 Объявляет — TArray<uint32> Temp;
225 Если (PendingAcknowledgments.Num() < MaxAckNum)
227   Вызывает Swap(Temp, PendingAcknowledgments)
229 Иначе
231   Вызывает Temp.Append(PendingAcknowledgments.GetData(), MaxAckNum)
232   Вызывает PendingAcknowledgments.RemoveAt(0, MaxAckNum, EAllowShrinking::No)
234 Возвращает Temp
```

<a id="sym-477224"></a>

## FUdpReassembledMessage::IsDelivered

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 241 · function

```
bool FUdpReassembledMessage::IsDelivered() const
```

Результат определяет оператор == для левого операнда DeliveryStatus и правого операнда EDeliveryStatus::Delivered.

AST · строки 241–244

```
243 Возвращает DeliveryStatus == EDeliveryStatus::Delivered
```

<a id="sym-477225"></a>

## FUdpReassembledMessage::IsPendingDelivery

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 249 · function

```
bool FUdpReassembledMessage::IsPendingDelivery() const
```

Результат определяет оператор == для левого операнда DeliveryStatus и правого операнда EDeliveryStatus::PendingDelivery.

AST · строки 249–252

```
251 Возвращает DeliveryStatus == EDeliveryStatus::PendingDelivery
```

<a id="sym-477226"></a>

## FUdpReassembledMessage::MarkDelivered

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 257 · function

```
void FUdpReassembledMessage::MarkDelivered()
```

Выполняет присваивание DeliveryStatus из EDeliveryStatus::Delivered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в DeliveryStatus значение EDeliveryStatus::Delivered
```

<a id="sym-477227"></a>

## FUdpReassembledMessage::MarkPendingDelivery

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 265 · function

```
void FUdpReassembledMessage::MarkPendingDelivery()
```

Выполняет присваивание DeliveryStatus из EDeliveryStatus::PendingDelivery. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–268

```
267 Записывает в DeliveryStatus значение EDeliveryStatus::PendingDelivery
```

<a id="sym-477228"></a>

## FUdpReassembledMessage::HasFirstSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 273 · function

```
bool FUdpReassembledMessage::HasFirstSegment() const
```

AST · строки 273–280

```
275 Если (PendingSegments.Num() > 0)
277   Возвращает PendingSegments[0] == false
279 Возвращает false
```

<a id="sym-477229"></a>

## FUdpReassembledMessage::Reassemble

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 290 · function

```
void FUdpReassembledMessage::Reassemble(int32 SegmentNumber,int32 SegmentOffset,const TArray<uint8> & SegmentData,const FUdpMessagingTime CurrentTime)
```

AST · строки 290–327

```
292 Если (IsPendingDelivery() || IsMalformed() || !IsInitialized() || SegmentData.Num() == 0)
294   Завершает вызов без значения
296 Иначе
296   Если (!PendingSegments.IsValidIndex(SegmentNumber))
298     Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpReassembledMessage::Reassemble: Invalid Segment Number, ignoring segment. Message=%ls, Segment=%d", *Describe(), SegmentNumber)
300     Завершает вызов без значения
303 Если (PendingSegments[SegmentNumber])
305   Объявляет — const int32 MaxAllowableOffset = Data.Num() - SegmentData.Num();
306   Если (SegmentOffset < 0 || SegmentOffset > MaxAllowableOffset)
308     Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpReassembledMessage::Reassemble: SegmentOffset is invalid or would overflow Data. Message=%ls, Segment=%d, SegmentOffset=%d, SegmentSize=%d, DataSize=%d", *Describe(), SegmentNumber, SegmentOffset, SegmentData.Num(), Data.Num())
310     Завершает вызов без значения
313   Вызывает FMemory::Memcpy(Data.GetData() + SegmentOffset, SegmentData.GetData(), SegmentData.Num())
315   Записывает в PendingSegments[SegmentNumber] значение false
316   Операция — --PendingSegmentsCount
317   Обновляет ReceivedBytes операцией += с SegmentData.Num()
320 Записывает в LastSegmentTime значение CurrentTime
323 Если (EnumHasAnyFlags(GetFlags(), EMessageFlags::Reliable))
325   Вызывает PendingAcknowledgments.AddUnique(SegmentNumber)
```

<a id="sym-477230"></a>

## FUdpReassembledMessage::IsReliable

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 330 · function

```
const bool FUdpReassembledMessage::IsReliable() const
```

AST · строки 330–333

```
332 Возвращает EnumHasAnyFlags(GetFlags(), EMessageFlags::Reliable)
```

<a id="sym-477231"></a>

## FUdpReassembledMessage::IsMalformed

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 339 · function

```
const bool FUdpReassembledMessage::IsMalformed() const
```

AST · строки 339–342

```
341 Возвращает bIsMalformed
```

<a id="sym-477232"></a>

## FUdpReassembledMessage::Describe

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 344 · function

```
FString FUdpReassembledMessage::Describe() const
```

AST · строки 344–347

```
346 Возвращает FString::Printf(TEXT("Sender=%s, Sequence=%llu"), *Sender.ToString(), Sequence)
```

<a id="sym-477233"></a>

## FUdpReassembledMessage::GetReceivedBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 349 · function

```
int32 FUdpReassembledMessage::GetReceivedBytes() const
```

AST · строки 349–352

```
351 Возвращает ReceivedBytes
```

<a id="sym-477234"></a>

## FUdpReassembledMessage::GetMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 354 · function

```
TWeakObjectPtr<UScriptStruct> FUdpReassembledMessage::GetMessageTypeInfo() const
```

AST · строки 354–357

```
356 Возвращает TypeInfo
```

<a id="sym-477235"></a>

## FUdpReassembledMessage::SetMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 359 · function

```
void FUdpReassembledMessage::SetMessageTypeInfo(TWeakObjectPtr<UScriptStruct> InTypeInfo)
```

AST · строки 359–362

```
361 Записывает в TypeInfo значение MoveTemp(InTypeInfo)
```

<a id="sym-477236"></a>

## FUdpReassembledMessage::GetTraceMetadata

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 372 · function

```
const FTraceMetadata & FUdpReassembledMessage::GetTraceMetadata() const
```

Границы Ctags · строки 372–375

```
374 Возвращает TraceMetadata
```

<a id="sym-477237"></a>

## FUdpReassembledMessage::GetTraceMetadata

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpReassembledMessage.h, строка 377 · function

```
FTraceMetadata & FUdpReassembledMessage::GetTraceMetadata()
```

Границы Ctags · строки 377–380

```
379 Возвращает TraceMetadata
```

<a id="sym-477238"></a>

## UdpSerializeMessageTaskDetails::SerializeMessageV10

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 20 · function

```
void UdpSerializeMessageTaskDetails::SerializeMessageV10(FArchive & Archive,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 20–52

```
22 Объявляет — const FName& MessageType = MessageContext->GetMessageTypePathName().GetAssetName();
23 Операция — Archive << const_cast<FName&>(MessageType)
25 Объявляет — const FMessageAddress& Sender = MessageContext->GetSender();
26 Операция — Archive << const_cast<FMessageAddress&>(Sender)
28 Объявляет — const TArray<FMessageAddress>& Recipients = MessageContext->GetRecipients();
29 Операция — Archive << const_cast<TArray<FMessageAddress>&>(Recipients)
31 Объявляет — EMessageScope Scope = MessageContext->GetScope();
32 Операция — Archive << Scope
34 Объявляет — const FDateTime& TimeSent = MessageContext->GetTimeSent();
35 Операция — Archive << const_cast<FDateTime&>(TimeSent)
37 Объявляет — const FDateTime& Expiration = MessageContext->GetExpiration();
38 Операция — Archive << const_cast<FDateTime&>(Expiration)
40 Объявляет — int32 NumAnnotations = MessageContext->GetAnnotations().Num();
41 Операция — Archive << NumAnnotations
43 Перебор — for (const auto& AnnotationPair : MessageContext->GetAnnotations())
45   Операция — Archive << const_cast<FName&>(AnnotationPair.Key)
46   Операция — Archive << const_cast<FString&>(AnnotationPair.Value)
50 Объявляет — FJsonStructSerializerBackend Backend(Archive, EStructSerializerBackendFlags::None);
51 Вызывает FStructSerializer::Serialize(MessageContext->GetMessage(), *MessageContext->GetMessageTypeInfo(), Backend)
```

<a id="sym-477239"></a>

## UdpSerializeMessageTaskDetails::SerializeMessageV11_15

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 55 · function

```
void UdpSerializeMessageTaskDetails::SerializeMessageV11_15(FArchive & Archive,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext,EUdpMessageFormat MessageFormat,const EStructSerializerBackendFlags StructSerializerBackendFlags)
```

AST · строки 55–95

```
57 Объявляет — const FName& MessageType = MessageContext->GetMessageTypePathName().GetAssetName();
58 Операция — Archive << const_cast<FName&>(MessageType)
60 Объявляет — const FMessageAddress& Sender = MessageContext->GetSender();
61 Операция — Archive << const_cast<FMessageAddress&>(Sender)
63 Объявляет — const TArray<FMessageAddress>& Recipients = MessageContext->GetRecipients();
64 Операция — Archive << const_cast<TArray<FMessageAddress>&>(Recipients)
66 Объявляет — EMessageScope Scope = MessageContext->GetScope();
67 Операция — Archive << Scope
69 Объявляет — EMessageFlags Flags = MessageContext->GetFlags();
70 Операция — Archive << Flags
72 Объявляет — const FDateTime& TimeSent = MessageContext->GetTimeSent();
73 Операция — Archive << const_cast<FDateTime&>(TimeSent)
75 Объявляет — const FDateTime& Expiration = MessageContext->GetExpiration();
76 Операция — Archive << const_cast<FDateTime&>(Expiration)
78 Объявляет — int32 NumAnnotations = MessageContext->GetAnnotations().Num();
79 Операция — Archive << NumAnnotations
81 Перебор — for (const auto& AnnotationPair : MessageContext->GetAnnotations())
83   Операция — Archive << const_cast<FName&>(AnnotationPair.Key)
84   Операция — Archive << const_cast<FString&>(AnnotationPair.Value)
88 Вызывает check(MessageFormat == EUdpMessageFormat::CborPlatformEndianness || MessageFormat == EUdpMessageFormat::CborStandardEndianness)
89 Объявляет — uint8 Format = (uint8)(MessageFormat);
90 Операция — Archive << Format
93 Объявляет — FCborStructSerializerBackend Backend(Archive, StructSerializerBackendFlags | (MessageFormat == EUdpMessageFormat::CborStandardEndianness ? EStructSerializerBackendFlags::WriteCborStandardEndianness : EStructSerializerBackendFlags::None));
94 Вызывает FStructSerializer::Serialize(MessageContext->GetMessage(), *MessageContext->GetMessageTypeInfo(), Backend)
```

<a id="sym-477240"></a>

## UdpSerializeMessageTaskDetails::SerializeMessageV16_18

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 98 · function

```
void UdpSerializeMessageTaskDetails::SerializeMessageV16_18(FArchive & Archive,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext,EUdpMessageFormat MessageFormat,const EStructSerializerBackendFlags StructSerializerBackendFlags)
```

AST · строки 98–138

```
100 Объявляет — const FTopLevelAssetPath& MessageType = MessageContext->GetMessageTypePathName();
101 Операция — Archive << const_cast<FTopLevelAssetPath&>(MessageType)
103 Объявляет — const FMessageAddress& Sender = MessageContext->GetSender();
104 Операция — Archive << const_cast<FMessageAddress&>(Sender)
106 Объявляет — const TArray<FMessageAddress>& Recipients = MessageContext->GetRecipients();
107 Операция — Archive << const_cast<TArray<FMessageAddress>&>(Recipients)
109 Объявляет — EMessageScope Scope = MessageContext->GetScope();
110 Операция — Archive << Scope
112 Объявляет — EMessageFlags Flags = MessageContext->GetFlags();
113 Операция — Archive << Flags
115 Объявляет — const FDateTime& TimeSent = MessageContext->GetTimeSent();
116 Операция — Archive << const_cast<FDateTime&>(TimeSent)
118 Объявляет — const FDateTime& Expiration = MessageContext->GetExpiration();
119 Операция — Archive << const_cast<FDateTime&>(Expiration)
121 Объявляет — int32 NumAnnotations = MessageContext->GetAnnotations().Num();
122 Операция — Archive << NumAnnotations
124 Перебор — for (const auto& AnnotationPair : MessageContext->GetAnnotations())
126   Операция — Archive << const_cast<FName&>(AnnotationPair.Key)
127   Операция — Archive << const_cast<FString&>(AnnotationPair.Value)
131 Вызывает check(MessageFormat == EUdpMessageFormat::CborPlatformEndianness || MessageFormat == EUdpMessageFormat::CborStandardEndianness)
132 Объявляет — uint8 Format = (uint8)(MessageFormat);
133 Операция — Archive << Format
136 Объявляет — FCborStructSerializerBackend Backend(Archive, StructSerializerBackendFlags | (MessageFormat == EUdpMessageFormat::CborStandardEndianness ? EStructSerializerBackendFlags::WriteCborStandardEndianness : EStructSerializerBackendFlags::None));
137 Вызывает FStructSerializer::Serialize(MessageContext->GetMessage(), *MessageContext->GetMessageTypeInfo(), Backend)
```

<a id="sym-477241"></a>

## FUdpSerializeMessageTask::DoTask

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 146 · function

```
void FUdpSerializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST с фрагментами · строки 146–268

```
148 Вызывает SCOPED_MESSAGING_TRACE(FUdpSerializeMessageTask_DoTask)
150 Ветка препроцессора — #if UDPMESSAGINGTRACE_ENABLED
151   Объявляет — FUdpSerializedMessage::FTraceMetadata& TraceMetadata = SerializedMessage->GetTraceMetadata();
152   Записывает в TraceMetadata.TypeInfo значение MessageContext->GetMessageTypePathName()
153   Записывает в TraceMetadata.SerializationStartTime значение FUdpMessagingTime::Now()
156 Если (MessageContext->IsValid())
162   Объявляет — const int64 MaxNumSegmentsV10_V11 = (int64)UINT16_MAX;
163   Объявляет — const int64 MaxNumSegments = (int64)INT32_MAX;
165   Операция — static_assert(UUdpMessagingSettings::MaxPacketSize_Min > (UE::UdpMessaging::PacketHeaderBytes + FUdpMessageSegmenter::GetDataSegmentHeaderSize()), "MaxPacketSize should always accommodate fixed headers");
169   Объявляет — const int32 MaxSegmentSize = (int32)GetDefault<UUdpMessagingSettings>()->GetMaxPacketSize() - UE::UdpMessaging::PacketHeaderBytes;
170   Объявляет — const uint16 MaxSegmentPayload = IntCastChecked<uint16>(MaxSegmentSize - FUdpMessageSegmenter::GetDataSegmentHeaderSize());
173   Объявляет — const int32 MaxSegmentSizeV10_V17 = FMath::Min(2048, MaxSegmentSize);
174   Объявляет — const uint16 MaxSegmentPayloadV10_V17 = IntCastChecked<uint16>(MaxSegmentSizeV10_V17 - FUdpMessageSegmenter::GetDataSegmentHeaderSize());
177   Объявляет — int64 ProtocolMaxMessageSize = MaxSegmentPayloadV10_V17 * MaxNumSegmentsV10_V11;
178   Объявляет — FArchive& Archive = SerializedMessage.Get();
179   Объявляет — bool Serialized = true;
180   Выбор ветви — switch (SerializedMessage->GetProtocolVersion())
182     Ветка 10
183       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegmentsV10_V11
184       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV10(Archive, MessageContext)
185       Выходит из ближайшего цикла или switch — break;
187     Ветка 11
188       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegmentsV10_V11
189       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV11_15(Archive, MessageContext, EUdpMessageFormat::CborPlatformEndianness, EStructSerializerBackendFlags::None)
190       Выходит из ближайшего цикла или switch — break;
192     Ветка 12
193       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegments
194       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV11_15(Archive, MessageContext, EUdpMessageFormat::CborPlatformEndianness, EStructSerializerBackendFlags::WriteTextAsComplexString)
195       Выходит из ближайшего цикла или switch — break;
197     Ветка 13
198       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegments
199       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV11_15(Archive, MessageContext, EUdpMessageFormat::CborPlatformEndianness, EStructSerializerBackendFlags::LegacyUE4)
200       Выходит из ближайшего цикла или switch — break;
202     Ветка 14
203       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegments
204       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV11_15(Archive, MessageContext, SerializedMessage->GetFormat(), EStructSerializerBackendFlags::LegacyUE4)
205       Выходит из ближайшего цикла или switch — break;
207     Ветка 15
208       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegments
209       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV11_15(Archive, MessageContext, SerializedMessage->GetFormat(), EStructSerializerBackendFlags::Default)
210       Выходит из ближайшего цикла или switch — break;
212     Ветка 16
213       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegments
214       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV16_18(Archive, MessageContext, SerializedMessage->GetFormat(), EStructSerializerBackendFlags::Default)
215       Выходит из ближайшего цикла или switch — break;
217     Ветка 17
218       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayloadV10_V17 * MaxNumSegments
219       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV16_18(Archive, MessageContext, SerializedMessage->GetFormat(), EStructSerializerBackendFlags::Default)
220       Выходит из ближайшего цикла или switch — break;
222     Ветка 18
223       Записывает в ProtocolMaxMessageSize значение MaxSegmentPayload * MaxNumSegments
224       Вызывает UdpSerializeMessageTaskDetails::SerializeMessageV16_18(Archive, MessageContext, SerializedMessage->GetFormat(), EStructSerializerBackendFlags::Default)
225       Выходит из ближайшего цикла или switch — break;
227     Ветка default
229       Записывает в Serialized значение false
230       Выходит из ближайшего цикла или switch — break;
234   Если (!Serialized)
236     Вызывает UE_LOGF(LogUdpMessaging, Error, "Unsupported Protocol Version message tasked for serialization, discarding...")
237     Вызывает SerializedMessage->UpdateState(EUdpSerializedMessageState::Invalid)
240   Иначе
240     Если (SerializedMessage->TotalSize() > ProtocolMaxMessageSize)
242       Вызывает UE_LOG(LogUdpMessaging, Error, TEXT("Serialized Message total size '%" INT64_FMT "' is over the allowed maximum '%" INT64_FMT "', discarding..."), SerializedMessage->TotalSize(), ProtocolMaxMessageSize)
243       Вызывает SerializedMessage->UpdateState(EUdpSerializedMessageState::Invalid)
245     Иначе
247       Вызывает SerializedMessage->UpdateState(EUdpSerializedMessageState::Complete)
250 Иначе
252   Вызывает SerializedMessage->UpdateState(EUdpSerializedMessageState::Invalid)
255 Ветка препроцессора — #if UDPMESSAGINGTRACE_ENABLED
256   Записывает в TraceMetadata.SerializationEndTime значение FUdpMessagingTime::Now()
259 Вызывает UE_LOG(LogUdpMessaging, Verbose, TEXT("Serialized %s from %s to %" INT64_FMT " bytes"), *MessageContext->GetMessageTypePathName().ToString(), *MessageContext->GetSender().ToString(), SerializedMessage->TotalSize())
262 Объявляет — TSharedPtr<FEvent, ESPMode::ThreadSafe> CompletionEvent = CompletionEventPtr.Pin();
264 Если (CompletionEvent.IsValid())
266   Вызывает CompletionEvent->Trigger()
```

<a id="sym-477242"></a>

## FUdpSerializeMessageTask::GetDesiredThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 271 · function

```
ENamedThreads::Type FUdpSerializeMessageTask::GetDesiredThread()
```

AST · строки 271–274

```
273 Возвращает ENamedThreads::AnyThread
```

<a id="sym-477243"></a>

## FUdpSerializeMessageTask::GetStatId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 277 · function

```
TStatId FUdpSerializeMessageTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FUdpSerializeMessageTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FUdpSerializeMessageTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-477244"></a>

## FUdpSerializeMessageTask::GetSubsequentsMode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.cpp, строка 283 · function

```
ESubsequentsMode::Type FUdpSerializeMessageTask::GetSubsequentsMode()
```

AST · строки 283–286

```
285 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-477245"></a>

## FUdpSerializeMessageTask::FUdpSerializeMessageTask

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.h, строка 27 · function

```
FUdpSerializeMessageTask::FUdpSerializeMessageTask(TSharedRef<IMessageContext,ESPMode::ThreadSafe> InMessageContext,TSharedRef<FUdpSerializedMessage,ESPMode::ThreadSafe> InSerializedMessage,TSharedPtr<FEvent,ESPMode::ThreadSafe> InCompletionEvent)
```

AST · строки 27–31

```
28 Инициализирует — : CompletionEventPtr(InCompletionEvent) , MessageContext(InMessageContext) , SerializedMessage(InSerializedMessage)
31 Пустое тело функции.
```

<a id="sym-477246"></a>

## FUdpSerializeMessageTask::DoTask

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.h, строка 41 · prototype

```
void FUdpSerializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0478.md#sym-477241)

Комментарий исходника

```
Performs the actual task.

@param CurrentThread The thread that this task is executing on.
@param MyCompletionGraphEvent The completion event.
```

<a id="sym-477247"></a>

## FUdpSerializeMessageTask::GetDesiredThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.h, строка 48 · prototype

```
ENamedThreads::Type FUdpSerializeMessageTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-0478.md#sym-477242)

Комментарий исходника

```
Returns the name of the thread that this task should run on.

@return Thread name.
```

<a id="sym-477248"></a>

## FUdpSerializeMessageTask::GetStatId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.h, строка 55 · prototype

```
TStatId FUdpSerializeMessageTask::GetStatId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477243)

Комментарий исходника

```
Gets the task's stats tracking identifier.

@return Stats identifier.
```

<a id="sym-477249"></a>

## FUdpSerializeMessageTask::GetSubsequentsMode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializeMessageTask.h, строка 62 · prototype

```
ESubsequentsMode::Type FUdpSerializeMessageTask::GetSubsequentsMode()
```

[Разбор связанной реализации](symbols-0478.md#sym-477244)

Комментарий исходника

```
Gets the mode for tracking subsequent tasks.

@return Always track subsequent tasks.
```

<a id="sym-477250"></a>

## FUdpSerializedMessage::FUdpSerializedMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 41 · function

```
FUdpSerializedMessage::FUdpSerializedMessage(EUdpMessageFormat InMessageFormat,uint8 InProtocolVersion,EMessageFlags InFlags)
```

AST · строки 41–53

```
42 Инициализирует — : FMemoryWriter(DataArray, true) , State(EUdpSerializedMessageState::Incomplete) , Flags(InFlags) , Format(InMessageFormat) , ProtocolVersion(InProtocolVersion)
49 Если (ProtocolVersion < 11)
51   Записывает в Flags значение EMessageFlags::None
```

<a id="sym-477251"></a>

## FUdpSerializedMessage::CreateReader

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 64 · function

```
FArchive * FUdpSerializedMessage::CreateReader()
```

AST · строки 64–67

```
66 Возвращает new FMemoryReader(DataArray, true)
```

<a id="sym-477252"></a>

## FUdpSerializedMessage::GetDataArray

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 75 · function

```
const TArray<uint8> & FUdpSerializedMessage::GetDataArray()
```

Границы Ctags · строки 75–78

```
77 Возвращает DataArray
```

<a id="sym-477253"></a>

## FUdpSerializedMessage::GetState

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 86 · function

```
EUdpSerializedMessageState FUdpSerializedMessage::GetState() const
```

Возвращает результат State.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает State.load(std::memory_order_acquire)
```

<a id="sym-477254"></a>

## FUdpSerializedMessage::UpdateState

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 97 · function

```
void FUdpSerializedMessage::UpdateState(EUdpSerializedMessageState InState)
```

Передаёт управление State.store с аргументами InState, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает State.store(InState, std::memory_order_release)
```

<a id="sym-477255"></a>

## FUdpSerializedMessage::GetFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 103 · function

```
EMessageFlags FUdpSerializedMessage::GetFlags() const
```

AST · строки 103–106

```
105 Возвращает Flags
```

<a id="sym-477256"></a>

## FUdpSerializedMessage::GetProtocolVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 109 · function

```
uint8 FUdpSerializedMessage::GetProtocolVersion() const
```

AST · строки 109–112

```
111 Возвращает ProtocolVersion
```

<a id="sym-477257"></a>

## FUdpSerializedMessage::GetFormat

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 115 · function

```
EUdpMessageFormat FUdpSerializedMessage::GetFormat() const
```

AST · строки 115–118

```
117 Возвращает Format
```

<a id="sym-477258"></a>

## FUdpSerializedMessage::GetTraceMetadata

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 128 · function

```
const FTraceMetadata & FUdpSerializedMessage::GetTraceMetadata() const
```

Границы Ctags · строки 128–131

```
130 Возвращает TraceMetadata
```

<a id="sym-477259"></a>

## FUdpSerializedMessage::GetTraceMetadata

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpSerializedMessage.h, строка 133 · function

```
FTraceMetadata & FUdpSerializedMessage::GetTraceMetadata()
```

Границы Ctags · строки 133–136

```
135 Возвращает TraceMetadata
```

<a id="sym-477260"></a>

## FUdpMessageTunnel::FUdpMessageTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 21 · function

```
FUdpMessageTunnel::FUdpMessageTunnel(const FIPv4Endpoint & InUnicastEndpoint,const FIPv4Endpoint & InMulticastEndpoint)
```

AST с фрагментами · строки 21–70

```
22 Инициализирует — : Listener(nullptr) , MulticastEndpoint(InMulticastEndpoint) , Stopping(false) , Thread(nullptr) , TotalInboundBytes(0) , TotalOutboundBytes(0)
29 Записывает в UnicastSocket значение FUdpSocketBuilder(TEXT("UdpMessageUnicastSocket")) .AsNonBlocking() .BoundToEndpoint(InUnicastEndpoint) .WithReceiveBufferSize(UDP_MESSAGING_RECEIVE_BUFFER_SIZE)
34 Если (UnicastSocket == nullptr)
36   Вызывает UE_LOGF(LogUdpMessaging, Error, "UdpMessageTunnel failed to create unicast socket on %ls", *InUnicastEndpoint.ToString())
37   Записывает в Stopping значение true
41 Записывает в MulticastSocket значение FUdpSocketBuilder(TEXT("UdpMessageMulticastSocket")) .AsNonBlocking() .AsReusable()
44 Ветка препроцессора — #if PLATFORM_WINDOWS
50   Фрагмент с неоднозначным синтаксисом — .
50   Вызывает BoundToAddress(InUnicastEndpoint.Address) #endif .BoundToPort(InMulticastEndpoint.Port) .JoinedToGroup(InMulticastEndpoint.Address, InUnicastEndpoint.Address) .WithMulticastLoopback() .WithMulticastTtl(1) .WithMulticastInterface(InUnicastEndpoint.Address) .WithReceiveBufferSize(UDP_MESSAGING_RECEIVE_BUFFER_SIZE)
59   Если (MulticastSocket == nullptr)
61     Вызывает UE_LOGF(LogUdpMessaging, Error, "UdpMessageTunnel failed to create multicast socket on %ls, joined to %ls", *InUnicastEndpoint.ToString(), *InMulticastEndpoint.ToString())
62     Записывает в Stopping значение true
66   Если (!Stopping)
68     Записывает в Thread значение FRunnableThread::Create(this, TEXT("FUdpMessageTunnel"), 128 * 1024, TPri_AboveNormal)
```

<a id="sym-477261"></a>

## FUdpMessageTunnel::~FUdpMessageTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 73 · function

```
FUdpMessageTunnel::~FUdpMessageTunnel()
```

AST · строки 73–93

```
75 Если (Thread != nullptr)
77   Вызывает Thread->Kill(true)
78   Операция — delete Thread
82 Если (MulticastSocket != nullptr)
84   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(MulticastSocket)
85   Записывает в MulticastSocket значение nullptr
88 Если (UnicastSocket != nullptr)
90   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(UnicastSocket)
91   Записывает в UnicastSocket значение nullptr
```

<a id="sym-477262"></a>

## FUdpMessageTunnel::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 99 · function

```
FSingleThreadRunnable * FUdpMessageTunnel::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 99–102

```
101 Возвращает this
```

<a id="sym-477263"></a>

## FUdpMessageTunnel::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 105 · function

```
bool FUdpMessageTunnel::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-477264"></a>

## FUdpMessageTunnel::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 111 · function

```
uint32 FUdpMessageTunnel::Run()
```

AST · строки 111–120

```
113 Цикл с условием — while (!Stopping)
115   Вызывает Update()
116   Вызывает FPlatformProcess::Sleep(0.0f)
119 Возвращает 0
```

<a id="sym-477265"></a>

## FUdpMessageTunnel::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 123 · function

```
void FUdpMessageTunnel::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в Stopping значение true
```

<a id="sym-477266"></a>

## FUdpMessageTunnel::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 129 · function

```
void FUdpMessageTunnel::Exit()
```

AST · строки 129–132

```
130 Пустое тело функции.
```

<a id="sym-477267"></a>

## FUdpMessageTunnel::Connect

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 138 · function

```
bool FUdpMessageTunnel::Connect(const FIPv4Endpoint & RemoteEndpoint)
```

AST · строки 138–157

```
140 Объявляет — FSocket* Socket = FTcpSocketBuilder(TEXT("FUdpMessageTunnel.RemoteConnection"));
142 Если (Socket == nullptr)
144   Возвращает false
147 Если (!Socket->Connect(*RemoteEndpoint.ToInternetAddr()))
149   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
151   Возвращает false
154 Вызывает PendingConnections.Enqueue(MakeShareable(new FUdpMessageTunnelConnection(Socket, RemoteEndpoint)))
156 Возвращает true
```

<a id="sym-477268"></a>

## FUdpMessageTunnel::GetConnections

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 160 · function

```
int32 FUdpMessageTunnel::GetConnections(TArray<TSharedPtr<IUdpMessageTunnelConnection>> & OutConnections)
```

AST · строки 160–170

```
162 Объявляет — FScopeLock Lock(&CriticalSection);
164 Перебор — for (const auto& Connection : Connections)
166   Вызывает OutConnections.Add(Connection)
169 Возвращает OutConnections.Num()
```

<a id="sym-477269"></a>

## FUdpMessageTunnel::GetTotalInboundBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 173 · function

```
uint64 FUdpMessageTunnel::GetTotalInboundBytes() const
```

AST · строки 173–176

```
175 Возвращает TotalInboundBytes
```

<a id="sym-477270"></a>

## FUdpMessageTunnel::GetTotalOutboundBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 179 · function

```
uint64 FUdpMessageTunnel::GetTotalOutboundBytes() const
```

AST · строки 179–182

```
181 Возвращает TotalOutboundBytes
```

<a id="sym-477271"></a>

## FUdpMessageTunnel::IsServerRunning

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 185 · function

```
bool FUdpMessageTunnel::IsServerRunning() const
```

AST · строки 185–188

```
187 Возвращает (Listener != nullptr)
```

<a id="sym-477272"></a>

## FUdpMessageTunnel::OnConnectionsChanged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 191 · function

```
FSimpleDelegate & FUdpMessageTunnel::OnConnectionsChanged()
```

Границы Ctags · строки 191–194

```
193 Возвращает ConnectionsChangedDelegate
```

<a id="sym-477273"></a>

## FUdpMessageTunnel::StartServer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 197 · function

```
void FUdpMessageTunnel::StartServer(const FIPv4Endpoint & LocalEndpoint)
```

AST · строки 197–203

```
199 Вызывает StopServer()
201 Записывает в Listener значение new FTcpListener(LocalEndpoint)
202 Вызывает Listener->OnConnectionAccepted().BindRaw(this, &FUdpMessageTunnel::HandleListenerConnectionAccepted)
```

<a id="sym-477274"></a>

## FUdpMessageTunnel::StopServer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 206 · function

```
void FUdpMessageTunnel::StopServer()
```

AST · строки 206–210

```
208 Операция — delete Listener
209 Записывает в Listener значение nullptr
```

<a id="sym-477275"></a>

## FUdpMessageTunnel::RemoveExpiredNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 216 · function

```
void FUdpMessageTunnel::RemoveExpiredNodes(TMap<FGuid,FNodeInfo> & Nodes)
```

AST · строки 216–225

```
218 Цикл — for (TMap<FGuid, FNodeInfo>::TIterator It(Nodes); It; ++It)
220   Если (CurrentTime - It.Value().LastDatagramReceivedTime > FTimespan::FromMinutes(2.0))
222     Вызывает It.RemoveCurrent()
```

<a id="sym-477276"></a>

## FUdpMessageTunnel::TcpToUdp

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 228 · function

```
void FUdpMessageTunnel::TcpToUdp()
```

AST · строки 228–282

```
230 Объявляет — TArray<TSharedPtr<FUdpMessageTunnelConnection>>::TIterator It(Connections);
231 Объявляет — TSharedPtr<FArrayReader, ESPMode::ThreadSafe> Payload;
233 Цикл с условием — while (It && UnicastSocket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::Zero()))
235   Если ((*It)->Receive(Payload))
237     Объявляет — FUdpMessageSegment::FHeader Header;
238     Операция — *Payload << Header
241     Если (Header.ProtocolVersion > UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION)
243       Завершает вызов без значения
246     Вызывает Payload->Seek(0)
249     Объявляет — FNodeInfo& RemoteNode = RemoteNodes.FindOrAdd(Header.SenderNodeId);
250     Записывает в RemoteNode.Connection значение *It
251     Записывает в RemoteNode.LastDatagramReceivedTime значение CurrentTime
253     Обновляет TotalInboundBytes операцией += с Payload->Num()
256     Объявляет — FIPv4Endpoint RecipientEndpoint;
258     Если (Header.RecipientNodeId.IsValid())
260       Объявляет — FNodeInfo* LocalNode = LocalNodes.Find(Header.RecipientNodeId);
262       Если (LocalNode == nullptr)
264         Переходит к следующей итерации — continue;
267       Записывает в RecipientEndpoint значение LocalNode->Endpoint
269     Иначе
271       Записывает в RecipientEndpoint значение MulticastEndpoint
274     Объявляет — int32 BytesSent = 0;
275     Вызывает UnicastSocket->SendTo(Payload->GetData(), Payload->Num(), BytesSent, *RecipientEndpoint.ToInternetAddr())
277   Иначе
279     Операция — ++It
```

<a id="sym-477277"></a>

## FUdpMessageTunnel::UdpToTcp

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 285 · function

```
void FUdpMessageTunnel::UdpToTcp(FSocket * Socket)
```

AST · строки 285–343

```
287 Объявляет — TSharedRef<FInternetAddr> Sender = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
289 Объявляет — uint32 DatagramSize = 0;
291 Цикл с условием — while (Socket->HasPendingData(DatagramSize))
293   Объявляет — TSharedRef<FArrayReader, ESPMode::ThreadSafe> Datagram = MakeShareable(new FArrayReader(true));
294   Вызывает Datagram->SetNumUninitialized(FMath::Min(DatagramSize, 65507u))
296   Объявляет — int32 BytesRead = 0;
298   Если (Socket->RecvFrom(Datagram->GetData(), Datagram->Num(), BytesRead, *Sender))
300     Объявляет — FUdpMessageSegment::FHeader Header;
301     Операция — *Datagram << Header
304     Если (Header.ProtocolVersion > UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION)
306       Завершает вызов без значения
310     Если (RemoteNodes.Contains(Header.SenderNodeId))
312       Завершает вызов без значения
315     Вызывает Datagram->Seek(0)
318     Если (Header.RecipientNodeId.IsValid())
320       Объявляет — FNodeInfo* RemoteNode = RemoteNodes.Find(Header.RecipientNodeId);
322       Если ((RemoteNode != nullptr) && (RemoteNode->Connection.IsValid()))
324         Вызывает RemoteNode->Connection->Send(Datagram)
327     Иначе
329       Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ++ConnectionIndex)
331         Вызывает Connections[ConnectionIndex]->Send(Datagram)
336     Объявляет — FNodeInfo& LocalNode = LocalNodes.FindOrAdd(Header.SenderNodeId);
337     Записывает в LocalNode.Endpoint значение FIPv4Endpoint(Sender)
338     Записывает в LocalNode.LastDatagramReceivedTime значение CurrentTime
340     Обновляет TotalOutboundBytes операцией += с Datagram->Num()
```

<a id="sym-477278"></a>

## FUdpMessageTunnel::Update

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 346 · function

```
void FUdpMessageTunnel::Update()
```

AST · строки 346–359

```
348 Записывает в CurrentTime значение FDateTime::UtcNow()
350 Вызывает UpdateConnections()
352 Вызывает UdpToTcp(MulticastSocket)
353 Вызывает UdpToTcp(UnicastSocket)
355 Вызывает TcpToUdp()
357 Вызывает RemoveExpiredNodes(LocalNodes)
358 Вызывает RemoveExpiredNodes(RemoteNodes)
```

<a id="sym-477279"></a>

## FUdpMessageTunnel::UpdateConnections

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 362 · function

```
void FUdpMessageTunnel::UpdateConnections()
```

AST · строки 362–394

```
364 Объявляет — bool ConnectionsChanged = false;
367 Цикл — for (int32 ConnectionIndex = Connections.Num() - 1; ConnectionIndex >= 0; --ConnectionIndex)
369   Если (!Connections[ConnectionIndex]->IsOpen())
371     Вызывает Connections.RemoveAtSwap(ConnectionIndex)
372     Записывает в ConnectionsChanged значение true
377 Если (!PendingConnections.IsEmpty())
379   Объявляет — TSharedPtr<FUdpMessageTunnelConnection> PendingConnection;
381   Цикл с условием — while (PendingConnections.Dequeue(PendingConnection))
383     Вызывает Connections.Add(PendingConnection)
386   Записывает в ConnectionsChanged значение true
390 Если (ConnectionsChanged)
392   Вызывает ConnectionsChangedDelegate.ExecuteIfBound()
```

<a id="sym-477280"></a>

## FUdpMessageTunnel::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 400 · function

```
void FUdpMessageTunnel::Tick()
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает Update()
```

<a id="sym-477281"></a>

## FUdpMessageTunnel::HandleListenerConnectionAccepted

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.cpp, строка 409 · function

```
bool FUdpMessageTunnel::HandleListenerConnectionAccepted(FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

AST · строки 409–414

```
411 Вызывает PendingConnections.Enqueue(MakeShareable(new FUdpMessageTunnelConnection(ClientSocket, ClientEndpoint)))
413 Возвращает true
```

<a id="sym-477282"></a>

## FUdpMessageTunnel::FUdpMessageTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 48 · prototype

```
FUdpMessageTunnel::FUdpMessageTunnel(const FIPv4Endpoint & InUnicastEndpoint,const FIPv4Endpoint & InMulticastEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477260)

Комментарий исходника

```
Creates and initializes a new instance.

@param InUnicastEndpoint The local IP endpoint to receive messages on.
@param InMulticastEndpoint The multicast group endpoint to transport messages to.
```

<a id="sym-477283"></a>

## FUdpMessageTunnel::~FUdpMessageTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 51 · prototype

```
FUdpMessageTunnel::~FUdpMessageTunnel()
```

[Разбор связанной реализации](symbols-0478.md#sym-477261)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-477284"></a>

## FUdpMessageTunnel::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 57 · prototype

```
FSingleThreadRunnable * FUdpMessageTunnel::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0478.md#sym-477262)

<a id="sym-477285"></a>

## FUdpMessageTunnel::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 58 · prototype

```
bool FUdpMessageTunnel::Init()
```

[Разбор связанной реализации](symbols-0478.md#sym-477263)

<a id="sym-477286"></a>

## FUdpMessageTunnel::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 59 · prototype

```
uint32 FUdpMessageTunnel::Run()
```

[Разбор связанной реализации](symbols-0478.md#sym-477264)

<a id="sym-477287"></a>

## FUdpMessageTunnel::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 60 · prototype

```
void FUdpMessageTunnel::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477265)

<a id="sym-477288"></a>

## FUdpMessageTunnel::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 61 · prototype

```
void FUdpMessageTunnel::Exit()
```

[Разбор связанной реализации](symbols-0478.md#sym-477266)

<a id="sym-477289"></a>

## FUdpMessageTunnel::Connect

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 67 · prototype

```
bool FUdpMessageTunnel::Connect(const FIPv4Endpoint & RemoteEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477267)

<a id="sym-477290"></a>

## FUdpMessageTunnel::GetConnections

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 68 · prototype

```
int32 FUdpMessageTunnel::GetConnections(TArray<TSharedPtr<IUdpMessageTunnelConnection>> & OutConnections)
```

[Разбор связанной реализации](symbols-0478.md#sym-477268)

<a id="sym-477291"></a>

## FUdpMessageTunnel::GetTotalInboundBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 69 · prototype

```
uint64 FUdpMessageTunnel::GetTotalInboundBytes() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477269)

<a id="sym-477292"></a>

## FUdpMessageTunnel::GetTotalOutboundBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 70 · prototype

```
uint64 FUdpMessageTunnel::GetTotalOutboundBytes() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477270)

<a id="sym-477293"></a>

## FUdpMessageTunnel::IsServerRunning

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 71 · prototype

```
bool FUdpMessageTunnel::IsServerRunning() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477271)

<a id="sym-477294"></a>

## FUdpMessageTunnel::OnConnectionsChanged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 72 · prototype

```
FSimpleDelegate & FUdpMessageTunnel::OnConnectionsChanged()
```

[Разбор связанной реализации](symbols-0478.md#sym-477272)

<a id="sym-477295"></a>

## FUdpMessageTunnel::StartServer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 73 · prototype

```
void FUdpMessageTunnel::StartServer(const FIPv4Endpoint & LocalEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477273)

<a id="sym-477296"></a>

## FUdpMessageTunnel::StopServer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 74 · prototype

```
void FUdpMessageTunnel::StopServer()
```

[Разбор связанной реализации](symbols-0478.md#sym-477274)

<a id="sym-477297"></a>

## FUdpMessageTunnel::RemoveExpiredNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 83 · prototype

```
void FUdpMessageTunnel::RemoveExpiredNodes(TMap<FGuid,FNodeInfo> & Nodes)
```

[Разбор связанной реализации](symbols-0478.md#sym-477275)

Комментарий исходника

```
Removes expired nodes from the specified collection of node infos.

@param Nodes The collection of nodes to clean up.
```

<a id="sym-477298"></a>

## FUdpMessageTunnel::TcpToUdp

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 90 · prototype

```
void FUdpMessageTunnel::TcpToUdp()
```

[Разбор связанной реализации](symbols-0478.md#sym-477276)

Комментарий исходника

```
Receives all pending payloads from the tunnels and forwards them to the local message bus.

@see UdpToTcp
```

<a id="sym-477299"></a>

## FUdpMessageTunnel::UdpToTcp

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 98 · prototype

```
void FUdpMessageTunnel::UdpToTcp(FSocket * Socket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477277)

Комментарий исходника

```
Receives all buffered datagrams from the specified socket and forwards them to the tunnels.

@param Socket The socket to receive from.
@see TcpToUdp
```

<a id="sym-477300"></a>

## FUdpMessageTunnel::Update

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 101 · prototype

```
void FUdpMessageTunnel::Update()
```

[Разбор связанной реализации](symbols-0478.md#sym-477278)

Комментарий исходника

```
Update the tunnel.
```

<a id="sym-477301"></a>

## FUdpMessageTunnel::UpdateConnections

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 104 · prototype

```
void FUdpMessageTunnel::UpdateConnections()
```

[Разбор связанной реализации](symbols-0478.md#sym-477279)

Комментарий исходника

```
Updates all active and pending connections.
```

<a id="sym-477302"></a>

## FUdpMessageTunnel::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 110 · prototype

```
void FUdpMessageTunnel::Tick()
```

[Разбор связанной реализации](symbols-0478.md#sym-477280)

<a id="sym-477303"></a>

## FUdpMessageTunnel::HandleListenerConnectionAccepted

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnel.h, строка 115 · prototype

```
bool FUdpMessageTunnel::HandleListenerConnectionAccepted(FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477281)

Комментарий исходника

```
Callback for accepted connections to the local tunnel server.
```

<a id="sym-477304"></a>

## FUdpMessageTunnelConnection::FUdpMessageTunnelConnection

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 17 · function

```
FUdpMessageTunnelConnection::FUdpMessageTunnelConnection(FSocket * InSocket,const FIPv4Endpoint & InRemoteEndpoint)
```

AST · строки 17–29

```
18 Инициализирует — : OpenedTime(FDateTime::UtcNow()) , RemoteEndpoint(InRemoteEndpoint) , Socket(InSocket) , TotalBytesReceived(0) , TotalBytesSent(0) , bRun(false)
25 Объявляет — int32 NewSize = 0;
26 Вызывает Socket->SetReceiveBufferSize(2*1024*1024, NewSize)
27 Вызывает Socket->SetSendBufferSize(2*1024*1024, NewSize)
28 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FUdpMessageTunnelConnection"), 128 * 1024, TPri_Normal)
```

<a id="sym-477305"></a>

## FUdpMessageTunnelConnection::~FUdpMessageTunnelConnection

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 32 · function

```
FUdpMessageTunnelConnection::~FUdpMessageTunnelConnection()
```

AST · строки 32–42

```
34 Если (Thread != nullptr)
36   Вызывает Thread->Kill(true)
37   Операция — delete Thread
40 Операция — delete Socket
41 Записывает в Socket значение nullptr
```

<a id="sym-477306"></a>

## FUdpMessageTunnelConnection::Receive

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 48 · function

```
bool FUdpMessageTunnelConnection::Receive(TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & OutPayload)
```

Возвращает результат Inbox.Dequeue с аргументами OutPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Inbox.Dequeue(OutPayload)
```

<a id="sym-477307"></a>

## FUdpMessageTunnelConnection::Send

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 54 · function

```
bool FUdpMessageTunnelConnection::Send(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Payload)
```

AST · строки 54–63

```
56 Если (IsOpen())
58   Вызывает Outbox.Enqueue(Payload)
59   Возвращает true
62 Возвращает false
```

<a id="sym-477308"></a>

## FUdpMessageTunnelConnection::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 69 · function

```
bool FUdpMessageTunnelConnection::Init()
```

AST · строки 69–72

```
71 Возвращает (Socket != nullptr)
```

<a id="sym-477309"></a>

## FUdpMessageTunnelConnection::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 75 · function

```
uint32 FUdpMessageTunnelConnection::Run()
```

AST · строки 75–93

```
77 Записывает в bRun значение true
79 Цикл с условием — while (bRun)
81   Если (Socket->Wait(ESocketWaitConditions::WaitForReadOrWrite, FTimespan::Zero()))
83     Записывает в bRun значение ReceivePayloads()
84     Записывает в bRun значение SendPayloads()
87   Вызывает FPlatformProcess::Sleep(0.0f)
90 Записывает в ClosedTime значение FDateTime::UtcNow()
92 Возвращает 0
```

<a id="sym-477310"></a>

## FUdpMessageTunnelConnection::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 96 · function

```
void FUdpMessageTunnelConnection::Stop()
```

AST · строки 96–100

```
98 Вызывает Socket->Close()
99 Записывает в bRun значение false
```

<a id="sym-477311"></a>

## FUdpMessageTunnelConnection::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 103 · function

```
void FUdpMessageTunnelConnection::Exit()
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-477312"></a>

## FUdpMessageTunnelConnection::Close

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 112 · function

```
void FUdpMessageTunnelConnection::Close()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Stop()
```

<a id="sym-477313"></a>

## FUdpMessageTunnelConnection::GetTotalBytesReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 118 · function

```
uint64 FUdpMessageTunnelConnection::GetTotalBytesReceived() const
```

AST · строки 118–121

```
120 Возвращает TotalBytesReceived
```

<a id="sym-477314"></a>

## FUdpMessageTunnelConnection::GetTotalBytesSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 124 · function

```
uint64 FUdpMessageTunnelConnection::GetTotalBytesSent() const
```

AST · строки 124–127

```
126 Возвращает TotalBytesSent
```

<a id="sym-477315"></a>

## FUdpMessageTunnelConnection::GetName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 130 · function

```
FText FUdpMessageTunnelConnection::GetName() const
```

Возвращает результат RemoteEndpoint.ToText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает RemoteEndpoint.ToText()
```

<a id="sym-477316"></a>

## FUdpMessageTunnelConnection::GetUptime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 136 · function

```
FTimespan FUdpMessageTunnelConnection::GetUptime() const
```

AST · строки 136–144

```
138 Если (IsOpen())
140   Возвращает (FDateTime::UtcNow() - OpenedTime)
143 Возвращает (ClosedTime - OpenedTime)
```

<a id="sym-477317"></a>

## FUdpMessageTunnelConnection::IsOpen

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 147 · function

```
bool FUdpMessageTunnelConnection::IsOpen() const
```

AST · строки 147–150

```
149 Возвращает (Socket->GetConnectionState() == SCS_Connected)
```

<a id="sym-477318"></a>

## FUdpMessageTunnelConnection::ReceivePayloads

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 156 · function

```
bool FUdpMessageTunnelConnection::ReceivePayloads()
```

AST · строки 156–211

```
158 Объявляет — uint32 PendingDataSize = 0;
161 Цикл с условием — while (Socket->HasPendingData(PendingDataSize) && (PendingDataSize >= sizeof(uint16)))
163   Объявляет — int32 BytesRead = 0;
165   Объявляет — FArrayReader PayloadSizeData = FArrayReader(true);
166   Вызывает PayloadSizeData.SetNumUninitialized(sizeof(uint16))
169   Если (!Socket->Recv(PayloadSizeData.GetData(), sizeof(uint16), BytesRead, ESocketReceiveFlags::Peek))
171     Возвращает false
174   Вызывает check(BytesRead == sizeof(uint16))
176   Объявляет — uint16 PayloadSize;
177   Операция — PayloadSizeData << PayloadSize
180   Если (Socket->HasPendingData(PendingDataSize) && (PendingDataSize >= sizeof(uint16) + PayloadSize))
183     Если (!Socket->Recv((uint8*)&PayloadSize, sizeof(uint16), BytesRead))
185       Возвращает false
188     Вызывает check(BytesRead == sizeof(uint16))
189     Обновляет TotalBytesReceived операцией += с BytesRead
192     Объявляет — TSharedPtr<FArrayReader, ESPMode::ThreadSafe> Payload = MakeShareable(new FArrayReader(true));
193     Вызывает Payload->SetNumUninitialized(PayloadSize)
195     Если (!Socket->Recv(Payload->GetData(), Payload->Num(), BytesRead))
197       Возвращает false
200     Вызывает check (BytesRead == PayloadSize)
201     Обновляет TotalBytesReceived операцией += с BytesRead
204     Вызывает Inbox.Enqueue(Payload)
206     Возвращает true
210 Возвращает true
```

<a id="sym-477319"></a>

## FUdpMessageTunnelConnection::SendPayloads

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.cpp, строка 214 · function

```
bool FUdpMessageTunnelConnection::SendPayloads()
```

AST · строки 214–251

```
216 Если (Outbox.IsEmpty())
218   Возвращает true
221 Если (!Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::Zero()))
223   Возвращает true
226 Объявляет — TSharedPtr<FArrayReader, ESPMode::ThreadSafe> Payload;
227 Вызывает Outbox.Dequeue(Payload)
228 Объявляет — int32 BytesSent = 0;
231 Объявляет — FArrayWriter PayloadSizeData = FArrayWriter(true);
232 Объявляет — uint16 PayloadSize = Payload->Num();
233 Операция — PayloadSizeData << PayloadSize
235 Если (!Socket->Send(PayloadSizeData.GetData(), sizeof(uint16), BytesSent))
237   Возвращает false
240 Обновляет TotalBytesSent операцией += с BytesSent
243 Если (!Socket->Send(Payload->GetData(), Payload->Num(), BytesSent))
245   Возвращает false
248 Обновляет TotalBytesSent операцией += с BytesSent
250 Возвращает true
```

<a id="sym-477320"></a>

## FUdpMessageTunnelConnection::FUdpMessageTunnelConnection

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 33 · prototype

```
FUdpMessageTunnelConnection::FUdpMessageTunnelConnection(FSocket * InSocket,const FIPv4Endpoint & InRemoteEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477304)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSocket The socket to use for this connection.
@param InRemoteAddress The IP endpoint of the remote client.
```

<a id="sym-477321"></a>

## FUdpMessageTunnelConnection::~FUdpMessageTunnelConnection

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 36 · prototype

```
FUdpMessageTunnelConnection::~FUdpMessageTunnelConnection()
```

[Разбор связанной реализации](symbols-0478.md#sym-477305)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-477322"></a>

## FUdpMessageTunnelConnection::Receive

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 47 · prototype

```
bool FUdpMessageTunnelConnection::Receive(TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & OutPayload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477306)

Комментарий исходника

```
Receives a payload from the connection's inbox.

@param OutPayload Will hold the received payload, if any.
@return true if a payload was returned, false otherwise.
@see Send
```

<a id="sym-477323"></a>

## FUdpMessageTunnelConnection::Send

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 55 · prototype

```
bool FUdpMessageTunnelConnection::Send(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Payload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477307)

Комментарий исходника

```
Sends a payload through this connection.

@param Payload The payload to send.
@see Receive
```

<a id="sym-477324"></a>

## FUdpMessageTunnelConnection::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 61 · prototype

```
bool FUdpMessageTunnelConnection::Init()
```

[Разбор связанной реализации](symbols-0478.md#sym-477308)

<a id="sym-477325"></a>

## FUdpMessageTunnelConnection::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 62 · prototype

```
uint32 FUdpMessageTunnelConnection::Run()
```

[Разбор связанной реализации](symbols-0478.md#sym-477309)

<a id="sym-477326"></a>

## FUdpMessageTunnelConnection::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 63 · prototype

```
void FUdpMessageTunnelConnection::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477310)

<a id="sym-477327"></a>

## FUdpMessageTunnelConnection::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 64 · prototype

```
void FUdpMessageTunnelConnection::Exit()
```

[Разбор связанной реализации](symbols-0478.md#sym-477311)

<a id="sym-477328"></a>

## FUdpMessageTunnelConnection::Close

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 70 · prototype

```
void FUdpMessageTunnelConnection::Close()
```

[Разбор связанной реализации](symbols-0478.md#sym-477312)

<a id="sym-477329"></a>

## FUdpMessageTunnelConnection::GetTotalBytesReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 71 · prototype

```
uint64 FUdpMessageTunnelConnection::GetTotalBytesReceived() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477313)

<a id="sym-477330"></a>

## FUdpMessageTunnelConnection::GetTotalBytesSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 72 · prototype

```
uint64 FUdpMessageTunnelConnection::GetTotalBytesSent() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477314)

<a id="sym-477331"></a>

## FUdpMessageTunnelConnection::GetName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 73 · prototype

```
FText FUdpMessageTunnelConnection::GetName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477315)

<a id="sym-477332"></a>

## FUdpMessageTunnelConnection::GetUptime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 74 · prototype

```
FTimespan FUdpMessageTunnelConnection::GetUptime() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477316)

<a id="sym-477333"></a>

## FUdpMessageTunnelConnection::IsOpen

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 75 · prototype

```
bool FUdpMessageTunnelConnection::IsOpen() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477317)

<a id="sym-477334"></a>

## FUdpMessageTunnelConnection::ReceivePayloads

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 85 · prototype

```
bool FUdpMessageTunnelConnection::ReceivePayloads()
```

[Разбор связанной реализации](symbols-0478.md#sym-477318)

Комментарий исходника

```
Receives all pending payloads from the socket.

@return true on success, false otherwise.
@see SendPayloads
```

<a id="sym-477335"></a>

## FUdpMessageTunnelConnection::SendPayloads

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tunnel/UdpMessageTunnelConnection.h, строка 93 · prototype

```
bool FUdpMessageTunnelConnection::SendPayloads()
```

[Разбор связанной реализации](symbols-0478.md#sym-477319)

Комментарий исходника

```
Sends all pending payloads to the socket.

@return true on success, false otherwise.
@see ReceivePayloads
```

<a id="sym-477336"></a>

## UUdpMessagingSettings::UUdpMessagingSettings

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingClasses.cpp, строка 6 · function

```
UUdpMessagingSettings::UUdpMessagingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–11

```
7 Инициализирует — : Super(ObjectInitializer) , EnableTransport(true) , MulticastTimeToLive(1) , EnableTunnel(false)
11 Пустое тело функции.
```

<a id="sym-477337"></a>

## DEFINE_LOG_CATEGORY

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogUdpMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-477338"></a>

## FUdpMessagingModule::Exec_Runtime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 40 · function

```
bool FUdpMessagingModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 40–211

```
42 Если (!FParse::Command(&Cmd, TEXT("UDPMESSAGING")))
44   Возвращает false
47 Если (FParse::Command(&Cmd, TEXT("STATUS")))
49   Объявляет — const UUdpMessagingSettings* Settings = GetDefault<UUdpMessagingSettings>();
52   Вызывает Ar.Logf(TEXT("Protocol Version: %i"), UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION)
55   Если (MessageBridge.IsValid())
57     Если (MessageBridge->IsEnabled())
59       Вызывает Ar.Log(TEXT("Message Bridge: Initialized and enabled"))
61     Иначе
63       Вызывает Ar.Log(TEXT("Message Bridge: Initialized, but disabled"))
66   Иначе
68     Вызывает Ar.Log(TEXT("Message Bridge: Not initialized."))
72   Если (Settings->UnicastEndpoint.IsEmpty())
74     Вызывает Ar.Logf(TEXT("    Unicast Endpoint: %s (default)"), *FIPv4Endpoint::Any.ToString())
76   Иначе
78     Вызывает Ar.Logf(TEXT("    Unicast Endpoint: %s"), *Settings->UnicastEndpoint)
81   Если (Settings->MulticastEndpoint.IsEmpty())
83     Вызывает Ar.Logf(TEXT("    Multicast Endpoint: %s (default)"), *UDP_MESSAGING_DEFAULT_MULTICAST_ENDPOINT.ToString())
85   Иначе
87     Вызывает Ar.Logf(TEXT("    Multicast Endpoint: %s"), *Settings->MulticastEndpoint)
90   Вызывает Ar.Logf(TEXT("    Multicast TTL: %i"), Settings->MulticastTimeToLive)
92   Если (Settings->StaticEndpoints.Num() > 0)
94     Вызывает Ar.Log(TEXT("    Static Endpoints:"))
96     Перебор — for (const auto& StaticEndpoint : Settings->StaticEndpoints)
98       Вызывает Ar.Logf(TEXT("        %s"), *StaticEndpoint)
101   Иначе
103     Вызывает Ar.Log(TEXT("    Static Endpoints: None"))
106   Ветка препроцессора — #if PLATFORM_DESKTOP
108     Если (MessageTunnel.IsValid())
110       Если (MessageTunnel->IsServerRunning())
112         Вызывает Ar.Log(TEXT("Message Tunnel: Initialized and started"))
114       Иначе
116         Вызывает Ar.Log(TEXT("Message Tunnel: Initialized, but stopped"))
119     Иначе
121       Вызывает Ar.Log(TEXT("Message Tunnel: Not initialized."))
125     Если (Settings->TunnelUnicastEndpoint.IsEmpty())
127       Вызывает Ar.Logf(TEXT("    Unicast Endpoint: %s (default)"), *FIPv4Endpoint::Any.ToString())
129     Иначе
131       Вызывает Ar.Logf(TEXT("    Unicast Endpoint: %s"), *Settings->TunnelUnicastEndpoint)
134     Если (Settings->TunnelMulticastEndpoint.IsEmpty())
136       Вызывает Ar.Logf(TEXT("    Multicast Endpoint: %s (default)"), *UDP_MESSAGING_DEFAULT_MULTICAST_ENDPOINT.ToString())
138     Иначе
140       Вызывает Ar.Logf(TEXT("    Multicast Endpoint: %s"), *Settings->TunnelMulticastEndpoint)
143     Если (Settings->RemoteTunnelEndpoints.Num() > 0)
145       Вызывает Ar.Log(TEXT("    Remote Endpoints:"))
147       Перебор — for (const auto& RemoteEndpoint : Settings->RemoteTunnelEndpoints)
149         Вызывает Ar.Logf(TEXT("        %s"), *RemoteEndpoint)
152     Иначе
154       Вызывает Ar.Log(TEXT("    Remote Endpoints: None"))
158     Если (MessageTunnel.IsValid())
160       Вызывает Ar.Logf(TEXT("    Total Bytes In: %i"), MessageTunnel->GetTotalInboundBytes())
161       Вызывает Ar.Logf(TEXT("    Total Bytes Out: %i"), MessageTunnel->GetTotalOutboundBytes())
163       Объявляет — TArray<TSharedPtr<IUdpMessageTunnelConnection>> Connections;
165       Если (MessageTunnel->GetConnections(Connections) > 0)
167         Вызывает Ar.Log(TEXT("  Active Connections:"))
169         Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
170         Перебор — for (const auto& Connection : Connections)
172           Вызывает Ar.Logf(TEXT("  > %s, Open: %s, Uptime: %s, Bytes Received: %i, Bytes Sent: %i"), *Connection->GetName().ToString(), Connection->IsOpen() ? *CoreTexts.Yes.ToString() : *CoreTexts.No.ToString(), *Connection->GetUptime().ToString(), Connection->GetTotalBytesReceived(), Connection->GetTotalBytesSent() )
181       Иначе
183         Вызывает Ar.Log(TEXT("  Active Connections: None"))
188 Иначе
188   Если (FParse::Command(&Cmd, TEXT("RESTART")))
190     Вызывает RestartServices()
192   Иначе
192     Если (FParse::Command(&Cmd, TEXT("SHUTDOWN")))
194       Вызывает ShutdownBridge()
195       Ветка препроцессора — #if PLATFORM_DESKTOP
196         Вызывает ShutdownTunnel()
199     Иначе
202       Вызывает Ar.Log(TEXT("Usage: UDPMESSAGING <Command>"))
203       Вызывает Ar.Log(TEXT(""))
204       Вызывает Ar.Log(TEXT("Command"))
205       Вызывает Ar.Log(TEXT("    RESTART = Restarts the message bridge and message tunnel, if enabled"))
206       Вызывает Ar.Log(TEXT("    SHUTDOWN = Shut down the message bridge and message tunnel, if running"))
207       Вызывает Ar.Log(TEXT("    STATUS = Displays the status of the UDP message transport"))
210 Возвращает true
```

<a id="sym-477339"></a>

## FUdpMessagingModule::StartupModule

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 216 · function

```
void FUdpMessagingModule::StartupModule()
```

AST · строки 216–269

```
218 Если (!IsSupportEnabled())
220   Завершает вызов без значения
224 Если (FModuleManager::Get().LoadModule(TEXT("Networking")) == nullptr)
226   Вызывает UE_LOGF(LogUdpMessaging, Error, "The required module 'Networking' failed to load. Plug-in 'UDP Messaging' cannot be used.")
228   Завершает вызов без значения
232 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FUdpMessagingModule::HandleAppPreExit)
234 Ветка препроцессора — #if WITH_EDITOR
236   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
237   Если (SettingsModule != nullptr)
239     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "UdpMessaging", LOCTEXT("UdpMessagingSettingsName", "UDP Messaging"), LOCTEXT("UdpMessagingSettingsDescription", "Configure the UDP Messaging plug-in."), GetMutableDefault<UUdpMessagingSettings>() );
245     Если (SettingsSection.IsValid())
247       Вызывает SettingsSection->OnModified().BindRaw(this, &FUdpMessagingModule::HandleSettingsSaved)
251   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
252   Вызывает PropertyModule.RegisterCustomClassLayout(UUdpMessagingSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FUdpSettingsDetailsCustomization::MakeInstance))
256 Вызывает ParseCommandLine(GetMutableDefault<UUdpMessagingSettings>(), FCommandLine::Get())
259 Объявляет — const UUdpMessagingSettings& Settings = *GetDefault<UUdpMessagingSettings>();
260 Если (Settings.bStopServiceWhenAppDeactivates)
262   Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FUdpMessagingModule::HandleApplicationHasReactivated)
263   Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddRaw(this, &FUdpMessagingModule::HandleApplicationWillDeactivate)
266 Вызывает RestartServices()
268 Вызывает IModularFeatures::Get().RegisterModularFeature(INetworkMessagingExtension::ModularFeatureName, this)
```

<a id="sym-477340"></a>

## FUdpMessagingModule::ShutdownModule

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 271 · function

```
void FUdpMessagingModule::ShutdownModule()
```

AST · строки 271–298

```
274 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
275 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
278 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
279 Вызывает HandleAppPreExit()
281 Ветка препроцессора — #if WITH_EDITOR
283   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
285   Если (SettingsModule != nullptr)
287     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "UdpMessaging")
292 Вызывает ShutdownBridge()
293 Ветка препроцессора — #if PLATFORM_DESKTOP
294   Вызывает ShutdownTunnel()
297 Вызывает IModularFeatures::Get().UnregisterModularFeature(INetworkMessagingExtension::ModularFeatureName, this)
```

<a id="sym-477341"></a>

## FUdpMessagingModule::SupportsDynamicReloading

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 300 · function

```
bool FUdpMessagingModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 300–303

```
302 Возвращает true
```

<a id="sym-477342"></a>

## FUdpMessagingModule::GetName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 306 · function

```
FName FUdpMessagingModule::GetName() const
```

AST · строки 306–309

```
308 Возвращает UdpMessagingName
```

<a id="sym-477343"></a>

## FUdpMessagingModule::IsSupportEnabled

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 311 · function

```
bool FUdpMessagingModule::IsSupportEnabled() const
```

AST · строки 311–338

```
313 Ветка препроцессора — #if !IS_PROGRAM && UE_BUILD_SHIPPING && !(defined(ALLOW_UDP_MESSAGING_SHIPPING) && ALLOW_UDP_MESSAGING_SHIPPING)
314   Возвращает false
315   Ветка препроцессора — #else
317     Если (!FPlatformMisc::SupportsMessaging())
319       Возвращает false
323     Если (!FApp::IsGame() && !IsRunningCommandlet())
325       Возвращает true
329     Если (FParse::Param(FCommandLine::Get(), TEXT("Messaging")))
331       Возвращает true
335     Объявляет — const UUdpMessagingSettings& Settings = *GetDefault<UUdpMessagingSettings>();
336     Возвращает Settings.EnabledByDefault
```

<a id="sym-477344"></a>

## FUdpMessagingModule::RestartServices

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 340 · function

```
void FUdpMessagingModule::RestartServices()
```

AST · строки 340–363

```
342 Объявляет — const UUdpMessagingSettings& Settings = *GetDefault<UUdpMessagingSettings>();
344 Если (Settings.EnableTransport)
346   Вызывает InitializeBridge()
348 Иначе
350   Вызывает ShutdownBridge()
353 Ветка препроцессора — #if PLATFORM_DESKTOP
354   Если (Settings.EnableTunnel)
356     Вызывает InitializeTunnel()
358   Иначе
360     Вызывает ShutdownTunnel()
```

<a id="sym-477345"></a>

## FUdpMessagingModule::ShutdownServices

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 365 · function

```
void FUdpMessagingModule::ShutdownServices()
```

AST · строки 365–372

```
367 Вызывает ShutdownBridge()
368 Ветка препроцессора — #if PLATFORM_DESKTOP
369   Вызывает ShutdownTunnel()
371 Вызывает AdditionalStaticEndpoints.Empty()
```

<a id="sym-477346"></a>

## FUdpMessagingModule::CanProvideNetworkStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 374 · function

```
bool FUdpMessagingModule::CanProvideNetworkStatistics() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 374–377

```
376 Возвращает true
```

<a id="sym-477347"></a>

## FUdpMessagingModule::GetLatestNetworkStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 379 · function

```
FMessageTransportStatistics FUdpMessagingModule::GetLatestNetworkStatistics(FGuid NodeId) const
```

AST · строки 379–386

```
381 Если (auto Transport = WeakBridgeTransport.Pin())
383   Возвращает Transport->GetLatestStatistics(NodeId)
385 Возвращает {}
```

<a id="sym-477348"></a>

## FUdpMessagingModule::GetNodeIdFromAddress

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 388 · function

```
FGuid FUdpMessagingModule::GetNodeIdFromAddress(const FMessageAddress & MessageAddress) const
```

Возвращает результат MessageBridge->LookupAddress с аргументами MessageAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает MessageBridge->LookupAddress(MessageAddress)
```

<a id="sym-477349"></a>

## FUdpMessagingModule::OnOutboundTransferUpdatedFromThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 393 · function

```
FOnOutboundTransferDataUpdated & FUdpMessagingModule::OnOutboundTransferUpdatedFromThread()
```

Возвращает результат UE::Private::MessageProcessor::OnSegmenterUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–396

```
395 Возвращает UE::Private::MessageProcessor::OnSegmenterUpdated()
```

<a id="sym-477350"></a>

## FUdpMessagingModule::OnInboundTransferUpdatedFromThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 398 · function

```
FOnInboundTransferDataUpdated & FUdpMessagingModule::OnInboundTransferUpdatedFromThread()
```

Возвращает результат UE::Private::MessageProcessor::OnReassemblerUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 398–401

```
400 Возвращает UE::Private::MessageProcessor::OnReassemblerUpdated()
```

<a id="sym-477351"></a>

## FUdpMessagingModule::GetListeningAddresses

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 403 · function

```
TArray<FString> FUdpMessagingModule::GetListeningAddresses() const
```

AST · строки 403–416

```
405 Если (auto Transport = WeakBridgeTransport.Pin())
407   Объявляет — TArray<FString> StringifiedEndpoints;
408   Объявляет — TArray<FIPv4Endpoint> Endpoints = Transport->GetListeningAddresses();
409   Перебор — for (const FIPv4Endpoint& Endpoint : Endpoints)
411     Вызывает StringifiedEndpoints.Add(Endpoint.ToString())
413   Возвращает StringifiedEndpoints
415 Возвращает {}
```

<a id="sym-477352"></a>

## FUdpMessagingModule::GetKnownEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 418 · function

```
TArray<FString> FUdpMessagingModule::GetKnownEndpoints() const
```

AST · строки 418–431

```
420 Если (auto Transport = WeakBridgeTransport.Pin())
422   Объявляет — TArray<FIPv4Endpoint> Endpoints = Transport->GetKnownEndpoints();
423   Объявляет — TArray<FString> StringifiedEndpoints;
424   Перебор — for (const FIPv4Endpoint& Endpoint : Endpoints)
426     Вызывает StringifiedEndpoints.Add(Endpoint.ToString())
428   Возвращает StringifiedEndpoints
430 Возвращает {}
```

<a id="sym-477353"></a>

## FUdpMessagingModule::AddEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 433 · function

```
void FUdpMessagingModule::AddEndpoint(const FString & InEndpoint)
```

AST · строки 433–445

```
435 Если (auto Transport = WeakBridgeTransport.Pin())
437   Объявляет — FScopeLock StaticEndpointsLock(&StaticEndpointsCS);
438   Объявляет — FIPv4Endpoint OutEndpoint;
439   Если (ParseEndpoint(InEndpoint, OutEndpoint) && !AdditionalStaticEndpoints.Contains(OutEndpoint))
441     Вызывает AdditionalStaticEndpoints.Add(OutEndpoint)
442     Вызывает Transport->AddStaticEndpoint(OutEndpoint)
```

<a id="sym-477354"></a>

## FUdpMessagingModule::RemoveEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 447 · function

```
void FUdpMessagingModule::RemoveEndpoint(const FString & InEndpoint)
```

AST · строки 447–459

```
449 Если (auto Transport = WeakBridgeTransport.Pin())
451   Объявляет — FScopeLock StaticEndpointsLock(&StaticEndpointsCS);
452   Объявляет — FIPv4Endpoint OutEndpoint;
453   Если (ParseEndpoint(InEndpoint,OutEndpoint) && AdditionalStaticEndpoints.Contains(OutEndpoint))
455     Вызывает AdditionalStaticEndpoints.Remove(OutEndpoint)
456     Вызывает Transport->RemoveStaticEndpoint(OutEndpoint)
```

<a id="sym-477355"></a>

## FUdpMessagingModule::ParseEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 463 · function

```
bool FUdpMessagingModule::ParseEndpoint(const FString & InEndpointString,FIPv4Endpoint & OutEndpoint,bool bSupportHostname=true)
```

AST · строки 463–479

```
465 Объявляет — bool bParsedAddr = FIPv4Endpoint::Parse(InEndpointString, OutEndpoint);
466 Если (bSupportHostname && !bParsedAddr)
468   Записывает в bParsedAddr значение FIPv4Endpoint::FromHostAndPort(InEndpointString, OutEndpoint)
470 Если (bParsedAddr)
473   Если (OutEndpoint.Address.A == 169 && OutEndpoint.Address.B == 254)
475     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Detected IPv4 address in the form of 169.254.x.x. This is a link assigned address and may prevent you from reach external endpoints. ")
478 Возвращает bParsedAddr
```

<a id="sym-477356"></a>

## FUdpMessagingModule::ParseStringArrayAddresses

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 481 · function

```
TArray<FIPv4Endpoint> FUdpMessagingModule::ParseStringArrayAddresses(const TArray<FString> & StringAddresses)
```

AST · строки 481–498

```
483 Объявляет — TArray<FIPv4Endpoint> Endpoints;
484 Перебор — for (const FString& EndpointAsString : StringAddresses)
486   Объявляет — FIPv4Endpoint Endpoint;
488   Если (ParseEndpoint(EndpointAsString, Endpoint))
490     Вызывает Endpoints.Add(Endpoint)
492   Иначе
494     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Invalid UDP Messaging Endpoint '%ls'", *EndpointAsString)
497 Возвращает Endpoints
```

<a id="sym-477357"></a>

## FUdpMessagingModule::InitializeBridge

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 501 · function

```
void FUdpMessagingModule::InitializeBridge()
```

AST · строки 501–556

```
503 Вызывает ShutdownBridge()
505 Объявляет — UUdpMessagingSettings* Settings = GetMutableDefault<UUdpMessagingSettings>();
506 Объявляет — bool ResaveSettings = false;
508 Объявляет — FIPv4Endpoint UnicastEndpoint;
509 Объявляет — FIPv4Endpoint MulticastEndpoint;
511 Если (!ParseEndpoint(Settings->UnicastEndpoint, UnicastEndpoint))
513   Если (!Settings->UnicastEndpoint.IsEmpty())
515     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Invalid setting for UnicastEndpoint '%ls' - binding to all local network adapters instead", *Settings->UnicastEndpoint)
518   Записывает в UnicastEndpoint значение FIPv4Endpoint::Any
519   Записывает в Settings->UnicastEndpoint значение UnicastEndpoint.ToText().ToString()
520   Записывает в ResaveSettings значение true
523 Если (!ParseEndpoint(Settings->MulticastEndpoint, MulticastEndpoint, false))
525   Если (!Settings->MulticastEndpoint.IsEmpty())
527     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Invalid setting for MulticastEndpoint '%ls' - using default endpoint '%ls' instead", *Settings->MulticastEndpoint, *UDP_MESSAGING_DEFAULT_MULTICAST_ENDPOINT.ToText().ToString())
530   Записывает в MulticastEndpoint значение UDP_MESSAGING_DEFAULT_MULTICAST_ENDPOINT
531   Записывает в Settings->MulticastEndpoint значение MulticastEndpoint.ToText().ToString()
532   Записывает в ResaveSettings значение true
536 Объявляет — TArray<FIPv4Endpoint> StaticEndpoints = AdditionalStaticEndpoints.Array();
537 Обновляет StaticEndpoints операцией += с ParseStringArrayAddresses(Settings->StaticEndpoints)
539 Если (Settings->MulticastTimeToLive == 0)
541   Записывает в Settings->MulticastTimeToLive значение 1
542   Записывает в ResaveSettings значение true
545 Если (ResaveSettings)
547   Вызывает Settings->SaveConfig()
549 Вызывает UE_LOGF(LogUdpMessaging, Log, "Initializing bridge on interface %ls to multicast group %ls.", *UnicastEndpoint.ToString(), *MulticastEndpoint.ToText().ToString())
551 Объявляет — TSharedRef<FUdpMessageTransport, ESPMode::ThreadSafe> Transport = MakeShared<FUdpMessageTransport, ESPMode::ThreadSafe>( UnicastEndpoint, MulticastEndpoint, MoveTemp(StaticEndpoints), Settings->ExcludedEndpoints, Settings->MulticastTimeToLive);
553 Записывает в WeakBridgeTransport значение Transport
554 Записывает в MessageBridge значение FMessageBridgeBuilder() .UsingTransport(Transport)
```

<a id="sym-477358"></a>

## FUdpMessagingModule::InitializeTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 560 · function

```
void FUdpMessagingModule::InitializeTunnel()
```

AST · строки 560–617

```
562 Вызывает ShutdownTunnel()
564 Объявляет — UUdpMessagingSettings* Settings = GetMutableDefault<UUdpMessagingSettings>();
565 Объявляет — bool ResaveSettings = false;
567 Объявляет — FIPv4Endpoint UnicastEndpoint;
568 Объявляет — FIPv4Endpoint MulticastEndpoint;
570 Если (!ParseEndpoint(Settings->TunnelUnicastEndpoint, UnicastEndpoint))
572   Если (!Settings->TunnelUnicastEndpoint.IsEmpty())
574     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Invalid setting for UnicastEndpoint '%ls' - binding to all local network adapters instead", *Settings->UnicastEndpoint)
577   Записывает в UnicastEndpoint значение FIPv4Endpoint::Any
578   Записывает в Settings->TunnelUnicastEndpoint значение UnicastEndpoint.ToString()
579   Записывает в ResaveSettings значение true
582 Если (!ParseEndpoint(Settings->TunnelMulticastEndpoint, MulticastEndpoint, false))
584   Если (!Settings->TunnelMulticastEndpoint.IsEmpty())
586     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Invalid setting for MulticastEndpoint '%ls' - using default endpoint '%ls' instead", *Settings->MulticastEndpoint, *UDP_MESSAGING_DEFAULT_MULTICAST_ENDPOINT.ToText().ToString())
589   Записывает в MulticastEndpoint значение UDP_MESSAGING_DEFAULT_MULTICAST_ENDPOINT
590   Записывает в Settings->TunnelMulticastEndpoint значение MulticastEndpoint.ToString()
591   Записывает в ResaveSettings значение true
594 Если (ResaveSettings)
596   Вызывает Settings->SaveConfig()
599 Вызывает UE_LOGF(LogUdpMessaging, Log, "Initializing tunnel on interface %ls to multicast group %ls.", *UnicastEndpoint.ToString(), *MulticastEndpoint.ToText().ToString())
601 Записывает в MessageTunnel значение MakeShareable(new FUdpMessageTunnel(UnicastEndpoint, MulticastEndpoint))
604 Цикл — for (int32 EndpointIndex = 0; EndpointIndex < Settings->RemoteTunnelEndpoints.Num(); ++EndpointIndex)
606   Объявляет — FIPv4Endpoint RemoteEndpoint;
608   Если (ParseEndpoint(Settings->RemoteTunnelEndpoints[EndpointIndex], RemoteEndpoint))
610     Вызывает MessageTunnel->Connect(RemoteEndpoint)
612   Иначе
614     Вызывает UE_LOGF(LogUdpMessaging, Warning, "Invalid UDP RemoteTunnelEndpoint '%ls' - skipping", *Settings->RemoteTunnelEndpoints[EndpointIndex])
```

<a id="sym-477359"></a>

## FUdpMessagingModule::ParseCommandLine

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 623 · function

```
void FUdpMessagingModule::ParseCommandLine(UUdpMessagingSettings * Settings,const TCHAR * CommandLine)
```

AST · строки 623–647

```
625 Если (Settings && CommandLine)
628   Вызывает FParse::Bool(CommandLine, TEXT("-UDPMESSAGING_TRANSPORT_ENABLE="), Settings->EnableTransport)
629   Вызывает FParse::Bool(CommandLine, TEXT("-UDPMESSAGING_SHARE_KNOWN_NODES="), Settings->bShareKnownNodesWithActiveConnections)
630   Вызывает FParse::Value(CommandLine, TEXT("-UDPMESSAGING_TRANSPORT_UNICAST="), Settings->UnicastEndpoint)
631   Вызывает FParse::Value(CommandLine, TEXT("-UDPMESSAGING_TRANSPORT_MULTICAST="), Settings->MulticastEndpoint)
633   Объявляет — FString StaticEndpoints;
634   Вызывает FParse::Value(CommandLine, TEXT("-UDPMESSAGING_TRANSPORT_STATIC="), StaticEndpoints, false)
635   Объявляет — TArray<FString> CommandLineStaticEndpoints;
636   Вызывает StaticEndpoints.ParseIntoArray(CommandLineStaticEndpoints, TEXT(","))
637   Перебор — for (const FString& CmdStaticEndpoint : CommandLineStaticEndpoints)
639     Вызывает Settings->StaticEndpoints.AddUnique(CmdStaticEndpoint)
642   Если (Settings->bShareKnownNodesWithActiveConnections)
644     Вызывает UE_LOGF(LogUdpMessaging, Display, "Sharing known nodes with endpoints is enabled.")
```

<a id="sym-477360"></a>

## FUdpMessagingModule::ShutdownBridge

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 650 · function

```
void FUdpMessagingModule::ShutdownBridge()
```

AST · строки 650–659

```
652 Вызывает WeakBridgeTransport.Reset()
653 Если (MessageBridge.IsValid())
655   Вызывает MessageBridge->Disable()
656   Вызывает FPlatformProcess::Sleep(0.1f)
657   Вызывает MessageBridge.Reset()
```

<a id="sym-477361"></a>

## FUdpMessagingModule::ShutdownTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 663 · function

```
void FUdpMessagingModule::ShutdownTunnel()
```

AST · строки 663–670

```
665 Если (MessageTunnel.IsValid())
667   Вызывает MessageTunnel->StopServer()
668   Вызывает MessageTunnel.Reset()
```

<a id="sym-477362"></a>

## FUdpMessagingModule::HandleApplicationHasReactivated

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 676 · function

```
void FUdpMessagingModule::HandleApplicationHasReactivated()
```

Передаёт управление RestartServices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает RestartServices()
```

<a id="sym-477363"></a>

## FUdpMessagingModule::HandleApplicationWillDeactivate

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 682 · function

```
void FUdpMessagingModule::HandleApplicationWillDeactivate()
```

Передаёт управление ShutdownServices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает ShutdownServices()
```

<a id="sym-477364"></a>

## FUdpMessagingModule::HandleSettingsSaved

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 688 · function

```
bool FUdpMessagingModule::HandleSettingsSaved()
```

AST · строки 688–693

```
690 Вызывает RestartServices()
692 Возвращает true
```

<a id="sym-477365"></a>

## FUdpMessagingModule::HandleAppPreExit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 695 · function

```
void FUdpMessagingModule::HandleAppPreExit()
```

AST · строки 695–701

```
697 Если (TSharedPtr<FUdpMessageTransport, ESPMode::ThreadSafe> UdpTransport = WeakBridgeTransport.Pin())
699   Вызывает UdpTransport->OnAppPreExit()
```

<a id="sym-477366"></a>

## EmptyLinkFunctionForStaticInitializationUdpMessagingTests

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 728 · function

```
void EmptyLinkFunctionForStaticInitializationUdpMessagingTests()
```

AST · строки 728–738

```
732 Объявляет — extern void EmptyLinkFunctionForStaticInitializationUdpMessageSegmenterTest();
733 Вызывает EmptyLinkFunctionForStaticInitializationUdpMessageSegmenterTest()
734 Объявляет — extern void EmptyLinkFunctionForStaticInitializationUdpMessageTransportTest();
735 Вызывает EmptyLinkFunctionForStaticInitializationUdpMessageTransportTest()
736 Объявляет — extern void EmptyLinkFunctionForStaticInitializationUdpSerializeMessageTaskTest();
737 Вызывает EmptyLinkFunctionForStaticInitializationUdpSerializeMessageTaskTest()
```

<a id="sym-477367"></a>

## IMPLEMENT_MODULE

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingModule.cpp, строка 741 · prototype

```
IMPLEMENT_MODULE(FUdpMessagingModule,UdpMessaging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-477368"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/UdpMessagingPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUdpMessaging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-477369"></a>

## IUdpMessageTunnel::Connect

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 26 · prototype

```
bool IUdpMessageTunnel::Connect(const FIPv4Endpoint & RemoteEndpoint)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477370"></a>

## IUdpMessageTunnel::StartServer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 34 · prototype

```
void IUdpMessageTunnel::StartServer(const FIPv4Endpoint & LocalEndpoint)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477371"></a>

## IUdpMessageTunnel::StopServer

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 41 · prototype

```
void IUdpMessageTunnel::StopServer()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477372"></a>

## IUdpMessageTunnel::GetConnections

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 52 · prototype

```
int32 IUdpMessageTunnel::GetConnections(TArray<TSharedPtr<IUdpMessageTunnelConnection>> & OutConnections)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477373"></a>

## IUdpMessageTunnel::GetTotalInboundBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 59 · prototype

```
uint64 IUdpMessageTunnel::GetTotalInboundBytes() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477374"></a>

## IUdpMessageTunnel::GetTotalOutboundBytes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 66 · prototype

```
uint64 IUdpMessageTunnel::GetTotalOutboundBytes() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477375"></a>

## IUdpMessageTunnel::IsServerRunning

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 74 · prototype

```
bool IUdpMessageTunnel::IsServerRunning() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477376"></a>

## IUdpMessageTunnel::OnConnectionsChanged

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 83 · prototype

```
FSimpleDelegate & IUdpMessageTunnel::OnConnectionsChanged()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477377"></a>

## IUdpMessageTunnel::~IUdpMessageTunnel

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnel.h, строка 88 · prototype

```
IUdpMessageTunnel::~IUdpMessageTunnel()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477378"></a>

## IUdpMessageTunnelConnection::Close

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 19 · prototype

```
void IUdpMessageTunnelConnection::Close()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477379"></a>

## IUdpMessageTunnelConnection::GetTotalBytesReceived

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 26 · prototype

```
uint64 IUdpMessageTunnelConnection::GetTotalBytesReceived() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477380"></a>

## IUdpMessageTunnelConnection::GetTotalBytesSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 33 · prototype

```
uint64 IUdpMessageTunnelConnection::GetTotalBytesSent() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477381"></a>

## IUdpMessageTunnelConnection::GetName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 40 · prototype

```
FText IUdpMessageTunnelConnection::GetName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477382"></a>

## IUdpMessageTunnelConnection::GetUptime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 47 · prototype

```
FTimespan IUdpMessageTunnelConnection::GetUptime() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477383"></a>

## IUdpMessageTunnelConnection::IsOpen

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 54 · prototype

```
bool IUdpMessageTunnelConnection::IsOpen() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477384"></a>

## IUdpMessageTunnelConnection::~IUdpMessageTunnelConnection

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/IUdpMessageTunnelConnection.h, строка 59 · prototype

```
IUdpMessageTunnelConnection::~IUdpMessageTunnelConnection()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477385"></a>

## UUdpMessagingSettings::GetMaxSendRate

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/Shared/UdpMessagingSettings.h, строка 81 · function

```
float UUdpMessagingSettings::GetMaxSendRate() const
```

AST · строки 81–84

```
83 Возвращает FMath::Clamp<float>(MaxSendRate, MaxSendRate_Min, MaxSendRate_Max)
```

<a id="sym-477386"></a>

## UUdpMessagingSettings::GetMaxPacketSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Public/Shared/UdpMessagingSettings.h, строка 109 · function

```
uint16 UUdpMessagingSettings::GetMaxPacketSize() const
```

AST · строки 109–112

```
111 Возвращает FMath::Clamp<uint16>(MaxPacketSize, MaxPacketSize_Min, MaxPacketSize_Max)
```

<a id="sym-477387"></a>

## FMetaHumanAnimationSerialization::SetupEncoder

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 10 · function

```
bool FMetaHumanAnimationSerialization::SetupEncoder(FArchive & InOutArchive,EMaxPrecisionType InMaxPrecisionType,ECompressionMethod InCompressionMethod)
```

AST · строки 10–30

```
12 Записывает в MaxPrecisionType значение InMaxPrecisionType
13 Записывает в CompressionMethod значение InCompressionMethod
15 Вызывает PreviousCurves.Reset()
17 Объявляет — FString WriteMagicNumber = MagicNumber;
19 Операция — InOutArchive << WriteMagicNumber
20 Операция — InOutArchive << MaxPrecisionType
21 Операция — InOutArchive << CompressionMethod
23 Если (CompressionMethod == ECompressionMethod::Sparse)
25   Операция — InOutArchive << SparsePrecision
26   Операция — InOutArchive << SparseFullDataInterval
29 Возвращает true
```

<a id="sym-477388"></a>

## FMetaHumanAnimationSerialization::Encode

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 32 · function

```
bool FMetaHumanAnimationSerialization::Encode(FArchive & InOutArchive,float InTime,const TArray<float> & InCurves)
```

AST · строки 32–98

```
34 Если (MaxPrecisionType == EMaxPrecisionType::Undefined || CompressionMethod == ECompressionMethod::Undefined)
36   Возвращает false
39 Операция — InOutArchive << InTime
41 Если (CompressionMethod == ECompressionMethod::None)
43   Если (!EncodeMaxPrecisionValues(InOutArchive, InCurves))
45     Возвращает false
48 Иначе
48   Если (CompressionMethod == ECompressionMethod::Sparse)
50     Объявляет — TBitArray SparseValuesMask;
52     Если (PreviousCurves.IsEmpty() || FMath::Abs(InTime - SparseLastFullDataTime) > SparseFullDataInterval)
54       Вызывает PreviousCurves.SetNum(InCurves.Num())
55       Вызывает SparseValuesMask.SetNum(InCurves.Num(), true)
56       Записывает в SparseLastFullDataTime значение InTime
58     Иначе
60       Если (PreviousCurves.Num() != InCurves.Num())
62         Возвращает false
65       Вызывает SparseValuesMask.SetNum(InCurves.Num(), false)
67       Цикл — for (int32 Index = 0; Index < InCurves.Num(); ++Index)
69         Записывает в SparseValuesMask[Index] значение FMath::Abs(InCurves[Index] - PreviousCurves[Index]) > SparsePrecision
73     Операция — InOutArchive << SparseValuesMask
75     Объявляет — TArray<float> SparseValues;
76     Вызывает SparseValues.Reserve(InCurves.Num())
78     Цикл — for (int32 Index = 0; Index < InCurves.Num(); ++Index)
80       Если (SparseValuesMask[Index])
82         Вызывает SparseValues.Add(InCurves[Index])
83         Записывает в PreviousCurves[Index] значение InCurves[Index]
87     Если (!EncodeMaxPrecisionValues(InOutArchive, SparseValues))
89       Возвращает false
92   Иначе
94     Вызывает checkf(false, TEXT("Unknown compression type"))
97 Возвращает true
```

<a id="sym-477389"></a>

## FMetaHumanAnimationSerialization::EncodeMaxPrecisionValues

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 100 · function

```
bool FMetaHumanAnimationSerialization::EncodeMaxPrecisionValues(FArchive & InOutArchive,const TArray<float> & InValues)
```

AST · строки 100–153

```
102 Если (InValues.Num() >= MAX_uint16)
104   Возвращает false
107 Объявляет — uint16 NumValues = (uint16) InValues.Num();
109 Операция — InOutArchive << NumValues
111 Если (MaxPrecisionType == EMaxPrecisionType::Float)
113   Цикл — for (int32 Index = 0; Index < InValues.Num(); ++Index)
115     Объявляет — float EncodedValue = InValues[Index];
116     Операция — InOutArchive << EncodedValue
119 Иначе
119   Если (MaxPrecisionType == EMaxPrecisionType::Int16)
121     Цикл — for (int32 Index = 0; Index < InValues.Num(); ++Index)
123       Объявляет — uint16 EncodedValue = static_cast<uint16>(FMath::Clamp(FMath::RoundToInt32(InValues[Index] * MAX_uint16), 0, MAX_uint16));
124       Операция — InOutArchive << EncodedValue
127   Иначе
127     Если (MaxPrecisionType == EMaxPrecisionType::Int10)
129       Объявляет — TBitArray EncodedBitValues;
130       Вызывает EncodedBitValues.Reserve(InValues.Num() * 10)
132       Цикл — for (int32 Index = 0; Index < InValues.Num(); ++Index)
134         Операция — #define MAX_uint10 ((uint16) 0x3ff)
135         Объявляет — uint16 EncodedValue = static_cast<uint16>(FMath::Clamp(FMath::RoundToInt32(InValues[Index] * MAX_uint10), 0, MAX_uint10));
136         Операция — #undef MAX_uint10
138         Цикл — for (int32 Bit = 0; Bit < 10; ++Bit)
140           Объявляет — bool EncodedBitValue = (EncodedValue & (1 << Bit));
141           Вызывает EncodedBitValues.Add(EncodedBitValue)
145       Операция — InOutArchive << EncodedBitValues
147     Иначе
149       Вызывает checkf(false, TEXT("Unknown max precision type"))
152 Возвращает true
```

<a id="sym-477390"></a>

## FMetaHumanAnimationSerialization::SetupDecoder

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 155 · function

```
bool FMetaHumanAnimationSerialization::SetupDecoder(FArchive & InOutArchive)
```

AST · строки 155–181

```
157 Записывает в MaxPrecisionType значение EMaxPrecisionType::Undefined
158 Записывает в CompressionMethod значение ECompressionMethod::Undefined
160 Вызывает PreviousCurves.Reset()
162 Объявляет — FString ReadMagicNumber;
164 Операция — InOutArchive << ReadMagicNumber
166 Если (ReadMagicNumber != MagicNumber)
168   Возвращает false
171 Операция — InOutArchive << MaxPrecisionType
172 Операция — InOutArchive << CompressionMethod
174 Если (CompressionMethod == ECompressionMethod::Sparse)
176   Операция — InOutArchive << SparsePrecision
177   Операция — InOutArchive << SparseFullDataInterval
180 Возвращает true
```

<a id="sym-477391"></a>

## FMetaHumanAnimationSerialization::Decode

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 183 · function

```
bool FMetaHumanAnimationSerialization::Decode(FArchive & InOutArchive,float & OutTime,TArray<float> & OutCurves)
```

AST · строки 183–243

```
185 Вызывает OutCurves.Reset()
187 Если (MaxPrecisionType == EMaxPrecisionType::Undefined || CompressionMethod == ECompressionMethod::Undefined)
189   Возвращает false
192 Операция — InOutArchive << OutTime
194 Если (CompressionMethod == ECompressionMethod::None)
196   Если (!DecodeMaxPrecisionValues(InOutArchive, OutCurves))
198     Возвращает false
201 Иначе
201   Если (CompressionMethod == ECompressionMethod::Sparse)
203     Объявляет — TBitArray SparseValuesMask;
204     Операция — InOutArchive << SparseValuesMask
206     Объявляет — TArray<float> SparseValues;
207     Если (!DecodeMaxPrecisionValues(InOutArchive, SparseValues))
209       Возвращает false
212     Цикл — for (int32 MaskIndex = 0, ValueIndex = 0; MaskIndex < SparseValuesMask.Num(); ++MaskIndex)
214       Если (SparseValuesMask[MaskIndex])
216         Если (ValueIndex >= SparseValues.Num())
218           Возвращает false
221         Вызывает OutCurves.Add(SparseValues[ValueIndex++])
223       Иначе
225         Если (MaskIndex >= PreviousCurves.Num())
227           Возвращает false
230         Вызывает OutCurves.Add(PreviousCurves[MaskIndex])
234   Иначе
236     Вызывает checkf(false, TEXT("Unknown compression type"))
237     Возвращает false
240 Записывает в PreviousCurves значение OutCurves
242 Возвращает true
```

<a id="sym-477392"></a>

## FMetaHumanAnimationSerialization::DecodeMaxPrecisionValues

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 245 · function

```
bool FMetaHumanAnimationSerialization::DecodeMaxPrecisionValues(FArchive & InOutArchive,TArray<float> & OutValues)
```

AST · строки 245–303

```
247 Объявляет — uint16 NumValues = 0;
249 Операция — InOutArchive << NumValues
251 Вызывает OutValues.Reset()
252 Вызывает OutValues.Reserve(NumValues)
254 Если (MaxPrecisionType == EMaxPrecisionType::Float)
256   Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
258     Объявляет — float DecodedValue = 0;
259     Операция — InOutArchive << DecodedValue
260     Вызывает OutValues.Add(DecodedValue)
263 Иначе
263   Если (MaxPrecisionType == EMaxPrecisionType::Int16)
265     Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
267       Объявляет — uint16 DecodedValue = 0;
268       Операция — InOutArchive << DecodedValue
269       Вызывает OutValues.Add(DecodedValue / (float) MAX_uint16)
272   Иначе
272     Если (MaxPrecisionType == EMaxPrecisionType::Int10)
274       Объявляет — TBitArray DecodedBitValues;
275       Вызывает DecodedBitValues.Reserve(NumValues * 10)
277       Операция — InOutArchive << DecodedBitValues
279       Цикл — for (int32 Index = 0, BitIndex = 0; Index < NumValues; ++Index)
281         Объявляет — int32 DecodedValue = 0;
283         Цикл — for (int32 Bit = 0; Bit < 10; ++Bit, ++BitIndex)
285           Если (DecodedBitValues[BitIndex])
287             Обновляет DecodedValue операцией += с (1 << Bit)
291         Операция — #define MAX_uint10 ((uint16) 0x3ff)
292         Вызывает OutValues.Add(DecodedValue / (float) MAX_uint10)
293         Операция — #undef MAX_uint10
296     Иначе
298       Вызывает checkf(false, TEXT("Unknown max precision type"))
299       Возвращает false
302 Возвращает true
```

<a id="sym-477393"></a>

## FMetaHumanAnimationSerialization::GetMaxPrecisionType

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 305 · function

```
FMetaHumanAnimationSerialization::EMaxPrecisionType FMetaHumanAnimationSerialization::GetMaxPrecisionType() const
```

AST · строки 305–308

```
307 Возвращает MaxPrecisionType
```

<a id="sym-477394"></a>

## FMetaHumanAnimationSerialization::GetCompressionMethod

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Private/MetaHumanAnimationSerialization.cpp, строка 310 · function

```
FMetaHumanAnimationSerialization::ECompressionMethod FMetaHumanAnimationSerialization::GetCompressionMethod() const
```

AST · строки 310–313

```
312 Возвращает CompressionMethod
```

<a id="sym-477395"></a>

## FMetaHumanAnimationSerialization::SetupEncoder

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 33 · prototype

```
UE_API bool FMetaHumanAnimationSerialization::SetupEncoder(FArchive & InOutArchive,EMaxPrecisionType InMaxPrecisionType,ECompressionMethod InCompressionMethod)
```

[Разбор связанной реализации](symbols-0478.md#sym-477387)

<a id="sym-477396"></a>

## FMetaHumanAnimationSerialization::Encode

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 34 · prototype

```
UE_API bool FMetaHumanAnimationSerialization::Encode(FArchive & InOutArchive,float InTime,const TArray<float> & InCurves)
```

[Разбор связанной реализации](symbols-0478.md#sym-477388)

<a id="sym-477397"></a>

## FMetaHumanAnimationSerialization::SetupDecoder

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 36 · prototype

```
UE_API bool FMetaHumanAnimationSerialization::SetupDecoder(FArchive & InOutArchive)
```

[Разбор связанной реализации](symbols-0478.md#sym-477390)

<a id="sym-477398"></a>

## FMetaHumanAnimationSerialization::Decode

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 37 · prototype

```
UE_API bool FMetaHumanAnimationSerialization::Decode(FArchive & InOutArchive,float & OutTime,TArray<float> & OutCurves)
```

[Разбор связанной реализации](symbols-0478.md#sym-477391)

<a id="sym-477399"></a>

## FMetaHumanAnimationSerialization::GetMaxPrecisionType

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 39 · prototype

```
UE_API EMaxPrecisionType FMetaHumanAnimationSerialization::GetMaxPrecisionType() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477393)

<a id="sym-477400"></a>

## FMetaHumanAnimationSerialization::GetCompressionMethod

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 40 · prototype

```
UE_API ECompressionMethod FMetaHumanAnimationSerialization::GetCompressionMethod() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477394)

<a id="sym-477401"></a>

## FMetaHumanAnimationSerialization::EncodeMaxPrecisionValues

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 53 · prototype

```
bool FMetaHumanAnimationSerialization::EncodeMaxPrecisionValues(FArchive & InOutArchive,const TArray<float> & InValues)
```

[Разбор связанной реализации](symbols-0478.md#sym-477389)

<a id="sym-477402"></a>

## FMetaHumanAnimationSerialization::DecodeMaxPrecisionValues

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerialization/Public/MetaHumanAnimationSerialization.h, строка 54 · prototype

```
bool FMetaHumanAnimationSerialization::DecodeMaxPrecisionValues(FArchive & InOutArchive,TArray<float> & OutValues)
```

[Разбор связанной реализации](symbols-0478.md#sym-477392)

<a id="sym-477403"></a>

## FMetaHumanAnimationSerializationEditorTest::RunTest

Plugins/MetaHuman/MetaHumanAnimationTools/Source/MetaHumanAnimationSerializationEditor/Private/MetaHumanAnimationSerializationEditorTests.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetaHumanAnimationSerializationEditorTest,"MetaHuman.AnimationTools.Serialization",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetaHumanAnimationSerializationEditorTest::RunTest(const FString & InTestCommand)
```

AST · строки 14–123

```
16 Объявляет — bool bIsOK = true;
18 Перебор — for (FMetaHumanAnimationSerialization::EMaxPrecisionType MaxPrecisionType : { FMetaHumanAnimationSerialization::EMaxPrecisionType::Float, FMetaHumanAnimationSerialization::EMaxPrecisionType::Int16, FMetaHumanAnimationSerialization::EMaxPrecisionType::Int10 } )
23   Перебор — for (FMetaHumanAnimationSerialization::ECompressionMethod CompressionMethod : { FMetaHumanAnimationSerialization::ECompressionMethod::None, FMetaHumanAnimationSerialization::ECompressionMethod::Sparse })
27     Объявляет — TArray<uint8> Data;
28     Объявляет — TMap<int32, TArray<float>> ExpectedValues;
30     Объявляет — FMemoryWriter WriteArchive(Data);
32     Объявляет — FMetaHumanAnimationSerialization Writer;
34     Обновляет bIsOK операцией &= с TestTrue(TEXT("Setup encoder"), Writer.SetupEncoder(WriteArchive, MaxPrecisionType, CompressionMethod))
36     Цикл — for (int32 Frame = 0; Frame < 500 && bIsOK; ++Frame)
38       Объявляет — TArray<float> Values;
40       Цикл — for (int32 Curve = 0; Curve < 50; ++Curve)
42         Объявляет — const int32 CurveType = Curve % 3;
44         Если (CurveType == 0)
46           Вызывает Values.Add(0.3f)
48         Иначе
48           Если (CurveType == 1)
50             Вызывает Values.Add((Frame / 500.0) * 0.5 + (Curve / 50.0) * 0.5)
52           Иначе
54             Вызывает Values.Add(((Frame / 18) / 30.0) * 0.5 + (Curve / 50.0) * 0.5)
58       Обновляет bIsOK операцией &= с TestTrue(TEXT("Encode frame"), Writer.Encode(WriteArchive, Frame / 60.0f, Values))
60       Вызывает ExpectedValues.Add(Frame, Values)
63     Если (!bIsOK)
65       Переходит к метке — goto done;
68     Объявляет — FMemoryReader ReadArchive(Data);
70     Объявляет — FMetaHumanAnimationSerialization Reader;
72     Обновляет bIsOK операцией &= с TestTrue(TEXT("Setup decoder"), Reader.SetupDecoder(ReadArchive))
74     Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected max precision type"), Reader.GetMaxPrecisionType(), MaxPrecisionType)
75     Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected compression method"), Reader.GetCompressionMethod(), CompressionMethod)
77     Объявляет — float Tolerance = 0;
79     Если (MaxPrecisionType == FMetaHumanAnimationSerialization::EMaxPrecisionType::Float)
81       Записывает в Tolerance значение 0
83     Иначе
83       Если (MaxPrecisionType == FMetaHumanAnimationSerialization::EMaxPrecisionType::Int16)
85         Записывает в Tolerance значение 1 / 65536.0
87       Иначе
87         Если (MaxPrecisionType == FMetaHumanAnimationSerialization::EMaxPrecisionType::Int10)
89           Записывает в Tolerance значение 1 / 1024.0
92     Если (CompressionMethod == FMetaHumanAnimationSerialization::ECompressionMethod::Sparse)
94       Обновляет Tolerance операцией += с 0.001f
97     Цикл — for (int32 Frame = 0; Frame < ExpectedValues.Num() && bIsOK; ++Frame)
99       Объявляет — TArray<float> Values;
100       Объявляет — float Time = 0;
102       Обновляет bIsOK операцией &= с TestTrue(TEXT("Decode frame"), Reader.Decode(ReadArchive, Time, Values))
104       Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected time"), Time, Frame / 60.0f)
105       Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected quantity"), Values.Num(), ExpectedValues[Frame].Num())
107       Цикл — for (int32 Curve = 0; Curve < ExpectedValues[Frame].Num() && bIsOK; ++Curve)
109         Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected value"), Values[Curve], ExpectedValues[Frame][Curve], Tolerance)
113     Если (!bIsOK)
115       Переходит к метке — goto done;
120 Операция — done: return bIsOK;
```

<a id="sym-477404"></a>

## IMPLEMENT_MODULE

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Private/MetaHumanFaceTrackerInterface.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MeshTrackerInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-477405"></a>

## IMetaHumanFaceTrackerInterface::~IMetaHumanFaceTrackerInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 12 · prototype

```
IMetaHumanFaceTrackerInterface::~IMetaHumanFaceTrackerInterface()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477406"></a>

## IMetaHumanFaceTrackerInterface::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 14 · prototype

```
bool IMetaHumanFaceTrackerInterface::Init(const FString & InTemplateDescriptionJson,const FString & InConfigurationJson,const struct FTrackerOpticalFlowConfiguration & InOptFlowConfig,const FString & InPhysicalDeviceLUID)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477407"></a>

## IMetaHumanFaceTrackerInterface::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 18 · prototype

```
bool IMetaHumanFaceTrackerInterface::LoadDNA(const FString & InDNAFile)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477408"></a>

## IMetaHumanFaceTrackerInterface::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 22 · prototype

```
bool IMetaHumanFaceTrackerInterface::LoadDNA(class UDNAAsset * InDNAAsset)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477409"></a>

## IMetaHumanFaceTrackerInterface::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 25 · prototype

```
bool IMetaHumanFaceTrackerInterface::LoadDNA(TSharedPtr<class IDNAReader> InDNAReader)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477410"></a>

## IMetaHumanFaceTrackerInterface::SetCameras

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 28 · prototype

```
bool IMetaHumanFaceTrackerInterface::SetCameras(const TArray<struct FCameraCalibration> & InCalibration)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477411"></a>

## IMetaHumanFaceTrackerInterface::SetCameraRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 31 · prototype

```
bool IMetaHumanFaceTrackerInterface::SetCameraRanges(const TMap<FString,TPair<float,float>> & InCameraRanges)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477412"></a>

## IMetaHumanFaceTrackerInterface::ResetTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 40 · prototype

```
bool IMetaHumanFaceTrackerInterface::ResetTrack(int32 InFrameStart,int32 InFrameEnd,const struct FTrackerOpticalFlowConfiguration & InOptFlowConfig)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477413"></a>

## IMetaHumanFaceTrackerInterface::SetStereoCameraPairs

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 46 · prototype

```
bool IMetaHumanFaceTrackerInterface::SetStereoCameraPairs(const TArray<TPair<FString,FString>> & InStereoReconstructionPairs)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477414"></a>

## IMetaHumanFaceTrackerInterface::Track

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 61 · prototype

```
bool IMetaHumanFaceTrackerInterface::Track(int32 InFrameNumber,const TMap<FString,TPair<TPair<const float *,const float * >,TPair<TPair<const float *,const float * >,TPair<const float *,const float * >>>> & InFlowInfo={},bool bUseFastSolver=false,const FString & InDebuggingDataFolder={},bool bSkipPredictiveSolver=false,bool bInSkipPerVertexSolve=true)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477415"></a>

## IMetaHumanFaceTrackerInterface::GetTrackingState

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 64 · prototype

```
bool IMetaHumanFaceTrackerInterface::GetTrackingState(int32 InFrameNumber,FTransform & OutHeadPose,TArray<float> & OutHeadPoseRaw,TMap<FString,float> & OutControls,TMap<FString,float> & OutRawControls,TArray<float> & OutFaceMeshVertices,TArray<float> & OutTeethMeshVertices,TArray<float> & OutLeftEyeMeshVertices,TArray<float> & OutRightEyeMeshVertices)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477416"></a>

## IMetaHumanFaceTrackerInterface::SetPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 68 · prototype

```
bool IMetaHumanFaceTrackerInterface::SetPCARig(const TArray<uint8> & InMemoryBuffer)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477417"></a>

## IMetaHumanFaceTrackerInterface::AddBrowMeshLandmarks

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 70 · prototype

```
bool IMetaHumanFaceTrackerInterface::AddBrowMeshLandmarks(const FString & InBrowMeshJson)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477418"></a>

## IMetaHumanFaceTrackerInterface::TrainSolverModelsSync

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 72 · prototype

```
bool IMetaHumanFaceTrackerInterface::TrainSolverModelsSync(const TArray<uint8> & InGlobalTeethPredictiveSolverTrainingDataMemoryBuffer,const TArray<uint8> & InPredictiveSolversTrainingDataMemoryBuffer)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477419"></a>

## IMetaHumanFaceTrackerInterface::GetPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 75 · prototype

```
bool IMetaHumanFaceTrackerInterface::GetPredictiveSolvers(TArray<uint8> & OutMemoryBufferPredictiveSolvers)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477420"></a>

## IMetaHumanFaceTrackerInterface::GetGlobalTeethPredictiveSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 77 · prototype

```
bool IMetaHumanFaceTrackerInterface::GetGlobalTeethPredictiveSolver(TArray<uint8> & OutMemoryBufferGlobalTeethPredictiveSolver)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477421"></a>

## IMetaHumanFaceTrackerInterface::SetPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 79 · prototype

```
bool IMetaHumanFaceTrackerInterface::SetPredictiveSolvers(const TArray<uint8> & InMemoryBufferPredictiveSolvers)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477422"></a>

## IMetaHumanFaceTrackerInterface::SetGlobalTeethPredictiveSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 81 · prototype

```
bool IMetaHumanFaceTrackerInterface::SetGlobalTeethPredictiveSolver(const TArray<uint8> & InMemoryBufferGlobalTeethPredictiveSolver)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477423"></a>

## IMetaHumanFaceTrackerInterface::EstimateScale

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 83 · prototype

```
bool IMetaHumanFaceTrackerInterface::EstimateScale(int32_t InFrameNumber,float & OutScale)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477424"></a>

## IMetaHumanFaceTrackerInterface::CreateFlattenedJsonStringWrapper

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 85 · prototype

```
bool IMetaHumanFaceTrackerInterface::CreateFlattenedJsonStringWrapper(const FString & InSolverDefinitionsFile,FString & OutSolverDefinitionsJson)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477425"></a>

## IMetaHumanFaceTrackerInterface::LoadPredictiveSolverTrainingDataWrapper

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 87 · prototype

```
bool IMetaHumanFaceTrackerInterface::LoadPredictiveSolverTrainingDataWrapper(const FString & InGlobalTeethPredictiveSolverDataFilename,const TArray<FString> & InPredictiveSolverDataFilenames,TArray<uint8> & OutGlobalTeethPredictiveSolverTrainingDataMemoryBuffer,TArray<uint8> & OutPredictiveSolversTrainingDataMemoryBuffer)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477426"></a>

## IDepthGeneratorInterface::~IDepthGeneratorInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 94 · prototype

```
IDepthGeneratorInterface::~IDepthGeneratorInterface()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477427"></a>

## IDepthGeneratorInterface::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 96 · prototype

```
bool IDepthGeneratorInterface::Init(const FString & InPhysicalDeviceLUID="")
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477428"></a>

## IDepthGeneratorInterface::SetCameras

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 98 · prototype

```
bool IDepthGeneratorInterface::SetCameras(const TArray<struct FCameraCalibration> & InCalibration)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477429"></a>

## IDepthGeneratorInterface::SetCameraRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 104 · prototype

```
bool IDepthGeneratorInterface::SetCameraRanges(const TMap<FString,TPair<float,float>> & InCameraRanges)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477430"></a>

## IDepthGeneratorInterface::SetStereoCameraPairs

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 110 · prototype

```
bool IDepthGeneratorInterface::SetStereoCameraPairs(const TArray<TPair<FString,FString>> & InStereoReconstructionPairs)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477431"></a>

## IDepthGeneratorInterface::SetInputData

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 119 · prototype

```
bool IDepthGeneratorInterface::SetInputData(const TMap<FString,const unsigned char * > & InImageDataPerCamera,int32 InLevel=0)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477432"></a>

## IDepthGeneratorInterface::GetReconstructerState

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 124 · prototype

```
uint32 IDepthGeneratorInterface::GetReconstructerState()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477433"></a>

## IDepthGeneratorInterface::GetDepthMap

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 129 · prototype

```
bool IDepthGeneratorInterface::GetDepthMap(int32 InStereoPairIndex,int32 & OutWidth,int32 & OutHeight,const float * & OutDataconst,const float * & OutIntrinsics,const float * & OutExtrinsics)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477434"></a>

## IDepthMapDiagnosticsInterface::~IDepthMapDiagnosticsInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 135 · prototype

```
IDepthMapDiagnosticsInterface::~IDepthMapDiagnosticsInterface()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477435"></a>

## IDepthMapDiagnosticsInterface::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 137 · prototype

```
bool IDepthMapDiagnosticsInterface::Init(const TArray<struct FCameraCalibration> & InCalibrations)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477436"></a>

## IDepthMapDiagnosticsInterface::CalcDiagnostics

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 139 · prototype

```
bool IDepthMapDiagnosticsInterface::CalcDiagnostics(const TMap<FString,const unsigned char * > & InImageDataPerCamera,const TMap<FString,const struct FFrameTrackingContourData * > & InLandmarksDataPerCamera,const TMap<FString,const float * > & InDepthmapDataPerCamera,TMap<FString,struct FDepthMapDiagnosticsResult> & OutDiagnostics)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477437"></a>

## IOpticalFlowInterface::~IOpticalFlowInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 147 · prototype

```
IOpticalFlowInterface::~IOpticalFlowInterface()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477438"></a>

## IOpticalFlowInterface::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 149 · prototype

```
bool IOpticalFlowInterface::Init(const FString & InConfigurationJson,const FString & InPhysicalDeviceLUID)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477439"></a>

## IOpticalFlowInterface::SetCameras

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 151 · prototype

```
bool IOpticalFlowInterface::SetCameras(const TArray<FCameraCalibration> & InCalibrations)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477440"></a>

## IOpticalFlowInterface::CalculateFlow

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 153 · prototype

```
bool IOpticalFlowInterface::CalculateFlow(const FString & InCameraName,bool bInUseConfidence,const TArray<float> & InImage0,const TArray<float> & InImage1,TArray<float> & OutFlow,TArray<float> & OutConfidence,TArray<float> & OutSourceCamera,TArray<float> & OutTargetCamera)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477441"></a>

## IOpticalFlowInterface::ConvertImageWrapper

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 156 · prototype

```
bool IOpticalFlowInterface::ConvertImageWrapper(const TArray<uint8_t> & InBGRAImageData,int32_t InWidth,int32_t InHeight,bool bIssRGB,TArray<float> & OutGreyImage)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477442"></a>

## IFaceTrackerPostProcessingInterface::~IFaceTrackerPostProcessingInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 162 · prototype

```
IFaceTrackerPostProcessingInterface::~IFaceTrackerPostProcessingInterface()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477443"></a>

## IFaceTrackerPostProcessingInterface::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 170 · prototype

```
bool IFaceTrackerPostProcessingInterface::Init(const FString & InTemplateDescriptionJson,const FString & InConfigurationJson)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477444"></a>

## IFaceTrackerPostProcessingInterface::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 179 · prototype

```
bool IFaceTrackerPostProcessingInterface::LoadDNA(const FString & InDNAFile,const FString & InSolverDefinitionsJson)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477445"></a>

## IFaceTrackerPostProcessingInterface::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 189 · prototype

```
bool IFaceTrackerPostProcessingInterface::LoadDNA(UDNAAsset * InDNAAsset,const FString & InSolverDefinitionsJson)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477446"></a>

## IFaceTrackerPostProcessingInterface::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 198 · prototype

```
bool IFaceTrackerPostProcessingInterface::LoadDNA(TSharedPtr<IDNAReader> InDNAReader,const FString & InSolverDefinitionsJson)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477447"></a>

## IFaceTrackerPostProcessingInterface::SetGlobalTeethPredictiveSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 206 · prototype

```
bool IFaceTrackerPostProcessingInterface::SetGlobalTeethPredictiveSolver(const TArray<uint8> & InMemoryBufferGlobalTeethSolver)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477448"></a>

## IFaceTrackerPostProcessingInterface::SetCameras

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 214 · prototype

```
bool IFaceTrackerPostProcessingInterface::SetCameras(const TArray<FCameraCalibration> & InCalibration,const FString & InCamera)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477449"></a>

## IFaceTrackerPostProcessingInterface::ConvertUIControlsToRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 222 · prototype

```
bool IFaceTrackerPostProcessingInterface::ConvertUIControlsToRawControls(const TMap<FString,float> & InGuiControls,TMap<FString,float> & OutRawControls) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477450"></a>

## IFaceTrackerPostProcessingInterface::SaveDebuggingData

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 233 · prototype

```
bool IFaceTrackerPostProcessingInterface::SaveDebuggingData(int32 InFrameNumberFirst,int32 InNumFramesToSolve,const TArray<FFrameTrackingContourData> & InTrackingData,const FString & InFilename,const FString & InDebuggingDataFolder) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477451"></a>

## IFaceTrackerPostProcessingInterface::SetDisableGlobalSolves

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 239 · prototype

```
void IFaceTrackerPostProcessingInterface::SetDisableGlobalSolves(bool bInDisableGlobalEyeGazeAndTeethSolves)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477452"></a>

## IFaceTrackerPostProcessingInterface::OfflineSolvePrepare

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 251 · prototype

```
bool IFaceTrackerPostProcessingInterface::OfflineSolvePrepare(int32 InFrameNumberFirst,int32 InNumFramesToSolve,const TArray<FFrameTrackingContourData> & InTrackingData,TArray<struct FFrameAnimationData> & InOutFrameData,const FString & InDebuggingDataFolder={}) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477453"></a>

## IFaceTrackerPostProcessingInterface::OfflineSolveProcessFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 264 · prototype

```
bool IFaceTrackerPostProcessingInterface::OfflineSolveProcessFrame(int32 InFrameNumber,int32 InFrameNumberFirst,int32 InNumFramesToSolve,TArray<FFrameAnimationData> & InOutFrameData,TArray<int32> & OutUpdatedFrames) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477454"></a>

## IFaceTrackerPostProcessingFilter::~IFaceTrackerPostProcessingFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 271 · prototype

```
IFaceTrackerPostProcessingFilter::~IFaceTrackerPostProcessingFilter()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477455"></a>

## IFaceTrackerPostProcessingFilter::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 279 · prototype

```
bool IFaceTrackerPostProcessingFilter::Init(const FString & InTemplateDescriptionJson,const FString & InConfigurationJson)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477456"></a>

## IFaceTrackerPostProcessingFilter::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 288 · prototype

```
bool IFaceTrackerPostProcessingFilter::LoadDNA(const FString & InDNAFile,const FString & InSolverDefinitions)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477457"></a>

## IFaceTrackerPostProcessingFilter::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 298 · prototype

```
bool IFaceTrackerPostProcessingFilter::LoadDNA(UDNAAsset * InDNAAsset,const FString & InSolverDefinitions)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477458"></a>

## IFaceTrackerPostProcessingFilter::LoadDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 307 · prototype

```
bool IFaceTrackerPostProcessingFilter::LoadDNA(TSharedPtr<IDNAReader> InDNAReader,const FString & InSolverDefinitions)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477459"></a>

## IFaceTrackerPostProcessingFilter::OfflineFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 316 · prototype

```
bool IFaceTrackerPostProcessingFilter::OfflineFilter(int32 InFrameNumberFirst,int32 InNumFramesToFilter,TArray<FFrameAnimationData> & InOutFrameData,const FString & InDebuggingDataFolder={}) const
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477460"></a>

## IPredictiveSolverInterface::GetModularFeatureName

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 323 · function

```
FName IPredictiveSolverInterface::GetModularFeatureName()
```

AST · строки 323–327

```
325 Объявляет — static const FName ModularFeatureName = FName(TEXT("PredictiveSolver"));
326 Возвращает ModularFeatureName
```

<a id="sym-477461"></a>

## IPredictiveSolverInterface::~IPredictiveSolverInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 329 · prototype

```
IPredictiveSolverInterface::~IPredictiveSolverInterface()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477462"></a>

## IPredictiveSolverInterface::TrainPredictiveSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 332 · prototype

```
void IPredictiveSolverInterface::TrainPredictiveSolver(std::atomic<bool> & bIsDone,std::atomic<float> & InProgress,SolverProgressFunc InOnProgress,std::atomic<bool> & bInIsCancelled,const struct FPredictiveSolversTaskConfig & InConfig,struct FPredictiveSolversResult & OutResult)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477463"></a>

## IDepthProcessingMetadataProvider::~IDepthProcessingMetadataProvider

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 340 · prototype

```
IDepthProcessingMetadataProvider::~IDepthProcessingMetadataProvider()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477464"></a>

## IDepthProcessingMetadataProvider::GetModularFeatureName

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 342 · function

```
FName IDepthProcessingMetadataProvider::GetModularFeatureName()
```

AST · строки 342–346

```
344 Объявляет — static const FName ModularFeatureName = FName(TEXT("DepthProcessingPluginMetadata"));
345 Возвращает ModularFeatureName
```

<a id="sym-477465"></a>

## IDepthProcessingMetadataProvider::ListPhysicalDeviceLUIDs

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 353 · prototype

```
bool IDepthProcessingMetadataProvider::ListPhysicalDeviceLUIDs(TArray<FString> & OutDeviceLUIDs)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477466"></a>

## IDepthProcessingMetadataProvider::GetMeshTrackerVersionString

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 356 · prototype

```
FString IDepthProcessingMetadataProvider::GetMeshTrackerVersionString()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477467"></a>

## IFaceTrackerNodeImplFactory::~IFaceTrackerNodeImplFactory

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 362 · prototype

```
IFaceTrackerNodeImplFactory::~IFaceTrackerNodeImplFactory()
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-477468"></a>

## IFaceTrackerNodeImplFactory::GetModularFeatureName

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 364 · function

```
FName IFaceTrackerNodeImplFactory::GetModularFeatureName()
```

AST · строки 364–368

```
366 Объявляет — static const FName ModularFeatureName = FName(TEXT("FaceTrackerNodeFactory"));
367 Возвращает ModularFeatureName
```

<a id="sym-477469"></a>

## IFaceTrackerNodeImplFactory::CreateFaceTrackerImplementor

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 370 · prototype

```
TSharedPtr<IMetaHumanFaceTrackerInterface> IFaceTrackerNodeImplFactory::CreateFaceTrackerImplementor()
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477470"></a>

## IFaceTrackerNodeImplFactory::CreateDepthMapImplementor

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 371 · prototype

```
TSharedPtr<IDepthMapDiagnosticsInterface> IFaceTrackerNodeImplFactory::CreateDepthMapImplementor()
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477471"></a>

## IFaceTrackerNodeImplFactory::CreateDepthGeneratorImplementor

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 372 · prototype

```
TSharedPtr<IDepthGeneratorInterface> IFaceTrackerNodeImplFactory::CreateDepthGeneratorImplementor()
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477472"></a>

## IFaceTrackerNodeImplFactory::CreateOpticalFlowImplementor

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 373 · prototype

```
TSharedPtr<IOpticalFlowInterface> IFaceTrackerNodeImplFactory::CreateOpticalFlowImplementor()
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477473"></a>

## IFaceTrackerNodeImplFactory::CreateFaceTrackerPostProcessingImplementor

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 374 · prototype

```
TSharedPtr<IFaceTrackerPostProcessingInterface> IFaceTrackerNodeImplFactory::CreateFaceTrackerPostProcessingImplementor()
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477474"></a>

## IFaceTrackerNodeImplFactory::CreateFaceTrackerPostProcessingFilterImplementor

Plugins/MetaHuman/MetaHumanAnimator/Source/MeshTrackerInterface/Public/MetaHumanFaceTrackerInterface.h, строка 375 · prototype

```
TSharedPtr<IFaceTrackerPostProcessingFilter> IFaceTrackerNodeImplFactory::CreateFaceTrackerPostProcessingFilterImplementor()
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-477475"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanBatch)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-477476"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanBatch,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-477477"></a>

## MetaHumanBatchMenuExtension::SetAssetsToProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 23 · function

```
void MetaHumanBatchMenuExtension::SetAssetsToProcess(FMetaHumanBatchOperationContext & InBatchContext,const FToolMenuContext & InContext,const UClass * InClass)
```

AST · строки 23–35

```
25 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
27   Перебор — for (const FAssetData& Asset : Context->GetSelectedAssetsOfType(InClass))
29     Если (UObject* Object = Cast<UObject>(Asset.GetAsset()))
31       Вызывает InBatchContext.AssetsToProcess.Add(Object)
```

<a id="sym-477478"></a>

## MetaHumanBatchMenuExtension::GetPerformanceBatchPathDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 38 · function

```
const TSharedRef<SMetaHumanBatchExportPathDialog> MetaHumanBatchMenuExtension::GetPerformanceBatchPathDialog(FMetaHumanBatchOperationContext & InBatchContext,bool bSetPathFromAsset)
```

AST · строки 38–63

```
40 Объявляет — static FText CanProcessText = FText::FromString(TEXT(""));
41 Объявляет — static FText CanNotProcessText = FText(LOCTEXT("MetaHumanBatchPaths_Performance", "Invalid paths. Output paths override source asset paths."));
44 Объявляет — TAttribute<FCanProcessResult> CanProcessConditional = TAttribute<FCanProcessResult>::CreateLambda([&]{ bool bValidNameRule = InBatchContext.ValidatePerformanceNameRule(); return FCanProcessResult(bValidNameRule, (bValidNameRule ? CanProcessText : CanNotProcessText)); });
49 Если (bSetPathFromAsset && !InBatchContext.AssetsToProcess.IsEmpty())
51   Объявляет — FString FolderPath, RightS;
52   Вызывает InBatchContext.AssetsToProcess[0].Get()->GetPathName().Split(TEXT("/"), &FolderPath, &RightS, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
53   Записывает в InBatchContext.PerformanceNameRule.FolderPath значение FolderPath
56 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> PathDialog = SNew(SMetaHumanBatchExportPathDialog) .NameRule(&InBatchContext.PerformanceNameRule) .AssetTypeName("Performance") .PrefixHint("e.g. PERF_") .CanProcessConditional(CanProcessConditional);
62 Возвращает PathDialog
```

<a id="sym-477479"></a>

## MetaHumanBatchMenuExtension::GetPerformanceBatchPathDialog::__anon5f8e88c20102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 44 · function

```
MetaHumanBatchMenuExtension::GetPerformanceBatchPathDialog::__anon5f8e88c20102
```

Лямбда AST · строки 44–47

```
44 Захват лямбды — [&]
45 Объявляет — bool bValidNameRule = InBatchContext.ValidatePerformanceNameRule();
46 Возвращает FCanProcessResult(bValidNameRule, (bValidNameRule ? CanProcessText : CanNotProcessText))
```

<a id="sym-477480"></a>

## MetaHumanBatchMenuExtension::GetAnimSequenceBatchPathDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 66 · function

```
const TSharedRef<SMetaHumanBatchExportPathDialog> MetaHumanBatchMenuExtension::GetAnimSequenceBatchPathDialog(FMetaHumanBatchOperationContext & InBatchContext,bool bSetPathFromAsset)
```

AST · строки 66–91

```
68 Объявляет — static FText CanProcessText = FText::FromString(TEXT(""));
69 Объявляет — static FText CanNotProcessText = FText(LOCTEXT("MetaHumanBatchPaths_AnimSequence", "Invalid paths. Output paths override source asset paths."));
72 Объявляет — TAttribute<FCanProcessResult> CanProcessConditional = TAttribute<FCanProcessResult>::CreateLambda([&]{ bool bValidNameRule = InBatchContext.ValidateExportAssetNameRule(); return FCanProcessResult(bValidNameRule, (bValidNameRule ? CanProcessText : CanNotProcessText)); });
77 Если (bSetPathFromAsset && !InBatchContext.AssetsToProcess.IsEmpty())
79   Объявляет — FString FolderPath, RightS;
80   Вызывает InBatchContext.AssetsToProcess[0].Get()->GetPathName().Split(TEXT("/"), &FolderPath, &RightS, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
81   Записывает в InBatchContext.ExportedAssetNameRule.FolderPath значение FolderPath
84 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> PathDialog = SNew(SMetaHumanBatchExportPathDialog) .NameRule(&InBatchContext.ExportedAssetNameRule) .AssetTypeName("Anim Sequence") .PrefixHint("e.g. AS_") .CanProcessConditional(CanProcessConditional);
90 Возвращает PathDialog
```

<a id="sym-477481"></a>

## MetaHumanBatchMenuExtension::GetAnimSequenceBatchPathDialog::__anon5f8e88c20202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 72 · function

```
MetaHumanBatchMenuExtension::GetAnimSequenceBatchPathDialog::__anon5f8e88c20202
```

Лямбда AST · строки 72–75

```
72 Захват лямбды — [&]
73 Объявляет — bool bValidNameRule = InBatchContext.ValidateExportAssetNameRule();
74 Возвращает FCanProcessResult(bValidNameRule, (bValidNameRule ? CanProcessText : CanNotProcessText))
```

<a id="sym-477482"></a>

## MetaHumanBatchMenuExtension::GetLevelSequenceBatchPathDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 94 · function

```
const TSharedRef<SMetaHumanBatchExportPathDialog> MetaHumanBatchMenuExtension::GetLevelSequenceBatchPathDialog(FMetaHumanBatchOperationContext & InBatchContext,bool bSetPathFromAsset)
```

AST · строки 94–119

```
96 Объявляет — static FText CanProcessText = FText::FromString(TEXT(""));
97 Объявляет — static FText CanNotProcessText = FText(LOCTEXT("MetaHumanBatchPaths_LevelSequence", "Invalid paths. Output export paths override source asset paths."));
100 Объявляет — TAttribute<FCanProcessResult> CanProcessConditional = TAttribute<FCanProcessResult>::CreateLambda([&]{ bool bValidNameRule = InBatchContext.ValidateExportAssetNameRule(); return FCanProcessResult(bValidNameRule, (bValidNameRule ? CanProcessText : CanNotProcessText)); });
105 Если (bSetPathFromAsset && !InBatchContext.AssetsToProcess.IsEmpty())
107   Объявляет — FString FolderPath, RightS;
108   Вызывает InBatchContext.AssetsToProcess[0].Get()->GetPathName().Split(TEXT("/"), &FolderPath, &RightS, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
109   Записывает в InBatchContext.ExportedAssetNameRule.FolderPath значение FolderPath
112 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> PathDialog = SNew(SMetaHumanBatchExportPathDialog) .NameRule(&InBatchContext.ExportedAssetNameRule) .AssetTypeName("Level Sequence") .PrefixHint("e.g. LS_") .CanProcessConditional(CanProcessConditional);
118 Возвращает PathDialog
```

<a id="sym-477483"></a>

## MetaHumanBatchMenuExtension::GetLevelSequenceBatchPathDialog::__anon5f8e88c20302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 100 · function

```
MetaHumanBatchMenuExtension::GetLevelSequenceBatchPathDialog::__anon5f8e88c20302
```

Лямбда AST · строки 100–103

```
100 Захват лямбды — [&]
101 Объявляет — bool bValidNameRule = InBatchContext.ValidateExportAssetNameRule();
102 Возвращает FCanProcessResult(bValidNameRule, (bValidNameRule ? CanProcessText : CanNotProcessText))
```

<a id="sym-477484"></a>

## MetaHumanBatchMenuExtension::GetFaceArchetypeSkeleton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 121 · function

```
TSoftObjectPtr<UObject> MetaHumanBatchMenuExtension::GetFaceArchetypeSkeleton()
```

AST · строки 121–128

```
123 Объявляет — FString NewClassPath;
124 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
125 Записывает в NewClassPath значение ContentBrowserModule.Get().GetInitialPathToSaveAsset(FContentBrowserItemPath(NewClassPath, EContentBrowserPathType::Internal)).GetInternalPathString()
126 Объявляет — const FSoftObjectPath FaceArchetypePath(NewClassPath + TEXT("/MetaHumans/Common/Face/Face_Archetype_Skeleton.Face_Archetype_Skeleton"));
127 Возвращает TSoftObjectPtr<UObject>(FaceArchetypePath)
```

<a id="sym-477485"></a>

## MetaHumanBatchMenuExtension::CreateAndProcessAudioPerformances

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 131 · function

```
void MetaHumanBatchMenuExtension::CreateAndProcessAudioPerformances(const FToolMenuContext & InContext)
```

AST · строки 131–164

```
133 Объявляет — FMetaHumanBatchOperationContext BatchContext;
134 Вызывает EnumAddFlags(BatchContext.BatchStepsFlags, EBatchOperationStepsFlags::SoundWaveToPerformance | EBatchOperationStepsFlags::ProcessPerformance)
135 Вызывает SetAssetsToProcess(BatchContext, InContext, USoundWave::StaticClass())
137 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> PathDialog = MetaHumanBatchMenuExtension::GetPerformanceBatchPathDialog(BatchContext, true);
138 Если (PathDialog->ShowModal() == EAppReturnType::Cancel)
140   Завершает вызов без значения
144 Объявляет — UMetaHumanSpeechToPerformance* SpeechProcessingSettings = GetMutableDefault<UMetaHumanSpeechToPerformance>();
145 Записывает в SpeechProcessingSettings->VisualizationMesh значение GetFaceArchetypeSkeleton()
146 Объявляет — TSharedRef<SMetaHumanSpeechToAnimProcessingSettings> SpeechToAnimSettingsDialog = SNew(SMetaHumanSpeechToAnimProcessingSettings).Settings(SpeechProcessingSettings);
147 Если (SpeechToAnimSettingsDialog->ShowModel() == EAppReturnType::Cancel)
149   Завершает вызов без значения
152 Записывает в BatchContext.bGenerateBlinks значение SpeechProcessingSettings->ProcessingSettings.bGenerateBlinks
153 Записывает в BatchContext.bMixAudioChannels значение SpeechProcessingSettings->ProcessingSettings.bMixAudioChannels
154 Записывает в BatchContext.AudioChannelIndex значение SpeechProcessingSettings->ProcessingSettings.AudioChannelIndex
155 Записывает в BatchContext.TargetSkeletonOrSkeletalMesh значение SpeechProcessingSettings->VisualizationMesh
156 Записывает в BatchContext.bOverrideAssets значение SpeechProcessingSettings->bOverwriteAssets
157 Записывает в BatchContext.AudioDrivenAnimationOutputControls значение SpeechProcessingSettings->ProcessingSettings.OutputControls
158 Записывает в BatchContext.AudioDrivenAnimationSolveOverrides значение SpeechProcessingSettings->ProcessingSettings.SolveOverrides
159 Записывает в BatchContext.bEnableHeadMovement значение SpeechProcessingSettings->ProcessingSettings.bEnableHeadMovement
162 Объявляет — const TStrongObjectPtr<UMetaHumanBatchOperation> BatchOperation(NewObject<UMetaHumanBatchOperation>());
163 Вызывает BatchOperation->RunProcess(BatchContext)
```

<a id="sym-477486"></a>

## MetaHumanBatchMenuExtension::ExportAnimSequences

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 167 · function

```
void MetaHumanBatchMenuExtension::ExportAnimSequences(const FToolMenuContext & InContext)
```

AST · строки 167–197

```
169 Объявляет — FMetaHumanBatchOperationContext BatchContext;
170 Вызывает EnumAddFlags(BatchContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportAnimSequence)
171 Вызывает SetAssetsToProcess(BatchContext, InContext, UMetaHumanPerformance::StaticClass())
173 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> PathDialog = MetaHumanBatchMenuExtension::GetAnimSequenceBatchPathDialog(BatchContext, true);
174 Если (PathDialog->ShowModal() == EAppReturnType::Cancel)
176   Завершает вызов без значения
180 Объявляет — UMetaHumanExportAnimSequenceSettings* ExportAnimSequenceSettings = GetMutableDefault<UMetaHumanExportAnimSequenceSettings>();
181 Записывает в ExportAnimSequenceSettings->ExportSettings.TargetSkeletonOrSkeletalMesh значение GetFaceArchetypeSkeleton()
182 Объявляет — TAttribute<bool> CanExportConditional = TAttribute<bool>::CreateLambda([ExportAnimSequenceSettings]{ return ExportAnimSequenceSettings->ExportSettings.TargetSkeletonOrSkeletalMesh != nullptr; });
183 Объявляет — TSharedRef<SMetaHumanSpeechToAnimProcessingSettings> SpeechToAnimSettingsDialog = SNew(SMetaHumanSpeechToAnimProcessingSettings).Settings(ExportAnimSequenceSettings).CanProcessConditional(CanExportConditional);
184 Если (SpeechToAnimSettingsDialog->ShowModel() == EAppReturnType::Cancel)
186   Завершает вызов без значения
189 Записывает в BatchContext.TargetSkeletonOrSkeletalMesh значение ExportAnimSequenceSettings->ExportSettings.TargetSkeletonOrSkeletalMesh
190 Записывает в BatchContext.CurveInterpolation значение ExportAnimSequenceSettings->ExportSettings.CurveInterpolation
191 Записывает в BatchContext.bRemoveRedundantKeys значение ExportAnimSequenceSettings->ExportSettings.bRemoveRedundantKeys
192 Записывает в BatchContext.bOverrideAssets значение ExportAnimSequenceSettings->ExportSettings.bOverwriteAssets
195 Объявляет — const TStrongObjectPtr<UMetaHumanBatchOperation> BatchOperation(NewObject<UMetaHumanBatchOperation>());
196 Вызывает BatchOperation->RunProcess(BatchContext)
```

<a id="sym-477487"></a>

## MetaHumanBatchMenuExtension::ExportAnimSequences::__anon5f8e88c20402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 182 · function

```
MetaHumanBatchMenuExtension::ExportAnimSequences::__anon5f8e88c20402
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [ExportAnimSequenceSettings]
182 Возвращает ExportAnimSequenceSettings->ExportSettings.TargetSkeletonOrSkeletalMesh != nullptr
```

<a id="sym-477488"></a>

## MetaHumanBatchMenuExtension::ExportLevelSequences

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 199 · function

```
void MetaHumanBatchMenuExtension::ExportLevelSequences(const FToolMenuContext & InContext)
```

AST · строки 199–237

```
201 Объявляет — FMetaHumanBatchOperationContext BatchContext;
202 Вызывает EnumAddFlags(BatchContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportLevelSequence)
203 Вызывает SetAssetsToProcess(BatchContext, InContext, UMetaHumanPerformance::StaticClass())
205 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> PathDialog = MetaHumanBatchMenuExtension::GetLevelSequenceBatchPathDialog(BatchContext, true);
206 Если (PathDialog->ShowModal() == EAppReturnType::Cancel)
208   Завершает вызов без значения
212 Объявляет — UMetaHumanExportLevelSequenceSettings* ExportLevelSequenceSettings = GetMutableDefault<UMetaHumanExportLevelSequenceSettings>();
213 Объявляет — TAttribute<bool> CanExportConditional = TAttribute<bool>::CreateLambda( [ExportLevelSequenceSettings]() { const bool bExportAudioTrackOrCamera = ExportLevelSequenceSettings->ExportSettings.bExportAudioTrack || ExportLevelSequenceSettings->ExportSettings.bExportCamera; const bool bIsValidMetaHumanClass = !ExportLevelSequenceSettings->ExportSettings.TargetMetaHumanClass.IsNull(); return bExportAudioTrackOrCamera && bIsValidMetaHumanClass; } );
221 Объявляет — TSharedRef<SMetaHumanSpeechToAnimProcessingSettings> SpeechToAnimSettingsDialog = SNew(SMetaHumanSpeechToAnimProcessingSettings).Settings(ExportLevelSequenceSettings).CanProcessConditional(CanExportConditional);
222 Если (SpeechToAnimSettingsDialog->ShowModel() == EAppReturnType::Cancel)
224   Завершает вызов без значения
227 Записывает в BatchContext.CurveInterpolation значение ExportLevelSequenceSettings->ExportSettings.CurveInterpolation
228 Записывает в BatchContext.bRemoveRedundantKeys значение ExportLevelSequenceSettings->ExportSettings.bRemoveRedundantKeys
229 Записывает в BatchContext.TargetMetaHuman значение ExportLevelSequenceSettings->ExportSettings.TargetMetaHumanClass
230 Записывает в BatchContext.bExportCamera значение ExportLevelSequenceSettings->ExportSettings.bExportCamera
231 Записывает в BatchContext.bExportAudioTrack значение ExportLevelSequenceSettings->ExportSettings.bExportAudioTrack
232 Записывает в BatchContext.bOverrideAssets значение ExportLevelSequenceSettings->ExportSettings.bOverwriteAssets
235 Объявляет — const TStrongObjectPtr<UMetaHumanBatchOperation> BatchOperation(NewObject<UMetaHumanBatchOperation>());
236 Вызывает BatchOperation->RunProcess(BatchContext)
```

<a id="sym-477489"></a>

## MetaHumanBatchMenuExtension::ExportLevelSequences::__anon5f8e88c20502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 215 · function

```
MetaHumanBatchMenuExtension::ExportLevelSequences::__anon5f8e88c20502()
```

Лямбда AST · строки 215–219

```
214 Захват лямбды — [ExportLevelSequenceSettings]
216 Объявляет — const bool bExportAudioTrackOrCamera = ExportLevelSequenceSettings->ExportSettings.bExportAudioTrack || ExportLevelSequenceSettings->ExportSettings.bExportCamera;
217 Объявляет — const bool bIsValidMetaHumanClass = !ExportLevelSequenceSettings->ExportSettings.TargetMetaHumanClass.IsNull();
218 Возвращает bExportAudioTrackOrCamera && bIsValidMetaHumanClass
```

<a id="sym-477490"></a>

## MetaHumanBatchMenuExtension::ProcessAudioPerformancesToAnimSequences

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 240 · function

```
void MetaHumanBatchMenuExtension::ProcessAudioPerformancesToAnimSequences(const FToolMenuContext & InContext)
```

AST · строки 240–276

```
242 Объявляет — FMetaHumanBatchOperationContext BatchContext;
243 Вызывает EnumAddFlags(BatchContext.BatchStepsFlags, EBatchOperationStepsFlags::ProcessPerformance | EBatchOperationStepsFlags::ExportAnimSequence)
244 Вызывает SetAssetsToProcess(BatchContext, InContext, USoundWave::StaticClass())
246 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> ExportPathDialog = MetaHumanBatchMenuExtension::GetAnimSequenceBatchPathDialog(BatchContext, true);
247 Если (ExportPathDialog->ShowModal() == EAppReturnType::Cancel)
249   Завершает вызов без значения
253 Объявляет — UMetaHumanSpeechToAnimSequenceProcessingSettings* SpeechToAnimSequenceProcessingSettings = GetMutableDefault<UMetaHumanSpeechToAnimSequenceProcessingSettings>();
254 Записывает в SpeechToAnimSequenceProcessingSettings->ExportSettings.TargetSkeletonOrSkeletalMesh значение GetFaceArchetypeSkeleton()
255 Объявляет — TAttribute<bool> CanExportConditional = TAttribute<bool>::CreateLambda([SpeechToAnimSequenceProcessingSettings]{ return !SpeechToAnimSequenceProcessingSettings->ExportSettings.TargetSkeletonOrSkeletalMesh.IsNull(); });
256 Объявляет — TSharedRef<SMetaHumanSpeechToAnimProcessingSettings> SpeechToAnimSettingsDialog = SNew(SMetaHumanSpeechToAnimProcessingSettings).Settings(SpeechToAnimSequenceProcessingSettings).CanProcessConditional(CanExportConditional);
257 Если (SpeechToAnimSettingsDialog->ShowModel() == EAppReturnType::Cancel)
259   Завершает вызов без значения
262 Записывает в BatchContext.bGenerateBlinks значение SpeechToAnimSequenceProcessingSettings->ProcessingSettings.bGenerateBlinks
263 Записывает в BatchContext.bMixAudioChannels значение SpeechToAnimSequenceProcessingSettings->ProcessingSettings.bMixAudioChannels
264 Записывает в BatchContext.AudioChannelIndex значение SpeechToAnimSequenceProcessingSettings->ProcessingSettings.AudioChannelIndex
265 Записывает в BatchContext.TargetSkeletonOrSkeletalMesh значение SpeechToAnimSequenceProcessingSettings->ExportSettings.TargetSkeletonOrSkeletalMesh
266 Записывает в BatchContext.CurveInterpolation значение SpeechToAnimSequenceProcessingSettings->ExportSettings.CurveInterpolation
267 Записывает в BatchContext.bRemoveRedundantKeys значение SpeechToAnimSequenceProcessingSettings->ExportSettings.bRemoveRedundantKeys
268 Записывает в BatchContext.bOverrideAssets значение SpeechToAnimSequenceProcessingSettings->ExportSettings.bOverwriteAssets
269 Записывает в BatchContext.AudioDrivenAnimationSolveOverrides значение SpeechToAnimSequenceProcessingSettings->ProcessingSettings.SolveOverrides
270 Записывает в BatchContext.AudioDrivenAnimationOutputControls значение SpeechToAnimSequenceProcessingSettings->ProcessingSettings.OutputControls
271 Записывает в BatchContext.bEnableHeadMovement значение SpeechToAnimSequenceProcessingSettings->ProcessingSettings.bEnableHeadMovement
274 Объявляет — const TStrongObjectPtr<UMetaHumanBatchOperation> BatchOperation(NewObject<UMetaHumanBatchOperation>());
275 Вызывает BatchOperation->RunProcess(BatchContext)
```

<a id="sym-477491"></a>

## MetaHumanBatchMenuExtension::ProcessAudioPerformancesToAnimSequences::__anon5f8e88c20602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 255 · function

```
MetaHumanBatchMenuExtension::ProcessAudioPerformancesToAnimSequences::__anon5f8e88c20602
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [SpeechToAnimSequenceProcessingSettings]
255 Возвращает !SpeechToAnimSequenceProcessingSettings->ExportSettings.TargetSkeletonOrSkeletalMesh.IsNull()
```

<a id="sym-477492"></a>

## MetaHumanBatchMenuExtension::ProcessAudioPerformancesToLevelSequences

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 279 · function

```
void MetaHumanBatchMenuExtension::ProcessAudioPerformancesToLevelSequences(const FToolMenuContext & InContext)
```

AST · строки 279–323

```
281 Объявляет — FMetaHumanBatchOperationContext BatchContext;
282 Вызывает EnumAddFlags(BatchContext.BatchStepsFlags, EBatchOperationStepsFlags::ProcessPerformance | EBatchOperationStepsFlags::ExportLevelSequence)
283 Вызывает SetAssetsToProcess(BatchContext, InContext, USoundWave::StaticClass())
285 Объявляет — const TSharedRef<SMetaHumanBatchExportPathDialog> ExportPathDialog = MetaHumanBatchMenuExtension::GetLevelSequenceBatchPathDialog(BatchContext, true);
286 Если (ExportPathDialog->ShowModal() == EAppReturnType::Cancel)
288   Завершает вызов без значения
292 Объявляет — UMetaHumanSpeechToLevelSequenceSettings* SpeechToLevelSequenceSettings = GetMutableDefault<UMetaHumanSpeechToLevelSequenceSettings>();
293 Объявляет — TAttribute<bool> CanExportConditional = TAttribute<bool>::CreateLambda( [SpeechToLevelSequenceSettings]() { const bool bExportAudioTrackOrCamera = SpeechToLevelSequenceSettings->ExportSettings.bExportAudioTrack || SpeechToLevelSequenceSettings->ExportSettings.bExportCamera; const bool bIsValidMetaHumanClass = !SpeechToLevelSequenceSettings->ExportSettings.TargetMetaHumanClass.IsNull(); return bExportAudioTrackOrCamera && bIsValidMetaHumanClass; } );
301 Объявляет — TSharedRef<SMetaHumanSpeechToAnimProcessingSettings> SpeechToAnimSettingsDialog = SNew(SMetaHumanSpeechToAnimProcessingSettings).Settings(SpeechToLevelSequenceSettings).CanProcessConditional(CanExportConditional);
302 Если (SpeechToAnimSettingsDialog->ShowModel() == EAppReturnType::Cancel)
304   Завершает вызов без значения
307 Записывает в BatchContext.bGenerateBlinks значение SpeechToLevelSequenceSettings->ProcessingSettings.bGenerateBlinks
308 Записывает в BatchContext.bMixAudioChannels значение SpeechToLevelSequenceSettings->ProcessingSettings.bMixAudioChannels
309 Записывает в BatchContext.AudioChannelIndex значение SpeechToLevelSequenceSettings->ProcessingSettings.AudioChannelIndex
310 Записывает в BatchContext.CurveInterpolation значение SpeechToLevelSequenceSettings->ExportSettings.CurveInterpolation
311 Записывает в BatchContext.bRemoveRedundantKeys значение SpeechToLevelSequenceSettings->ExportSettings.bRemoveRedundantKeys
312 Записывает в BatchContext.TargetMetaHuman значение SpeechToLevelSequenceSettings->ExportSettings.TargetMetaHumanClass
313 Записывает в BatchContext.bExportCamera значение SpeechToLevelSequenceSettings->ExportSettings.bExportCamera
314 Записывает в BatchContext.bExportAudioTrack значение SpeechToLevelSequenceSettings->ExportSettings.bExportAudioTrack
315 Записывает в BatchContext.bOverrideAssets значение SpeechToLevelSequenceSettings->ExportSettings.bOverwriteAssets
316 Записывает в BatchContext.AudioDrivenAnimationSolveOverrides значение SpeechToLevelSequenceSettings->ProcessingSettings.SolveOverrides
317 Записывает в BatchContext.AudioDrivenAnimationOutputControls значение SpeechToLevelSequenceSettings->ProcessingSettings.OutputControls
318 Записывает в BatchContext.bEnableHeadMovement значение SpeechToLevelSequenceSettings->ProcessingSettings.bEnableHeadMovement
321 Объявляет — const TStrongObjectPtr<UMetaHumanBatchOperation> BatchOperation(NewObject<UMetaHumanBatchOperation>());
322 Вызывает BatchOperation->RunProcess(BatchContext)
```

<a id="sym-477493"></a>

## MetaHumanBatchMenuExtension::ProcessAudioPerformancesToLevelSequences::__anon5f8e88c20702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 295 · function

```
MetaHumanBatchMenuExtension::ProcessAudioPerformancesToLevelSequences::__anon5f8e88c20702()
```

Лямбда AST · строки 295–299

```
294 Захват лямбды — [SpeechToLevelSequenceSettings]
296 Объявляет — const bool bExportAudioTrackOrCamera = SpeechToLevelSequenceSettings->ExportSettings.bExportAudioTrack || SpeechToLevelSequenceSettings->ExportSettings.bExportCamera;
297 Объявляет — const bool bIsValidMetaHumanClass = !SpeechToLevelSequenceSettings->ExportSettings.TargetMetaHumanClass.IsNull();
298 Возвращает bExportAudioTrackOrCamera && bIsValidMetaHumanClass
```

<a id="sym-477494"></a>

## MetaHumanBatchMenuExtension::CanExportFromPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 326 · function

```
bool MetaHumanBatchMenuExtension::CanExportFromPerformance(const FToolMenuContext & InContext)
```

AST · строки 326–363

```
328 Объявляет — bool bCanExport = false;
330 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
332   Объявляет — TArray<FAssetData> SelectedAssets = Context->GetSelectedAssetsOfType(UMetaHumanPerformance::StaticClass());
334   Записывает в bCanExport значение !SelectedAssets.IsEmpty()
336   Объявляет — EDataInputType InputType = EDataInputType::DepthFootage;
337   Объявляет — bool bFaceTracking = false;
338   Объявляет — bool bBodyTracking = false;
340   Цикл — for (int32 Index = 0; Index < SelectedAssets.Num() && bCanExport; ++Index)
342     Если (UMetaHumanPerformance* Performance = Cast<UMetaHumanPerformance>(SelectedAssets[Index].GetAsset()))
344       Если (Index == 0)
346         Записывает в InputType значение Performance->InputType
347         Записывает в bFaceTracking значение Performance->bFaceTracking
348         Записывает в bBodyTracking значение Performance->bBodyTracking
351       Записывает в bCanExport значение Performance->CanExportAnimation() && Performance->InputType == InputType && Performance->bFaceTracking == bFaceTracking && Performance->bBodyTracking == bBodyTracking
353       Записывает в bCanExport значение Performance->InputType == EDataInputType::Audio
355     Иначе
357       Записывает в bCanExport значение false
362 Возвращает bCanExport
```

<a id="sym-477495"></a>

## MetaHumanBatchMenuExtension::FillSoundWaveProcessPerformanceSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 366 · function

```
void MetaHumanBatchMenuExtension::FillSoundWaveProcessPerformanceSubMenu(UToolMenu * Menu)
```

AST · строки 366–393

```
368 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ProcessPerformances");
370 Объявляет — FToolUIAction ProcessAction;
371 Записывает в ProcessAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::CreateAndProcessAudioPerformances)
372 Вызывает Section.AddMenuEntry("SoundWave_ProcessMetaHumanPerformance", LOCTEXT("SoundWave_ProcessMetaHumanPerformance", "Create Performances And Process"), LOCTEXT("SoundWave_ProcessMetaHumanPerformanceTooltip", "Create MetaHuman performance assets and and process from audio"), FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("Performance.StartProcessingShot"), TEXT("Performance.StartProcessingShot")), ProcessAction)
378 Объявляет — FToolUIAction ProcessToASAction;
379 Записывает в ProcessToASAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::ProcessAudioPerformancesToAnimSequences)
380 Вызывает Section.AddMenuEntry("SoundWave_ProcessMetaHumanPerformanceToAS", LOCTEXT("SoundWave_ProcessMetaHumanPerformanceToAS", "Process And Export to Anim Sequences"), LOCTEXT("SoundWave_ProcessMetaHumanPerformanceToASTooltip", "Process audio as MetaHuman performances and export to anim sequences"), FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("Performance.ExportAnimation"), TEXT("Performance.ExportAnimation")), ProcessToASAction)
386 Объявляет — FToolUIAction ProcessToLSAction;
387 Записывает в ProcessToLSAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::ProcessAudioPerformancesToLevelSequences)
388 Вызывает Section.AddMenuEntry("SoundWave_ProcessMetaHumanPerformanceToLS", LOCTEXT("SoundWave_ProcessMetaHumanPerformanceToLS", "Process and Export To Level Sequences"), LOCTEXT("SoundWave_ProcessMetaHumanPerformanceToLSTooltip", "Process audio as MetaHuman performances and export to level sequences"), FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("Performance.ExportLevelSequence"), TEXT("Performance.ExportLevelSequence")), ProcessToLSAction)
```

<a id="sym-477496"></a>

## MetaHumanBatchMenuExtension::FillPerformanceExportSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 396 · function

```
void MetaHumanBatchMenuExtension::FillPerformanceExportSubMenu(UToolMenu * Menu)
```

AST · строки 396–417

```
398 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Export");
400 Объявляет — FToolUIAction ExportASAction;
401 Записывает в ExportASAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::ExportAnimSequences)
402 Записывает в ExportASAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::CanExportFromPerformance)
403 Вызывает Section.AddMenuEntry("MetaHumanPerformance_ExportAS", LOCTEXT("MetaHumanPerformance_ExportAS", "Export Anim Sequences"), LOCTEXT("MetaHumanPerformance_ExportASTooltip", "Export animation sequences from processed audio performance"), FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("Performance.ExportAnimation"), TEXT("Performance.ExportAnimation")), ExportASAction)
409 Объявляет — FToolUIAction ExportLSAction;
410 Записывает в ExportLSAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::ExportLevelSequences)
411 Записывает в ExportLSAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&MetaHumanBatchMenuExtension::CanExportFromPerformance)
412 Вызывает Section.AddMenuEntry("MetaHumanPerformance_ExportLS", LOCTEXT("MetaHumanPerformance_ExportLS", "Export Level Sequences"), LOCTEXT("MetaHumanPerformance_ExportLSTooltip", "Export level sequences from processed audio performance"), FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("Performance.ExportLevelSequence"), TEXT("Performance.ExportLevelSequence")), ExportLSAction)
```

<a id="sym-477497"></a>

## FMetaHumanBatchMenuExtensions::FMetaHumanBatchMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 420 · function

```
FMetaHumanBatchMenuExtensions::FMetaHumanBatchMenuExtensions()
```

AST · строки 420–422

```
421 Пустое тело функции.
```

<a id="sym-477498"></a>

## FMetaHumanBatchMenuExtensions::~FMetaHumanBatchMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 424 · function

```
FMetaHumanBatchMenuExtensions::~FMetaHumanBatchMenuExtensions()
```

AST · строки 424–426

```
425 Пустое тело функции.
```

<a id="sym-477499"></a>

## FMetaHumanBatchMenuExtensions::RegisterMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 428 · function

```
void FMetaHumanBatchMenuExtensions::RegisterMenuExtensions()
```

AST · строки 428–431

```
430 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FMetaHumanBatchMenuExtensions::AddMenuExtensions))
```

<a id="sym-477500"></a>

## FMetaHumanBatchMenuExtensions::UnregisterMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 433 · function

```
void FMetaHumanBatchMenuExtensions::UnregisterMenuExtensions()
```

AST · строки 433–437

```
435 Вызывает UToolMenus::UnRegisterStartupCallback(this)
436 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-477501"></a>

## FMetaHumanBatchMenuExtensions::AddMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 439 · function

```
void FMetaHumanBatchMenuExtensions::AddMenuExtensions()
```

AST · строки 439–443

```
441 Вызывает AddSoundWaveMenuExtensions()
442 Вызывает AddPerformanceMenuExtensions()
```

<a id="sym-477502"></a>

## FMetaHumanBatchMenuExtensions::AddSoundWaveMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 445 · function

```
void FMetaHumanBatchMenuExtensions::AddSoundWaveMenuExtensions()
```

AST · строки 445–461

```
447 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
449 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
450 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
451 Вызывает check(Section)
452 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { InSection.AddSubMenu("SoundWave_ProcessMetaHumanPerformanceSubMenu", LOCTEXT("ProcessMetaHumanPerformanceSubMenu", "MetaHuman Performance"), LOCTEXT("ProcesssMetaHumanPerformanceSubMenu_Tooltip", "Process MetaHuman performances using speech audio"), FNewToolMenuDelegate::CreateStatic(&MetaHumanBatchMenuExtension::FillSoundWaveProcessPerformanceSubMenu), false, FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("ClassIcon.MetaHumanPerformance"), TEXT("ClassIcon.MetaHumanPerformance"))); }))
```

<a id="sym-477503"></a>

## FMetaHumanBatchMenuExtensions::AddSoundWaveMenuExtensions::__anon5f8e88c20802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 453 · function

```
FMetaHumanBatchMenuExtensions::AddSoundWaveMenuExtensions::__anon5f8e88c20802(FToolMenuSection& InSection)
```

Лямбда AST · строки 453–460

```
452 Захват лямбды — [this]
454 Вызывает InSection.AddSubMenu("SoundWave_ProcessMetaHumanPerformanceSubMenu", LOCTEXT("ProcessMetaHumanPerformanceSubMenu", "MetaHuman Performance"), LOCTEXT("ProcesssMetaHumanPerformanceSubMenu_Tooltip", "Process MetaHuman performances using speech audio"), FNewToolMenuDelegate::CreateStatic(&MetaHumanBatchMenuExtension::FillSoundWaveProcessPerformanceSubMenu), false, FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("ClassIcon.MetaHumanPerformance"), TEXT("ClassIcon.MetaHumanPerformance")))
```

<a id="sym-477504"></a>

## FMetaHumanBatchMenuExtensions::AddPerformanceMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 463 · function

```
void FMetaHumanBatchMenuExtensions::AddPerformanceMenuExtensions()
```

AST · строки 463–479

```
465 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
467 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMetaHumanPerformance::StaticClass());
469 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
470 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { InSection.AddSubMenu("MetaHumanPerformance_ExportSubMenu", LOCTEXT("MetaHumanPerformanceExportSubMenu", "Export"), LOCTEXT("MetaHumanPerformanceExportSubMenu_Tooltip", "Export processed MetaHuman performances"), FNewToolMenuDelegate::CreateStatic(&MetaHumanBatchMenuExtension::FillPerformanceExportSubMenu), false, FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("ClassIcon.MetaHumanPerformance"), TEXT("ClassIcon.MetaHumanPerformance"))); }))
```

<a id="sym-477505"></a>

## FMetaHumanBatchMenuExtensions::AddPerformanceMenuExtensions::__anon5f8e88c20902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.cpp, строка 471 · function

```
FMetaHumanBatchMenuExtensions::AddPerformanceMenuExtensions::__anon5f8e88c20902(FToolMenuSection& InSection)
```

Лямбда AST · строки 471–478

```
470 Захват лямбды — [this]
472 Вызывает InSection.AddSubMenu("MetaHumanPerformance_ExportSubMenu", LOCTEXT("MetaHumanPerformanceExportSubMenu", "Export"), LOCTEXT("MetaHumanPerformanceExportSubMenu_Tooltip", "Export processed MetaHuman performances"), FNewToolMenuDelegate::CreateStatic(&MetaHumanBatchMenuExtension::FillPerformanceExportSubMenu), false, FSlateIcon(TEXT("MetaHumanPerformanceStyle"), TEXT("ClassIcon.MetaHumanPerformance"), TEXT("ClassIcon.MetaHumanPerformance")))
```

<a id="sym-477506"></a>

## FMetaHumanBatchMenuExtensions::FMetaHumanBatchMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 12 · prototype

```
FMetaHumanBatchMenuExtensions::FMetaHumanBatchMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477497)

<a id="sym-477507"></a>

## FMetaHumanBatchMenuExtensions::~FMetaHumanBatchMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 13 · prototype

```
FMetaHumanBatchMenuExtensions::~FMetaHumanBatchMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477498)

<a id="sym-477508"></a>

## FMetaHumanBatchMenuExtensions::RegisterMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 15 · prototype

```
void FMetaHumanBatchMenuExtensions::RegisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477499)

<a id="sym-477509"></a>

## FMetaHumanBatchMenuExtensions::UnregisterMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 16 · prototype

```
void FMetaHumanBatchMenuExtensions::UnregisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477500)

<a id="sym-477510"></a>

## FMetaHumanBatchMenuExtensions::AddMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 19 · prototype

```
void FMetaHumanBatchMenuExtensions::AddMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477501)

<a id="sym-477511"></a>

## FMetaHumanBatchMenuExtensions::AddSoundWaveMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 20 · prototype

```
void FMetaHumanBatchMenuExtensions::AddSoundWaveMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477502)

<a id="sym-477512"></a>

## FMetaHumanBatchMenuExtensions::AddPerformanceMenuExtensions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchMenuExtensions.h, строка 21 · prototype

```
void FMetaHumanBatchMenuExtensions::AddPerformanceMenuExtensions()
```

[Разбор связанной реализации](symbols-0478.md#sym-477504)

<a id="sym-477513"></a>

## FMetaHumanBatchOperationContext::IsValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 28 · function

```
bool FMetaHumanBatchOperationContext::IsValid() const
```

AST с фрагментами · строки 28–68

```
30 Объявляет — bool bIsValid = true;
32 Если (AssetsToProcess.Num() == 0)
34   Обновляет UE_LOGF(LogMetaHumanBatch, Warning, "Invalid Batch Context. No assets were specified.") операцией bIsValid = с false
39 Если (EnumHasAnyFlags(BatchStepsFlags, EBatchOperationStepsFlags::SoundWaveToPerformance))
41   Если (!ValidatePerformanceNameRule())
43     Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Invalid Batch Context. Performance output asset paths override source asset paths.")
44     Записывает в bIsValid значение false
48 Если (EnumHasAnyFlags(BatchStepsFlags, EBatchOperationStepsFlags::ExportAnimSequence | EBatchOperationStepsFlags::ExportLevelSequence))
50   Если (!ValidateExportAssetNameRule())
52     Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Invalid Batch Context. Export output asset paths override source asset paths.")
53     Записывает в bIsValid значение false
58 Если (EnumHasAnyFlags(BatchStepsFlags, EBatchOperationStepsFlags::ExportAnimSequence))
60   Если (TargetSkeletonOrSkeletalMesh.IsNull())
62     Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Invalid Batch Context. A target skeleton or skel mesh must be specified when exporting anim sequence.")
63     Записывает в bIsValid значение false
67 Возвращает bIsValid
```

<a id="sym-477514"></a>

## FMetaHumanBatchOperationContext::ValidatePerformanceNameRule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 70 · function

```
bool FMetaHumanBatchOperationContext::ValidatePerformanceNameRule() const
```

AST · строки 70–87

```
72 Перебор — for (const TWeakObjectPtr<UObject> AssetPtr : AssetsToProcess)
74   Объявляет — const UObject* Asset = AssetPtr.Get();
75   Объявляет — FString AssetPathName = Asset->GetPathName();
77   Объявляет — const FString TargetPerfName = PerformanceNameRule.Rename(Asset);
78   Объявляет — const FString TargetPerfPathName = UPackageTools::SanitizePackageName(PerformanceNameRule.FolderPath + TEXT("/") + TargetPerfName) + TEXT(".") + TargetPerfName;
80   Если (AssetPathName == TargetPerfPathName)
82     Возвращает false
86 Возвращает true
```

<a id="sym-477515"></a>

## FMetaHumanBatchOperationContext::ValidateExportAssetNameRule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 89 · function

```
bool FMetaHumanBatchOperationContext::ValidateExportAssetNameRule() const
```

AST · строки 89–114

```
91 Перебор — for (TWeakObjectPtr<UObject> AssetPtr : AssetsToProcess)
93   Объявляет — UObject* Asset = AssetPtr.Get();
94   Объявляет — FString AssetPathName = Asset->GetPathName();
96   Объявляет — const FString TargetExportName = ExportedAssetNameRule.Rename(Asset);
97   Объявляет — const FString TargetExportPathName = UPackageTools::SanitizePackageName(ExportedAssetNameRule.FolderPath + TEXT("/") + TargetExportName) + TEXT(".") + TargetExportName;
99   Если (AssetPathName == TargetExportPathName)
101     Возвращает false
104   Объявляет — const FString TargetPerfName = PerformanceNameRule.Rename(Asset);
105   Объявляет — const FString TargetPerfPathName = UPackageTools::SanitizePackageName(PerformanceNameRule.FolderPath + TEXT("/") + TargetPerfName) + TEXT(".") + TargetPerfName;
107   Если (TargetPerfPathName == TargetExportPathName)
109     Возвращает false
113 Возвращает true
```

<a id="sym-477516"></a>

## UMetaHumanBatchOperation::RunProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 116 · function

```
void UMetaHumanBatchOperation::RunProcess(FMetaHumanBatchOperationContext & InContext)
```

AST · строки 116–190

```
118 Объявляет — const int32 FixedSteps = 1;
119 Объявляет — const int32 StepsPerAsset = EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::SoundWaveToPerformance) + EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ProcessPerformance) + EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportAnimSequence) + EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportLevelSequence);
124 Объявляет — const int32 NumProgressSteps = FixedSteps + StepsPerAsset * InContext.AssetsToProcess.Num();
126 Объявляет — FScopedSlowTask Progress(NumProgressSteps, LOCTEXT("BatchProcessingAudio", "Batch process audio assets to animation..."));
127 Объявляет — constexpr bool bShowCancelButton = true;
128 Вызывает Progress.MakeDialog(bShowCancelButton)
130 Если (!InContext.IsValid())
132   Вызывает NotifyResults(InContext, Progress, true)
133   Завершает вызов без значения
137 Объявляет — UObject* SkeletonOrSkelMesh = InContext.TargetSkeletonOrSkeletalMesh.LoadSynchronous();
138 Записывает в ExportSkeleton значение Cast<USkeleton>(SkeletonOrSkelMesh)
139 Записывает в ExportSkeletalMesh значение Cast<USkeletalMesh>(SkeletonOrSkelMesh)
140 Записывает в ExportMetaHuman значение InContext.TargetMetaHuman.LoadSynchronous()
141 Если (EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportAnimSequence) && !ExportSkeleton && !ExportSkeletalMesh)
143   Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Batch speech to animation aborted. Unable to load skeleton or skeletal mesh needed to export anim sequence")
144   Вызывает NotifyResults(InContext, Progress, true)
145   Завершает вызов без значения
148 Объявляет — bool bProcessingErrorOccurred = false;
149 Перебор — for (TWeakObjectPtr<UObject> AssetPtr : InContext.AssetsToProcess)
151   Объявляет — TObjectPtr<USoundWave> SoundWave = Cast<USoundWave>(AssetPtr.Get());
152   Объявляет — TObjectPtr<UMetaHumanPerformance> Performance = Cast<UMetaHumanPerformance>(AssetPtr.Get());
154   Если (SoundWave)
156     Если (EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::SoundWaveToPerformance) && SoundWave)
158       Записывает в Performance значение CreatePerformanceFromSoundWave(InContext, SoundWave, Progress)
160     Иначе
162       Записывает в Performance значение GetTransientPerformance(InContext, SoundWave)
164     Вызывает SetupPerformance(InContext, SoundWave, Performance)
167   Если (EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ProcessPerformance) && Performance)
169     Если (!ProcessPerformanceAsset(InContext, Performance, Progress))
171       Записывает в bProcessingErrorOccurred значение true
172       Выходит из ближайшего цикла или switch — break;
176   Если (EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportAnimSequence) && Performance)
178     Вызывает ExportAnimationSequence(InContext, SoundWave, Performance, Progress)
181   Если (EnumHasAnyFlags(InContext.BatchStepsFlags, EBatchOperationStepsFlags::ExportLevelSequence) && Performance)
183     Вызывает ExportLevelSequence(InContext, SoundWave, Performance, Progress)
187 Вызывает OverwriteExistingAssets(InContext, Progress)
188 Вызывает NotifyResults(InContext, Progress, bProcessingErrorOccurred)
189 Вызывает CleanupIfCancelled(Progress)
```

<a id="sym-477517"></a>

## GetUniqueAssetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 192 · function

```
FString GetUniqueAssetName(const UObject * InAsset,const EditorAnimUtils::FNameDuplicationRule & InNameRule)
```

AST · строки 192–202

```
194 Объявляет — FString TargetAssetName = InNameRule.Rename(InAsset);
195 Объявляет — FString TargetBasePackageName = InNameRule.FolderPath + "/" + TargetAssetName;
197 Объявляет — FString OutPackageName, TargetUniqueAssetName;
198 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
199 Вызывает AssetTools.CreateUniqueAssetName(TargetBasePackageName, TEXT(""), OutPackageName, TargetUniqueAssetName)
201 Возвращает TargetUniqueAssetName
```

<a id="sym-477518"></a>

## UMetaHumanBatchOperation::CreatePerformanceFromSoundWave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 204 · function

```
TObjectPtr<UMetaHumanPerformance> UMetaHumanBatchOperation::CreatePerformanceFromSoundWave(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSoundWave,FScopedSlowTask & InProgress)
```

AST · строки 204–224

```
206 Если (InProgress.ShouldCancel())
208   Возвращает nullptr
211 Объявляет — FString AssetName = InSoundWave->GetName();
212 Вызывает InProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("CreatingPerformanceAsset", "Creating performance asset from: {0}"), FText::FromString(AssetName)))
214 Объявляет — FString TargetAssetName = GetUniqueAssetName(InSoundWave, InContext.PerformanceNameRule);
215 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
216 Объявляет — UMetaHumanPerformance* Performance = Cast<UMetaHumanPerformance>(AssetTools.CreateAsset(TargetAssetName, InContext.PerformanceNameRule.FolderPath, UMetaHumanPerformance::StaticClass(), nullptr));
218 Если (Performance)
220   Вызывает CreatedAssets.Add({FAssetData(InSoundWave), FAssetData(Performance)})
223 Возвращает Performance
```

<a id="sym-477519"></a>

## UMetaHumanBatchOperation::GetTransientPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 226 · function

```
TObjectPtr<UMetaHumanPerformance> UMetaHumanBatchOperation::GetTransientPerformance(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSoundWave)
```

AST · строки 226–238

```
228 Если (!TransientPerformance)
230   Записывает в TransientPerformance значение NewObject<UMetaHumanPerformance>(this, FName(TEXT("BatchTransientMetaHumanPerformance")), RF_Transient)
233 Объявляет — TObjectPtr<UMetaHumanPerformance> Performance = TransientPerformance;
235 Объявляет — FString TargetAssetName = GetUniqueAssetName(InSoundWave, InContext.PerformanceNameRule);
236 Вызывает Performance->Rename(*TargetAssetName)
237 Возвращает Performance
```

<a id="sym-477520"></a>

## UMetaHumanBatchOperation::SetupPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 240 · function

```
void UMetaHumanBatchOperation::SetupPerformance(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSoundWave,TObjectPtr<UMetaHumanPerformance> InPerformance)
```

AST · строки 240–266

```
242 Если (InPerformance)
244   Объявляет — USkeletalMesh* VisualizationMesh = ExportSkeletalMesh;
246   Если (!VisualizationMesh && ExportSkeleton)
248     Записывает в VisualizationMesh значение ExportSkeleton->GetPreviewMesh(true)
251   Записывает в InPerformance->InputType значение EDataInputType::Audio
252   Записывает в InPerformance->Audio значение InSoundWave
253   Записывает в InPerformance->VisualizationObject значение VisualizationMesh
254   Записывает в InPerformance->bGenerateBlinks значение InContext.bGenerateBlinks
255   Записывает в InPerformance->bDownmixChannels значение InContext.bMixAudioChannels
256   Записывает в InPerformance->AudioChannelIndex значение InContext.AudioChannelIndex
257   Записывает в InPerformance->HeadMovementMode значение InContext.bEnableHeadMovement ? EPerformanceHeadMovementMode::ControlRig : EPerformanceHeadMovementMode::Disabled
258   Записывает в InPerformance->AudioDrivenAnimationSolveOverrides значение InContext.AudioDrivenAnimationSolveOverrides
259   Записывает в InPerformance->AudioDrivenAnimationOutputControls значение InContext.AudioDrivenAnimationOutputControls
261   Объявляет — static const FName AudioPropertyName = GET_MEMBER_NAME_STRING_CHECKED(UMetaHumanPerformance, Audio);
262   Объявляет — static FProperty* AudioProperty = UMetaHumanPerformance::StaticClass()->FindPropertyByName(AudioPropertyName);
263   Объявляет — FPropertyChangedEvent AudioChangedEvent(AudioProperty);
264   Вызывает InPerformance->PostEditChangeProperty(AudioChangedEvent)
```

<a id="sym-477521"></a>

## UMetaHumanBatchOperation::ProcessPerformanceAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 268 · function

```
bool UMetaHumanBatchOperation::ProcessPerformanceAsset(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<UMetaHumanPerformance> InPerformance,FScopedSlowTask & InProgress)
```

AST · строки 268–355

```
270 Если (InProgress.ShouldCancel())
272   Возвращает false
275 Объявляет — FString AssetName = InPerformance->GetName();
276 Вызывает InProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("ProcessingPerformanceAsset", "Processing performance asset: {0}"), FText::FromString(AssetName)))
277 Вызывает InProgress.ForceRefresh()
279 Если (!InPerformance->CanProcess())
281   Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Unable to process performance: %ls", *AssetName)
282   Возвращает false
287 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipeline> Speech2FacePipeline = MakeShared<UE::MetaHuman::Pipeline::FPipeline>();
288 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> SpeechToAnimNode = MakeShared<UE::MetaHuman::Pipeline::FSpeechToAnimNode>("SpeechToAnimNode");
289 Вызывает SpeechToAnimNode->LoadModels()
290 Записывает в SpeechToAnimNode->Audio значение InPerformance->GetAudioForProcessing()
291 Записывает в SpeechToAnimNode->bDownmixChannels значение InPerformance->bDownmixChannels
292 Записывает в SpeechToAnimNode->AudioChannelIndex значение InPerformance->AudioChannelIndex
293 Записывает в SpeechToAnimNode->FrameRate значение InPerformance->GetFrameRate().AsDecimal()
294 Записывает в SpeechToAnimNode->bGenerateBlinks значение InPerformance->bGenerateBlinks
295 Вызывает SpeechToAnimNode->SetMood(InPerformance->AudioDrivenAnimationSolveOverrides.Mood)
296 Вызывает SpeechToAnimNode->SetMoodIntensity(InPerformance->AudioDrivenAnimationSolveOverrides.MoodIntensity)
297 Вызывает SpeechToAnimNode->SetOutputControls(InPerformance->AudioDrivenAnimationOutputControls)
299 Вызывает Speech2FacePipeline->AddNode(SpeechToAnimNode)
301 Объявляет — TRange<FFrameNumber> PerfFrameRange = InPerformance->GetProcessingLimitFrameRange();
304 Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameComplete;
305 Вызывает OnFrameComplete.AddLambda( [InPerformance, PerfFrameRange](TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData) { const int32 FrameNumber = InPipelineData->GetFrameNumber() - PerfFrameRange.GetLowerBoundValue().Value; FFrameAnimationData& AnimationFrame = InPerformance->AnimationData[FrameNumber]; AnimationFrame = InPipelineData->MoveData<FFrameAnimationData>("SpeechToAnimNode.Animation Out"); FTransform TransformedPose = InPerformance->AudioDrivenHeadPoseTransform(AnimationFrame.Pose); AnimationFrame.Pose = TransformedPose; } )
317 Объявляет — bool bProcessStatusOk = false;
318 Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnProcessComplete;
319 Вызывает OnProcessComplete.AddLambda([InPerformance, &bProcessStatusOk](TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData){ UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus(); bProcessStatusOk = ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok || ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted; if (!bProcessStatusOk) { UE_LOGF(LogMetaHumanBatch, Warning, "Performance processing pipeline exited with an error %ls", *(InPipelineData->GetErrorMessage())); } })
328 Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParameters;
329 Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
330 Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
331 Вызывает PipelineRunParameters.SetMode(UE::MetaHuman::Pipeline::EPipelineMode::PushSync)
332 Вызывает PipelineRunParameters.SetRestrictStartingToGameThread(false)
333 Вызывает PipelineRunParameters.SetCheckProcessingSpeed(false)
334 Вызывает PipelineRunParameters.SetStartFrame(PerfFrameRange.GetLowerBoundValue().Value)
335 Вызывает PipelineRunParameters.SetEndFrame(PerfFrameRange.GetUpperBoundValue().Value)
338 Объявляет — TFuture<void> PipelineRunFuture = AsyncThread([Speech2FacePipeline, PipelineRunParameters]() { Speech2FacePipeline->Run(PipelineRunParameters); });
343 Цикл с условием — while (!PipelineRunFuture.WaitFor(FTimespan::FromMilliseconds(100)))
345   Вызывает InProgress.TickProgress()
346   Если (InProgress.ShouldCancel())
348     Вызывает SpeechToAnimNode->CancelModelSolve()
349     Вызывает Speech2FacePipeline->Cancel()
350     Выходит из ближайшего цикла или switch — break;
354 Возвращает bProcessStatusOk
```

<a id="sym-477522"></a>

## UMetaHumanBatchOperation::ProcessPerformanceAsset::__anone8cadd2e0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 307 · function

```
UMetaHumanBatchOperation::ProcessPerformanceAsset::__anone8cadd2e0102(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Лямбда AST · строки 307–314

```
306 Захват лямбды — [InPerformance, PerfFrameRange]
308 Объявляет — const int32 FrameNumber = InPipelineData->GetFrameNumber() - PerfFrameRange.GetLowerBoundValue().Value;
309 Объявляет — FFrameAnimationData& AnimationFrame = InPerformance->AnimationData[FrameNumber];
310 Записывает в AnimationFrame значение InPipelineData->MoveData<FFrameAnimationData>("SpeechToAnimNode.Animation Out")
312 Объявляет — FTransform TransformedPose = InPerformance->AudioDrivenHeadPoseTransform(AnimationFrame.Pose);
313 Записывает в AnimationFrame.Pose значение TransformedPose
```

<a id="sym-477523"></a>

## UMetaHumanBatchOperation::ProcessPerformanceAsset::__anone8cadd2e0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 319 · function

```
UMetaHumanBatchOperation::ProcessPerformanceAsset::__anone8cadd2e0202(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Лямбда AST · строки 319–326

```
319 Захват лямбды — [InPerformance, &bProcessStatusOk]
320 Объявляет — UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus();
321 Записывает в bProcessStatusOk значение ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok || ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted
322 Если (!bProcessStatusOk)
324   Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Performance processing pipeline exited with an error %ls", *(InPipelineData->GetErrorMessage()))
```

<a id="sym-477524"></a>

## UMetaHumanBatchOperation::ProcessPerformanceAsset::__anone8cadd2e0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 338 · function

```
UMetaHumanBatchOperation::ProcessPerformanceAsset::__anone8cadd2e0302()
```

Лямбда AST · строки 338–340

```
338 Захват лямбды — [Speech2FacePipeline, PipelineRunParameters]
339 Вызывает Speech2FacePipeline->Run(PipelineRunParameters)
```

<a id="sym-477525"></a>

## UMetaHumanBatchOperation::ExportAnimationSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 357 · function

```
void UMetaHumanBatchOperation::ExportAnimationSequence(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSourceSoundWave,TObjectPtr<UMetaHumanPerformance> InPerformance,FScopedSlowTask & InProgress)
```

AST · строки 357–393

```
359 Если (InProgress.ShouldCancel())
361   Завершает вызов без значения
364 Объявляет — UObject* SourceAsset = (InSourceSoundWave != nullptr) ? Cast<UObject>(InSourceSoundWave) : Cast<UObject>(InPerformance);
365 Объявляет — FString ExportAssetName = GetUniqueAssetName(SourceAsset, InContext.ExportedAssetNameRule);
367 Если (InPerformance)
369   Объявляет — FString AssetName = InPerformance->GetName();
370   Вызывает InProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("ExportingAnimSequence", "Exporting anim sequence for: {0}"), FText::FromString(AssetName)))
372   Если (!InPerformance->CanExportAnimation())
374     Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Unable to export anim sequence from performance: %ls", *AssetName)
375     Завершает вызов без значения
378   Объявляет — UMetaHumanPerformanceExportAnimationSettings* ExportSettings = GetMutableDefault<UMetaHumanPerformanceExportAnimationSettings>();
379   Записывает в ExportSettings->bShowExportDialog значение false
380   Записывает в ExportSettings->bAutoSaveAnimSequence значение false
381   Записывает в ExportSettings->bEnableHeadMovement значение InContext.bEnableHeadMovement
382   Записывает в ExportSettings->TargetSkeletonOrSkeletalMesh значение ExportSkeletalMesh ? Cast<UObject>(ExportSkeletalMesh) : Cast<UObject>(ExportSkeleton)
383   Записывает в ExportSettings->CurveInterpolation значение InContext.CurveInterpolation
384   Записывает в ExportSettings->bRemoveRedundantCurveKeys значение InContext.bRemoveRedundantKeys
385   Записывает в ExportSettings->PackagePath значение InContext.ExportedAssetNameRule.FolderPath
386   Записывает в ExportSettings->AssetName значение ExportAssetName
388   Если (UAnimSequence* ExportedAnimSequence = UMetaHumanPerformanceExportUtils::ExportAnimationSequence(InPerformance, ExportSettings))
390     Вызывает CreatedAssets.Add({FAssetData(SourceAsset), FAssetData(ExportedAnimSequence)})
```

<a id="sym-477526"></a>

## UMetaHumanBatchOperation::ExportLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 395 · function

```
void UMetaHumanBatchOperation::ExportLevelSequence(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSourceSoundWave,TObjectPtr<UMetaHumanPerformance> InPerformance,FScopedSlowTask & InProgress)
```

AST · строки 395–442

```
397 Если (InProgress.ShouldCancel())
399   Завершает вызов без значения
402 Объявляет — UObject* SourceAsset = (InSourceSoundWave != nullptr) ? Cast<UObject>(InSourceSoundWave) : Cast<UObject>(InPerformance);
403 Объявляет — FString ExportAssetName = GetUniqueAssetName(SourceAsset, InContext.ExportedAssetNameRule);
405 Если (InPerformance)
407   Объявляет — FString AssetName = InPerformance->GetName();
408   Вызывает InProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("ExportingLevelSequence", "Exporting level sequence for: {0}"), FText::FromString(AssetName)))
410   Если (!InPerformance->CanExportAnimation())
412     Вызывает UE_LOGF(LogMetaHumanBatch, Warning, "Unable to export level sequence from performance: %ls", *AssetName)
413     Завершает вызов без значения
416   Объявляет — UMetaHumanPerformanceExportLevelSequenceSettings* ExportSettings = GetMutableDefault<UMetaHumanPerformanceExportLevelSequenceSettings>();
417   Записывает в ExportSettings->bShowExportDialog значение false
418   Записывает в ExportSettings->bExportVideoTrack значение false
419   Записывает в ExportSettings->bExportDepthTrack значение false
420   Записывает в ExportSettings->bExportDepthMesh значение false
421   Записывает в ExportSettings->bExportAudioTrack значение InContext.bExportAudioTrack
422   Записывает в ExportSettings->bExportCamera значение InContext.bExportCamera
423   Записывает в ExportSettings->bExportImagePlane значение false
424   Записывает в ExportSettings->bExportIdentity значение false
425   Записывает в ExportSettings->bExportControlRigTrack значение false
426   Записывает в ExportSettings->bEnableControlRigHeadMovement значение false
427   Записывает в ExportSettings->bExportTransformTrack значение false
428   Записывает в ExportSettings->bEnableMetaHumanHeadMovement значение InContext.bEnableHeadMovement
429   Записывает в ExportSettings->CurveInterpolation значение InContext.CurveInterpolation
430   Записывает в ExportSettings->bRemoveRedundantKeys значение InContext.bRemoveRedundantKeys
432   Записывает в ExportSettings->TargetMetaHumanClass значение ExportMetaHuman
434   Записывает в ExportSettings->PackagePath значение InContext.ExportedAssetNameRule.FolderPath
435   Записывает в ExportSettings->AssetName значение ExportAssetName
437   Если (ULevelSequence* ExportedLevelSequence = UMetaHumanPerformanceExportUtils::ExportLevelSequence(InPerformance, ExportSettings))
439     Вызывает CreatedAssets.Add({FAssetData(SourceAsset), FAssetData(ExportedLevelSequence)})
```

<a id="sym-477527"></a>

## UMetaHumanBatchOperation::OverwriteExistingAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 444 · function

```
void UMetaHumanBatchOperation::OverwriteExistingAssets(const FMetaHumanBatchOperationContext & InContext,FScopedSlowTask & InProgress)
```

AST · строки 444–511

```
446 Если (InProgress.ShouldCancel())
448   Завершает вызов без значения
451 Если (!InContext.bOverrideAssets)
453   Завершает вызов без значения
456 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
457 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
459 Перебор — for(const TPair<FAssetData, FAssetData>& AssetData : CreatedAssets)
461   Объявляет — UObject* SourceAsset = AssetData.Key.GetAsset();
462   Объявляет — UObject* CreatedAsset = AssetData.Value.GetAsset();
464   Объявляет — FString DesiredObjectName;
465   Если (Cast<UMetaHumanPerformance>(CreatedAsset) != nullptr)
467     Записывает в DesiredObjectName значение InContext.PerformanceNameRule.Rename(SourceAsset)
469   Иначе
471     Записывает в DesiredObjectName значение InContext.ExportedAssetNameRule.Rename(SourceAsset)
474   Если (CreatedAsset->GetName() == DesiredObjectName)
477     Переходит к следующей итерации — continue;
480   Объявляет — FString PathName = FPackageName::GetLongPackagePath(CreatedAsset->GetPathName());
481   Объявляет — FString DesiredPackageName = PathName + "/" + DesiredObjectName;
482   Объявляет — FString DesiredObjectPath = DesiredPackageName + "." + DesiredObjectName;
483   Объявляет — FAssetData AssetDataToReplace = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(DesiredObjectPath));
485   Объявляет — const bool bHasDuplicateToReplace = AssetDataToReplace.IsValid() && AssetDataToReplace.GetAsset()->GetClass() == CreatedAsset->GetClass();
486   Если (!bHasDuplicateToReplace)
489     Переходит к следующей итерации — continue;
492   Объявляет — UObject* AssetToReplace = AssetDataToReplace.GetAsset();
493   Если (AssetToReplace == SourceAsset)
496     Переходит к следующей итерации — continue;
500   Объявляет — TArray<UObject*> AssetsToReplace = {AssetToReplace};
501   Вызывает ObjectTools::ForceReplaceReferences(CreatedAsset, AssetsToReplace)
504   Вызывает ObjectTools::ForceDeleteObjects({AssetToReplace}, false /*bShowConfirmation*/)
507   Объявляет — FString CurrentAssetPath = CreatedAsset->GetPathName();
508   Объявляет — TArray<FAssetRenameData> AssetsToRename = { FAssetRenameData(CurrentAssetPath, DesiredObjectPath) };
509   Вызывает AssetToolsModule.Get().RenameAssets(AssetsToRename)
```

<a id="sym-477528"></a>

## UMetaHumanBatchOperation::NotifyResults

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 513 · function

```
void UMetaHumanBatchOperation::NotifyResults(const FMetaHumanBatchOperationContext & InContext,FScopedSlowTask & InProgress,bool bInErrorOccurred)
```

AST · строки 513–558

```
516 Объявляет — constexpr float NotificationDuration = 5.0f;
517 Объявляет — FNotificationInfo Notification(FText::GetEmpty());
518 Записывает в Notification.ExpireDuration значение NotificationDuration
520 Если (InProgress.ShouldCancel())
522   Вызывает InProgress.EnterProgressFrame(1.f, FText(LOCTEXT("CancelledBatchProcessMetaHuman", "Cancelled.")))
525   Записывает в Notification.Text значение FText(LOCTEXT("CancelledBatchProcessMetaHumanPerformance", "Process MetaHuman Performance cancelled."))
526   Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
528 Иначе
528   Если (bInErrorOccurred)
530     Записывает в Notification.Text значение FText(LOCTEXT("ErroredBatchProcessMetaHumanPerformance", "Error processing MetaHuman Performance. See output log for details."))
531     Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
533   Иначе
535     Вызывает InProgress.EnterProgressFrame(1.f, FText(LOCTEXT("DoneBatchProcessMetaHumanPerformance", "Process MetaHuman Performance complete!")))
537     Объявляет — TArray<FAssetData> CreatedAssetsArray;
538     Перебор — for(const TPair<FAssetData, FAssetData>& AssetData : CreatedAssets)
540       Вызывает CreatedAssetsArray.Add(AssetData.Value)
543     Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
544     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CreatedAssetsArray)
547     Перебор — for (const FAssetData& CreatedAssetData : CreatedAssetsArray)
549       Вызывает UE_LOGF(LogMetaHumanBatch, Display, "Process MetaHuman Performance - New Asset Created: %ls", *(CreatedAssetData.GetAsset()->GetPathName()))
553     Записывает в Notification.Text значение FText::Format( LOCTEXT("MultiProcessMetaHumanPerformances", "{0} assets were created. See Output for details."), FText::AsNumber(CreatedAssets.Num()))
556     Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
```

<a id="sym-477529"></a>

## UMetaHumanBatchOperation::CleanupIfCancelled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchOperation.cpp, строка 560 · function

```
void UMetaHumanBatchOperation::CleanupIfCancelled(const FScopedSlowTask & InProgress) const
```

AST · строки 560–576

```
562 Если (!InProgress.ShouldCancel())
564   Завершает вызов без значения
567 Объявляет — TArray<UObject*> NewAssets;
568 Перебор — for(const TPair<FAssetData, FAssetData>& AssetData : CreatedAssets)
570   Вызывает NewAssets.Add(AssetData.Value.GetAsset())
574 Объявляет — constexpr bool bShowConfirmation = true;
575 Вызывает ObjectTools::DeleteObjects(NewAssets, bShowConfirmation)
```

<a id="sym-477530"></a>

## FMetaHumanBatchProcessorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchProcessorModule.cpp, строка 6 · function

```
void FMetaHumanBatchProcessorModule::StartupModule()
```

AST · строки 6–11

```
9 Записывает в MetaHumanBatchMenuExtensions значение MakeUnique<FMetaHumanBatchMenuExtensions>()
10 Вызывает MetaHumanBatchMenuExtensions->RegisterMenuExtensions()
```

<a id="sym-477531"></a>

## FMetaHumanBatchProcessorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchProcessorModule.cpp, строка 13 · function

```
void FMetaHumanBatchProcessorModule::ShutdownModule()
```

Передаёт управление MetaHumanBatchMenuExtensions->UnregisterMenuExtensions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает MetaHumanBatchMenuExtensions->UnregisterMenuExtensions()
```

<a id="sym-477532"></a>

## FMetaHumanBatchProcessorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchProcessorModule.h, строка 13 · prototype

```
void FMetaHumanBatchProcessorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0478.md#sym-477530)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-477533"></a>

## FMetaHumanBatchProcessorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/MetaHumanBatchProcessorModule.h, строка 14 · prototype

```
void FMetaHumanBatchProcessorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0478.md#sym-477531)

<a id="sym-477534"></a>

## SMetaHumanBatchExportPathDialog::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 15 · function

```
void SMetaHumanBatchExportPathDialog::Construct(const FArguments & InArgs)
```

AST · строки 15–301

```
17 Записывает в CanProcessConditional значение InArgs._CanProcessConditional
18 Записывает в NameRule значение InArgs._NameRule
19 Вызывает check(NameRule)
20 Если (NameRule->FolderPath.IsEmpty())
22   Если (InArgs._DefaultFolder.IsEmpty())
24     Записывает в NameRule->FolderPath значение "/Game"
26   Иначе
28     Записывает в NameRule->FolderPath значение InArgs._DefaultFolder
33 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
34 Объявляет — FPathPickerConfig PathPickerConfig;
35 Записывает в PathPickerConfig.DefaultPath значение NameRule->FolderPath
36 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateLambda([this](const FString& NewPath){ NameRule->FolderPath = NewPath; UpdateCanProcess(); })
40 Записывает в PathPickerConfig.bAddDefaultPath значение true
41 Записывает в PathPickerConfig.bShowViewOptions значение true
43 Объявляет — const FText TitleText = FText::Format(LOCTEXT("MetaHumanBatchExport_Title", "{0} Output Paths"), FText::FromString(InArgs._AssetTypeName));
44 Объявляет — const int32 WindowHeight = 650;
46 Вызывает SWindow::Construct(SWindow::FArguments() .Title(TitleText) .SupportsMinimize(false) .SupportsMaximize(false) .IsTopmostWindow(true) .ClientSize(FVector2D(350, WindowHeight)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 3) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("MetaHumanBatchExport_Folder", "Export Path:")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) [ SNew(STextBlock).Text_Lambda([this]() { return FText::FromString(NameRule->FolderPath); }) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("MetaHumanBatchExport_RenameLabel", "Name New {0} Assets"), FText::FromString(InArgs._AssetTypeName))) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(STextBlock).Text(LOCTEXT("MetaHumanBatchExport_Prefix", "Prefix")) ] +SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text_Lambda([this]() { return FText::FromString(NameRule->Prefix); }) .OnTextChanged_Lambda([this](const FText& InText) { NameRule->Prefix = ConvertToCleanString(InText); UpdateCanProcess(); UpdateExampleText(); }) .MinDesiredWidth(100) .IsReadOnly(false) .RevertTextOnEscape(true) .HintText(FText::FromString(InArgs._PrefixHint)) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(STextBlock).Text(LOCTEXT("MetaHumanBatchExport_Suffix", "Suffix")) ] +SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text_Lambda([this]() { return FText::FromString(NameRule->Suffix); }) .OnTextChanged_Lambda([this](const FText& InText) { NameRule->Suffix = ConvertToCleanString(InText); UpdateCanProcess(); UpdateExampleText(); }) .MinDesiredWidth(100) .IsReadOnly(false) .RevertTextOnEscape(true) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(STextBlock).Text(LOCTEXT("MetaHumanBatchExport_Search", "Search")) ] +SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text_Lambda([this]() { return FText::FromString(NameRule->ReplaceFrom); }) .OnTextChanged_Lambda([this](const FText& InText) { NameRule->ReplaceFrom = ConvertToCleanString(InText); UpdateCanProcess(); UpdateExampleText(); }) .MinDesiredWidth(100) .IsReadOnly(false) .RevertTextOnEscape(true) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(STextBlock).Text(LOCTEXT("MetaHumanBatchExport_Replace", "Replace")) ] +SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text_Lambda([this]() { return FText::FromString(NameRule->ReplaceTo); }) .OnTextChanged_Lambda([this](const FText& InText) { NameRule->ReplaceTo = ConvertToCleanString(InText); UpdateCanProcess(); UpdateExampleText(); }) .MinDesiredWidth(100) .IsReadOnly(false) .RevertTextOnEscape(true) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 3) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(5, 5) [ SNew(STextBlock) .Text_Lambda([this](){return ExampleText; }) .Font(FAppStyle::GetFontStyle("Persona.RetargetManager.ItalicFont")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(5, 2) [ SNew(STextBlock) .Text_Lambda([this](){return CanProcessText; }) .Font(FAppStyle::GetFontStyle("Persona.RetargetManager.ItalicFont")) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Export", "Export")) .OnClicked(this, &SMetaHumanBatchExportPathDialog::OnButtonClick, EAppReturnType::Ok) .IsEnabled(this, &SMetaHumanBatchExportPathDialog::CanProcess) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SMetaHumanBatchExportPathDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ])
299 Вызывает UpdateCanProcess()
300 Вызывает UpdateExampleText()
```

<a id="sym-477535"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 36 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0102(const FString& NewPath)
```

Лямбда AST · строки 36–39

```
36 Захват лямбды — [this]
37 Записывает в NameRule->FolderPath значение NewPath
38 Вызывает UpdateCanProcess()
```

<a id="sym-477536"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 85 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0202()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Возвращает FText::FromString(NameRule->FolderPath)
```

<a id="sym-477537"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 126 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0302()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [this]
127 Возвращает FText::FromString(NameRule->Prefix)
```

<a id="sym-477538"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 130 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0402(const FText& InText)
```

Лямбда AST · строки 130–134

```
129 Захват лямбды — [this]
131 Записывает в NameRule->Prefix значение ConvertToCleanString(InText)
132 Вызывает UpdateCanProcess()
133 Вызывает UpdateExampleText()
```

<a id="sym-477539"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 159 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0502()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Возвращает FText::FromString(NameRule->Suffix)
```

<a id="sym-477540"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 163 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0602(const FText& InText)
```

Лямбда AST · строки 163–167

```
162 Захват лямбды — [this]
164 Записывает в NameRule->Suffix значение ConvertToCleanString(InText)
165 Вызывает UpdateCanProcess()
166 Вызывает UpdateExampleText()
```

<a id="sym-477541"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 191 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0702()
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [this]
192 Возвращает FText::FromString(NameRule->ReplaceFrom)
```

<a id="sym-477542"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 195 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0802(const FText& InText)
```

Лямбда AST · строки 195–199

```
194 Захват лямбды — [this]
196 Записывает в NameRule->ReplaceFrom значение ConvertToCleanString(InText)
197 Вызывает UpdateCanProcess()
198 Вызывает UpdateExampleText()
```

<a id="sym-477543"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 223 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0902()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [this]
224 Возвращает FText::FromString(NameRule->ReplaceTo)
```

<a id="sym-477544"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 227 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0a02(const FText& InText)
```

Лямбда AST · строки 227–231

```
226 Захват лямбды — [this]
228 Записывает в NameRule->ReplaceTo значение ConvertToCleanString(InText)
229 Вызывает UpdateCanProcess()
230 Вызывает UpdateExampleText()
```

<a id="sym-477545"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 247 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0b02()
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [this]
247 Возвращает ExampleText
```

<a id="sym-477546"></a>

## SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 260 · function

```
SMetaHumanBatchExportPathDialog::Construct::__anonb31c33ef0c02()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this]
260 Возвращает CanProcessText
```

<a id="sym-477547"></a>

## SMetaHumanBatchExportPathDialog::OnButtonClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 303 · function

```
FReply SMetaHumanBatchExportPathDialog::OnButtonClick(EAppReturnType::Type InButtonID)
```

AST · строки 303–308

```
305 Записывает в UserResponse значение InButtonID
306 Вызывает RequestDestroyWindow()
307 Возвращает FReply::Handled()
```

<a id="sym-477548"></a>

## SMetaHumanBatchExportPathDialog::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 310 · function

```
bool SMetaHumanBatchExportPathDialog::CanProcess() const
```

AST · строки 310–313

```
312 Возвращает bCanProcess
```

<a id="sym-477549"></a>

## SMetaHumanBatchExportPathDialog::UpdateCanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 315 · function

```
void SMetaHumanBatchExportPathDialog::UpdateCanProcess()
```

AST · строки 315–323

```
317 Если (CanProcessConditional.IsBound())
319   Объявляет — FCanProcessResult CanProcessResult = CanProcessConditional.Get();
320   Записывает в bCanProcess значение CanProcessResult.bCanProcess
321   Записывает в CanProcessText значение CanProcessResult.CanProcessText
```

<a id="sym-477550"></a>

## SMetaHumanBatchExportPathDialog::ShowModal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 325 · function

```
EAppReturnType::Type SMetaHumanBatchExportPathDialog::ShowModal()
```

AST · строки 325–329

```
327 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
328 Возвращает UserResponse
```

<a id="sym-477551"></a>

## SMetaHumanBatchExportPathDialog::UpdateExampleText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 331 · function

```
void SMetaHumanBatchExportPathDialog::UpdateExampleText()
```

AST · строки 331–336

```
333 Объявляет — const FString ReplaceFrom = FString::Printf(TEXT("Old Name : ***%s***"), *(NameRule->ReplaceFrom));
334 Объявляет — const FString ReplaceTo = FString::Printf(TEXT("New Name : %s***%s***%s"), *(NameRule->Prefix), *(NameRule->ReplaceTo), *(NameRule->Suffix));
335 Записывает в ExampleText значение FText::FromString(FString::Printf(TEXT("%s\n%s"), *ReplaceFrom, *ReplaceTo))
```

<a id="sym-477552"></a>

## SMetaHumanBatchExportPathDialog::GetFolderPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 338 · function

```
FText SMetaHumanBatchExportPathDialog::GetFolderPath() const
```

Возвращает результат FText::FromString с аргументами NameRule->FolderPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FText::FromString(NameRule->FolderPath)
```

<a id="sym-477553"></a>

## SMetaHumanBatchExportPathDialog::ConvertToCleanString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.cpp, строка 343 · function

```
FString SMetaHumanBatchExportPathDialog::ConvertToCleanString(const FText & InToClean)
```

AST · строки 343–357

```
345 Объявляет — static TSet<TCHAR> IllegalChars = {' ','$', '&', '^', '/', '\\', '#', '@', '!', '*', '_', '(', ')'};
347 Объявляет — FString StrToClean = InToClean.ToString();
348 Перебор — for (TCHAR& Char : StrToClean)
350   Если (IllegalChars.Contains(Char))
352     Записывает в Char значение TEXT('_')
356 Возвращает MoveTemp(StrToClean)
```

<a id="sym-477554"></a>

## SMetaHumanBatchExportPathDialog::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 22 · function

```
SMetaHumanBatchExportPathDialog::SLATE_BEGIN_ARGS(SMetaHumanBatchExportPathDialog)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-477555"></a>

## SMetaHumanBatchExportPathDialog::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 23 · prototype

```
SMetaHumanBatchExportPathDialog::SLATE_ARGUMENT(FString,AssetTypeName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-477556"></a>

## SMetaHumanBatchExportPathDialog::ShowModal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 33 · prototype

```
EAppReturnType::Type SMetaHumanBatchExportPathDialog::ShowModal()
```

[Разбор связанной реализации](symbols-0478.md#sym-477550)

Комментарий исходника

```
displays the dialog in a blocking fashion
```

<a id="sym-477557"></a>

## SMetaHumanBatchExportPathDialog::OnButtonClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 37 · prototype

```
FReply SMetaHumanBatchExportPathDialog::OnButtonClick(EAppReturnType::Type InButtonID)
```

[Разбор связанной реализации](symbols-0478.md#sym-477547)

<a id="sym-477558"></a>

## SMetaHumanBatchExportPathDialog::UpdateExampleText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 40 · prototype

```
void SMetaHumanBatchExportPathDialog::UpdateExampleText()
```

[Разбор связанной реализации](symbols-0478.md#sym-477551)

Комментарий исходника

```
example rename text
```

<a id="sym-477559"></a>

## SMetaHumanBatchExportPathDialog::GetFolderPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 43 · prototype

```
FText SMetaHumanBatchExportPathDialog::GetFolderPath() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477552)

Комментарий исходника

```
modify folder output path
```

<a id="sym-477560"></a>

## SMetaHumanBatchExportPathDialog::ConvertToCleanString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 46 · prototype

```
FString SMetaHumanBatchExportPathDialog::ConvertToCleanString(const FText & InToClean)
```

[Разбор связанной реализации](symbols-0478.md#sym-477553)

Комментарий исходника

```
remove characters not allowed in asset names
```

<a id="sym-477561"></a>

## SMetaHumanBatchExportPathDialog::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 59 · prototype

```
bool SMetaHumanBatchExportPathDialog::CanProcess() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477548)

<a id="sym-477562"></a>

## SMetaHumanBatchExportPathDialog::UpdateCanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanBatchExportPathDialog.h, строка 60 · prototype

```
void SMetaHumanBatchExportPathDialog::UpdateCanProcess()
```

[Разбор связанной реализации](symbols-0478.md#sym-477549)

<a id="sym-477563"></a>

## SMetaHumanSpeechToAnimProcessingSettings::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanSpeechProcessingSettings.cpp, строка 14 · function

```
void SMetaHumanSpeechToAnimProcessingSettings::Construct(const FArguments & InArgs)
```

AST · строки 14–72

```
16 Вызывает check(InArgs._Settings)
18 Записывает в SettingsObject значение InArgs._Settings
19 Записывает в CanProcessConditional значение InArgs._CanProcessConditional
21 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
22 Объявляет — FDetailsViewArgs DetailsViewArgs;
23 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
24 Записывает в DetailsViewArgs.bAllowSearch значение false
25 Записывает в DetailsViewArgs.bHideSelectionTip значение true
26 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
28 Вызывает DetailsView->SetObject(InArgs._Settings)
30 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView ] // Export/Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SMetaHumanSpeechToAnimProcessingSettings::ProcessClicked) .IsEnabled(this, &SMetaHumanSpeechToAnimProcessingSettings::CanProcess) .Text(LOCTEXT("CreateButton", "Create")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SMetaHumanSpeechToAnimProcessingSettings::CancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
```

<a id="sym-477564"></a>

## SMetaHumanSpeechToAnimProcessingSettings::ShowModel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanSpeechProcessingSettings.cpp, строка 74 · function

```
EAppReturnType::Type SMetaHumanSpeechToAnimProcessingSettings::ShowModel()
```

AST · строки 74–96

```
76 Вызывает check(!DialogWindow.IsValid())
78 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("SMetaHumanSpeechToAnimProcessorSettingsTitle", "Process Audio To Animation")) .Type(EWindowType::Normal) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::FirstShown) [ AsShared() ];
89 Вызывает Window->SetWidgetToFocusOnActivate(AsShared())
91 Записывает в DialogWindow значение Window
93 Вызывает GEditor->EditorAddModalWindow(Window)
95 Возвращает UserResponse
```

<a id="sym-477565"></a>

## SMetaHumanSpeechToAnimProcessingSettings::RequestDestroyWindow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanSpeechProcessingSettings.cpp, строка 98 · function

```
void SMetaHumanSpeechToAnimProcessingSettings::RequestDestroyWindow()
```

AST · строки 98–105

```
100 Если (DialogWindow.IsValid())
102   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
103   Вызывает DialogWindow.Reset()
```

<a id="sym-477566"></a>

## SMetaHumanSpeechToAnimProcessingSettings::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanSpeechProcessingSettings.cpp, строка 107 · function

```
bool SMetaHumanSpeechToAnimProcessingSettings::CanProcess() const
```

AST · строки 107–110

```
109 Возвращает !CanProcessConditional.IsBound() || CanProcessConditional.Get()
```

<a id="sym-477567"></a>

## SMetaHumanSpeechToAnimProcessingSettings::ProcessClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanSpeechProcessingSettings.cpp, строка 112 · function

```
FReply SMetaHumanSpeechToAnimProcessingSettings::ProcessClicked()
```

AST · строки 112–117

```
114 Записывает в UserResponse значение EAppReturnType::Ok
115 Вызывает RequestDestroyWindow()
116 Возвращает FReply::Handled()
```

<a id="sym-477568"></a>

## SMetaHumanSpeechToAnimProcessingSettings::CancelClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Private/SMetaHumanSpeechProcessingSettings.cpp, строка 119 · function

```
FReply SMetaHumanSpeechToAnimProcessingSettings::CancelClicked()
```

AST · строки 119–124

```
121 Записывает в UserResponse значение EAppReturnType::Cancel
122 Вызывает RequestDestroyWindow()
123 Возвращает FReply::Handled()
```

<a id="sym-477569"></a>

## ENUM_CLASS_FLAGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 27 · prototype

```
ENUM_CLASS_FLAGS(EBatchOperationStepsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-477570"></a>

## FMetaHumanBatchOperationContext::IsValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 68 · prototype

```
bool FMetaHumanBatchOperationContext::IsValid() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477513)

Комментарий исходника

```
Is the data configured in such a way that we could process
```

<a id="sym-477571"></a>

## FMetaHumanBatchOperationContext::ValidatePerformanceNameRule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 70 · prototype

```
bool FMetaHumanBatchOperationContext::ValidatePerformanceNameRule() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477514)

<a id="sym-477572"></a>

## FMetaHumanBatchOperationContext::ValidateExportAssetNameRule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 71 · prototype

```
bool FMetaHumanBatchOperationContext::ValidateExportAssetNameRule() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477515)

<a id="sym-477573"></a>

## UMetaHumanBatchOperation::RunProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 83 · prototype

```
void UMetaHumanBatchOperation::RunProcess(FMetaHumanBatchOperationContext & InContext)
```

[Разбор связанной реализации](symbols-0478.md#sym-477516)

Комментарий исходника

```
Run the process from audio to animation
```

<a id="sym-477574"></a>

## UMetaHumanBatchOperation::CreatePerformanceFromSoundWave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 87 · prototype

```
TObjectPtr<UMetaHumanPerformance> UMetaHumanBatchOperation::CreatePerformanceFromSoundWave(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSoundWave,FScopedSlowTask & InProgress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477518)

<a id="sym-477575"></a>

## UMetaHumanBatchOperation::GetTransientPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 88 · prototype

```
TObjectPtr<UMetaHumanPerformance> UMetaHumanBatchOperation::GetTransientPerformance(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSoundWave)
```

[Разбор связанной реализации](symbols-0478.md#sym-477519)

<a id="sym-477576"></a>

## UMetaHumanBatchOperation::SetupPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 89 · prototype

```
void UMetaHumanBatchOperation::SetupPerformance(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSoundWave,TObjectPtr<UMetaHumanPerformance> InPerformance)
```

[Разбор связанной реализации](symbols-0478.md#sym-477520)

<a id="sym-477577"></a>

## UMetaHumanBatchOperation::ProcessPerformanceAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 90 · prototype

```
bool UMetaHumanBatchOperation::ProcessPerformanceAsset(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<UMetaHumanPerformance> InPerformance,FScopedSlowTask & InProgress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477521)

<a id="sym-477578"></a>

## UMetaHumanBatchOperation::ExportAnimationSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 91 · prototype

```
void UMetaHumanBatchOperation::ExportAnimationSequence(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSourceSoundWave,TObjectPtr<UMetaHumanPerformance> InPerformance,FScopedSlowTask & InProgress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477525)

<a id="sym-477579"></a>

## UMetaHumanBatchOperation::ExportLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 92 · prototype

```
void UMetaHumanBatchOperation::ExportLevelSequence(const FMetaHumanBatchOperationContext & InContext,TObjectPtr<USoundWave> InSourceSoundWave,TObjectPtr<UMetaHumanPerformance> InPerformance,FScopedSlowTask & InProgress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477526)

<a id="sym-477580"></a>

## UMetaHumanBatchOperation::OverwriteExistingAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 95 · prototype

```
void UMetaHumanBatchOperation::OverwriteExistingAssets(const FMetaHumanBatchOperationContext & InContext,FScopedSlowTask & InProgress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477527)

Комментарий исходника

```
Overwrite existing assets
```

<a id="sym-477581"></a>

## UMetaHumanBatchOperation::NotifyResults

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 97 · prototype

```
void UMetaHumanBatchOperation::NotifyResults(const FMetaHumanBatchOperationContext & InContext,FScopedSlowTask & InProgress,bool bInErrorOccurred)
```

[Разбор связанной реализации](symbols-0478.md#sym-477528)

Комментарий исходника

```
Notify user of results
```

<a id="sym-477582"></a>

## UMetaHumanBatchOperation::CleanupIfCancelled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanBatchOperation.h, строка 99 · prototype

```
void UMetaHumanBatchOperation::CleanupIfCancelled(const FScopedSlowTask & Progress) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477529)

Комментарий исходника

```
If user cancelled half way, cleanup all new created assets
```

<a id="sym-477583"></a>

## FMetaHumanSpeechProcessingSettings::GENERATED_USTRUCT_BODY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanSpeechProcessingSettings.h, строка 15 · prototype

```
FMetaHumanSpeechProcessingSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-477584"></a>

## FExportAnimSequenceSettings::GENERATED_USTRUCT_BODY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanSpeechProcessingSettings.h, строка 45 · prototype

```
FExportAnimSequenceSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-477585"></a>

## FExportLevelSequenceSettings::GENERATED_USTRUCT_BODY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/MetaHumanSpeechProcessingSettings.h, строка 68 · prototype

```
FExportLevelSequenceSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-477586"></a>

## SMetaHumanSpeechToAnimProcessingSettings::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 14 · function

```
SMetaHumanSpeechToAnimProcessingSettings::SLATE_BEGIN_ARGS(SMetaHumanSpeechToAnimProcessingSettings)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-477587"></a>

## SMetaHumanSpeechToAnimProcessingSettings::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 15 · prototype

```
SMetaHumanSpeechToAnimProcessingSettings::SLATE_ARGUMENT(UObject *,Settings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-477588"></a>

## SMetaHumanSpeechToAnimProcessingSettings::ShowModel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 21 · prototype

```
EAppReturnType::Type SMetaHumanSpeechToAnimProcessingSettings::ShowModel()
```

[Разбор связанной реализации](symbols-0478.md#sym-477564)

<a id="sym-477589"></a>

## SMetaHumanSpeechToAnimProcessingSettings::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 23 · prototype

```
bool SMetaHumanSpeechToAnimProcessingSettings::CanProcess() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477566)

<a id="sym-477590"></a>

## SMetaHumanSpeechToAnimProcessingSettings::ProcessClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 25 · prototype

```
FReply SMetaHumanSpeechToAnimProcessingSettings::ProcessClicked()
```

[Разбор связанной реализации](symbols-0478.md#sym-477567)

<a id="sym-477591"></a>

## SMetaHumanSpeechToAnimProcessingSettings::CancelClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 26 · prototype

```
FReply SMetaHumanSpeechToAnimProcessingSettings::CancelClicked()
```

[Разбор связанной реализации](symbols-0478.md#sym-477568)

<a id="sym-477592"></a>

## SMetaHumanSpeechToAnimProcessingSettings::RequestDestroyWindow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanBatchProcessor/Public/SMetaHumanSpeechProcessingSettings.h, строка 33 · prototype

```
void SMetaHumanSpeechToAnimProcessingSettings::RequestDestroyWindow()
```

[Разбор связанной реализации](symbols-0478.md#sym-477565)

<a id="sym-477593"></a>

## MetaHumanCaptureDataUtils::CreatePreviewComponentFromFootage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/CaptureDataUtils.cpp, строка 16 · function

```
USceneComponent * MetaHumanCaptureDataUtils::CreatePreviewComponentFromFootage(UFootageCaptureData * InCaptureData,UObject * InObject)
```

AST · строки 16–34

```
18 Объявляет — USceneComponent* PreviewComponent = nullptr;
20 Если (!InCaptureData->CameraCalibrations.IsEmpty())
22   Объявляет — TObjectPtr<UCameraCalibration> CameraCalibration = InCaptureData->CameraCalibrations[0];
24   Если (CameraCalibration != nullptr)
26     Объявляет — UMetaHumanFootageComponent* FootageSceneComponent = NewObject<UMetaHumanFootageComponent>(InObject, NAME_None, RF_Transactional);
27     Вызывает FootageSceneComponent->SetCameraCalibration(CameraCalibration)
29     Записывает в PreviewComponent значение FootageSceneComponent
33 Возвращает PreviewComponent
```

<a id="sym-477594"></a>

## MetaHumanCaptureDataUtils::CreatePreviewComponentFromMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/CaptureDataUtils.cpp, строка 36 · function

```
USceneComponent * MetaHumanCaptureDataUtils::CreatePreviewComponentFromMesh(UMeshCaptureData * InCaptureData,UObject * InObject)
```

AST · строки 36–67

```
38 Объявляет — USceneComponent* PreviewComponent = nullptr;
40 Объявляет — TObjectPtr<UObject> TargetMesh = InCaptureData->TargetMesh;
42 Если (TargetMesh != nullptr)
44   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(TargetMesh))
46     Объявляет — UStaticMeshComponent* StaticMeshComponent = NewObject<UStaticMeshComponent>(InObject, NAME_None, RF_Transactional);
47     Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
49     Записывает в PreviewComponent значение StaticMeshComponent
52   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(TargetMesh))
54     Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(InObject, NAME_None, RF_Transactional);
55     Вызывает SkeletalMeshComponent->SetSkeletalMesh(SkeletalMesh)
57     Записывает в PreviewComponent значение SkeletalMeshComponent
60   Если (PreviewComponent != nullptr)
62     Вызывает PreviewComponent->SetMobility(EComponentMobility::Movable)
66 Возвращает PreviewComponent
```

<a id="sym-477595"></a>

## MetaHumanCaptureDataUtils::CreatePreviewComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/CaptureDataUtils.cpp, строка 69 · function

```
USceneComponent * MetaHumanCaptureDataUtils::CreatePreviewComponent(UCaptureData * InCaptureData,UObject * InObject)
```

AST · строки 69–80

```
71 Если (InCaptureData->IsA<UFootageCaptureData>())
73   Возвращает CreatePreviewComponentFromFootage(static_cast<UFootageCaptureData*>(InCaptureData), InObject)
75 Иначе
75   Если (InCaptureData->IsA<UMeshCaptureData>())
77     Возвращает CreatePreviewComponentFromMesh(static_cast<UMeshCaptureData*>(InCaptureData), InObject)
79 Возвращает nullptr
```

<a id="sym-477596"></a>

## FMetaHumanCaptureDataEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/MetaHumanCaptureDataEditorModule.cpp, строка 10 · function

```
void FMetaHumanCaptureDataEditorModule::StartupModule()
```

AST · строки 10–15

```
12 Записывает в ClassToUnregisterOnShutdown значение UFootageCaptureData::StaticClass()->GetFName()
13 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
14 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassToUnregisterOnShutdown, FOnGetDetailCustomizationInstance::CreateStatic(&FFootageCaptureDataCustomization::MakeInstance))
```

<a id="sym-477597"></a>

## FMetaHumanCaptureDataEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/MetaHumanCaptureDataEditorModule.cpp, строка 17 · function

```
void FMetaHumanCaptureDataEditorModule::ShutdownModule()
```

AST · строки 17–21

```
19 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassToUnregisterOnShutdown)
```

<a id="sym-477598"></a>

## FMetaHumanCaptureDataEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/MetaHumanCaptureDataEditorModule.h, строка 14 · prototype

```
void FMetaHumanCaptureDataEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0478.md#sym-477596)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-477599"></a>

## FMetaHumanCaptureDataEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/MetaHumanCaptureDataEditorModule.h, строка 15 · prototype

```
void FMetaHumanCaptureDataEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0478.md#sym-477597)

<a id="sym-477600"></a>

## SMetaHumanCameraCombo::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 8 · function

```
void SMetaHumanCameraCombo::Construct(const FArguments & InArgs,const TArray<TSharedPtr<FString>> * InOptionsSource,const FString * InCamera,TObjectPtr<UObject> InPropertyOwner,TSharedPtr<IPropertyHandle> InProperty)
```

AST · строки 8–29

```
10 Записывает в Camera значение InCamera
11 Записывает в PropertyOwner значение InPropertyOwner
12 Записывает в Property значение InProperty
14 Записывает в Combo значение SNew(SComboBox<FComboItemType>) .OptionsSource(InOptionsSource) .OnSelectionChanged(this, &SMetaHumanCameraCombo::OnSelectionChanged) .OnGenerateWidget(this, &SMetaHumanCameraCombo::MakeWidgetForOption) .IsEnabled(this, &SMetaHumanCameraCombo::IsEnabled) [ SNew(STextBlock) .Text(this, &SMetaHumanCameraCombo::GetCurrentItemLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
25 Операция — ChildSlot [ Combo.ToSharedRef() ]
```

<a id="sym-477601"></a>

## SMetaHumanCameraCombo::HandleSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 31 · function

```
void SMetaHumanCameraCombo::HandleSourceDataChanged(UFootageCaptureData * InFootageCaptureData,class USoundWave * InAudio,bool bInResetRanges)
```

Передаёт управление Combo->RefreshOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Combo->RefreshOptions()
```

<a id="sym-477602"></a>

## SMetaHumanCameraCombo::HandleSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 36 · function

```
void SMetaHumanCameraCombo::HandleSourceDataChanged(bool bInResetRanges)
```

Передаёт управление Combo->RefreshOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Combo->RefreshOptions()
```

<a id="sym-477603"></a>

## SMetaHumanCameraCombo::MakeWidgetForOption

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 41 · function

```
TSharedRef<SWidget> SMetaHumanCameraCombo::MakeWidgetForOption(FComboItemType InOption)
```

AST · строки 41–44

```
43 Возвращает SNew(STextBlock).Text(FText::FromString(*InOption))
```

<a id="sym-477604"></a>

## SMetaHumanCameraCombo::OnSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 46 · function

```
void SMetaHumanCameraCombo::OnSelectionChanged(FComboItemType InNewValue,ESelectInfo::Type)
```

AST · строки 46–54

```
48 Если (InNewValue.IsValid())
50   Вызывает Property->SetValue(*InNewValue)
53 Вызывает Combo->ClearSelection()
```

<a id="sym-477605"></a>

## SMetaHumanCameraCombo::GetCurrentItemLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 56 · function

```
FText SMetaHumanCameraCombo::GetCurrentItemLabel() const
```

Возвращает результат FText::FromString с аргументами *Camera. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FText::FromString(*Camera)
```

<a id="sym-477606"></a>

## SMetaHumanCameraCombo::IsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Private/SMetaHumanCameraCombo.cpp, строка 61 · function

```
bool SMetaHumanCameraCombo::IsEnabled() const
```

AST · строки 61–64

```
63 Возвращает PropertyOwner && Property && PropertyOwner->CanEditChange(Property->GetProperty())
```

<a id="sym-477607"></a>

## MetaHumanCaptureDataUtils::CreatePreviewComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/CaptureDataUtils.h, строка 13 · prototype

```
USceneComponent * MetaHumanCaptureDataUtils::CreatePreviewComponent(UCaptureData * InCaptureData,UObject * InObject)
```

[Разбор связанной реализации](symbols-0478.md#sym-477595)

<a id="sym-477608"></a>

## SMetaHumanCameraCombo::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 17 · function

```
SMetaHumanCameraCombo::SLATE_BEGIN_ARGS(SMetaHumanCameraCombo)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-477609"></a>

## SMetaHumanCameraCombo::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 24 · prototype

```
UE_API void SMetaHumanCameraCombo::Construct(const FArguments & InArgs,const TArray<TSharedPtr<FString>> * InOptionsSource,const FString * InCamera,TObjectPtr<UObject> InPropertyOwner,TSharedPtr<IPropertyHandle> InProperty)
```

[Разбор связанной реализации](symbols-0478.md#sym-477600)

<a id="sym-477610"></a>

## SMetaHumanCameraCombo::HandleSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 26 · prototype

```
UE_API void SMetaHumanCameraCombo::HandleSourceDataChanged(class UFootageCaptureData * InFootageCaptureData,class USoundWave * InAudio,bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0478.md#sym-477601)

<a id="sym-477611"></a>

## SMetaHumanCameraCombo::HandleSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 27 · prototype

```
UE_API void SMetaHumanCameraCombo::HandleSourceDataChanged(bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0478.md#sym-477602)

<a id="sym-477612"></a>

## SMetaHumanCameraCombo::MakeWidgetForOption

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanCameraCombo::MakeWidgetForOption(FComboItemType InOption)
```

[Разбор связанной реализации](symbols-0478.md#sym-477603)

<a id="sym-477613"></a>

## SMetaHumanCameraCombo::OnSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 31 · prototype

```
UE_API void SMetaHumanCameraCombo::OnSelectionChanged(FComboItemType InNewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0478.md#sym-477604)

<a id="sym-477614"></a>

## SMetaHumanCameraCombo::GetCurrentItemLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 33 · prototype

```
UE_API FText SMetaHumanCameraCombo::GetCurrentItemLabel() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477605)

<a id="sym-477615"></a>

## SMetaHumanCameraCombo::IsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureDataEditor/Public/SMetaHumanCameraCombo.h, строка 35 · prototype

```
UE_API bool SMetaHumanCameraCombo::IsEnabled() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477606)

<a id="sym-477616"></a>

## FTcpClient::FTcpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 5 · function

```
FTcpClient::FTcpClient()
```

AST · строки 5–8

```
6 Инициализирует — : bRunning(false)
7 Пустое тело функции.
```

<a id="sym-477617"></a>

## FTcpClient::~FTcpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 10 · function

```
FTcpClient::~FTcpClient()
```

AST с фрагментами · строки 10–15

```
12 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Stop();
14 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-477618"></a>

## FTcpClient::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 17 · function

```
TProtocolResult<void> FTcpClient::Init()
```

AST с фрагментами · строки 17–45

```
19 Если (bRunning)
21   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Can't initialize the client while running."));
23   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
27 Объявляет — FSocket* RawSocket = FTcpSocketBuilder(TEXT("CPS TCP Socket")) .AsNonBlocking() .AsReusable() .WithReceiveBufferSize(BufferSize) .WithSendBufferSize(BufferSize) .Build();
34 Если (!RawSocket)
36   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Failed to create a client socket"));
38   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
42 Записывает в TcpSocket значение FSocketPtr(RawSocket, FSocketDeleter(ISocketSubsystem::Get()))
44 Возвращает ResultOk
```

<a id="sym-477619"></a>

## FTcpClient::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 48 · function

```
TProtocolResult<void> FTcpClient::Start(const FString & InServerAddress)
```

AST с фрагментами · строки 48–83

```
50 Если (bRunning)
52   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("The client is already started"));
54   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
57 Объявляет — FIPv4Endpoint Endpoint;
58 Вызывает FIPv4Endpoint::FromHostAndPort(InServerAddress, Endpoint)
60 Объявляет — bool IsConnected = TcpSocket->Connect(*Endpoint.ToInternetAddr());
63 Объявляет — FDateTime Time = FDateTime::UtcNow();
64 Цикл с условием — while (IsConnected && TcpSocket->GetConnectionState() != SCS_Connected)
66   Вызывает FPlatformProcess::Sleep(0.20f)
67   Если ((FDateTime::UtcNow() - Time).GetTotalMilliseconds() > 500)
69     Записывает в IsConnected значение false
73 Если (!IsConnected)
75   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Failed to connect the client"));
77   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
80 Записывает в bRunning значение true
82 Возвращает ResultOk
```

<a id="sym-477620"></a>

## FTcpClient::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 85 · function

```
TProtocolResult<void> FTcpClient::Stop()
```

AST с фрагментами · строки 85–101

```
87 Если (!bRunning)
89   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("The client is already stopped"));
91   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
94 Вызывает TcpSocket->Shutdown(ESocketShutdownMode::ReadWrite)
95 Вызывает TcpSocket->Close()
96 Записывает в TcpSocket значение nullptr
98 Записывает в bRunning значение false
100 Возвращает ResultOk
```

<a id="sym-477621"></a>

## FTcpClient::IsRunning

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 103 · function

```
bool FTcpClient::IsRunning() const
```

AST · строки 103–106

```
105 Возвращает bRunning
```

<a id="sym-477622"></a>

## FTcpClient::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 108 · function

```
TProtocolResult<void> FTcpClient::SendMessage(const TArray<uint8> & InPayload)
```

AST с фрагментами · строки 108–133

```
110 Если (!TcpSocket)
112   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid TCP socket"));
114   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
117 Объявляет — int32 TotalSent = 0;
118 Цикл с условием — while (TotalSent != InPayload.Num())
120   Объявляет — int32 Sent = 0;
121   Объявляет — bool Result = TcpSocket->Send(InPayload.GetData() + TotalSent, InPayload.Num() - TotalSent, Sent);
122   Если (!Result)
124     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Failed to send the data"));
126     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
129   Обновляет TotalSent операцией += с Sent
132 Возвращает ResultOk
```

<a id="sym-477623"></a>

## FTcpClient::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 136 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<TArray<uint8>> FTcpClient::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

AST · строки 136–180

```
138 Если (!TcpSocket)
140   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
143 Объявляет — TArray<uint8> ReadData;
144 Вызывает ReadData.AddUninitialized(InSize)
146 Объявляет — uint32 LeftToRead = InSize;
148 Цикл с условием — while (LeftToRead != 0)
150   Объявляет — uint32 PendingSize = 0;
151   Объявляет — int32 ReadSize = 0;
153   Если (!TcpSocket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromMilliseconds(InWaitTimeoutMs)))
155     Возвращает FCaptureProtocolError(TEXT("Timeout has expired"), TimeoutError)
158   Если (!TcpSocket->HasPendingData(PendingSize))
160     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
163   Объявляет — int32 Size = FMath::Min(LeftToRead, PendingSize);
165   Объявляет — const uint32 Offset = InSize - LeftToRead;
166   Если (!TcpSocket->Recv(ReadData.GetData() + Offset, Size, ReadSize))
168     Возвращает FCaptureProtocolError(TEXT("Failed to read the data from the TCP socket"))
171   Если (PendingSize == 0 && ReadSize == 0)
173     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
176   Обновляет LeftToRead операцией -= с ReadSize
179 Возвращает ReadData
```

<a id="sym-477624"></a>

## FTcpClientReader::FTcpClientReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 184 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FTcpClientReader::FTcpClientReader(FTcpClient & InClient)
```

AST · строки 184–187

```
185 Инициализирует — : Client(InClient)
186 Пустое тело функции.
```

<a id="sym-477625"></a>

## FTcpClientReader::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 189 · function

```
TProtocolResult<TArray<uint8>> FTcpClientReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

Возвращает результат Client.ReceiveMessage с аргументами InSize, InWaitTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает Client.ReceiveMessage(InSize, InWaitTimeoutMs)
```

<a id="sym-477626"></a>

## FTcpClientWriter::FTcpClientWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 195 · function

```
FTcpClientWriter::FTcpClientWriter(FTcpClient & InClient)
```

AST · строки 195–198

```
196 Инициализирует — : Client(InClient)
197 Пустое тело функции.
```

<a id="sym-477627"></a>

## FTcpClientWriter::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpClient.cpp, строка 200 · function

```
TProtocolResult<void> FTcpClientWriter::SendMessage(const TArray<uint8> & InPayload)
```

Возвращает результат Client.SendMessage с аргументами InPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Client.SendMessage(InPayload)
```

<a id="sym-477628"></a>

## FTcpClientHandler::FTcpClientHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 5 · function

```
FTcpClientHandler::FTcpClientHandler(FSocketPtr InSocket,FString InEndpoint)
```

AST · строки 5–9

```
6 Инициализирует — : Socket(MoveTemp(InSocket)) , Endpoint(MoveTemp(InEndpoint))
8 Пустое тело функции.
```

<a id="sym-477629"></a>

## FTcpClientHandler::~FTcpClientHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 11 · function

```
FTcpClientHandler::~FTcpClientHandler()
```

AST · строки 11–19

```
13 Если (Socket)
15   Вызывает Socket->Shutdown(ESocketShutdownMode::ReadWrite)
16   Вызывает Socket->Close()
17   Записывает в Socket значение nullptr
```

<a id="sym-477630"></a>

## FTcpClientHandler::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 22 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FTcpClientHandler::SendMessage(const TArray<uint8> & InData)
```

AST · строки 22–43

```
24 Если (!Socket)
26   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
29 Объявляет — int32 TotalSent = 0;
30 Цикл с условием — while (TotalSent != InData.Num())
32   Объявляет — int32 Sent = 0;
33   Объявляет — bool Result = Socket->Send(InData.GetData() + TotalSent, InData.Num() - TotalSent, Sent);
34   Если (!Result)
36     Возвращает FCaptureProtocolError(TEXT("Failed to send the data"))
39   Обновляет TotalSent операцией += с Sent
42 Возвращает ResultOk
```

<a id="sym-477631"></a>

## FTcpClientHandler::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 45 · function

```
TProtocolResult<TArray<uint8>> FTcpClientHandler::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

AST · строки 45–89

```
47 Если (!Socket)
49   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
52 Объявляет — TArray<uint8> ReadData;
53 Вызывает ReadData.AddUninitialized(InSize)
55 Объявляет — uint32 LeftToRead = InSize;
57 Цикл с условием — while (LeftToRead != 0)
59   Объявляет — uint32 PendingSize = 0;
60   Объявляет — int32 ReadSize = 0;
62   Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromMilliseconds(InWaitTimeoutMs)))
64     Возвращает FCaptureProtocolError(TEXT("Timeout has expired"), TimeoutError)
67   Если (!Socket->HasPendingData(PendingSize))
69     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
72   Объявляет — int32 Size = FMath::Min(LeftToRead, PendingSize);
74   Объявляет — const uint32 Offset = InSize - LeftToRead;
75   Если (!Socket->Recv(ReadData.GetData() + Offset, Size, ReadSize))
77     Возвращает FCaptureProtocolError(TEXT("Failed to read the data from the TCP socket"))
80   Если (PendingSize == 0 && ReadSize == 0)
82     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
85   Обновляет LeftToRead операцией -= с ReadSize
88 Возвращает ReadData
```

<a id="sym-477632"></a>

## FTcpClientHandler::GetEndpoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 91 · function

```
const FString & FTcpClientHandler::GetEndpoint() const
```

Границы Ctags · строки 91–94

```
93 Возвращает Endpoint
```

<a id="sym-477633"></a>

## FTcpClientHandler::operator ==

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 96 · function

```
bool FTcpClientHandler::operator ==(const FTcpClientHandler & InOther)
```

Результат определяет оператор == для левого операнда InOther.Endpoint и правого операнда Endpoint.

AST · строки 96–99

```
98 Возвращает InOther.Endpoint == Endpoint
```

<a id="sym-477634"></a>

## FTcpServer::FTcpServer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 102 · function

```
FTcpServer::FTcpServer(const uint32 InMaxNumberOfClients)
```

AST · строки 102–108

```
103 Инициализирует — : Listener(nullptr) , MaxNumberOfClients(InMaxNumberOfClients) , bRunning(false)
107 Вызывает Clients.Reserve(MaxNumberOfClients)
```

<a id="sym-477635"></a>

## FTcpServer::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 110 · function

```
TProtocolResult<uint16> FTcpServer::Start(const uint16 InListeningPort)
```

AST · строки 110–166

```
112 Если (bRunning)
114   Возвращает FCaptureProtocolError(TEXT("The server is already started"))
117 Объявляет — FIPv4Endpoint ListenEndpoint(FIPv4Address::Any, InListeningPort);
119 Объявляет — FSocket* RawPointer = FTcpSocketBuilder(TEXT("FTcpListener server")) .AsReusable(true) .BoundToEndpoint(ListenEndpoint) .Listening(8) // Max number of connections in queue before refusing them .WithSendBufferSize(2 * 1024 * 1024).Build();
125 Если (!RawPointer)
127   Возвращает FCaptureProtocolError(TEXT("Failed to create a server socket"))
131 Записывает в Socket значение FSocketPtr(RawPointer, FSocketDeleter(ISocketSubsystem::Get()))
133 Вызывает Listener.Reset(new FTcpListener(*Socket.Get(), FTimespan::FromMilliseconds(ThreadWaitTime)))
135 Если (!Listener)
137   Возвращает FCaptureProtocolError(TEXT("The server is failed to create a listener"))
140 Вызывает Listener->OnConnectionAccepted().BindLambda([this](FSocket* InSocket, const FIPv4Endpoint& InEndpoint) mutable { if (Clients.Num() >= (int32) MaxNumberOfClients) { return false; } FSocketPtr ClientSocket(InSocket, FSocketDeleter(ISocketSubsystem::Get())); int32 NewSize = 0; ClientSocket->SetReceiveBufferSize(FTcpClientHandler::MaxBufferSize, NewSize); TSharedPtr<FTcpClientHandler> NewClient = MakeShared<FTcpClientHandler>(MoveTemp(ClientSocket), InEndpoint.ToString()); TWeakPtr<FTcpClientHandler> ClientObserver(NewClient); OnConnectionHandler.ExecuteIfBound(MoveTemp(ClientObserver), true); FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write); Clients.Add(InEndpoint.ToString(), MoveTemp(NewClient)); return true; })
163 Записывает в bRunning значение true
165 Возвращает GetPort()
```

<a id="sym-477636"></a>

## FTcpServer::Start::__anon721ebb180102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 141 · function

```
FTcpServer::Start::__anon721ebb180102(FSocket* InSocket, const FIPv4Endpoint& InEndpoint)
```

Лямбда AST · строки 141–161

```
140 Захват лямбды — [this]
142 Если (Clients.Num() >= (int32) MaxNumberOfClients)
144   Возвращает false
147 Объявляет — FSocketPtr ClientSocket(InSocket, FSocketDeleter(ISocketSubsystem::Get()));
149 Объявляет — int32 NewSize = 0;
150 Вызывает ClientSocket->SetReceiveBufferSize(FTcpClientHandler::MaxBufferSize, NewSize)
152 Объявляет — TSharedPtr<FTcpClientHandler> NewClient = MakeShared<FTcpClientHandler>(MoveTemp(ClientSocket), InEndpoint.ToString());
154 Объявляет — TWeakPtr<FTcpClientHandler> ClientObserver(NewClient);
155 Вызывает OnConnectionHandler.ExecuteIfBound(MoveTemp(ClientObserver), true)
157 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write);
158 Вызывает Clients.Add(InEndpoint.ToString(), MoveTemp(NewClient))
160 Возвращает true
```

<a id="sym-477637"></a>

## FTcpServer::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 168 · function

```
TProtocolResult<void> FTcpServer::Stop()
```

AST · строки 168–188

```
170 Если (!bRunning)
172   Возвращает FCaptureProtocolError(TEXT("The server is already stopped"))
175 Вызывает Listener->Stop()
176 Записывает в Listener значение nullptr
178 Вызывает Socket->Close()
179 Записывает в Socket значение nullptr
181 Записывает в bRunning значение false
183 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write);
185 Вызывает Clients.Empty()
187 Возвращает ResultOk
```

<a id="sym-477638"></a>

## FTcpServer::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 190 · function

```
TProtocolResult<void> FTcpServer::SendMessage(const TArray<uint8> & InMessage,const FString & InEndpoint)
```

AST · строки 190–200

```
192 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_ReadOnly);
194 Объявляет — TSharedPtr<FTcpClientHandler>* Iterator = Clients.Find(InEndpoint);
195 Вызывает verifyf(Iterator != nullptr, TEXT("Client doesn't exist"))
197 Объявляет — const TSharedPtr<FTcpClientHandler>& Client = *Iterator;
199 Возвращает Client->SendMessage(InMessage)
```

<a id="sym-477639"></a>

## FTcpServer::DisconnectClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 202 · function

```
void FTcpServer::DisconnectClient(const FString & InEndpoint)
```

AST · строки 202–213

```
204 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write);
206 Объявляет — TSharedPtr<FTcpClientHandler>* Iterator = Clients.Find(InEndpoint);
208 Если (Iterator)
210   Вызывает OnConnectionHandler.ExecuteIfBound(*Iterator, false)
211   Вызывает Clients.Remove(InEndpoint)
```

<a id="sym-477640"></a>

## FTcpServer::DisconnectClientAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 215 · function

```
void FTcpServer::DisconnectClientAsync(const FString & InEndpoint)
```

AST · строки 215–221

```
217 Вызывает Async(EAsyncExecution::LargeThreadPool, [this, InEndpoint]() { DisconnectClient(InEndpoint); })
```

<a id="sym-477641"></a>

## FTcpServer::DisconnectClientAsync::__anon721ebb180202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 218 · function

```
FTcpServer::DisconnectClientAsync::__anon721ebb180202()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this, InEndpoint]
219 Вызывает DisconnectClient(InEndpoint)
```

<a id="sym-477642"></a>

## FTcpServer::SetConnectionHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 223 · function

```
void FTcpServer::SetConnectionHandler(FConnectionHandler InOnConnectionHandler)
```

AST · строки 223–226

```
225 Записывает в OnConnectionHandler значение MoveTemp(InOnConnectionHandler)
```

<a id="sym-477643"></a>

## FTcpServer::GetPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 228 · function

```
int32 FTcpServer::GetPort() const
```

Возвращает результат Socket->GetPortNo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает Socket->GetPortNo()
```

<a id="sym-477644"></a>

## FTcpConnectionReader::FTcpConnectionReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 233 · function

```
FTcpConnectionReader::FTcpConnectionReader(FTcpClientHandler & InClient)
```

AST · строки 233–236

```
234 Инициализирует — : Client(InClient)
235 Пустое тело функции.
```

<a id="sym-477645"></a>

## FTcpConnectionReader::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 238 · function

```
TProtocolResult<TArray<uint8>> FTcpConnectionReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

Возвращает результат Client.ReceiveMessage с аргументами InSize, InWaitTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает Client.ReceiveMessage(InSize, InWaitTimeoutMs)
```

<a id="sym-477646"></a>

## FTcpConnectionWriter::FTcpConnectionWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 244 · function

```
FTcpConnectionWriter::FTcpConnectionWriter(FTcpClientHandler & InClient)
```

AST · строки 244–247

```
245 Инициализирует — : Client(InClient)
246 Пустое тело функции.
```

<a id="sym-477647"></a>

## FTcpConnectionWriter::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/TcpServer.cpp, строка 249 · function

```
TProtocolResult<void> FTcpConnectionWriter::SendMessage(const TArray<uint8> & InPayload)
```

Возвращает результат Client.SendMessage с аргументами InPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает Client.SendMessage(InPayload)
```

<a id="sym-477648"></a>

## FUdpClient::FUdpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/UdpClient.cpp, строка 7 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FUdpClient::FUdpClient()
```

AST · строки 7–10

```
8 Инициализирует — : bRunning(false)
9 Пустое тело функции.
```

<a id="sym-477649"></a>

## FUdpClient::~FUdpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/UdpClient.cpp, строка 12 · function

```
FUdpClient::~FUdpClient()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Stop()
```

<a id="sym-477650"></a>

## FUdpClient::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/UdpClient.cpp, строка 17 · function

```
TProtocolResult<void> FUdpClient::Init(FUdpClientConfigure InConfig,FOnSocketDataReceived InReceiveHandler)
```

AST · строки 17–56

```
19 Если (bRunning)
21   Возвращает FCaptureProtocolError(TEXT("Can't initialize the client while running."))
24 Объявляет — FIPv4Endpoint Endpoint(FIPv4Address::Any, InConfig.ListenPort);
27 Вызывает UdpSocket.Reset(FUdpSocketBuilder(TEXT("CPS UDP Socket")) .AsNonBlocking() .AsReusable() .BoundToEndpoint(Endpoint) .WithReceiveBufferSize(BufferSize) .WithSendBufferSize(BufferSize) .Build())
35 Если (!UdpSocket)
37   Возвращает FCaptureProtocolError(TEXT("Failed to create a client socket"))
40 Если (!InConfig.MulticastIpAddress.IsEmpty())
42   Объявляет — FIPv4Endpoint MulticastEndpoint;
43   Объявляет — FString MulticastHostAnDPort = FString::Format(TEXT("{0}:{1}"), { InConfig.MulticastIpAddress, InConfig.ListenPort });
45   Вызывает CHECK_BOOL(FIPv4Endpoint::FromHostAndPort(MulticastHostAnDPort, MulticastEndpoint))
46   Вызывает CHECK_BOOL(UdpSocket->JoinMulticastGroup(*MulticastEndpoint.ToInternetAddr()))
47   Вызывает CHECK_BOOL(UdpSocket->SetMulticastLoopback(true))
51 Вызывает UdpReceiver.Reset(new FUdpSocketReceiver(UdpSocket.Get(), FTimespan::FromMilliseconds(ThreadWaitTime), TEXT("CPS RECEIVER-FUdpCommunication")))
53 Записывает в UdpReceiver->OnDataReceived() значение MoveTemp(InReceiveHandler)
55 Возвращает ResultOk
```

<a id="sym-477651"></a>

## FUdpClient::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/UdpClient.cpp, строка 58 · function

```
TProtocolResult<void> FUdpClient::Start()
```

AST · строки 58–70

```
60 Если (bRunning)
62   Возвращает FCaptureProtocolError(TEXT("The client is already started"))
65 Вызывает UdpReceiver->Start()
67 Записывает в bRunning значение true
69 Возвращает ResultOk
```

<a id="sym-477652"></a>

## FUdpClient::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/UdpClient.cpp, строка 72 · function

```
TProtocolResult<void> FUdpClient::Stop()
```

AST · строки 72–88

```
74 Если (!bRunning)
76   Возвращает FCaptureProtocolError(TEXT("The client is already stopped"))
79 Вызывает UdpReceiver->Stop()
80 Записывает в UdpReceiver значение nullptr
82 Вызывает UdpSocket->Close()
83 Записывает в UdpSocket значение nullptr
85 Записывает в bRunning значение false
87 Возвращает ResultOk
```

<a id="sym-477653"></a>

## FUdpClient::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Communication/UdpClient.cpp, строка 90 · function

```
TProtocolResult<int32> FUdpClient::SendMessage(const TArray<uint8> & InPayload,const FString & InEndpoint)
```

AST · строки 90–110

```
92 Если (!UdpSocket)
94   Возвращает FCaptureProtocolError(TEXT("Udp socket not configured"))
97 Объявляет — FIPv4Endpoint Endpoint;
98 Вызывает FIPv4Endpoint::FromHostAndPort(InEndpoint, Endpoint)
100 Объявляет — TSharedRef<FInternetAddr> Address = Endpoint.ToInternetAddr();
102 Объявляет — int32 Sent = 0;
103 Объявляет — bool Result = UdpSocket->SendTo(InPayload.GetData(), InPayload.Num(), Sent, *Address);
104 Если (!Result)
106   Возвращает FCaptureProtocolError(TEXT("Failed to send the data"))
109 Возвращает Sent
```

<a id="sym-477654"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 8 · function

```
DEFINE_LOG_CATEGORY(LogCPSControlCommunication)
```

Границы Ctags · строки 8–16

```
15 Пустое тело функции.
```

<a id="sym-477655"></a>

## FControlCommunication::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FControlCommunication::Init()
```

Возвращает результат Client.Init без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Client.Init()
```

<a id="sym-477656"></a>

## FControlCommunication::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 24 · function

```
TProtocolResult<void> FControlCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

AST · строки 24–36

```
26 Объявляет — TProtocolResult<void> Result = Client.Start(InServerIp + TEXT(":") + FString::FromInt(InServerPort));
27 Если (Result.IsValid())
29   Объявляет — TSharedPtr<FCommunicationRunnable> CommunicationRunnable = MakeShared<FCommunicationRunnable>(*this);
30   Записывает в Runnable значение CommunicationRunnable
32   Вызывает SynchronizedRunnable.Add(CommunicationRunnable)
35 Возвращает Result
```

<a id="sym-477657"></a>

## FControlCommunication::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 38 · function

```
TProtocolResult<void> FControlCommunication::Stop()
```

AST · строки 38–48

```
40 Если (TSharedPtr<FCommunicationRunnable> CommunicationRunnable = Runnable.Pin(); CommunicationRunnable)
42   Вызывает CommunicationRunnable->Stop()
43   Вызывает CommunicationRunnable->Join()
44   Вызывает Runnable.Reset()
47 Возвращает Client.Stop()
```

<a id="sym-477658"></a>

## FControlCommunication::IsRunning

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 50 · function

```
bool FControlCommunication::IsRunning() const
```

Возвращает результат Client.IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Client.IsRunning()
```

<a id="sym-477659"></a>

## FControlCommunication::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 55 · function

```
void FControlCommunication::SendMessage(FControlPacket InMessage)
```

AST · строки 55–58

```
57 Вызывает SynchronizedSender.Add(MoveTemp(InMessage))
```

<a id="sym-477660"></a>

## FControlCommunication::SetReceiveHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 60 · function

```
void FControlCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

AST · строки 60–63

```
62 Записывает в ReceiveHandler значение MoveTemp(InReceiveHandler)
```

<a id="sym-477661"></a>

## FControlCommunication::OnProcessReceivedPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 65 · function

```
void FControlCommunication::OnProcessReceivedPacket(FControlPacket InMessage)
```

AST · строки 65–68

```
67 Вызывает ReceiveHandler.ExecuteIfBound(MoveTemp(InMessage))
```

<a id="sym-477662"></a>

## FControlCommunication::OnProcessSentPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 70 · function

```
void FControlCommunication::OnProcessSentPacket(FControlPacket InMessage)
```

AST · строки 70–80

```
72 Объявляет — FTcpClientWriter Writer(Client);
74 Объявляет — TProtocolResult<void> SerializeResult = FControlPacket::Serialize(InMessage, Writer);
75 Если (SerializeResult.IsError())
77   Вызывает UE_LOGF(LogCPSControlCommunication, Error, "Invalid message: %ls", *(SerializeResult.ClaimError().GetMessage()))
78   Завершает вызов без значения
```

<a id="sym-477663"></a>

## FControlCommunication::RunnableHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 82 · function

```
void FControlCommunication::RunnableHandler(TSharedPtr<FRunnable> InRunnable)
```

Передаёт управление InRunnable->Run без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает InRunnable->Run()
```

<a id="sym-477664"></a>

## FControlCommunication::ReceiveControlHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 87 · function

```
TProtocolResult<FControlPacketHeader> FControlCommunication::ReceiveControlHeader()
```

AST · строки 87–92

```
89 Объявляет — FTcpClientReader Reader(Client);
91 Возвращает FControlPacketHeader::Deserialize(Reader)
```

<a id="sym-477665"></a>

## FControlCommunication::ReceiveControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 94 · function

```
TProtocolResult<void> FControlCommunication::ReceiveControlPacket(const FControlPacketHeader & InHeader)
```

AST · строки 94–107

```
96 Объявляет — FTcpClientReader Reader(Client);
98 Объявляет — TProtocolResult<FControlPacket> PacketDeserialize = FControlPacket::Deserialize(InHeader, Reader);
99 Если (PacketDeserialize.IsError())
101   Возвращает PacketDeserialize.ClaimError()
104 Вызывает SynchronizedReceiver.Add(PacketDeserialize.ClaimResult())
106 Возвращает ResultOk
```

<a id="sym-477666"></a>

## FControlCommunication::FCommunicationRunnable::FCommunicationRunnable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 109 · function

```
FControlCommunication::FCommunicationRunnable::FCommunicationRunnable(FControlCommunication & InCommunication)
```

Границы Ctags · строки 109–115

```
113 Записывает в DoneEvent значение FGenericPlatformProcess::GetSynchEventFromPool(false)
114 Вызывает check(DoneEvent)
```

<a id="sym-477667"></a>

## FControlCommunication::FCommunicationRunnable::~FCommunicationRunnable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 117 · function

```
FControlCommunication::FCommunicationRunnable::~FCommunicationRunnable()
```

Передаёт управление FGenericPlatformProcess::ReturnSynchEventToPool с аргументами DoneEvent. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 117–120

```
119 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(DoneEvent)
```

<a id="sym-477668"></a>

## FControlCommunication::FCommunicationRunnable::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 122 · function

```
uint32 FControlCommunication::FCommunicationRunnable::Run()
```

Границы Ctags · строки 122–152

```
124 Цикл с условием — while (bIsRunning)
126   Объявляет — TProtocolResult<FControlPacketHeader> ReceiveHeaderResult = Communication.ReceiveControlHeader();
127   Если (ReceiveHeaderResult.IsError())
129     Объявляет — FCaptureProtocolError Error = ReceiveHeaderResult.ClaimError();
130     Если (Error.GetCode() == FTcpClient::DisconnectedError)
132       Вызывает Stop()
135     Переходит к следующей итерации — continue;
138   Объявляет — TProtocolResult<void> ReceivePacketResult = Communication.ReceiveControlPacket(ReceiveHeaderResult.ClaimResult());
139   Если (ReceivePacketResult.IsError())
141     Объявляет — FCaptureProtocolError Error = ReceivePacketResult.ClaimError();
142     Если (Error.GetCode() == FTcpClient::DisconnectedError)
144       Вызывает Stop()
149 Вызывает DoneEvent->Trigger()
151 Возвращает 0
```

<a id="sym-477669"></a>

## FControlCommunication::FCommunicationRunnable::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 154 · function

```
void FControlCommunication::FCommunicationRunnable::Stop()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 154–157

```
156 Записывает в bIsRunning значение false
```

<a id="sym-477670"></a>

## FControlCommunication::FCommunicationRunnable::Join

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlCommunication.cpp, строка 159 · function

```
void FControlCommunication::FCommunicationRunnable::Join()
```

Передаёт управление DoneEvent->Wait без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 159–162

```
161 Вызывает DoneEvent->Wait()
```

<a id="sym-477671"></a>

## FControlPacketHeader::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FControlPacketHeader> FControlPacketHeader::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 16–43

```
18 Объявляет — TProtocolResult<TArray<uint8>> HeaderResult = InReader.ReceiveMessage(Header.Num());
19 Вызывает CPS_CHECK_RESULT_RET_ERROR(HeaderResult)
21 Объявляет — TArray<uint8> HeaderData = HeaderResult.ClaimResult();
23 Если (FMemory::Memcmp(HeaderData.GetData(), Header.GetData(), Header.Num()) != 0)
25   Возвращает FCaptureProtocolError(TEXT("Header doesn't match"))
28 Объявляет — TProtocolResult<TArray<uint8>> VersionResult = InReader.ReceiveMessage(sizeof(uint16));
29 Вызывает CPS_CHECK_RESULT_RET_ERROR(VersionResult)
31 Объявляет — TArray<uint8> VersionData = VersionResult.ClaimResult();
33 Объявляет — TProtocolResult<TArray<uint8>> PayloadSizeResult = InReader.ReceiveMessage(sizeof(uint32));
34 Вызывает CPS_CHECK_RESULT_RET_ERROR(PayloadSizeResult)
36 Объявляет — TArray<uint8> PayloadSizeData = PayloadSizeResult.ClaimResult();
38 Объявляет — FControlPacketHeader PacketHeader;
39 Записывает в PacketHeader.Version значение *(reinterpret_cast<const uint16*>(VersionData.GetData()))
40 Записывает в PacketHeader.PayloadSize значение *(reinterpret_cast<const uint32*>(PayloadSizeData.GetData()))
42 Возвращает PacketHeader
```

<a id="sym-477672"></a>

## FControlPacketHeader::GetHeaderSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 46 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 FControlPacketHeader::GetHeaderSize()
```

AST · строки 46–49

```
48 Возвращает Header.Num() + sizeof(uint16) + sizeof(uint32)
```

<a id="sym-477673"></a>

## FControlPacketHeader::FControlPacketHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 51 · function

```
FControlPacketHeader::FControlPacketHeader()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-477674"></a>

## FControlPacketHeader::FControlPacketHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 55 · function

```
FControlPacketHeader::FControlPacketHeader(uint16 InVersion,uint32 InPayloadSize)
```

AST · строки 55–59

```
56 Инициализирует — : Version(InVersion) , PayloadSize(InPayloadSize)
58 Пустое тело функции.
```

<a id="sym-477675"></a>

## FControlPacketHeader::GetVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 61 · function

```
uint16 FControlPacketHeader::GetVersion() const
```

AST · строки 61–64

```
63 Возвращает Version
```

<a id="sym-477676"></a>

## FControlPacketHeader::GetPayloadSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 66 · function

```
uint32 FControlPacketHeader::GetPayloadSize() const
```

AST · строки 66–69

```
68 Возвращает PayloadSize
```

<a id="sym-477677"></a>

## FControlPacket::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 72 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FControlPacket> FControlPacket::Deserialize(const FControlPacketHeader & InPacketHeader,ITcpSocketReader & InReader)
```

AST · строки 72–83

```
74 Объявляет — TProtocolResult<TArray<uint8>> PayloadResult = InReader.ReceiveMessage(InPacketHeader.GetPayloadSize());
75 Вызывает CPS_CHECK_RESULT_RET_ERROR(PayloadResult)
77 Объявляет — FControlPacket Packet;
79 Записывает в Packet.Header значение InPacketHeader
80 Записывает в Packet.Payload значение PayloadResult.ClaimResult()
82 Возвращает Packet
```

<a id="sym-477678"></a>

## FControlPacket::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 85 · function

```
TProtocolResult<void> FControlPacket::Serialize(const FControlPacket & InMessage,ITcpSocketWriter & InWriter)
```

AST · строки 85–99

```
87 Объявляет — TArray<uint8> Data;
88 Вызывает Data.Append(FControlPacketHeader::Header.GetData(), FControlPacketHeader::Header.Num())
90 Объявляет — uint16 Version = InMessage.GetVersion();
91 Вызывает Data.Append(reinterpret_cast<uint8*>(&Version), sizeof(Version))
93 Объявляет — uint32 PayloadLength = InMessage.Payload.Num();
95 Вызывает Data.Append(reinterpret_cast<uint8*>(&PayloadLength), sizeof(PayloadLength))
96 Вызывает Data.Append(InMessage.Payload.GetData(), PayloadLength)
98 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-477679"></a>

## FControlPacket::FControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 102 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FControlPacket::FControlPacket()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-477680"></a>

## FControlPacket::FControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 106 · function

```
FControlPacket::FControlPacket(uint16 InVersion,TArray<uint8> InPayload)
```

AST · строки 106–110

```
107 Инициализирует — : Header(FControlPacketHeader(InVersion, InPayload.Num())) , Payload(MoveTemp(InPayload))
109 Пустое тело функции.
```

<a id="sym-477681"></a>

## FControlPacket::GetVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 112 · function

```
uint16 FControlPacket::GetVersion() const
```

Возвращает результат Header.GetVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Header.GetVersion()
```

<a id="sym-477682"></a>

## FControlPacket::GetPayload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 117 · function

```
const TArray<uint8> & FControlPacket::GetPayload() const
```

Границы Ctags · строки 117–120

```
119 Возвращает Payload
```

<a id="sym-477683"></a>

## FControlPacket::GetPayloadSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Communication/ControlPacket.cpp, строка 122 · function

```
uint32 FControlPacket::GetPayloadSize() const
```

Возвращает результат Header.GetPayloadSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Header.GetPayloadSize()
```

<a id="sym-477684"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 10 · function

```
DEFINE_LOG_CATEGORY(LogCPSControlMessenger)
```

Границы Ctags · строки 10–16

```
15 Пустое тело функции.
```

<a id="sym-477685"></a>

## FKeepAliveCounter::Increment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 18 · function

```
void FKeepAliveCounter::Increment()
```

AST · строки 18–21

```
20 Операция — ++Counter
```

<a id="sym-477686"></a>

## FKeepAliveCounter::Reset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 23 · function

```
void FKeepAliveCounter::Reset()
```

Передаёт управление Counter.store с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Counter.store(0)
```

<a id="sym-477687"></a>

## FKeepAliveCounter::HasReached

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 28 · function

```
bool FKeepAliveCounter::HasReached(uint16 InBound)
```

AST · строки 28–40

```
30 Объявляет — uint16 CurrentCounter = Counter.exchange(0);
32 Если (CurrentCounter == InBound)
34   Возвращает true
37 Вызывает Counter.exchange(CurrentCounter)
39 Возвращает false
```

<a id="sym-477688"></a>

## FControlMessenger::FControlMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 44 · function

```
FControlMessenger::FControlMessenger()
```

AST · строки 44–49

```
45 Инициализирует — : SessionId(HandshakeSessionId) , AsyncRequestRunner(TQueueRunner<FAsyncRequestDelegate>::FOnProcess::CreateRaw(this, &FControlMessenger::OnAsyncRequestProcess)) , RandomStream(GetTimestamp())
48 Пустое тело функции.
```

<a id="sym-477689"></a>

## FControlMessenger::~FControlMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 51 · function

```
FControlMessenger::~FControlMessenger()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Stop()
```

<a id="sym-477690"></a>

## FControlMessenger::RegisterUpdateHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 56 · function

```
void FControlMessenger::RegisterUpdateHandler(FString InAddressPath,FControlUpdate::FOnUpdateMessage InUpdateHandler)
```

AST · строки 56–60

```
58 Объявляет — FScopeLock Lock(&UpdatesMutex);
59 Вызывает UpdateHandlers.Emplace(MoveTemp(InAddressPath), MoveTemp(InUpdateHandler))
```

<a id="sym-477691"></a>

## FControlMessenger::RegisterDisconnectHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 62 · function

```
void FControlMessenger::RegisterDisconnectHandler(FOnDisconnect InOnDisconnectHandler)
```

AST · строки 62–65

```
64 Записывает в OnDisconnectHandler значение MoveTemp(InOnDisconnectHandler)
```

<a id="sym-477692"></a>

## FControlMessenger::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 67 · function

```
TProtocolResult<void> FControlMessenger::Start(const FString & InServerIp,const uint16 InServerPort)
```

AST · строки 67–77

```
69 Если (!Communication.IsRunning())
71   Вызывает CPS_CHECK_VOID_RESULT(Communication.Init())
72   Вызывает Communication.SetReceiveHandler(FControlCommunication::FOnPacketReceived::CreateRaw(this, &FControlMessenger::MessageHandler))
73   Вызывает CPS_CHECK_VOID_RESULT(Communication.Start(InServerIp, InServerPort))
76 Возвращает ResultOk
```

<a id="sym-477693"></a>

## FControlMessenger::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 79 · function

```
TProtocolResult<void> FControlMessenger::Stop()
```

AST · строки 79–92

```
81 Если (Communication.IsRunning())
83   Вызывает CPS_CHECK_VOID_RESULT(Communication.Stop())
85   Если (KeepAliveTimer.IsValid())
87     Вызывает StopKeepAliveTimer()
91 Возвращает ResultOk
```

<a id="sym-477694"></a>

## FControlMessenger::StartSession

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 94 · function

```
TProtocolResult<void> FControlMessenger::StartSession()
```

AST · строки 94–116

```
96 Объявляет — TProtocolResult<FStartSessionResponse> Response = SendRequest(FStartSessionRequest());
98 Если (Response.IsError())
100   Возвращает FCaptureProtocolError(TEXT("Response for Start Session Request is invalid."))
103 Объявляет — FScopeLock Lock(&SessionIdMutex);
104 Если (SessionId != Response.GetResult().GetSessionId())
106   Записывает в SessionId значение Response.GetResult().GetSessionId()
107   Если (KeepAliveTimer.IsValid())
109     Вызывает StopKeepAliveTimer()
112   Вызывает StartKeepAliveTimer()
115 Возвращает ResultOk
```

<a id="sym-477695"></a>

## FControlMessenger::GetServerInformation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 118 · function

```
TProtocolResult<FGetServerInformationResponse> FControlMessenger::GetServerInformation()
```

AST · строки 118–121

```
120 Возвращает SendRequest(FGetServerInformationRequest())
```

<a id="sym-477696"></a>

## FControlMessenger::SendPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 123 · function

```
void FControlMessenger::SendPacket(FControlPacket InPacket)
```

AST · строки 123–126

```
125 Вызывает Communication.SendMessage(MoveTemp(InPacket))
```

<a id="sym-477697"></a>

## FControlMessenger::KeepAlive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 128 · function

```
void FControlMessenger::KeepAlive()
```

AST · строки 128–156

```
130 Вызывает SendAsyncRequest(FKeepAliveRequest(), FOnControlResponse<FKeepAliveRequest>::CreateLambda([this](TProtocolResult<FKeepAliveResponse> InResult) { if (InResult.IsError()) { KeepAliveFailures.Increment(); if (KeepAliveFailures.HasReached(3)) { UE_LOGF(LogCPSControlMessenger, Warning, "Server disconnected."); { FScopeLock Lock(&SessionIdMutex); SessionId = HandshakeSessionId; } Stop(); OnDisconnectHandler.ExecuteIfBound(TEXT("Server failed to respond to Keep Alive message")); } } else { KeepAliveFailures.Reset(); } }))
```

<a id="sym-477698"></a>

## FControlMessenger::KeepAlive::__anonb6a5672f0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 132 · function

```
FControlMessenger::KeepAlive::__anonb6a5672f0102(TProtocolResult<FKeepAliveResponse> InResult)
```

Лямбда AST · строки 132–155

```
131 Захват лямбды — [this]
133 Если (InResult.IsError())
135   Вызывает KeepAliveFailures.Increment()
137   Если (KeepAliveFailures.HasReached(3))
139     Вызывает UE_LOGF(LogCPSControlMessenger, Warning, "Server disconnected.")
142     Объявляет — FScopeLock Lock(&SessionIdMutex);
143     Записывает в SessionId значение HandshakeSessionId
146     Вызывает Stop()
148     Вызывает OnDisconnectHandler.ExecuteIfBound(TEXT("Server failed to respond to Keep Alive message"))
151 Иначе
153   Вызывает KeepAliveFailures.Reset()
```

<a id="sym-477699"></a>

## FControlMessenger::MessageHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 158 · function

```
void FControlMessenger::MessageHandler(FControlPacket InPacket)
```

AST · строки 158–228

```
160 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(InPacket);
161 Если (DeserializeResult.IsError())
163   Объявляет — FCaptureProtocolError DeserializeError = DeserializeResult.ClaimError();
164   Вызывает UE_LOGF(LogCPSControlMessenger, Error, "Failed to parse: %ls", *DeserializeError.GetMessage())
165   Завершает вызов без значения
168 Объявляет — FControlMessage Message = DeserializeResult.ClaimResult();
170 Если (Message.GetType() == FControlMessage::EType::Request)
172   Вызывает UE_LOGF(LogCPSControlMessenger, Error, "Client currently doesn't support requests.")
173   Завершает вызов без значения
175 Иначе
175   Если (Message.GetType() == FControlMessage::EType::Response)
177     Объявляет — FScopeLock Lock(&RequestsMutex);
179     Если (const TUniquePtr<FRequestContext>* Iterator = RequestContexts.Find(Message.GetTransactionId()))
181       Объявляет — const TUniquePtr<FRequestContext>& RequestContext = *Iterator;
183       Если (Message.GetAddressPath() != RequestContext->Request.GetAddressPath())
185         Вызывает UE_LOGF(LogCPSControlMessenger, Error, "Invalid response arrived")
186         Завершает вызов без значения
189       Вызывает RequestContext->Promise.SetValue(MoveTemp(Message))
191     Завершает вызов без значения
193   Иначе
193     Если (Message.GetType() == FControlMessage::EType::Update)
195       Объявляет — FScopeLock Lock(&UpdatesMutex);
197       Если (const FControlUpdate::FOnUpdateMessage* Iterator = UpdateHandlers.Find(Message.GetAddressPath()))
199         Объявляет — const FControlUpdate::FOnUpdateMessage& Handler = *Iterator;
202         Объявляет — TProtocolResult<TSharedRef<FControlUpdate>> UpdateCreateResult = FControlUpdateCreator::Create(Message.GetAddressPath());
204         Если (UpdateCreateResult.IsError())
206           Вызывает UE_LOGF(LogCPSControlMessenger, Error, "%ls", *(UpdateCreateResult.ClaimError().GetMessage()))
207           Завершает вызов без значения
210         Объявляет — TSharedPtr<FControlUpdate> Update = UpdateCreateResult.ClaimResult();
211         Объявляет — TProtocolResult<void> ParseResult = Update->Parse(Message.GetBody());
212         Если (ParseResult.IsError())
214           Вызывает UE_LOGF(LogCPSControlMessenger, Error, "Failed to parse update: %ls", *(ParseResult.ClaimError().GetMessage()))
215           Завершает вызов без значения
218         Вызывает Handler.ExecuteIfBound(MoveTemp(Update))
221       Завершает вызов без значения
223     Иначе
225       Вызывает UE_LOGF(LogCPSControlMessenger, Error, "Invalid message arrived")
226       Завершает вызов без значения
```

<a id="sym-477700"></a>

## FControlMessenger::GenerateTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 230 · function

```
uint32 FControlMessenger::GenerateTransactionId() const
```

AST · строки 230–236

```
232 Объявляет — float Fraction = RandomStream.GetFraction();
234 Объявляет — uint32 RandomNumber = Fraction * MAX_uint32;
235 Возвращает RandomNumber
```

<a id="sym-477701"></a>

## FControlMessenger::GetTimestamp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 238 · function

```
uint64 FControlMessenger::GetTimestamp() const
```

AST · строки 238–244

```
240 Объявляет — FDateTime Now = FDateTime::UtcNow();
241 Объявляет — FDateTime Epoch(1970, 1, 1);
243 Возвращает static_cast<uint64>((Now - Epoch).GetTotalMilliseconds())
```

<a id="sym-477702"></a>

## FControlMessenger::StartKeepAliveTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 246 · function

```
void FControlMessenger::StartKeepAliveTimer()
```

AST · строки 246–249

```
248 Записывает в KeepAliveTimer значение FCPSTimerManager::Get().AddTimer(FTimerDelegate::CreateRaw(this, &FControlMessenger::KeepAlive), KeepAliveInterval, true, KeepAliveInterval)
```

<a id="sym-477703"></a>

## FControlMessenger::StopKeepAliveTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 251 · function

```
void FControlMessenger::StopKeepAliveTimer()
```

AST · строки 251–254

```
253 Вызывает FCPSTimerManager::Get().RemoveTimer(KeepAliveTimer)
```

<a id="sym-477704"></a>

## FControlMessenger::OnAsyncRequestProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 256 · function

```
void FControlMessenger::OnAsyncRequestProcess(FAsyncRequestDelegate InAsyncDelegate)
```

Передаёт управление InAsyncDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает InAsyncDelegate.ExecuteIfBound()
```

<a id="sym-477705"></a>

## FJsonUtility::CreateJsonFromUTF8Data

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 6 · function

```
bool FJsonUtility::CreateJsonFromUTF8Data(const TArray<uint8> & InData,TSharedPtr<FJsonObject> & OutObject)
```

AST · строки 6–12

```
8 Объявляет — FMemoryReader Reader(InData);
10 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(&Reader);
11 Возвращает FJsonSerializer::Deserialize(JsonReader, OutObject)
```

<a id="sym-477706"></a>

## FJsonUtility::CreateUTF8DataFromJson

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 14 · function

```
bool FJsonUtility::CreateUTF8DataFromJson(TSharedPtr<FJsonObject> InObject,TArray<uint8> & OutData)
```

AST · строки 14–23

```
16 Объявляет — FMemoryWriter Writer(OutData);
18 Операция — using FJsonWriterCondensedFactory = TJsonWriterFactory<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>;
19 Операция — using FJsonWriterCondensed = TJsonWriter<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>;
21 Объявляет — TSharedRef<FJsonWriterCondensed> JsonWriter = FJsonWriterCondensedFactory::Create(&Writer);
22 Возвращает FJsonSerializer::Serialize(InObject.ToSharedRef(), JsonWriter)
```

<a id="sym-477707"></a>

## FJsonUtility::ParseString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FJsonUtility::ParseString(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,FString & OutFieldValue)
```

AST · строки 26–34

```
28 Если (!InBody->TryGetStringField(InFieldName, OutFieldValue))
30   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
33 Возвращает ResultOk
```

<a id="sym-477708"></a>

## FJsonUtility::ParseBool

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 36 · function

```
TProtocolResult<void> FJsonUtility::ParseBool(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,bool & OutFieldValue)
```

AST · строки 36–44

```
38 Если (!InBody->TryGetBoolField(InFieldName, OutFieldValue))
40   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
43 Возвращает ResultOk
```

<a id="sym-477709"></a>

## FJsonUtility::ParseObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 46 · function

```
TProtocolResult<void> FJsonUtility::ParseObject(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TSharedPtr<FJsonObject> * & OutFieldValue)
```

AST · строки 46–54

```
48 Если (!InBody->TryGetObjectField(InFieldName, OutFieldValue))
50   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
53 Возвращает ResultOk
```

<a id="sym-477710"></a>

## FJsonUtility::ParseArray

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 56 · function

```
TProtocolResult<void> FJsonUtility::ParseArray(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TArray<TSharedPtr<FJsonValue>> * & OutFieldValue)
```

AST · строки 56–64

```
58 Если (!InBody->TryGetArrayField(InFieldName, OutFieldValue))
60   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
63 Возвращает ResultOk
```

<a id="sym-477711"></a>

## FControlMessage::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FControlMessage> FControlMessage::Deserialize(const FControlPacket & InPacket)
```

AST · строки 11–69

```
13 Если (InPacket.GetVersion() != CPS_VERSION)
15   Возвращает FCaptureProtocolError(TEXT("Version not supported"))
18 Объявляет — const TArray<uint8>& PayloadData = InPacket.GetPayload();
20 Объявляет — TSharedPtr<FJsonObject> Payload;
21 Если (!FJsonUtility::CreateJsonFromUTF8Data(PayloadData, Payload))
23   Возвращает FCaptureProtocolError(TEXT("Failed to parse the data"))
26 Объявляет — FString SessionId;
27 Вызывает CHECK_PARSE(FJsonUtility::ParseString(Payload, UE::CPS::Properties::GSessionId, SessionId))
29 Объявляет — FString AddressPath;
30 Вызывает CHECK_PARSE(FJsonUtility::ParseString(Payload, UE::CPS::Properties::GAddressPath, AddressPath))
32 Объявляет — uint32 TransactionId;
33 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(Payload, UE::CPS::Properties::GTransactionId, TransactionId))
35 Объявляет — uint64 Timestamp;
36 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(Payload, UE::CPS::Properties::GTimestamp, Timestamp))
38 Объявляет — FString MessageTypeStr;
39 Вызывает CHECK_PARSE(FJsonUtility::ParseString(Payload, UE::CPS::Properties::GType, MessageTypeStr))
41 Объявляет — FControlMessage::EType MessageType = FControlMessage::DeserializeType(MoveTemp(MessageTypeStr));
43 Если (MessageType == EType::Invalid)
45   Возвращает FCaptureProtocolError(TEXT("Invalid message type"))
49 Объявляет — const TSharedPtr<FJsonObject>* Body;
50 Объявляет — TProtocolResult<void> ParseBodyResult = FJsonUtility::ParseObject(Payload, UE::CPS::Properties::GBody, Body);
52 Объявляет — const TSharedPtr<FJsonObject>* Error;
53 Объявляет — TProtocolResult<void> ParseErrorResult = FJsonUtility::ParseObject(Payload, UE::CPS::Properties::GError, Error);
55 Объявляет — FErrorResponse ErrorStruct;
56 Если (ParseErrorResult.IsValid())
58   Вызывает CHECK_PARSE(FJsonUtility::ParseString(*Error, UE::CPS::Properties::GName, ErrorStruct.Name))
59   Вызывает CHECK_PARSE(FJsonUtility::ParseString(*Error, UE::CPS::Properties::GDescription, ErrorStruct.Description))
62 Возвращает FControlMessage(MoveTemp(SessionId), MoveTemp(AddressPath), TransactionId, Timestamp, MessageType, ParseBodyResult.IsValid() ? *Body : nullptr, MoveTemp(ErrorStruct))
```

<a id="sym-477712"></a>

## FControlMessage::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 71 · function

```
TProtocolResult<FControlPacket> FControlMessage::Serialize(const FControlMessage & InMessage)
```

AST · строки 71–104

```
73 Объявляет — TSharedPtr<FJsonObject> Payload = MakeShared<FJsonObject>();
75 Вызывает Payload->SetStringField(UE::CPS::Properties::GSessionId, InMessage.SessionId)
76 Вызывает Payload->SetStringField(UE::CPS::Properties::GAddressPath, InMessage.AddressPath)
77 Вызывает Payload->SetNumberField(UE::CPS::Properties::GTransactionId, InMessage.TransactionId)
78 Вызывает Payload->SetNumberField(UE::CPS::Properties::GTimestamp, InMessage.Timestamp)
80 Объявляет — FString MessageTypeStr = SerializeType(InMessage.MessageType);
81 Вызывает Payload->SetStringField(UE::CPS::Properties::GType, MessageTypeStr)
83 Если (InMessage.Body)
85   Вызывает Payload->SetObjectField(UE::CPS::Properties::GBody, InMessage.Body)
88 Если (!InMessage.Error.Name.IsEmpty())
90   Объявляет — TSharedPtr<FJsonObject> Error = MakeShared<FJsonObject>();
91   Вызывает Error->SetStringField(UE::CPS::Properties::GName, InMessage.Error.Name)
92   Вызывает Error->SetStringField(UE::CPS::Properties::GDescription, InMessage.Error.Description)
94   Вызывает Payload->SetObjectField(UE::CPS::Properties::GError, Error)
97 Объявляет — TArray<uint8> Data;
98 Если (!FJsonUtility::CreateUTF8DataFromJson(Payload, Data))
100   Возвращает FCaptureProtocolError(TEXT("Failed to serialize the payload"))
103 Возвращает FControlPacket(CPS_VERSION, MoveTemp(Data))
```

<a id="sym-477713"></a>

## FControlMessage::FControlMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 107 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FControlMessage::FControlMessage(FString InSessionId,FString InAddressPath,uint32 InTransactionId,uint64 InTimestamp,EType InMessageType,TSharedPtr<FJsonObject> InBody,FErrorResponse InError)
```

AST · строки 107–122

```
114 Инициализирует — : SessionId(MoveTemp(InSessionId)) , AddressPath(MoveTemp(InAddressPath)) , TransactionId(InTransactionId) , Timestamp(InTimestamp) , MessageType(InMessageType) , Body(MoveTemp(InBody)) , Error(MoveTemp(InError))
121 Пустое тело функции.
```

<a id="sym-477714"></a>

## FControlMessage::FControlMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 124 · function

```
FControlMessage::FControlMessage(FString InAddressPath,EType InType,TSharedPtr<FJsonObject> InBody)
```

AST · строки 124–131

```
127 Инициализирует — : AddressPath(MoveTemp(InAddressPath)) , MessageType(InType) , Body(MoveTemp(InBody))
130 Пустое тело функции.
```

<a id="sym-477715"></a>

## FControlMessage::SetSessionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 133 · function

```
void FControlMessage::SetSessionId(FString InSessionId)
```

AST · строки 133–136

```
135 Записывает в SessionId значение MoveTemp(InSessionId)
```

<a id="sym-477716"></a>

## FControlMessage::SetTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 138 · function

```
void FControlMessage::SetTransactionId(uint32 InTransactionId)
```

Выполняет присваивание TransactionId из InTransactionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в TransactionId значение InTransactionId
```

<a id="sym-477717"></a>

## FControlMessage::SetTimestamp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 143 · function

```
void FControlMessage::SetTimestamp(uint64 InTimestamp)
```

Выполняет присваивание Timestamp из InTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в Timestamp значение InTimestamp
```

<a id="sym-477718"></a>

## FControlMessage::GetSessionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 149 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FControlMessage::GetSessionId() const
```

Границы Ctags · строки 149–153

```
152 Возвращает SessionId
```

<a id="sym-477719"></a>

## FControlMessage::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 156 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FControlMessage::GetAddressPath() const
```

Границы Ctags · строки 156–160

```
159 Возвращает AddressPath
```

<a id="sym-477720"></a>

## FControlMessage::GetTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 162 · function

```
uint32 FControlMessage::GetTransactionId() const
```

AST · строки 162–165

```
164 Возвращает TransactionId
```

<a id="sym-477721"></a>

## FControlMessage::GetTimestamp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 167 · function

```
uint64 FControlMessage::GetTimestamp() const
```

AST · строки 167–170

```
169 Возвращает Timestamp
```

<a id="sym-477722"></a>

## FControlMessage::GetType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 172 · function

```
FControlMessage::EType FControlMessage::GetType() const
```

AST · строки 172–175

```
174 Возвращает MessageType
```

<a id="sym-477723"></a>

## FControlMessage::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 178 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TSharedPtr<FJsonObject> & FControlMessage::GetBody() const
```

Границы Ctags · строки 178–182

```
181 Возвращает Body
```

<a id="sym-477724"></a>

## FControlMessage::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 185 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FJsonObject> & FControlMessage::GetBody()
```

Границы Ctags · строки 185–189

```
188 Возвращает Body
```

<a id="sym-477725"></a>

## FControlMessage::GetErrorName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 192 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FControlMessage::GetErrorName() const
```

Границы Ctags · строки 192–196

```
195 Возвращает Error.Name
```

<a id="sym-477726"></a>

## FControlMessage::GetErrorDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 199 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FControlMessage::GetErrorDescription() const
```

Границы Ctags · строки 199–203

```
202 Возвращает Error.Description
```

<a id="sym-477727"></a>

## FControlMessage::DeserializeType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 205 · function

```
FControlMessage::EType FControlMessage::DeserializeType(FString InMessageTypeStr)
```

AST с фрагментами · строки 205–225

```
207 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InMessageTypeStr == UE::CPS::Properties::GRequest)
210 Возвращает EType::Request
212 Объявляет — else if (InMessageTypeStr == UE::CPS::Properties::GResponse)
214 Возвращает EType::Response
216 Объявляет — else if (InMessageTypeStr == UE::CPS::Properties::GUpdate)
218 Возвращает EType::Update
220 Операция — else { return EType::Invalid
```

<a id="sym-477728"></a>

## FControlMessage::SerializeType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 227 · function

```
FString FControlMessage::SerializeType(EType InMessageType)
```

AST с фрагментами · строки 227–242

```
229 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
241 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-477729"></a>

## FControlRequest::FControlRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 6 · function

```
FControlRequest::FControlRequest(FString InAddressPath)
```

AST · строки 6–9

```
7 Инициализирует — : AddressPath(MoveTemp(InAddressPath))
8 Пустое тело функции.
```

<a id="sym-477730"></a>

## FControlRequest::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FControlRequest::GetAddressPath() const
```

Границы Ctags · строки 12–16

```
15 Возвращает AddressPath
```

<a id="sym-477731"></a>

## FControlRequest::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 18 · function

```
TSharedPtr<FJsonObject> FControlRequest::GetBody() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–21

```
20 Возвращает nullptr
```

<a id="sym-477732"></a>

## FKeepAliveRequest::FKeepAliveRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 23 · function

```
FKeepAliveRequest::FKeepAliveRequest()
```

Границы Ctags · строки 23–28

```
27 Пустое тело функции.
```

<a id="sym-477733"></a>

## FStartSessionRequest::FStartSessionRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 30 · function

```
FStartSessionRequest::FStartSessionRequest()
```

Границы Ctags · строки 30–35

```
34 Пустое тело функции.
```

<a id="sym-477734"></a>

## FStopSessionRequest::FStopSessionRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 37 · function

```
FStopSessionRequest::FStopSessionRequest()
```

Границы Ctags · строки 37–42

```
41 Пустое тело функции.
```

<a id="sym-477735"></a>

## FGetServerInformationRequest::FGetServerInformationRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 44 · function

```
FGetServerInformationRequest::FGetServerInformationRequest()
```

Границы Ctags · строки 44–49

```
48 Пустое тело функции.
```

<a id="sym-477736"></a>

## FSubscribeRequest::FSubscribeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 51 · function

```
FSubscribeRequest::FSubscribeRequest()
```

Границы Ctags · строки 51–56

```
55 Пустое тело функции.
```

<a id="sym-477737"></a>

## FUnsubscribeRequest::FUnsubscribeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 58 · function

```
FUnsubscribeRequest::FUnsubscribeRequest()
```

Границы Ctags · строки 58–63

```
62 Пустое тело функции.
```

<a id="sym-477738"></a>

## FGetStateRequest::FGetStateRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 65 · function

```
FGetStateRequest::FGetStateRequest()
```

Границы Ctags · строки 65–70

```
69 Пустое тело функции.
```

<a id="sym-477739"></a>

## FStartRecordingTakeRequest::FStartRecordingTakeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 72 · function

```
FStartRecordingTakeRequest::FStartRecordingTakeRequest(FString InSlateName,uint16 InTakeNumber,TOptional<FString> InSubject,TOptional<FString> InScenario,TOptional<TArray<FString>> InTags)
```

AST · строки 72–86

```
78 Инициализирует — : FControlRequest(UE::CPS::AddressPaths::GStartRecordingTake) PRAGMA_ENABLE_DEPRECATION_WARNINGS , SlateName(MoveTemp(InSlateName)) , TakeNumber(InTakeNumber) , Subject(MoveTemp(InSubject)) , Scenario(MoveTemp(InScenario)) , Tags(MoveTemp(InTags))
85 Пустое тело функции.
```

<a id="sym-477740"></a>

## FStartRecordingTakeRequest::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 88 · function

```
TSharedPtr<FJsonObject> FStartRecordingTakeRequest::GetBody() const
```

AST с фрагментами · строки 88–120

```
90 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
92 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Body->SetStringField(UE::CPS::Properties::GSlateName, SlateName);
94 Вызывает Body->SetNumberField(UE::CPS::Properties::GTakeNumber, TakeNumber)
95 Если (Subject.IsSet())
97   Вызывает Body->SetStringField(UE::CPS::Properties::GSubject, Subject.GetValue())
100 Если (Scenario.IsSet())
102   Вызывает Body->SetStringField(UE::CPS::Properties::GScenario, Scenario.GetValue())
104 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Tags.IsSet())
108 Объявляет — TArray<TSharedPtr<FJsonValue>> TagsJson;
109 Перебор — for (const FString& Tag : Tags.GetValue())
111   Вызывает TagsJson.Add(MakeShared<FJsonValueString>(Tag))
114 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Body->SetArrayField(UE::CPS::Properties::GTags, TagsJson);
116 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
119 Возвращает Body
```

<a id="sym-477741"></a>

## FStopRecordingTakeRequest::FStopRecordingTakeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 122 · function

```
FStopRecordingTakeRequest::FStopRecordingTakeRequest()
```

Границы Ctags · строки 122–127

```
126 Пустое тело функции.
```

<a id="sym-477742"></a>

## FAbortRecordingTakeRequest::FAbortRecordingTakeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 129 · function

```
FAbortRecordingTakeRequest::FAbortRecordingTakeRequest()
```

Границы Ctags · строки 129–134

```
133 Пустое тело функции.
```

<a id="sym-477743"></a>

## FGetTakeListRequest::FGetTakeListRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 136 · function

```
FGetTakeListRequest::FGetTakeListRequest()
```

Границы Ctags · строки 136–141

```
140 Пустое тело функции.
```

<a id="sym-477744"></a>

## FGetTakeMetadataRequest::FGetTakeMetadataRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 143 · function

```
FGetTakeMetadataRequest::FGetTakeMetadataRequest(TArray<FString> InNames)
```

AST · строки 143–149

```
145 Инициализирует — : FControlRequest(UE::CPS::AddressPaths::GGetTakeMetadata) PRAGMA_ENABLE_DEPRECATION_WARNINGS , Names(MoveTemp(InNames))
148 Пустое тело функции.
```

<a id="sym-477745"></a>

## FGetTakeMetadataRequest::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 151 · function

```
TSharedPtr<FJsonObject> FGetTakeMetadataRequest::GetBody() const
```

AST с фрагментами · строки 151–166

```
153 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
155 Объявляет — TArray<TSharedPtr<FJsonValue>> NamesJson;
156 Перебор — for (const FString& Name : Names)
158   Вызывает NamesJson.Add(MakeShared<FJsonValueString>(Name))
161 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Body->SetArrayField(UE::CPS::Properties::GNames, NamesJson);
163 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Body;
```

<a id="sym-477746"></a>

## FControlResponse::FControlResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FControlResponse::FControlResponse(FString InAddressPath)
```

AST · строки 10–13

```
11 Инициализирует — : AddressPath(MoveTemp(InAddressPath))
12 Пустое тело функции.
```

<a id="sym-477747"></a>

## FControlResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 15 · function

```
TProtocolResult<void> FControlResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 15–23

```
17 Если (InBody.IsValid() && !InBody->Values.IsEmpty())
19   Возвращает FCaptureProtocolError("Response must NOT have a body")
22 Возвращает ResultOk
```

<a id="sym-477748"></a>

## FControlResponse::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 25 · function

```
const FString & FControlResponse::GetAddressPath() const
```

Границы Ctags · строки 25–28

```
27 Возвращает AddressPath
```

<a id="sym-477749"></a>

## FKeepAliveResponse::FKeepAliveResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 30 · function

```
FKeepAliveResponse::FKeepAliveResponse()
```

AST · строки 30–33

```
31 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GKeepAlive)
32 Пустое тело функции.
```

<a id="sym-477750"></a>

## FStartSessionResponse::FStartSessionResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 35 · function

```
FStartSessionResponse::FStartSessionResponse()
```

AST · строки 35–38

```
36 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GStartSession)
37 Пустое тело функции.
```

<a id="sym-477751"></a>

## FStartSessionResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 40 · function

```
TProtocolResult<void> FStartSessionResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 40–45

```
42 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GSessionId, SessionId))
44 Возвращает ResultOk
```

<a id="sym-477752"></a>

## FStartSessionResponse::GetSessionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 47 · function

```
const FString & FStartSessionResponse::GetSessionId() const
```

Границы Ctags · строки 47–50

```
49 Возвращает SessionId
```

<a id="sym-477753"></a>

## FStopSessionResponse::FStopSessionResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 52 · function

```
FStopSessionResponse::FStopSessionResponse()
```

AST · строки 52–55

```
53 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GStopSession)
54 Пустое тело функции.
```

<a id="sym-477754"></a>

## FGetServerInformationResponse::FGetServerInformationResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 57 · function

```
FGetServerInformationResponse::FGetServerInformationResponse()
```

AST · строки 57–60

```
58 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GGetServerInformation)
59 Пустое тело функции.
```

<a id="sym-477755"></a>

## FGetServerInformationResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 62 · function

```
TProtocolResult<void> FGetServerInformationResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 62–74

```
64 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GId, Id))
65 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GName, Name))
66 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GModel, Model))
67 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GPlatformName, PlatformName))
68 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GPlatformVersion, PlatformVersion))
69 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GSoftwareName, SoftwareName))
70 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GSoftwareVersion, SoftwareVersion))
71 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, UE::CPS::Properties::GExportPort, ExportPort))
73 Возвращает ResultOk
```

<a id="sym-477756"></a>

## FGetServerInformationResponse::GetId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 76 · function

```
const FString & FGetServerInformationResponse::GetId() const
```

Границы Ctags · строки 76–79

```
78 Возвращает Id
```

<a id="sym-477757"></a>

## FGetServerInformationResponse::GetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 81 · function

```
const FString & FGetServerInformationResponse::GetName() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Name
```

<a id="sym-477758"></a>

## FGetServerInformationResponse::GetModel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 86 · function

```
const FString & FGetServerInformationResponse::GetModel() const
```

Границы Ctags · строки 86–89

```
88 Возвращает Model
```

<a id="sym-477759"></a>

## FGetServerInformationResponse::GetPlatformName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 91 · function

```
const FString & FGetServerInformationResponse::GetPlatformName() const
```

Границы Ctags · строки 91–94

```
93 Возвращает PlatformName
```

<a id="sym-477760"></a>

## FGetServerInformationResponse::GetPlatformVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 96 · function

```
const FString & FGetServerInformationResponse::GetPlatformVersion() const
```

Границы Ctags · строки 96–99

```
98 Возвращает PlatformVersion
```

<a id="sym-477761"></a>

## FGetServerInformationResponse::GetSoftwareName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 101 · function

```
const FString & FGetServerInformationResponse::GetSoftwareName() const
```

Границы Ctags · строки 101–104

```
103 Возвращает SoftwareName
```

<a id="sym-477762"></a>

## FGetServerInformationResponse::GetSoftwareVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 106 · function

```
const FString & FGetServerInformationResponse::GetSoftwareVersion() const
```

Границы Ctags · строки 106–109

```
108 Возвращает SoftwareVersion
```

<a id="sym-477763"></a>

## FGetServerInformationResponse::GetExportPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 111 · function

```
uint16 FGetServerInformationResponse::GetExportPort() const
```

AST · строки 111–114

```
113 Возвращает ExportPort
```

<a id="sym-477764"></a>

## FSubscribeResponse::FSubscribeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 116 · function

```
FSubscribeResponse::FSubscribeResponse()
```

AST · строки 116–119

```
117 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GSubscribe)
118 Пустое тело функции.
```

<a id="sym-477765"></a>

## FUnsubscribeResponse::FUnsubscribeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 121 · function

```
FUnsubscribeResponse::FUnsubscribeResponse()
```

AST · строки 121–124

```
122 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GUnsubscribe)
123 Пустое тело функции.
```

<a id="sym-477766"></a>

## FGetStateResponse::FGetStateResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 126 · function

```
FGetStateResponse::FGetStateResponse()
```

AST · строки 126–129

```
127 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GGetState)
128 Пустое тело функции.
```

<a id="sym-477767"></a>

## FGetStateResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 131 · function

```
TProtocolResult<void> FGetStateResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 131–144

```
133 Вызывает CHECK_PARSE(FJsonUtility::ParseBool(InBody, UE::CPS::Properties::GIsRecording, bIsRecording))
136 Объявляет — const TSharedPtr<FJsonObject>* PlatformStatePtr;
137 Объявляет — TProtocolResult<void> Result = FJsonUtility::ParseObject(InBody, UE::CPS::Properties::GPlatformState, PlatformStatePtr);
138 Если (Result.IsValid())
140   Записывает в PlatformState значение *PlatformStatePtr
143 Возвращает ResultOk
```

<a id="sym-477768"></a>

## FGetStateResponse::IsRecording

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 146 · function

```
bool FGetStateResponse::IsRecording() const
```

AST · строки 146–149

```
148 Возвращает bIsRecording
```

<a id="sym-477769"></a>

## FGetStateResponse::GetPlatformState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 151 · function

```
const TSharedPtr<FJsonObject> & FGetStateResponse::GetPlatformState() const
```

Границы Ctags · строки 151–154

```
153 Возвращает PlatformState
```

<a id="sym-477770"></a>

## FStartRecordingTakeResponse::FStartRecordingTakeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 156 · function

```
FStartRecordingTakeResponse::FStartRecordingTakeResponse()
```

AST · строки 156–159

```
157 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GStartRecordingTake)
158 Пустое тело функции.
```

<a id="sym-477771"></a>

## FStopRecordingTakeResponse::FStopRecordingTakeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 161 · function

```
FStopRecordingTakeResponse::FStopRecordingTakeResponse()
```

AST · строки 161–164

```
162 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GStopRecordingTake)
163 Пустое тело функции.
```

<a id="sym-477772"></a>

## FAbortRecordingTakeResponse::FAbortRecordingTakeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 166 · function

```
FAbortRecordingTakeResponse::FAbortRecordingTakeResponse()
```

AST · строки 166–169

```
167 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GAbortRecordingTake)
168 Пустое тело функции.
```

<a id="sym-477773"></a>

## FStopRecordingTakeResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 171 · function

```
TProtocolResult<void> FStopRecordingTakeResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 171–176

```
173 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GName, TakeName))
175 Возвращает ResultOk
```

<a id="sym-477774"></a>

## FStopRecordingTakeResponse::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 178 · function

```
const FString & FStopRecordingTakeResponse::GetTakeName() const
```

Границы Ctags · строки 178–181

```
180 Возвращает TakeName
```

<a id="sym-477775"></a>

## FGetTakeListResponse::FGetTakeListResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 183 · function

```
FGetTakeListResponse::FGetTakeListResponse()
```

AST · строки 183–186

```
184 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GGetTakeList)
185 Пустое тело функции.
```

<a id="sym-477776"></a>

## FGetTakeListResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 188 · function

```
TProtocolResult<void> FGetTakeListResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 188–199

```
190 Объявляет — const TArray<TSharedPtr<FJsonValue>>* NamesJson;
191 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, UE::CPS::Properties::GNames, NamesJson))
193 Перебор — for (const TSharedPtr<FJsonValue>& NameJson : *NamesJson)
195   Вызывает Names.Add(NameJson->AsString())
198 Возвращает ResultOk
```

<a id="sym-477777"></a>

## FGetTakeListResponse::GetNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 201 · function

```
const TArray<FString> & FGetTakeListResponse::GetNames() const
```

Границы Ctags · строки 201–204

```
203 Возвращает Names
```

<a id="sym-477778"></a>

## FGetTakeMetadataResponse::FGetTakeMetadataResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 206 · function

```
FGetTakeMetadataResponse::FGetTakeMetadataResponse()
```

AST · строки 206–209

```
207 Инициализирует — : FControlResponse(UE::CPS::AddressPaths::GGetTakeMetadata)
208 Пустое тело функции.
```

<a id="sym-477779"></a>

## FGetTakeMetadataResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 211 · function

```
TProtocolResult<void> FGetTakeMetadataResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 211–226

```
213 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TakesJson;
214 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, UE::CPS::Properties::GTakes, TakesJson))
216 Перебор — for (const TSharedPtr<FJsonValue>& TakeJson : *TakesJson)
218   Объявляет — const TSharedPtr<FJsonObject>& TakeJsonObject = TakeJson->AsObject();
220   Объявляет — FTakeObject Take;
221   Вызывает CHECK_PARSE(CreateTakeObject(TakeJsonObject, Take))
222   Вызывает Takes.Add(MoveTemp(Take))
225 Возвращает ResultOk
```

<a id="sym-477780"></a>

## FGetTakeMetadataResponse::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 228 · function

```
const TArray<FGetTakeMetadataResponse::FTakeObject> & FGetTakeMetadataResponse::GetTakes() const
```

Границы Ctags · строки 228–231

```
230 Возвращает Takes
```

<a id="sym-477781"></a>

## FGetTakeMetadataResponse::CreateTakeObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 233 · function

```
TProtocolResult<void> FGetTakeMetadataResponse::CreateTakeObject(const TSharedPtr<FJsonObject> & InTakeObject,FTakeObject & OutTake) const
```

AST · строки 233–288

```
235 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GName, OutTake.Name))
236 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GSlateName, OutTake.Slate))
237 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InTakeObject, UE::CPS::Properties::GTakeNumber, OutTake.TakeNumber))
238 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GDateTime, OutTake.DateTime))
239 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GAppVersion, OutTake.AppVersion))
240 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GModel, OutTake.Model))
243 Вызывает FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GSubject, OutTake.Subject)
244 Вызывает FJsonUtility::ParseString(InTakeObject, UE::CPS::Properties::GScenario, OutTake.Scenario)
246 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagsJson;
247 Объявляет — TProtocolResult<void> ParseArrayResult = FJsonUtility::ParseArray(InTakeObject, UE::CPS::Properties::GTags, TagsJson);
249 Если (ParseArrayResult.IsValid())
251   Перебор — for (const TSharedPtr<FJsonValue>& TagJson : *TagsJson)
253     Вызывает OutTake.Tags.Add(TagJson->AsString())
257 Объявляет — const TArray<TSharedPtr<FJsonValue>>* FilesJson;
258 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InTakeObject, UE::CPS::Properties::GFiles, FilesJson))
260 Перебор — for (const TSharedPtr<FJsonValue>& FileJson : *FilesJson)
262   Объявляет — const TSharedPtr<FJsonObject>& FileJsonObject = FileJson->AsObject();
263   Объявляет — FFileObject File;
264   Вызывает CHECK_PARSE(CreateFileObject(FileJsonObject, File))
265   Вызывает OutTake.Files.Add(MoveTemp(File))
268 Объявляет — const TSharedPtr<FJsonObject>* VideoMetadata;
269 Объявляет — TProtocolResult<void> ParseVideoObject = FJsonUtility::ParseObject(InTakeObject, UE::CPS::Properties::GVideo, VideoMetadata);
270 Если (ParseVideoObject.IsValid())
272   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, UE::CPS::Properties::GFrames, OutTake.Video.Frames))
273   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, UE::CPS::Properties::GFrameRate, OutTake.Video.FrameRate))
274   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, UE::CPS::Properties::GHeight, OutTake.Video.Height))
275   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, UE::CPS::Properties::GWidth, OutTake.Video.Width))
278 Объявляет — const TSharedPtr<FJsonObject>* AudioMetadata;
279 Объявляет — TProtocolResult<void> ParseAudioObject = FJsonUtility::ParseObject(InTakeObject, UE::CPS::Properties::GAudio, AudioMetadata);
280 Если (ParseAudioObject.IsValid())
282   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*AudioMetadata, UE::CPS::Properties::GChannels, OutTake.Audio.Channels))
283   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*AudioMetadata, UE::CPS::Properties::GSampleRate, OutTake.Audio.SampleRate))
284   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*AudioMetadata, UE::CPS::Properties::GBitsPerChannel, OutTake.Audio.BitsPerChannel))
287 Возвращает ResultOk
```

<a id="sym-477782"></a>

## FGetTakeMetadataResponse::CreateFileObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 290 · function

```
TProtocolResult<void> FGetTakeMetadataResponse::CreateFileObject(const TSharedPtr<FJsonObject> & InFileObject,FFileObject & OutFile) const
```

AST · строки 290–296

```
292 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InFileObject, UE::CPS::Properties::GName, OutFile.Name))
293 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InFileObject, UE::CPS::Properties::GLength, OutFile.Length))
295 Возвращает ResultOk
```

<a id="sym-477783"></a>

## FControlUpdateCreator::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<TSharedRef<FControlUpdate>> FControlUpdateCreator::Create(const FString & InAddressPath)
```

AST · строки 10–48

```
12 Если (InAddressPath == UE::CPS::AddressPaths::GSessionStopped)
14   Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FSessionStopped>())
16 Иначе
16   Если (InAddressPath == UE::CPS::AddressPaths::GTakeAdded)
18     Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FTakeAddedUpdate>())
20   Иначе
20     Если (InAddressPath == UE::CPS::AddressPaths::GTakeRemoved)
22       Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FTakeRemovedUpdate>())
24     Иначе
24       Если (InAddressPath == UE::CPS::AddressPaths::GTakeUpdated)
26         Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FTakeUpdatedUpdate>())
28       Иначе
28         Если (InAddressPath == UE::CPS::AddressPaths::GRecordingStatus)
30           Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FRecordingStatusUpdate>())
32         Иначе
32           Если (InAddressPath == UE::CPS::AddressPaths::GDiskCapacity)
34             Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FDiskCapacityUpdate>())
36           Иначе
36             Если (InAddressPath == UE::CPS::AddressPaths::GBattery)
38               Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FBatteryPercentageUpdate>())
40             Иначе
40               Если (InAddressPath == UE::CPS::AddressPaths::GThermalState)
42                 Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FThermalStateUpdate>())
44               Иначе
46                 Возвращает FCaptureProtocolError(TEXT("Unknown update arrived"))
```

<a id="sym-477784"></a>

## FControlUpdate::FControlUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 50 · function

```
FControlUpdate::FControlUpdate(FString InAddressPath)
```

AST · строки 50–53

```
51 Инициализирует — : AddressPath(MoveTemp(InAddressPath))
52 Пустое тело функции.
```

<a id="sym-477785"></a>

## FControlUpdate::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 55 · function

```
const FString & FControlUpdate::GetAddressPath() const
```

Границы Ctags · строки 55–58

```
57 Возвращает AddressPath
```

<a id="sym-477786"></a>

## FControlUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 60 · function

```
TProtocolResult<void> FControlUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 60–68

```
62 Если (InBody.IsValid() && !InBody->Values.IsEmpty())
64   Возвращает FCaptureProtocolError("Update must NOT have a body")
67 Возвращает ResultOk
```

<a id="sym-477787"></a>

## FSessionStopped::FSessionStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 70 · function

```
FSessionStopped::FSessionStopped()
```

AST · строки 70–73

```
71 Инициализирует — : FControlUpdate(UE::CPS::AddressPaths::GSessionStopped)
72 Пустое тело функции.
```

<a id="sym-477788"></a>

## FRecordingStatusUpdate::FRecordingStatusUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 75 · function

```
FRecordingStatusUpdate::FRecordingStatusUpdate()
```

AST · строки 75–78

```
76 Инициализирует — : FControlUpdate(UE::CPS::AddressPaths::GRecordingStatus)
77 Пустое тело функции.
```

<a id="sym-477789"></a>

## FRecordingStatusUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 80 · function

```
TProtocolResult<void> FRecordingStatusUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 80–85

```
82 Вызывает CHECK_PARSE(FJsonUtility::ParseBool(InBody, UE::CPS::Properties::GIsRecording, bIsRecording))
84 Возвращает ResultOk
```

<a id="sym-477790"></a>

## FRecordingStatusUpdate::IsRecording

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 87 · function

```
bool FRecordingStatusUpdate::IsRecording() const
```

AST · строки 87–90

```
89 Возвращает bIsRecording
```

<a id="sym-477791"></a>

## FBaseTakeUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 92 · function

```
TProtocolResult<void> FBaseTakeUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 92–97

```
94 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GName, TakeName))
96 Возвращает ResultOk
```

<a id="sym-477792"></a>

## FBaseTakeUpdate::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 99 · function

```
const FString & FBaseTakeUpdate::GetTakeName() const
```

Границы Ctags · строки 99–102

```
101 Возвращает TakeName
```

<a id="sym-477793"></a>

## FTakeAddedUpdate::FTakeAddedUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 104 · function

```
FTakeAddedUpdate::FTakeAddedUpdate()
```

AST · строки 104–107

```
105 Инициализирует — : FBaseTakeUpdate(UE::CPS::AddressPaths::GTakeAdded)
106 Пустое тело функции.
```

<a id="sym-477794"></a>

## FTakeRemovedUpdate::FTakeRemovedUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 109 · function

```
FTakeRemovedUpdate::FTakeRemovedUpdate()
```

AST · строки 109–112

```
110 Инициализирует — : FBaseTakeUpdate(UE::CPS::AddressPaths::GTakeRemoved)
111 Пустое тело функции.
```

<a id="sym-477795"></a>

## FTakeUpdatedUpdate::FTakeUpdatedUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 114 · function

```
FTakeUpdatedUpdate::FTakeUpdatedUpdate()
```

AST · строки 114–117

```
115 Инициализирует — : FBaseTakeUpdate(UE::CPS::AddressPaths::GTakeUpdated)
116 Пустое тело функции.
```

<a id="sym-477796"></a>

## FDiskCapacityUpdate::FDiskCapacityUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 119 · function

```
FDiskCapacityUpdate::FDiskCapacityUpdate()
```

AST · строки 119–122

```
120 Инициализирует — : FControlUpdate(UE::CPS::AddressPaths::GDiskCapacity)
121 Пустое тело функции.
```

<a id="sym-477797"></a>

## FDiskCapacityUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 124 · function

```
TProtocolResult<void> FDiskCapacityUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 124–130

```
126 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, UE::CPS::Properties::GTotal, Total))
127 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, UE::CPS::Properties::GRemaining, Remaining))
129 Возвращает ResultOk
```

<a id="sym-477798"></a>

## FDiskCapacityUpdate::GetTotal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 132 · function

```
uint64 FDiskCapacityUpdate::GetTotal() const
```

AST · строки 132–135

```
134 Возвращает Total
```

<a id="sym-477799"></a>

## FDiskCapacityUpdate::GetRemaining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 137 · function

```
uint64 FDiskCapacityUpdate::GetRemaining() const
```

AST · строки 137–140

```
139 Возвращает Remaining
```

<a id="sym-477800"></a>

## FBatteryPercentageUpdate::FBatteryPercentageUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 142 · function

```
FBatteryPercentageUpdate::FBatteryPercentageUpdate()
```

AST · строки 142–145

```
143 Инициализирует — : FControlUpdate(UE::CPS::AddressPaths::GBattery)
144 Пустое тело функции.
```

<a id="sym-477801"></a>

## FBatteryPercentageUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 147 · function

```
TProtocolResult<void> FBatteryPercentageUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 147–152

```
149 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, UE::CPS::Properties::GLevel, Level))
151 Возвращает ResultOk
```

<a id="sym-477802"></a>

## FBatteryPercentageUpdate::GetLevel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 154 · function

```
float FBatteryPercentageUpdate::GetLevel() const
```

AST · строки 154–157

```
156 Возвращает Level
```

<a id="sym-477803"></a>

## FThermalStateUpdate::FThermalStateUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 159 · function

```
FThermalStateUpdate::FThermalStateUpdate()
```

AST · строки 159–162

```
160 Инициализирует — : FControlUpdate(UE::CPS::AddressPaths::GThermalState)
161 Пустое тело функции.
```

<a id="sym-477804"></a>

## FThermalStateUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 164 · function

```
TProtocolResult<void> FThermalStateUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 164–176

```
166 Объявляет — FString StateStr;
167 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, UE::CPS::Properties::GState, StateStr))
169 Записывает в State значение ConvertState(StateStr)
170 Если (State == EState::Invalid)
172   Возвращает FCaptureProtocolError("Invalid thermal state provided: " + StateStr)
175 Возвращает ResultOk
```

<a id="sym-477805"></a>

## FThermalStateUpdate::GetState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 178 · function

```
FThermalStateUpdate::EState FThermalStateUpdate::GetState() const
```

AST · строки 178–181

```
180 Возвращает State
```

<a id="sym-477806"></a>

## FThermalStateUpdate::ConvertState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 183 · function

```
FThermalStateUpdate::EState FThermalStateUpdate::ConvertState(const FString & InStateString)
```

AST · строки 183–205

```
185 Если (InStateString == UE::CPS::Properties::GNominal)
187   Возвращает EState::Nominal
189 Иначе
189   Если (InStateString == UE::CPS::Properties::GFair)
191     Возвращает EState::Fair
193   Иначе
193     Если (InStateString == UE::CPS::Properties::GSerious)
195       Возвращает EState::Serious
197     Иначе
197       Если (InStateString == UE::CPS::Properties::GCritical)
199         Возвращает EState::Critical
201       Иначе
203         Возвращает EState::Invalid
```

<a id="sym-477807"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogCPSDiscoveryCommunication) const
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-477808"></a>

## FDiscoveryCommunication::FDiscoveryCommunication

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 9 · function

```
FDiscoveryCommunication::FDiscoveryCommunication()
```

AST · строки 9–12

```
10 Инициализирует — : SynchronizedReceiver(FRunnerType::FOnProcess::CreateRaw(this, &FDiscoveryCommunication::OnProcessReceivedPacket))
11 Пустое тело функции.
```

<a id="sym-477809"></a>

## FDiscoveryCommunication::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FDiscoveryCommunication::Start()
```

AST · строки 16–22

```
18 Вызывает CPS_CHECK_VOID_RESULT(Client.Init({ MulticastPort, MulticastAddress }, FOnSocketDataReceived::CreateRaw(this, &FDiscoveryCommunication::OnPacketArrived)))
19 Вызывает CPS_CHECK_VOID_RESULT(Client.Start())
21 Возвращает ResultOk
```

<a id="sym-477810"></a>

## FDiscoveryCommunication::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 24 · function

```
TProtocolResult<void> FDiscoveryCommunication::Stop()
```

Возвращает результат Client.Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Client.Stop()
```

<a id="sym-477811"></a>

## FDiscoveryCommunication::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 29 · function

```
void FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & InEndpoint)
```

AST · строки 29–40

```
31 Объявляет — TProtocolResult<TArray<uint8>> SerializeResult = FDiscoveryPacket::Serialize(InMessage);
33 Если (SerializeResult.IsError())
35   Вызывает UE_LOGF(LogCPSDiscoveryCommunication, Error, "Invalid message: %ls", *(SerializeResult.ClaimError().GetMessage()))
36   Завершает вызов без значения
39 Вызывает Client.SendMessage(SerializeResult.ClaimResult(), InEndpoint)
```

<a id="sym-477812"></a>

## FDiscoveryCommunication::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 42 · function

```
void FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & InEndpointIp,const uint16 InEndpointPort)
```

AST · строки 42–45

```
44 Вызывает SendMessage(MoveTemp(InMessage), InEndpointIp + TEXT(":") + FString::FromInt(InEndpointPort))
```

<a id="sym-477813"></a>

## FDiscoveryCommunication::SetReceiveHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 47 · function

```
void FDiscoveryCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

AST · строки 47–50

```
49 Записывает в OnPacketReceived значение MoveTemp(InReceiveHandler)
```

<a id="sym-477814"></a>

## FDiscoveryCommunication::OnPacketArrived

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 52 · function

```
void FDiscoveryCommunication::OnPacketArrived(const FArrayReaderPtr & InPayload,const FIPv4Endpoint & InEndpoint)
```

AST · строки 52–65

```
54 Объявляет — const TArray<uint8>& Payload = *InPayload;
56 Объявляет — TProtocolResult<FDiscoveryPacket> DeserializeResult = FDiscoveryPacket::Deserialize(Payload);
57 Если (DeserializeResult.IsError())
59   Вызывает UE_LOGF(LogCPSDiscoveryCommunication, Error, "Invalid message: %ls", *(DeserializeResult.ClaimError().GetMessage()))
60   Завершает вызов без значения
63 Объявляет — FDiscoveryPacket Packet = DeserializeResult.ClaimResult();
64 Вызывает SynchronizedReceiver.Add(MoveTemp(Packet))
```

<a id="sym-477815"></a>

## FDiscoveryCommunication::OnProcessReceivedPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 67 · function

```
void FDiscoveryCommunication::OnProcessReceivedPacket(FDiscoveryPacket InPacket)
```

AST · строки 67–70

```
69 Вызывает OnPacketReceived.ExecuteIfBound(MoveTemp(InPacket))
```

<a id="sym-477816"></a>

## FDiscoveryPacket::FDiscoveryPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 9 · function

```
FDiscoveryPacket::FDiscoveryPacket(EMessageType InMessageType,TArray<uint8> InPayload)
```

AST · строки 9–13

```
10 Инициализирует — : MessageType(InMessageType) , Payload(MoveTemp(InPayload))
12 Пустое тело функции.
```

<a id="sym-477817"></a>

## FDiscoveryPacket::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryPacket> FDiscoveryPacket::Deserialize(const TConstArrayView<uint8> & InData)
```

AST · строки 16–42

```
18 Если (InData.Num() < Header.Num() + 1)
20   Возвращает FCaptureProtocolError(TEXT("Message with incorrect number of bytes arrived"))
23 Объявляет — int32 Result = FMemory::Memcmp(InData.GetData(), Header.GetData(), Header.Num());
24 Если (Result != 0)
26   Возвращает FCaptureProtocolError(TEXT("Message with incorrect header arrived"))
29 Объявляет — EMessageType MessageType = ToMessageType(InData[Header.Num()]);
31 Если (MessageType == EMessageType::Invalid)
33   Возвращает FCaptureProtocolError(TEXT("Invalid message type field"))
36 Объявляет — FDiscoveryPacket Packet;
38 Записывает в Packet.MessageType значение MessageType
39 Записывает в Packet.Payload значение InData.RightChop(Header.Num() + sizeof(MessageType))
41 Возвращает Packet
```

<a id="sym-477818"></a>

## FDiscoveryPacket::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 44 · function

```
TProtocolResult<TArray<uint8>> FDiscoveryPacket::Serialize(const FDiscoveryPacket & InMessage)
```

AST · строки 44–53

```
46 Объявляет — TArray<uint8> OutData;
48 Вызывает OutData.Append(InMessage.Header.GetData(), InMessage.Header.Num())
49 Вызывает OutData.Add(FromMessageType(InMessage.MessageType))
50 Вызывает OutData.Append(InMessage.Payload.GetData(), InMessage.Payload.Num())
52 Возвращает OutData
```

<a id="sym-477819"></a>

## FDiscoveryPacket::GetMessageType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 56 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FDiscoveryPacket::EMessageType FDiscoveryPacket::GetMessageType() const
```

AST · строки 56–59

```
58 Возвращает MessageType
```

<a id="sym-477820"></a>

## FDiscoveryPacket::GetPayload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 61 · function

```
const TArray<uint8> & FDiscoveryPacket::GetPayload() const
```

Границы Ctags · строки 61–64

```
63 Возвращает Payload
```

<a id="sym-477821"></a>

## FDiscoveryPacket::ToMessageType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 66 · function

```
FDiscoveryPacket::EMessageType FDiscoveryPacket::ToMessageType(uint8 InMessageType)
```

AST · строки 66–84

```
68 Если (InMessageType == static_cast<uint8>(EMessageType::Request))
70   Возвращает EMessageType::Request
72 Иначе
72   Если (InMessageType == static_cast<uint8>(EMessageType::Response))
74     Возвращает EMessageType::Response
76   Иначе
76     Если (InMessageType == static_cast<uint8>(EMessageType::Notify))
78       Возвращает EMessageType::Notify
80     Иначе
82       Возвращает EMessageType::Invalid
```

<a id="sym-477822"></a>

## FDiscoveryPacket::FromMessageType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 86 · function

```
uint8 FDiscoveryPacket::FromMessageType(EMessageType InMessageType)
```

AST · строки 86–99

```
88 Выбор ветви — switch (InMessageType)
90   Ветка EMessageType::Request
91     Возвращает 0
92   Ветка EMessageType::Response
93     Возвращает 1
94   Ветка EMessageType::Notify
95     Возвращает 2
96   Ветка default
97     Возвращает MAX_uint8
```

<a id="sym-477823"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 5 · function

```
DEFINE_LOG_CATEGORY(LogCPSDiscoveryMessenger)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-477824"></a>

## FDiscoveryMessenger::~FDiscoveryMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 11 · function

```
FDiscoveryMessenger::~FDiscoveryMessenger()
```

AST с фрагментами · строки 11–16

```
13 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Stop();
15 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-477825"></a>

## FDiscoveryMessenger::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 18 · function

```
TProtocolResult<void> FDiscoveryMessenger::Start()
```

AST · строки 18–25

```
20 Вызывает CPS_CHECK_VOID_RESULT(Communication.Start())
21 Вызывает Communication.SetReceiveHandler( FDiscoveryCommunication::FOnPacketReceived::CreateRaw(this, &FDiscoveryMessenger::OnPacketArrived))
24 Возвращает ResultOk
```

<a id="sym-477826"></a>

## FDiscoveryMessenger::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 27 · function

```
TProtocolResult<void> FDiscoveryMessenger::Stop()
```

Возвращает результат Communication.Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Communication.Stop()
```

<a id="sym-477827"></a>

## FDiscoveryMessenger::SendMulticastRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 32 · function

```
TProtocolResult<void> FDiscoveryMessenger::SendMulticastRequest()
```

AST с фрагментами · строки 32–53

```
34 Объявляет — constexpr int32 NumberOfRequests = 3;
36 Объявляет — FDiscoveryRequest Request;
37 Объявляет — TProtocolResult<FDiscoveryPacket> SerializeResult = FDiscoveryRequest::Serialize(Request);
39 Если (SerializeResult.IsError())
41   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Failed to serialize request"));
43   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
46 Цикл — for (int32 Counter = 0; Counter < NumberOfRequests; ++Counter)
48   Объявляет — FDiscoveryPacket Packet = SerializeResult.GetResult();
49   Вызывает Communication.SendMessage(MoveTemp(Packet), FDiscoveryCommunication::MulticastAddress, FDiscoveryCommunication::MulticastPort)
52 Возвращает ResultOk
```

<a id="sym-477828"></a>

## FDiscoveryMessenger::SetResponseHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 56 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDiscoveryMessenger::SetResponseHandler(FOnResponseArrived InOnResponse)
```

AST · строки 56–60

```
59 Записывает в OnResponse значение MoveTemp(InOnResponse)
```

<a id="sym-477829"></a>

## FDiscoveryMessenger::SetNotifyHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 63 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDiscoveryMessenger::SetNotifyHandler(FOnNotifyArrived InOnNotify)
```

AST · строки 63–67

```
66 Записывает в OnNotify значение MoveTemp(InOnNotify)
```

<a id="sym-477830"></a>

## FDiscoveryMessenger::OnPacketArrived

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 69 · function

```
void FDiscoveryMessenger::OnPacketArrived(FDiscoveryPacket InPacket)
```

AST с фрагментами · строки 69–117

```
71 Объявляет — const TArray<uint8>& Payload = InPacket.GetPayload();
73 Если (InPacket.GetMessageType() == FDiscoveryPacket::EMessageType::Request)
75   Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Client currently doesn't support requests.")
76   Завершает вызов без значения
78 Иначе
78   Если (InPacket.GetMessageType() == FDiscoveryPacket::EMessageType::Response)
80     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryResponse> DeserializeResult = FDiscoveryResponse::Deserialize(InPacket);
82     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DeserializeResult.IsError())
86     Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Failed to parse the response message.")
87     Завершает вызов без значения
90     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FDiscoveryResponse Response = DeserializeResult.ClaimResult();
92     Вызывает OnResponse.ExecuteIfBound(MoveTemp(Response))
93     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
95   Иначе
95     Если (InPacket.GetMessageType() == FDiscoveryPacket::EMessageType::Notify)
97       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryNotify> DeserializeResult = FDiscoveryNotify::Deserialize(InPacket);
99       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DeserializeResult.IsError())
103       Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Failed to parse the notify message.")
104       Завершает вызов без значения
107       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FDiscoveryNotify Notify = DeserializeResult.ClaimResult();
109       Вызывает OnNotify.ExecuteIfBound(MoveTemp(Notify))
110       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
112     Иначе
114       Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Invalid message arrived.")
115       Завершает вызов без значения
```

<a id="sym-477831"></a>

## FDiscoveryNotify::FDiscoveryNotify

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 8 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDiscoveryNotify::FDiscoveryNotify(FServerId InServerId,uint16 InControlPort,EConnectionState InConnectionState,TArray<uint16> InSupportedVersions)
```

AST · строки 8–15

```
10 Инициализирует — : ServerId(MoveTemp(InServerId)) , ControlPort(InControlPort) , ConnectionState(InConnectionState) , SupportedVersions(MoveTemp(InSupportedVersions))
14 Пустое тело функции.
```

<a id="sym-477832"></a>

## FDiscoveryNotify::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryNotify> FDiscoveryNotify::Deserialize(const FDiscoveryPacket & InPacket)
```

AST с фрагментами · строки 19–58

```
22 Если (InPacket.GetMessageType() != FDiscoveryPacket::EMessageType::Notify)
24   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid request arrived"));
26   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
29 Объявляет — TConstArrayView<uint8> Payload = InPacket.GetPayload();
31 Если (Payload.Num() < MinPayloadSize)
33   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid number of bytes"));
35   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
38 Объявляет — FServerId ServerId;
39 Вызывает FMemory::Memcpy(ServerId.GetData(), Payload.GetData(), ServerId.Num())
41 Объявляет — uint16 ControlPort = *reinterpret_cast<const uint16*>(Payload.GetData() + ServerId.Num());
42 Объявляет — uint8 ConnectionState = Payload[ServerId.Num() + sizeof(ControlPort)];
44 Объявляет — EConnectionState ConnectionStateEnum = ToConnectionState(ConnectionState);
46 Если (ConnectionStateEnum == EConnectionState::Invalid)
48   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid connection state field"));
50   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
53 Объявляет — TConstArrayView<uint8> SupportedVersionsBytes = Payload.RightChop(ServerId.Num() + sizeof(ControlPort) + sizeof(ConnectionStateEnum));
54 Объявляет — TArray<uint16> SupportedVersions;
55 Вызывает SupportedVersions.Append((uint16*)SupportedVersionsBytes.GetData(), SupportedVersionsBytes.Num() / 2)
57 Возвращает FDiscoveryNotify(MoveTemp(ServerId), ControlPort, ConnectionStateEnum, MoveTemp(SupportedVersions))
```

<a id="sym-477833"></a>

## FDiscoveryNotify::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 61 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryPacket> FDiscoveryNotify::Serialize(const FDiscoveryNotify & InNotify)
```

AST с фрагментами · строки 61–83

```
64 Объявляет — TArray<uint8> Payload;
65 Вызывает Payload.Reserve(InNotify.ServerId.Num() + sizeof(InNotify.ControlPort) + sizeof(InNotify.ConnectionState) + InNotify.SupportedVersions.Num() * sizeof(uint16))
67 Вызывает Payload.Append(InNotify.ServerId.GetData(), InNotify.ServerId.Num())
68 Вызывает Payload.Append((uint8*) &InNotify.ControlPort, sizeof(InNotify.ControlPort))
70 Объявляет — uint8 ConnectionState = FromConnectionState(InNotify.ConnectionState);
72 Если (ConnectionState == MAX_uint8)
74   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid connection state field"));
76   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
79 Вызывает Payload.Add(ConnectionState)
80 Вызывает Payload.Append((uint8*) InNotify.SupportedVersions.GetData(), InNotify.SupportedVersions.Num() * sizeof(uint16))
82 Возвращает FDiscoveryPacket(FDiscoveryPacket::EMessageType::Notify, MoveTemp(Payload))
```

<a id="sym-477834"></a>

## FDiscoveryNotify::GetServerId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 86 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FDiscoveryNotify::FServerId & FDiscoveryNotify::GetServerId() const
```

Границы Ctags · строки 86–90

```
89 Возвращает ServerId
```

<a id="sym-477835"></a>

## FDiscoveryNotify::GetControlPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 93 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS uint16 FDiscoveryNotify::GetControlPort() const
```

AST · строки 93–97

```
96 Возвращает ControlPort
```

<a id="sym-477836"></a>

## FDiscoveryNotify::GetConnectionState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 99 · function

```
FDiscoveryNotify::EConnectionState FDiscoveryNotify::GetConnectionState() const
```

AST · строки 99–102

```
101 Возвращает ConnectionState
```

<a id="sym-477837"></a>

## FDiscoveryNotify::GetSupportedVersions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 105 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<uint16> & FDiscoveryNotify::GetSupportedVersions() const
```

Границы Ctags · строки 105–109

```
108 Возвращает SupportedVersions
```

<a id="sym-477838"></a>

## FDiscoveryNotify::ToConnectionState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 111 · function

```
FDiscoveryNotify::EConnectionState FDiscoveryNotify::ToConnectionState(uint8 InConnectionState)
```

AST · строки 111–125

```
113 Если (InConnectionState == 0)
115   Возвращает EConnectionState::Offline
117 Иначе
117   Если (InConnectionState == 1)
119     Возвращает EConnectionState::Online
121   Иначе
123     Возвращает EConnectionState::Invalid
```

<a id="sym-477839"></a>

## FDiscoveryNotify::FromConnectionState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 127 · function

```
uint8 FDiscoveryNotify::FromConnectionState(EConnectionState InConnectionState)
```

AST · строки 127–139

```
129 Выбор ветви — switch (InConnectionState)
131   Ветка EConnectionState::Offline
132     Возвращает 0
133   Ветка EConnectionState::Online
134     Возвращает 1
135   Ветка EConnectionState::Invalid
136   Ветка default
137     Возвращает MAX_uint8
```

<a id="sym-477840"></a>

## FDiscoveryRequest::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryRequest.cpp, строка 9 · function

```
TProtocolResult<FDiscoveryRequest> FDiscoveryRequest::Deserialize(const FDiscoveryPacket & InPacket)
```

AST с фрагментами · строки 9–26

```
11 Если (InPacket.GetMessageType() != FDiscoveryPacket::EMessageType::Request)
13   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid request arrived"));
15   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
18 Если (InPacket.GetPayload().Num() != PayloadSize)
20   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid number of bytes"));
22   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
25 Возвращает FDiscoveryRequest()
```

<a id="sym-477841"></a>

## FDiscoveryRequest::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryRequest.cpp, строка 28 · function

```
TProtocolResult<FDiscoveryPacket> FDiscoveryRequest::Serialize(const FDiscoveryRequest & InRequest)
```

AST · строки 28–31

```
30 Возвращает FDiscoveryPacket(FDiscoveryPacket::EMessageType::Request, TArray<uint8>())
```

<a id="sym-477842"></a>

## FDiscoveryResponse::FDiscoveryResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 8 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDiscoveryResponse::FDiscoveryResponse(FServerId InServerId,uint16 InControlPort,TArray<uint16> InSupportedVersions)
```

AST · строки 8–14

```
10 Инициализирует — : ServerId(MoveTemp(InServerId)) , ControlPort(InControlPort) , SupportedVersions(MoveTemp(InSupportedVersions))
13 Пустое тело функции.
```

<a id="sym-477843"></a>

## FDiscoveryResponse::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 17 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryResponse> FDiscoveryResponse::Deserialize(const FDiscoveryPacket & InPacket)
```

AST с фрагментами · строки 17–46

```
20 Если (InPacket.GetMessageType() != FDiscoveryPacket::EMessageType::Response)
22   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid request arrived"));
24   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
27 Объявляет — TConstArrayView<uint8> Payload = InPacket.GetPayload();
29 Если (Payload.Num() < MinPayloadSize)
31   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Invalid number of bytes"));
33   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
36 Объявляет — FServerId ServerId;
37 Вызывает FMemory::Memcpy(ServerId.GetData(), Payload.GetData(), ServerId.Num())
39 Объявляет — uint16 ControlPort = *reinterpret_cast<const uint16*>(Payload.GetData() + ServerId.Num());
41 Объявляет — TConstArrayView<uint8> SupportedVersionsBytes = Payload.RightChop(ServerId.Num() + sizeof(ControlPort));
42 Объявляет — TArray<uint16> SupportedVersions;
43 Вызывает SupportedVersions.Append((uint16*) SupportedVersionsBytes.GetData(), SupportedVersionsBytes.Num() / 2)
45 Возвращает FDiscoveryResponse(MoveTemp(ServerId), ControlPort, MoveTemp(SupportedVersions))
```

<a id="sym-477844"></a>

## FDiscoveryResponse::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 49 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FDiscoveryPacket> FDiscoveryResponse::Serialize(const FDiscoveryResponse & InResponse)
```

AST · строки 49–60

```
52 Объявляет — TArray<uint8> Payload;
53 Вызывает Payload.Reserve(InResponse.ServerId.Num() + sizeof(InResponse.ControlPort) + InResponse.SupportedVersions.Num() * sizeof(uint16))
55 Вызывает Payload.Append(InResponse.ServerId.GetData(), InResponse.ServerId.Num())
56 Вызывает Payload.Append((uint8*) &InResponse.ControlPort, sizeof(InResponse.ControlPort))
57 Вызывает Payload.Append((uint8*) InResponse.SupportedVersions.GetData(), InResponse.SupportedVersions.Num() * sizeof(uint16))
59 Возвращает FDiscoveryPacket(FDiscoveryPacket::EMessageType::Response, MoveTemp(Payload))
```

<a id="sym-477845"></a>

## FDiscoveryResponse::GetServerId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 63 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FDiscoveryResponse::FServerId & FDiscoveryResponse::GetServerId() const
```

Границы Ctags · строки 63–67

```
66 Возвращает ServerId
```

<a id="sym-477846"></a>

## FDiscoveryResponse::GetControlPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 70 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS uint16 FDiscoveryResponse::GetControlPort() const
```

AST · строки 70–74

```
73 Возвращает ControlPort
```

<a id="sym-477847"></a>

## FDiscoveryResponse::GetSupportedVersions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 77 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<uint16> & FDiscoveryResponse::GetSupportedVersions() const
```

Границы Ctags · строки 77–81

```
80 Возвращает SupportedVersions
```

<a id="sym-477848"></a>

## FExportCommunication::FExportCommunication

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 7 · function

```
FExportCommunication::FExportCommunication()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-477849"></a>

## FExportCommunication::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FExportCommunication::Init()
```

Возвращает результат Client.Init без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Client.Init()
```

<a id="sym-477850"></a>

## FExportCommunication::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 17 · function

```
TProtocolResult<void> FExportCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

AST · строки 17–20

```
19 Возвращает Client.Start(InServerIp + TEXT(":") + FString::FromInt(InServerPort))
```

<a id="sym-477851"></a>

## FExportCommunication::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 22 · function

```
TProtocolResult<void> FExportCommunication::Stop()
```

Возвращает результат Client.Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Client.Stop()
```

<a id="sym-477852"></a>

## FExportCommunication::IsRunning

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 27 · function

```
bool FExportCommunication::IsRunning() const
```

Возвращает результат Client.IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Client.IsRunning()
```

<a id="sym-477853"></a>

## FExportCommunication::SendRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 32 · function

```
TProtocolResult<void> FExportCommunication::SendRequest(FExportHeader InHeader,FExportRequest InRequest)
```

AST · строки 32–44

```
34 Объявляет — FExportRequestPacket Packet = { MoveTemp(InHeader) , MoveTemp(InRequest) };
35 Объявляет — FTcpClientWriter Writer(Client);
37 Объявляет — TProtocolResult<void> SerializeResult = FExportRequestPacket::Serialize(Packet, Writer);
38 Если (SerializeResult.IsError())
40   Возвращает SerializeResult.ClaimError()
43 Возвращает ResultOk
```

<a id="sym-477854"></a>

## FExportCommunication::ReceiveResponseHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 46 · function

```
TProtocolResult<FExportResponseHeader> FExportCommunication::ReceiveResponseHeader()
```

AST · строки 46–51

```
48 Объявляет — FTcpClientReader Reader(Client);
50 Возвращает FExportResponseHeader::Deserialize(Reader)
```

<a id="sym-477855"></a>

## FExportCommunication::ReceiveResponseData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 53 · function

```
TProtocolResult<TArray<uint8>> FExportCommunication::ReceiveResponseData(const uint64 InSize)
```

Возвращает результат Client.ReceiveMessage с аргументами InSize, InactivityTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Client.ReceiveMessage(InSize, InactivityTimeoutMs)
```

<a id="sym-477856"></a>

## FExportCommunication::ReceiveFileHash

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 58 · function

```
TProtocolResult<TStaticArray<uint8,16>> FExportCommunication::ReceiveFileHash()
```

AST · строки 58–63

```
60 Объявляет — FTcpClientReader Reader(Client);
62 Возвращает FExportResponse::DeserializeHash(Reader)
```

<a id="sym-477857"></a>

## FExportRequestPacket::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 65 · function

```
TProtocolResult<void> FExportRequestPacket::Serialize(const FExportRequestPacket & InRequestPacket,ITcpSocketWriter & InWriter)
```

AST · строки 65–71

```
67 Вызывает CPS_CHECK_VOID_RESULT(FExportHeader::Serialize(InRequestPacket.Header, InWriter))
68 Вызывает CPS_CHECK_VOID_RESULT(FExportRequest::Serialize(InRequestPacket.Request, InWriter))
70 Возвращает ResultOk
```

<a id="sym-477858"></a>

## FExportResponseHeader::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 73 · function

```
TProtocolResult<FExportResponseHeader> FExportResponseHeader::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 73–89

```
75 Объявляет — TProtocolResult<FExportHeader> HeaderResult = FExportHeader::Deserialize(InReader);
76 Если (HeaderResult.IsError())
78   Возвращает HeaderResult.ClaimError()
81 Объявляет — TProtocolResult<FExportResponse> ResponseResult = FExportResponse::Deserialize(InReader);
82 Если (ResponseResult.IsError())
84   Возвращает ResponseResult.ClaimError()
87 Объявляет — FExportResponseHeader ResponseHeader = { HeaderResult.ClaimResult(), ResponseResult.ClaimResult() };
88 Возвращает ResponseHeader
```

<a id="sym-477859"></a>

## FExportHeader::FExportHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 14 · function

```
FExportHeader::FExportHeader(uint16 InVersion,uint32 InTransactionId)
```

AST · строки 14–18

```
15 Инициализирует — : Version(InVersion) , TransactionId(InTransactionId)
17 Пустое тело функции.
```

<a id="sym-477860"></a>

## FExportHeader::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 21 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FExportHeader> FExportHeader::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 21–50

```
23 Объявляет — FExportHeader ExportHeader;
25 Объявляет — TProtocolResult<TArray<uint8>> HeaderResult = InReader.ReceiveMessage(Header.Num(), InactivityTimeoutMs);
26 Вызывает CPS_CHECK_RESULT_RET_ERROR(HeaderResult)
28 Объявляет — TArray<uint8> HeaderData = HeaderResult.ClaimResult();
30 Если (FMemory::Memcmp(HeaderData.GetData(), Header.GetData(), Header.Num()) != 0)
32   Возвращает FCaptureProtocolError(TEXT("Header doesn't match"))
35 Объявляет — TProtocolResult<TArray<uint8>> VersionResult = InReader.ReceiveMessage(sizeof(ExportHeader.Version), InactivityTimeoutMs);
36 Вызывает CPS_CHECK_RESULT_RET_ERROR(VersionResult)
38 Объявляет — TArray<uint8> VersionData = VersionResult.ClaimResult();
40 Записывает в ExportHeader.Version значение *reinterpret_cast<const uint16*>(VersionData.GetData())
42 Объявляет — TProtocolResult<TArray<uint8>> TransactionIdResult = InReader.ReceiveMessage(sizeof(ExportHeader.TransactionId), InactivityTimeoutMs);
43 Вызывает CPS_CHECK_RESULT_RET_ERROR(TransactionIdResult)
45 Объявляет — TArray<uint8> TransactionIdData = TransactionIdResult.ClaimResult();
47 Записывает в ExportHeader.TransactionId значение *reinterpret_cast<const uint32*>(TransactionIdData.GetData())
49 Возвращает ExportHeader
```

<a id="sym-477861"></a>

## FExportHeader::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 52 · function

```
TProtocolResult<void> FExportHeader::Serialize(const FExportHeader & InHeader,ITcpSocketWriter & InWriter)
```

AST · строки 52–63

```
54 Объявляет — uint16 Version = InHeader.GetVersion();
55 Объявляет — uint32 TransactionId = InHeader.GetTransactionId();
57 Объявляет — TArray<uint8> Data;
58 Вызывает Data.Append(Header.GetData(), Header.Num())
59 Вызывает Data.Append(reinterpret_cast<uint8*>(&Version), sizeof(Version))
60 Вызывает Data.Append(reinterpret_cast<uint8*>(&TransactionId), sizeof(TransactionId))
62 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-477862"></a>

## FExportHeader::GetVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 66 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint16 FExportHeader::GetVersion() const
```

AST · строки 66–69

```
68 Возвращает Version
```

<a id="sym-477863"></a>

## FExportHeader::GetTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 71 · function

```
uint32 FExportHeader::GetTransactionId() const
```

AST · строки 71–74

```
73 Возвращает TransactionId
```

<a id="sym-477864"></a>

## FExportTaskStopToken::FExportTaskStopToken

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 9 · function

```
FExportTaskStopToken::FExportTaskStopToken()
```

AST · строки 9–12

```
10 Инициализирует — : bCanceled(false)
11 Пустое тело функции.
```

<a id="sym-477865"></a>

## FExportTaskStopToken::Cancel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 14 · function

```
void FExportTaskStopToken::Cancel()
```

Передаёт управление bCanceled.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает bCanceled.store(true)
```

<a id="sym-477866"></a>

## FExportTaskStopToken::IsCanceled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 19 · function

```
bool FExportTaskStopToken::IsCanceled()
```

Возвращает результат bCanceled.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает bCanceled.load()
```

<a id="sym-477867"></a>

## FExportClient::FExportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 24 · function

```
FExportClient::FExportClient(FString InServerIp,const uint16 InExportPort)
```

AST · строки 24–32

```
25 Инициализирует — : ServerIp(MoveTemp(InServerIp)) , ServerPort(InExportPort) , Communication(MakeUnique<FExportCommunication>()) , ExportWorker(*this) , TransactionIdCounter(0)
31 Вызывает Thread.Reset(FRunnableThread::Create(&ExportWorker, TEXT("Queue Runner"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-477868"></a>

## FExportClient::~FExportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 36 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FExportClient::~FExportClient()
```

AST · строки 36–40

```
38 Вызывает Thread->Kill(true)
39 Вызывает Stop()
```

<a id="sym-477869"></a>

## FExportClient::ExportTakeFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 42 · function

```
FExportClient::FTaskId FExportClient::ExportTakeFiles(FString InTakeName,FTakeFileArray InTakeFileArray,TUniquePtr<FBaseStream> InStream)
```

AST · строки 42–54

```
44 Вызывает check(InStream)
45 Вызывает check(ServerPort != 0)
47 Объявляет — FExportTakeTask::FExportContexts ExportContexts;
48 Перебор — for (FTakeFile& File : InTakeFileArray)
50   Вызывает ExportContexts.Add({ InTakeName, MoveTemp(File) })
53 Возвращает StartExport(MoveTemp(ExportContexts), MoveTemp(InStream))
```

<a id="sym-477870"></a>

## FExportClient::ExportFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 56 · function

```
FExportClient::FTaskId FExportClient::ExportFiles(TMap<FString,FTakeFileArray> InTakesFilesMap,TUniquePtr<FBaseStream> InStream)
```

AST · строки 56–71

```
58 Вызывает check(InStream)
59 Вызывает check(ServerPort != 0)
61 Объявляет — FExportTakeTask::FExportContexts ExportContexts;
62 Перебор — for (TPair<FString, FTakeFileArray>& TakeFiles : InTakesFilesMap)
64   Перебор — for (FTakeFile& File : TakeFiles.Value)
66     Вызывает ExportContexts.Add({ TakeFiles.Key, MoveTemp(File) })
70 Возвращает StartExport(MoveTemp(ExportContexts), MoveTemp(InStream))
```

<a id="sym-477871"></a>

## FExportClient::AbortExport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 73 · function

```
void FExportClient::AbortExport(const FTaskId InTaskId)
```

AST · строки 73–86

```
75 Объявляет — TProtocolResult<TUniquePtr<FExportTakeTask>> RemovedTaskResult = ExportWorker.Remove(InTaskId);
76 Если (RemovedTaskResult.IsValid())
78   Объявляет — TUniquePtr<FExportTakeTask> RemovedTask = RemovedTaskResult.ClaimResult();
80   Вызывает RemovedTask->Stream->Done(FCaptureProtocolError(TEXT("Take aborted")))
82 Иначе
84   Операция — CurrentTaskStopToken.IsValid() ? CurrentTaskStopToken->Cancel() : void()
```

<a id="sym-477872"></a>

## FExportClient::AbortAllExports

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 88 · function

```
void FExportClient::AbortAllExports()
```

AST · строки 88–98

```
90 Объявляет — TArray<TUniquePtr<FExportTakeTask>> Tasks = ExportWorker.GetAndEmpty();
92 Перебор — for (const TUniquePtr<FExportTakeTask>& Task : Tasks)
94   Вызывает Task->Stream->Done(FCaptureProtocolError(TEXT("Take aborted")))
97 Операция — CurrentTaskStopToken.IsValid() ? CurrentTaskStopToken->Cancel() : void()
```

<a id="sym-477873"></a>

## FExportClient::StartExport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 100 · function

```
FExportClient::FTaskId FExportClient::StartExport(FExportTakeTask::FExportContexts InContexts,TUniquePtr<FBaseStream> InStream)
```

AST · строки 100–110

```
102 Объявляет — TUniquePtr<FExportTakeTask> ExportTakeTask = MakeUnique<FExportTakeTask>(MoveTemp(InContexts), MoveTemp(InStream));
105 Объявляет — FTaskId TaskIdToReturn = CurrentTaskId.fetch_add(1);
107 Вызывает ExportWorker.Add(TaskIdToReturn, MoveTemp(ExportTakeTask))
109 Возвращает TaskIdToReturn
```

<a id="sym-477874"></a>

## FExportClient::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 112 · function

```
TProtocolResult<void> FExportClient::Start()
```

AST · строки 112–121

```
114 Если (!Communication->IsRunning())
116   Вызывает CPS_CHECK_VOID_RESULT(Communication->Init())
117   Вызывает CPS_CHECK_VOID_RESULT(Communication->Start(ServerIp, ServerPort))
120 Возвращает ResultOk
```

<a id="sym-477875"></a>

## FExportClient::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 123 · function

```
TProtocolResult<void> FExportClient::Stop()
```

AST · строки 123–131

```
125 Если (Communication->IsRunning())
127   Вызывает CPS_CHECK_VOID_RESULT(Communication->Stop())
130 Возвращает ResultOk
```

<a id="sym-477876"></a>

## FExportClient::OnTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 133 · function

```
void FExportClient::OnTask(TUniquePtr<FExportTakeTask> InTask)
```

AST · строки 133–154

```
135 Объявляет — TProtocolResult<void> StartResult = Start();
136 Если (StartResult.IsError())
138   Вызывает InTask->Stream->Done(StartResult.ClaimError())
139   Завершает вызов без значения
142 Записывает в CurrentTaskStopToken значение MakeUnique<FExportTaskStopToken>()
144 Объявляет — bool bShouldKeepConnection = OnExportTask(MoveTemp(InTask));
146 Если (ExportWorker.IsEmpty() || CurrentTaskStopToken->IsCanceled() || !bShouldKeepConnection)
150   Записывает в CurrentTaskStopToken значение nullptr
152   Вызывает Stop()
```

<a id="sym-477877"></a>

## FExportClient::OnExportTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 156 · function

```
bool FExportClient::OnExportTask(TUniquePtr<FExportTakeTask> InTask)
```

AST · строки 156–185

```
158 Если (!Communication.IsValid())
160   Вызывает InTask->Stream->Done(FCaptureProtocolError(TEXT("Failed to start export")))
161   Возвращает false
165 Объявляет — TProtocolResult<TMap<uint32, TPair<FString, FTakeFile>>> SendResult = SendRequests(MoveTemp(InTask->ExportContexts));
166 Если (SendResult.IsError())
168   Вызывает InTask->Stream->Done(SendResult.ClaimError())
169   Возвращает false
172 Объявляет — TMap<uint32, TPair<FString, FTakeFile>> RequestToResponseData = SendResult.ClaimResult();
175 Объявляет — TProtocolResult<void> ReceiveResult = ReceiveResponses(MoveTemp(RequestToResponseData), *InTask->Stream);
176 Если (ReceiveResult.IsError())
178   Вызывает InTask->Stream->Done(ReceiveResult.ClaimError())
179   Возвращает false
182 Вызывает InTask->Stream->Done(ResultOk)
184 Возвращает true
```

<a id="sym-477878"></a>

## FExportClient::SendRequests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 187 · function

```
TProtocolResult<TMap<uint32,TPair<FString,FTakeFile>>> FExportClient::SendRequests(FExportTakeTask::FExportContexts InContexts)
```

AST · строки 187–214

```
189 Объявляет — TMap<uint32, TPair<FString, FTakeFile>> ResponseMap;
191 Перебор — for (FExportTakeTask::FExportContext& ExportContext : InContexts)
193   Если (CurrentTaskStopToken->IsCanceled())
195     Возвращает FCaptureProtocolError(TEXT("Take aborted"))
198   Объявляет — uint32 TransactionId = TransactionIdCounter++;
200   Объявляет — FExportHeader ExportHeader(CPS_VERSION, TransactionId);
201   Объявляет — FExportRequest ExportRequest(ExportContext.TakeName, ExportContext.File.FileName, ExportContext.File.Offset);
203   Объявляет — TProtocolResult<void> SendRequestResult = Communication->SendRequest(MoveTemp(ExportHeader), MoveTemp(ExportRequest));
205   Если (SendRequestResult.IsError())
207     Возвращает SendRequestResult.ClaimError()
210   Вызывает ResponseMap.Emplace(TransactionId, { ExportContext.TakeName, MoveTemp(ExportContext.File) })
213 Возвращает ResponseMap
```

<a id="sym-477879"></a>

## FExportClient::ReceiveResponses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 216 · function

```
TProtocolResult<void> FExportClient::ReceiveResponses(TMap<uint32,TPair<FString,FTakeFile>> InResponseMap,FBaseStream & InBaseStream)
```

AST · строки 216–298

```
219 Цикл с условием — while (!InResponseMap.IsEmpty())
221   Если (CurrentTaskStopToken->IsCanceled())
223     Возвращает FCaptureProtocolError(TEXT("Take aborted"))
226   Объявляет — TProtocolResult<FExportResponseHeader> ResponseHeaderResult = Communication->ReceiveResponseHeader();
228   Если (ResponseHeaderResult.IsError())
230     Возвращает ResponseHeaderResult.ClaimError()
233   Объявляет — FExportResponseHeader ResponseHeader = ResponseHeaderResult.ClaimResult();
235   Объявляет — uint32 ResponseTransactionId = ResponseHeader.Header.GetTransactionId();
236   Объявляет — FExportResponse::EStatus Status = ResponseHeader.Response.GetStatus();
238   Если (Status != FExportResponse::EStatus::Success)
240     Возвращает FCaptureProtocolError(TEXT("Server responded with error status"), static_cast<int32>(Status))
243   Объявляет — const TPair<FString, FTakeFile>& TakeFile = InResponseMap[ResponseTransactionId];
245   Объявляет — const FTakeFile& File = TakeFile.Value;
246   Если (!InBaseStream.StartFile(TakeFile.Key, File.FileName))
249     Возвращает FCaptureProtocolError(TEXT("Stream error"))
252   Объявляет — uint64 BytesLeft = File.Length;
254   Объявляет — constexpr uint32 MaxChunkSize = 64 * 1024;
256   Цикл с условием — while (BytesLeft != 0)
258     Если (CurrentTaskStopToken->IsCanceled())
260       Возвращает FCaptureProtocolError(TEXT("Take aborted"))
263     Объявляет — uint32 ChunkSize = BytesLeft > MaxChunkSize ? MaxChunkSize : BytesLeft;
265     Объявляет — TProtocolResult<TArray<uint8>> FileDataResult = Communication->ReceiveResponseData(ChunkSize);
267     Если (FileDataResult.IsError())
269       Возвращает FileDataResult.ClaimError()
272     Объявляет — TArray<uint8> FileData = FileDataResult.ClaimResult();
274     Если (!InBaseStream.ProcessData(TakeFile.Key, File.FileName, FileData))
277       Возвращает FCaptureProtocolError(TEXT("Stream error"))
280     Обновляет BytesLeft операцией -= с FileData.Num()
283   Объявляет — TProtocolResult<TStaticArray<uint8, 16>> FileHashResult = Communication->ReceiveFileHash();
284   Если (FileHashResult.IsError())
286     Возвращает FileHashResult.ClaimError()
289   Если (!InBaseStream.FinishFile(TakeFile.Key, File.FileName, FileHashResult.ClaimResult()))
291     Возвращает FCaptureProtocolError(TEXT("Stream error"))
294   Вызывает InResponseMap.Remove(ResponseTransactionId)
297 Возвращает ResultOk
```

<a id="sym-477880"></a>

## FExportTakeTask::FExportTakeTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 5 · function

```
FExportTakeTask::FExportTakeTask(FExportContexts InExportContexts,TUniquePtr<FBaseStream> InStream)
```

AST · строки 5–10

```
7 Инициализирует — : ExportContexts(MoveTemp(InExportContexts)) , Stream(MoveTemp(InStream))
9 Пустое тело функции.
```

<a id="sym-477881"></a>

## FExportQueue::FExportQueue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 12 · function

```
FExportQueue::FExportQueue()
```

AST · строки 12–14

```
13 Инициализирует — : Semaphore(0, MaxNumberOfElements)
13 Пустое тело функции.
```

<a id="sym-477882"></a>

## FExportQueue::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 17 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FExportQueue::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

AST · строки 17–32

```
20 Объявляет — FScopeLock Lock(&Mutex);
21 Если (Queue.Num() >= MaxNumberOfElements)
23   Возвращает FCaptureProtocolError(TEXT("Number of elements exceeded"))
26 Вызывает Queue.Add({ InTaskId, MoveTemp(InElement) })
29 Вызывает Semaphore.Release()
31 Возвращает ResultOk
```

<a id="sym-477883"></a>

## FExportQueue::Pop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 34 · function

```
TUniquePtr<FExportTakeTask> FExportQueue::Pop()
```

AST · строки 34–49

```
36 Цикл с условием — while (true)
38   Вызывает Semaphore.Acquire()
40   Объявляет — FScopeLock Lock(&Mutex);
41   Если (!Queue.IsEmpty())
43     Объявляет — TUniquePtr<FExportTakeTask> RemovedItem = MoveTemp(Queue[0].Value);
44     Вызывает Queue.RemoveAt(0)
46     Возвращает MoveTemp(RemovedItem)
```

<a id="sym-477884"></a>

## FExportQueue::Remove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 51 · function

```
TProtocolResult<TUniquePtr<FExportTakeTask>> FExportQueue::Remove(uint32 InTaskId)
```

AST · строки 51–73

```
53 Объявляет — int32 Index = 0;
55 Объявляет — FScopeLock Lock(&Mutex);
56 Цикл — for (; Index < Queue.Num(); ++Index)
58   Если (Queue[Index].Key == InTaskId)
60     Выходит из ближайшего цикла или switch — break;
64 Если (Index == Queue.Num())
66   Возвращает FCaptureProtocolError(TEXT("Element doesn't exist"))
69 Объявляет — TUniquePtr<FExportTakeTask> RemovedItem = MoveTemp(Queue[Index].Value);
70 Вызывает Queue.RemoveAt(Index)
72 Возвращает RemovedItem
```

<a id="sym-477885"></a>

## FExportQueue::IsEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 75 · function

```
bool FExportQueue::IsEmpty() const
```

AST · строки 75–79

```
77 Объявляет — FScopeLock Lock(&Mutex);
78 Возвращает Queue.IsEmpty()
```

<a id="sym-477886"></a>

## FExportQueue::GetAndEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 81 · function

```
TArray<TUniquePtr<FExportTakeTask>> FExportQueue::GetAndEmpty()
```

AST · строки 81–95

```
83 Объявляет — TArray<TUniquePtr<FExportTakeTask>> TaskArray;
85 Объявляет — FScopeLock Lock(&Mutex);
87 Перебор — for (TPair<uint32, TUniquePtr<FExportTakeTask>>& Task : Queue)
89   Вызывает TaskArray.Add(MoveTemp(Task.Value))
92 Вызывает Queue.Empty()
94 Возвращает TaskArray
```

<a id="sym-477887"></a>

## FExportWorker::FExportWorker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 97 · function

```
FExportWorker::FExportWorker(FExportTaskExecutor & InClient)
```

AST · строки 97–101

```
98 Инициализирует — : bRunning(true) , Client(InClient)
100 Пустое тело функции.
```

<a id="sym-477888"></a>

## FExportWorker::~FExportWorker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 103 · function

```
FExportWorker::~FExportWorker()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-477889"></a>

## FExportWorker::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 107 · function

```
TProtocolResult<void> FExportWorker::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

AST · строки 107–110

```
109 Возвращает Queue.Add(InTaskId, MoveTemp(InElement))
```

<a id="sym-477890"></a>

## FExportWorker::Remove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 112 · function

```
TProtocolResult<TUniquePtr<FExportTakeTask>> FExportWorker::Remove(uint32 InTaskId)
```

Возвращает результат Queue.Remove с аргументами InTaskId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Queue.Remove(InTaskId)
```

<a id="sym-477891"></a>

## FExportWorker::IsEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 117 · function

```
bool FExportWorker::IsEmpty() const
```

Возвращает результат Queue.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Queue.IsEmpty()
```

<a id="sym-477892"></a>

## FExportWorker::GetAndEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 122 · function

```
TArray<TUniquePtr<FExportTakeTask>> FExportWorker::GetAndEmpty()
```

Возвращает результат Queue.GetAndEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Queue.GetAndEmpty()
```

<a id="sym-477893"></a>

## FExportWorker::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 127 · function

```
uint32 FExportWorker::Run()
```

AST · строки 127–139

```
129 Цикл с условием — while (bRunning.load())
131   Объявляет — TUniquePtr<FExportTakeTask> Elem = Queue.Pop();
132   Если (Elem.IsValid())
134     Вызывает Client.OnTask(MoveTemp(Elem))
138 Возвращает 0
```

<a id="sym-477894"></a>

## FExportWorker::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 141 · function

```
void FExportWorker::Stop()
```

AST · строки 141–146

```
143 Вызывает bRunning.store(false)
145 Вызывает Queue.Add(0, nullptr)
```

<a id="sym-477895"></a>

## FExportRequest::FExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 12 · function

```
FExportRequest::FExportRequest(FString InTakeName,FString InFileName,uint64 InOffset)
```

AST · строки 12–17

```
13 Инициализирует — : TakeName(MoveTemp(InTakeName)) , FileName(MoveTemp(InFileName)) , Offset(InOffset)
16 Пустое тело функции.
```

<a id="sym-477896"></a>

## FExportRequest::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FExportRequest> FExportRequest::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 20–53

```
22 Объявляет — FExportRequest Request;
24 Объявляет — uint16 Length;
25 Объявляет — TProtocolResult<TArray<uint8>> TakeNameLengthResult = InReader.ReceiveMessage(sizeof(Length));
26 Вызывает CPS_CHECK_RESULT_RET_ERROR(TakeNameLengthResult)
27 Записывает в Length значение *reinterpret_cast<uint16*>(TakeNameLengthResult.ClaimResult().GetData())
29 Объявляет — TProtocolResult<TArray<uint8>> TakeNameResult = InReader.ReceiveMessage(Length);
30 Вызывает CPS_CHECK_RESULT_RET_ERROR(TakeNameResult)
32 Объявляет — TArray<uint8> TakeNameData = TakeNameResult.ClaimResult();
33 Записывает в Request.TakeName значение FString::ConstructFromPtrSize((const UTF8CHAR*) TakeNameData.GetData(), Length)
35 Объявляет — TProtocolResult<TArray<uint8>> FileNameLengthResult = InReader.ReceiveMessage(sizeof(Length));
36 Вызывает CPS_CHECK_RESULT_RET_ERROR(FileNameLengthResult)
37 Записывает в Length значение *reinterpret_cast<uint16*>(FileNameLengthResult.ClaimResult().GetData())
39 Объявляет — TProtocolResult<TArray<uint8>> FileNameResult = InReader.ReceiveMessage(Length);
40 Вызывает CPS_CHECK_RESULT_RET_ERROR(FileNameResult)
42 Объявляет — TArray<uint8> FileNameData = FileNameResult.ClaimResult();
43 Записывает в Request.FileName значение FString::ConstructFromPtrSize((const UTF8CHAR*) FileNameData.GetData(), Length)
45 Объявляет — TProtocolResult<TArray<uint8>> OffsetResult = InReader.ReceiveMessage(sizeof(Request.Offset));
46 Вызывает CPS_CHECK_RESULT_RET_ERROR(OffsetResult)
48 Объявляет — TArray<uint8> OffsetData = OffsetResult.ClaimResult();
50 Записывает в Request.Offset значение *reinterpret_cast<uint64*>(OffsetData.GetData())
52 Возвращает Request
```

<a id="sym-477897"></a>

## FExportRequest::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 55 · function

```
TProtocolResult<void> FExportRequest::Serialize(const FExportRequest & InRequest,ITcpSocketWriter & InWriter)
```

AST · строки 55–77

```
57 Объявляет — const FString& TakeName = InRequest.GetTakeName();
58 Объявляет — const FString& FileName = InRequest.GetFileName();
60 Объявляет — const uint64 Offset = InRequest.GetOffset();
62 Объявляет — TArray<uint8> Data;
64 Объявляет — auto TakeNameUTF8 = StringCast<UTF8CHAR>(*TakeName);
65 Объявляет — auto FileNameUTF8 = StringCast<UTF8CHAR>(*FileName);
67 Объявляет — const uint16 TakeNameLen = TakeNameUTF8.Length();
68 Объявляет — const uint16 FileNameLen = FileNameUTF8.Length();
70 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
71 Вызывает Data.Append(reinterpret_cast<const uint8*>(TakeNameUTF8.Get()), TakeNameLen)
72 Вызывает Data.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
73 Вызывает Data.Append(reinterpret_cast<const uint8*>(FileNameUTF8.Get()), FileNameLen)
74 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
76 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-477898"></a>

## FExportRequest::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 80 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FString & FExportRequest::GetTakeName() const
```

Границы Ctags · строки 80–83

```
82 Возвращает TakeName
```

<a id="sym-477899"></a>

## FExportRequest::GetFileName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 85 · function

```
const FString & FExportRequest::GetFileName() const
```

Границы Ctags · строки 85–88

```
87 Возвращает FileName
```

<a id="sym-477900"></a>

## FExportRequest::GetOffset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 90 · function

```
uint64 FExportRequest::GetOffset() const
```

AST · строки 90–93

```
92 Возвращает Offset
```

<a id="sym-477901"></a>

## FExportResponse::FExportResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 12 · function

```
FExportResponse::FExportResponse(EStatus InStatus,uint64 InLength)
```

AST · строки 12–16

```
13 Инициализирует — : Status(InStatus) , Length(InLength)
15 Пустое тело функции.
```

<a id="sym-477902"></a>

## FExportResponse::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<FExportResponse> FExportResponse::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 19–39

```
21 Объявляет — FExportResponse Response;
23 Объявляет — TProtocolResult<TArray<uint8>> StatusResult = InReader.ReceiveMessage(sizeof(Response.Status), InactivityTimeoutMs);
24 Вызывает CPS_CHECK_RESULT_RET_ERROR(StatusResult)
26 Записывает в Response.Status значение ToStatus(StatusResult.ClaimResult()[0])
28 Если (Response.Status == EStatus::Success)
30   Объявляет — TProtocolResult<TArray<uint8>> LengthResult = InReader.ReceiveMessage(sizeof(Response.Length), InactivityTimeoutMs);
31   Вызывает CPS_CHECK_RESULT_RET_ERROR(LengthResult)
33   Объявляет — TArray<uint8> LengthData = LengthResult.ClaimResult();
35   Записывает в Response.Length значение *reinterpret_cast<const uint64*>(LengthData.GetData())
38 Возвращает Response
```

<a id="sym-477903"></a>

## FExportResponse::DeserializeHash

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 41 · function

```
TProtocolResult<TStaticArray<uint8,16>> FExportResponse::DeserializeHash(ITcpSocketReader & InReader)
```

AST · строки 41–53

```
43 Объявляет — TStaticArray<uint8, 16> Hash(0);
45 Объявляет — TProtocolResult<TArray<uint8>> HashResult = InReader.ReceiveMessage(Hash.Num(), InactivityTimeoutMs);
46 Вызывает CPS_CHECK_RESULT_RET_ERROR(HashResult)
48 Объявляет — TArray<uint8> HashData = HashResult.ClaimResult();
50 Вызывает FMemory::Memcpy(Hash.GetData(), HashData.GetData(), Hash.Num())
52 Возвращает Hash
```

<a id="sym-477904"></a>

## FExportResponse::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 55 · function

```
TProtocolResult<void> FExportResponse::Serialize(const FExportResponse & InResponse,ITcpSocketWriter & InWriter)
```

AST · строки 55–69

```
57 Объявляет — uint8 Status = FromStatus(InResponse.GetStatus());
59 Объявляет — TArray<uint8> Data;
60 Вызывает Data.Append(reinterpret_cast<uint8*>(&Status), sizeof(Status))
62 Если (InResponse.GetStatus() == EStatus::Success)
64   Объявляет — uint64 Length = InResponse.GetLength();
65   Вызывает Data.Append(reinterpret_cast<uint8*>(&Length), sizeof(Length))
68 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-477905"></a>

## FExportResponse::SerializeHash

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 71 · function

```
TProtocolResult<void> FExportResponse::SerializeHash(const TStaticArray<uint8,16> & InHash,ITcpSocketWriter & InWriter)
```

AST · строки 71–78

```
73 Объявляет — TArray<uint8> Data;
75 Вызывает Data.Append(InHash.GetData(), InHash.Num())
77 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-477906"></a>

## FExportResponse::GetStatus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 81 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FExportResponse::EStatus FExportResponse::GetStatus() const
```

AST · строки 81–84

```
83 Возвращает Status
```

<a id="sym-477907"></a>

## FExportResponse::GetLength

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 86 · function

```
uint64 FExportResponse::GetLength() const
```

AST · строки 86–89

```
88 Возвращает Length
```

<a id="sym-477908"></a>

## FExportResponse::ToStatus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 91 · function

```
FExportResponse::EStatus FExportResponse::ToStatus(uint8 InStatus)
```

AST · строки 91–117

```
93 Если (InStatus == 0)
95   Возвращает EStatus::Success
97 Иначе
97   Если (InStatus == 1)
99     Возвращает EStatus::InvalidTakeName
101   Иначе
101     Если (InStatus == 2)
103       Возвращает EStatus::InvalidFileName
105     Иначе
105       Если (InStatus == 3)
107         Возвращает EStatus::InvalidOffset
109       Иначе
109         Если (InStatus == 4)
111           Возвращает EStatus::ServerError
113         Иначе
115           Возвращает EStatus::Reserved
```

<a id="sym-477909"></a>

## FExportResponse::FromStatus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 119 · function

```
uint8 FExportResponse::FromStatus(EStatus InStatus)
```

AST · строки 119–137

```
121 Выбор ветви — switch (InStatus)
123   Ветка EStatus::Success
124     Возвращает 0
125   Ветка EStatus::InvalidTakeName
126     Возвращает 1
127   Ветка EStatus::InvalidFileName
128     Возвращает 2
129   Ветка EStatus::InvalidOffset
130     Возвращает 3
131   Ветка EStatus::ServerError
132     Возвращает 4
133   Ветка EStatus::Reserved
134   Ветка default
135     Возвращает 255
```

<a id="sym-477910"></a>

## FMetaHumanCaptureProtocolStackModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/MetaHumanCaptureProtocolStack.cpp, строка 5 · function

```
void FMetaHumanCaptureProtocolStackModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-477911"></a>

## FMetaHumanCaptureProtocolStackModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/MetaHumanCaptureProtocolStack.cpp, строка 9 · function

```
void FMetaHumanCaptureProtocolStackModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-477912"></a>

## FMetaHumanCaptureProtocolStackModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/MetaHumanCaptureProtocolStack.h, строка 12 · prototype

```
void FMetaHumanCaptureProtocolStackModule::StartupModule()
```

[Разбор связанной реализации](symbols-0478.md#sym-477910)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-477913"></a>

## FMetaHumanCaptureProtocolStackModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/MetaHumanCaptureProtocolStack.h, строка 13 · prototype

```
void FMetaHumanCaptureProtocolStackModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0478.md#sym-477911)

<a id="sym-477914"></a>

## TMetaHumanControlJsonUtilitiesParseNumber::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseNumber,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseNumber.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseNumber::RunTest(const FString & InParameters)
```

AST · строки 11–31

```
13 Объявляет — FString KeyInteger = TEXT("KeyInteger");
14 Объявляет — int32 ValueInteger = 10;
15 Объявляет — FString KeyFloat = TEXT("KeyFloat");
16 Объявляет — float ValueFloat = 10.0;
18 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
19 Вызывает Object->SetNumberField(KeyInteger, ValueInteger)
20 Вызывает Object->SetNumberField(KeyFloat, ValueFloat)
22 Объявляет — int32 ParseValueInteger;
23 Вызывает TestTrue(TEXT("ParseNumber"), FJsonUtility::ParseNumber(Object, KeyInteger, ParseValueInteger).IsValid())
24 Вызывает TestEqual(TEXT("ParseNumber"), ParseValueInteger, ValueInteger)
26 Объявляет — float ParseValueFloat;
27 Вызывает TestTrue(TEXT("ParseNumber"), FJsonUtility::ParseNumber(Object, KeyFloat, ParseValueFloat).IsValid())
28 Вызывает TestEqual(TEXT("ParseNumber"), ParseValueFloat, ValueFloat)
30 Возвращает true
```

<a id="sym-477915"></a>

## TMetaHumanControlJsonUtilitiesParseNumberMissingField::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 34 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseNumberMissingField,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseNumber.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseNumberMissingField::RunTest(const FString & InParameters)
```

AST · строки 34–47

```
36 Объявляет — FString Key = TEXT("KeyInteger");
37 Объявляет — FString KeyInvalid = TEXT("KeyIntegerInvalid");
38 Объявляет — int32 Value = 10;
40 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
41 Вызывает Object->SetNumberField(Key, Value)
43 Объявляет — int32 ParseValue;
44 Вызывает TestTrue(TEXT("ParseNumber"), FJsonUtility::ParseNumber(Object, KeyInvalid, ParseValue).IsError())
46 Возвращает true
```

<a id="sym-477916"></a>

## TMetaHumanControlJsonUtilitiesParseString::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 50 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseString,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseString.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseString::RunTest(const FString & InParameters)
```

AST · строки 50–63

```
52 Объявляет — FString Key = TEXT("KeyString");
53 Объявляет — FString Value = TEXT("ValueString");
55 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
56 Вызывает Object->SetStringField(Key, Value)
58 Объявляет — FString ParseValue;
59 Вызывает TestTrue(TEXT("ParseString"), FJsonUtility::ParseString(Object, Key, ParseValue).IsValid())
60 Вызывает TestEqual(TEXT("ParseString"), ParseValue, Value)
62 Возвращает true
```

<a id="sym-477917"></a>

## TMetaHumanControlJsonUtilitiesParseStringMissingField::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 66 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseStringMissingField,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseString.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseStringMissingField::RunTest(const FString & InParameters)
```

AST · строки 66–79

```
68 Объявляет — FString Key = TEXT("KeyString");
69 Объявляет — FString KeyInvalid = TEXT("KeyStringInvalid");
70 Объявляет — FString Value = TEXT("ValueString");
72 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
73 Вызывает Object->SetStringField(Key, Value)
75 Объявляет — FString ParseValue;
76 Вызывает TestTrue(TEXT("ParseString"), FJsonUtility::ParseString(Object, KeyInvalid, ParseValue).IsError())
78 Возвращает true
```

<a id="sym-477918"></a>

## TMetaHumanControlJsonUtilitiesParseBool::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 82 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseBool,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseBool.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseBool::RunTest(const FString & InParameters)
```

AST · строки 82–95

```
84 Объявляет — FString Key = TEXT("KeyBool");
85 Объявляет — bool Value = true;
87 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
88 Вызывает Object->SetBoolField(Key, Value)
90 Объявляет — bool ParseValue;
91 Вызывает TestTrue(TEXT("ParseBool"), FJsonUtility::ParseBool(Object, Key, ParseValue).IsValid())
92 Вызывает TestEqual(TEXT("ParseBool"), ParseValue, Value)
94 Возвращает true
```

<a id="sym-477919"></a>

## TMetaHumanControlJsonUtilitiesParseBoolMissingField::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 98 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseBoolMissingField,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseString.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseBoolMissingField::RunTest(const FString & InParameters)
```

AST · строки 98–111

```
100 Объявляет — FString Key = TEXT("KeyBool");
101 Объявляет — FString KeyInvalid = TEXT("KeyInvalid");
102 Объявляет — bool Value = true;
104 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
105 Вызывает Object->SetBoolField(Key, Value)
107 Объявляет — bool ParseValue;
108 Вызывает TestTrue(TEXT("ParseBool"), FJsonUtility::ParseBool(Object, KeyInvalid, ParseValue).IsError())
110 Возвращает true
```

<a id="sym-477920"></a>

## TMetaHumanControlJsonUtilitiesParseObject::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 114 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseObject,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseObject.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseObject::RunTest(const FString & InParameters)
```

AST · строки 114–137

```
116 Объявляет — FString Key = TEXT("KeyObject");
117 Объявляет — TSharedPtr<FJsonObject> Value = MakeShared<FJsonObject>();
118 Вызывает Value->SetStringField(TEXT("Field"), TEXT("Value"))
120 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
121 Вызывает Object->SetObjectField(Key, Value)
123 Объявляет — const TSharedPtr<FJsonObject>* ParseValue;
124 Вызывает TestTrue(TEXT("ParseObject"), FJsonUtility::ParseObject(Object, Key, ParseValue).IsValid())
126 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : Value->Values)
128   Вызывает TestTrue(TEXT("ParseObject"), (*ParseValue)->HasField(Pair.Key))
130   Объявляет — TSharedPtr<FJsonValue> ParseFieldValue = (*ParseValue)->TryGetField(Pair.Key);
132   Вызывает TestNotNull(TEXT("ParseObject"), ParseFieldValue.Get())
133   Вызывает TestEqual(TEXT("ParseObject"), *Pair.Value, *ParseFieldValue)
136 Возвращает true
```

<a id="sym-477921"></a>

## TMetaHumanControlJsonUtilitiesParseObjectMissingField::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 140 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseObjectMissingField,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseObject.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseObjectMissingField::RunTest(const FString & InParameters)
```

AST · строки 140–154

```
142 Объявляет — FString Key = TEXT("KeyObject");
143 Объявляет — FString KeyInvalid = TEXT("KeyInvalid");
144 Объявляет — TSharedPtr<FJsonObject> Value = MakeShared<FJsonObject>();
145 Вызывает Value->SetStringField(TEXT("Field"), TEXT("Value"))
147 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
148 Вызывает Object->SetObjectField(Key, Value)
150 Объявляет — const TSharedPtr<FJsonObject>* ParseValue;
151 Вызывает TestTrue(TEXT("ParseObject"), FJsonUtility::ParseObject(Object, KeyInvalid, ParseValue).IsError())
153 Возвращает true
```

<a id="sym-477922"></a>

## TMetaHumanControlJsonUtilitiesParseArray::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 157 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseArray,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseArray.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseArray::RunTest(const FString & InParameters)
```

AST · строки 157–182

```
159 Объявляет — FString Key = TEXT("KeyArray");
161 Объявляет — constexpr uint32 MaxNumberOfElements = 10;
162 Объявляет — TArray<TSharedPtr<FJsonValue>> Value;
163 Вызывает Value.Reserve(MaxNumberOfElements)
165 Цикл — for (int32 ArrayValue = 0; ArrayValue < MaxNumberOfElements; ++ArrayValue)
167   Вызывает Value.Add(MakeShared<FJsonValueNumber>(ArrayValue))
170 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
171 Вызывает Object->SetArrayField(Key, Value)
173 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ParseValue;
174 Вызывает TestTrue(TEXT("ParseArray"), FJsonUtility::ParseArray(Object, Key, ParseValue).IsValid())
176 Цикл — for (int32 Index = 0; Index < MaxNumberOfElements; ++Index)
178   Вызывает TestEqual(TEXT("ParseArray"), Value[Index], (*ParseValue)[Index])
181 Возвращает true
```

<a id="sym-477923"></a>

## TMetaHumanControlJsonUtilitiesParseArrayMissingField::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 185 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesParseArrayMissingField,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.ParseArray.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesParseArrayMissingField::RunTest(const FString & InParameters)
```

AST · строки 185–206

```
187 Объявляет — FString Key = TEXT("KeyArray");
188 Объявляет — FString KeyInvalid = TEXT("KeyInvalid");
190 Объявляет — constexpr uint32 MaxNumberOfElements = 10;
191 Объявляет — TArray<TSharedPtr<FJsonValue>> Value;
192 Вызывает Value.Reserve(MaxNumberOfElements)
194 Цикл — for (int32 ArrayValue = 0; ArrayValue < MaxNumberOfElements; ++ArrayValue)
196   Вызывает Value.Add(MakeShared<FJsonValueNumber>(ArrayValue))
199 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
200 Вызывает Object->SetArrayField(Key, Value)
202 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ParseValue;
203 Вызывает TestTrue(TEXT("ParseArray"), FJsonUtility::ParseArray(Object, KeyInvalid, ParseValue).IsError())
205 Возвращает true
```

<a id="sym-477924"></a>

## TMetaHumanControlJsonUtilitiesCreateJsonFromData::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 209 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesCreateJsonFromData,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.CreateJsonFromData.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesCreateJsonFromData::RunTest(const FString & InParameters)
```

AST · строки 209–227

```
211 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(TEXT("{\"Hello\":\"World\",\"Time\":123123123}"));
213 Объявляет — TArray<uint8> Data(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
215 Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
216 Вызывает TestTrue(TEXT("CreateJsonFromData"), FJsonUtility::CreateJsonFromUTF8Data(Data, Json))
218 Объявляет — FString ValueStr;
219 Вызывает TestTrue(TEXT("CreateJsonFromData"), Json->TryGetStringField(TEXT("Hello"), ValueStr))
220 Вызывает TestEqual(TEXT("CreateJsonFromData"), TEXT("World"), ValueStr)
222 Объявляет — uint32 ValueInt;
223 Вызывает TestTrue(TEXT("CreateJsonFromData"), Json->TryGetNumberField(TEXT("Time"), ValueInt))
224 Вызывает TestEqual(TEXT("CreateJsonFromData"), 123123123, ValueInt)
226 Возвращает true
```

<a id="sym-477925"></a>

## TMetaHumanControlJsonUtilitiesCreateJsonFromDataFail::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesCreateJsonFromDataFail,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.CreateJsonFromData.Failure",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesCreateJsonFromDataFail::RunTest(const FString & InParameters)
```

AST · строки 230–240

```
232 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(TEXT("\"Hello\":\"World\",\"Time\":123123123"));
234 Объявляет — TArray<uint8> Data(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
236 Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
237 Вызывает TestFalse(TEXT("CreateJsonFromData"), FJsonUtility::CreateJsonFromUTF8Data(Data, Json))
239 Возвращает true
```

<a id="sym-477926"></a>

## TMetaHumanControlJsonUtilitiesCreateDataFromJson::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 243 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlJsonUtilitiesCreateDataFromJson,"MetaHumanCaptureProtocolStack.Control.ControlJsonUtilities.CreateDataFromJson.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlJsonUtilitiesCreateDataFromJson::RunTest(const FString & InParameters)
```

AST · строки 243–257

```
245 Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
246 Вызывает Json->SetStringField(TEXT("Hello"), TEXT("World"))
247 Вызывает Json->SetNumberField(TEXT("Time"), 123123123)
249 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(TEXT("{\"Hello\":\"World\",\"Time\":123123123}"));
250 Объявляет — TArray<uint8> ExpectedData(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
252 Объявляет — TArray<uint8> Data;
253 Вызывает TestTrue(TEXT("CreateDataFromJson"), FJsonUtility::CreateUTF8DataFromJson(Json, Data))
254 Вызывает TestEqual(TEXT("CreateDataFromJson"), Data, ExpectedData)
256 Возвращает true
```

<a id="sym-477927"></a>

## TMetaHumanControlMessageDeserializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 16–37

```
18 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"timestamp\":112233445566,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
20 Объявляет — TArray<uint8> Data;
21 Вызывает Data.Append(Payload)
23 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
24 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsValid())
26 Объявляет — FControlMessage Message = DeserializeResult.ClaimResult();
27 Вызывает TestEqual(TEXT("Deserialize"), Message.GetAddressPath(), TEXT("/session/start"))
28 Вызывает TestEqual(TEXT("Deserialize"), Message.GetSessionId(), TEXT("handshake"))
29 Вызывает TestEqual(TEXT("Deserialize"), Message.GetTransactionId(), (uint32) 123456789)
30 Вызывает TestEqual(TEXT("Deserialize"), Message.GetTimestamp(), (uint64) 112233445566)
31 Вызывает TestEqual(TEXT("Deserialize"), Message.GetType(), FControlMessage::EType::Request)
32 Вызывает TestNull(TEXT("Deserialize"), Message.GetBody().Get())
33 Вызывает TestTrue(TEXT("Deserialize"), Message.GetErrorName().IsEmpty())
34 Вызывает TestTrue(TEXT("Deserialize"), Message.GetErrorDescription().IsEmpty())
36 Возвращает true
```

<a id="sym-477928"></a>

## TMetaHumanControlMessageDeserializeTestInvalidPayload::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 40 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeTestInvalidPayload,"MetaHumanCaptureProtocolStack.Control.ControlMessage.DeserializeOne.InvalidPayload",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeTestInvalidPayload::RunTest(const FString & InParameters)
```

AST · строки 40–52

```
43 Объявляет — FString Payload = TEXT("Hello");
45 Объявляет — TArray<uint8> Data;
46 Вызывает Data.Append(Payload)
48 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
49 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsError())
51 Возвращает true
```

<a id="sym-477929"></a>

## TMetaHumanControlMessageDeserializeSessionIdMissingTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 55 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeSessionIdMissingTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Deserialize.SessionIdMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeSessionIdMissingTest::RunTest(const FString & InParameters)
```

AST · строки 55–66

```
57 Объявляет — FString Payload = TEXT("{\"transactionId\":123456789,\"timestamp\":112233445566,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
59 Объявляет — TArray<uint8> Data;
60 Вызывает Data.Append(Payload)
62 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
63 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsError())
65 Возвращает true
```

<a id="sym-477930"></a>

## TMetaHumanControlMessageDeserializeTransactionIdMissingTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 69 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeTransactionIdMissingTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Deserialize.TransactionIdMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeTransactionIdMissingTest::RunTest(const FString & InParameters)
```

AST · строки 69–80

```
71 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"timestamp\":112233445566,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
73 Объявляет — TArray<uint8> Data;
74 Вызывает Data.Append(Payload)
76 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
77 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsError())
79 Возвращает true
```

<a id="sym-477931"></a>

## TMetaHumanControlMessageDeserializeTimestampMissingTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeTimestampMissingTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Deserialize.TimestampMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeTimestampMissingTest::RunTest(const FString & InParameters)
```

AST · строки 83–94

```
85 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
87 Объявляет — TArray<uint8> Data;
88 Вызывает Data.Append(Payload)
90 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
91 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsError())
93 Возвращает true
```

<a id="sym-477932"></a>

## TMetaHumanControlMessageDeserializeTypeMissingTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 97 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeTypeMissingTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Deserialize.TypeMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeTypeMissingTest::RunTest(const FString & InParameters)
```

AST · строки 97–108

```
99 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"timestamp\":112233445566,\"addressPath\":\"/session/start\"}");
101 Объявляет — TArray<uint8> Data;
102 Вызывает Data.Append(Payload)
104 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
105 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsError())
107 Возвращает true
```

<a id="sym-477933"></a>

## TMetaHumanControlMessageDeserializeAddressPathMissingTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 111 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageDeserializeAddressPathMissingTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Deserialize.AddressPathMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageDeserializeAddressPathMissingTest::RunTest(const FString & InParameters)
```

AST · строки 111–122

```
113 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"timestamp\":112233445566,\"type\":\"request\"}");
115 Объявляет — TArray<uint8> Data;
116 Вызывает Data.Append(Payload)
118 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
119 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.IsError())
121 Возвращает true
```

<a id="sym-477934"></a>

## TMetaHumanControlMessageSerializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 125 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlMessageSerializeTest,"MetaHumanCaptureProtocolStack.Control.ControlMessage.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlMessageSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 125–149

```
127 Объявляет — FControlMessage Message(TEXT("/session/start"), FControlMessage::EType::Request, nullptr);
128 Вызывает Message.SetSessionId(TEXT("handshake"))
129 Вызывает Message.SetTransactionId(123456789)
130 Вызывает Message.SetTimestamp(112233445566)
132 Объявляет — TProtocolResult<FControlPacket> SerializeResult = FControlMessage::Serialize(Message);
133 Вызывает TestTrue(TEXT("Serialize"), SerializeResult.IsValid())
135 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(SerializeResult.ClaimResult());
136 Вызывает TestTrue(TEXT("Serialize"), DeserializeResult.IsValid())
138 Объявляет — FControlMessage DeserializedMessage = DeserializeResult.ClaimResult();
139 Вызывает TestEqual(TEXT("Serialize"), Message.GetAddressPath(), DeserializedMessage.GetAddressPath())
140 Вызывает TestEqual(TEXT("Serialize"), Message.GetSessionId(), DeserializedMessage.GetSessionId())
141 Вызывает TestEqual(TEXT("Serialize"), Message.GetTransactionId(), DeserializedMessage.GetTransactionId())
142 Вызывает TestEqual(TEXT("Serialize"), Message.GetTimestamp(), DeserializedMessage.GetTimestamp())
143 Вызывает TestEqual(TEXT("Serialize"), Message.GetType(), DeserializedMessage.GetType())
144 Вызывает TestEqual(TEXT("Serialize"), Message.GetBody(), DeserializedMessage.GetBody())
145 Вызывает TestEqual(TEXT("Serialize"), Message.GetErrorName(), DeserializedMessage.GetErrorName())
146 Вызывает TestEqual(TEXT("Serialize"), Message.GetErrorDescription(), DeserializedMessage.GetErrorDescription())
148 Возвращает true
```

<a id="sym-477935"></a>

## TMetaHumanControlPacketDeserializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlPacketDeserializeOneTest,"MetaHumanCaptureProtocolStack.Control.ControlPacket.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlPacketDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 16–56

```
19 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0'};
20 Объявляет — const uint16 Version = 1;
21 Объявляет — const FString Payload = TEXT("{\"Hello\": \"World\"}");
22 Объявляет — const uint32 Length = Payload.Len();
24 Объявляет — TArray<uint8> Packet;
25 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
26 Вызывает Packet.Append(Header)
27 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
28 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
29 Вызывает Packet.Append(Payload)
31 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
34 Объявляет — TProtocolResult<FControlPacketHeader> HeaderResult = FControlPacketHeader::Deserialize(DataProvider);
35 Вызывает TestTrue(TEXT("Header Deserialize"), HeaderResult.IsValid())
37 Объявляет — FControlPacketHeader ControlHeader = HeaderResult.ClaimResult();
38 Объявляет — TProtocolResult<FControlPacket> PacketProtocolResult = FControlPacket::Deserialize(ControlHeader, DataProvider);
39 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketProtocolResult.IsValid())
41 Объявляет — FControlPacket ControlPacket = PacketProtocolResult.ClaimResult();
42 Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetVersion(), Version)
43 Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetPayloadSize(), Length)
45 Объявляет — TArray<uint8> PayloadData = ControlPacket.GetPayload();
47 Объявляет — TSharedPtr<FJsonObject> JsonPayload;
48 Объявляет — bool Result = FJsonUtility::CreateJsonFromUTF8Data(PayloadData, JsonPayload);
49 Вызывает TestTrue(TEXT("Packet Deserialize"), Result)
51 Объявляет — FString Field;
52 Вызывает TestTrue(TEXT("Packet Deserialize"), JsonPayload->TryGetStringField(TEXT("Hello"), Field))
53 Вызывает TestEqual(TEXT("Packet Deserialize"), TEXT("World"), Field)
55 Возвращает true
```

<a id="sym-477936"></a>

## TMetaHumanControlPacketDeserializeOneTestInvalidHeader::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 59 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlPacketDeserializeOneTestInvalidHeader,"MetaHumanCaptureProtocolStack.Control.ControlPacket.DeserializeOne.InvalidHeader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlPacketDeserializeOneTestInvalidHeader::RunTest(const FString & InParameters)
```

AST · строки 59–81

```
62 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', '\0' };
63 Объявляет — const uint16 Version = 1;
64 Объявляет — const FString Payload = TEXT("{\"Hello\": \"World\"}");
65 Объявляет — const uint32 Length = Payload.Len();
67 Объявляет — TArray<uint8> Packet;
68 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
69 Вызывает Packet.Append(Header)
70 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
71 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
72 Вызывает Packet.Append(Payload)
74 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
77 Объявляет — TProtocolResult<FControlPacketHeader> HeaderResult = FControlPacketHeader::Deserialize(DataProvider);
78 Вызывает TestTrue(TEXT("Header Deserialize"), HeaderResult.IsError())
80 Возвращает true
```

<a id="sym-477937"></a>

## TMetaHumanControlPacketDeserializeMoreTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlPacketDeserializeMoreTest,"MetaHumanCaptureProtocolStack.Control.ControlPacket.DeserializeMore.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlPacketDeserializeMoreTest::RunTest(const FString & InParameters)
```

AST · строки 84–135

```
87 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
88 Объявляет — const uint16 Version = 1;
89 Объявляет — const FString Payload = TEXT("{\"Hello\": \"World\"}");
90 Объявляет — const uint32 Length = Payload.Len();
92 Объявляет — constexpr uint32 NumberOfPackets = 5;
94 Объявляет — TArray<uint8> Packet;
95 Цикл — for (int32 PacketIndex = 0; PacketIndex < NumberOfPackets; ++PacketIndex)
97   Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
98   Вызывает Packet.Append(Header)
99   Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
100   Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
101   Вызывает Packet.Append(Payload)
104 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
107 Объявляет — uint32 PacketsDeserialized = 0;
108 Цикл с условием — while (PacketsDeserialized != NumberOfPackets)
110   Объявляет — TProtocolResult<FControlPacketHeader> HeaderResult = FControlPacketHeader::Deserialize(DataProvider);
111   Вызывает TestTrue(TEXT("Header Deserialize"), HeaderResult.IsValid())
113   Объявляет — FControlPacketHeader ControlHeader = HeaderResult.ClaimResult();
114   Объявляет — TProtocolResult<FControlPacket> PacketProtocolResult = FControlPacket::Deserialize(ControlHeader, DataProvider);
115   Вызывает TestTrue(TEXT("Packet Deserialize"), PacketProtocolResult.IsValid())
117   Объявляет — FControlPacket ControlPacket = PacketProtocolResult.ClaimResult();
118   Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetVersion(), Version)
119   Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetPayloadSize(), Length)
121   Объявляет — TArray<uint8> PayloadData = ControlPacket.GetPayload();
123   Объявляет — TSharedPtr<FJsonObject> JsonPayload;
124   Объявляет — bool Result = FJsonUtility::CreateJsonFromUTF8Data(PayloadData, JsonPayload);
125   Вызывает TestTrue(TEXT("Packet Deserialize"), Result)
127   Объявляет — FString Field;
128   Вызывает TestTrue(TEXT("Packet Deserialize"), JsonPayload->TryGetStringField(TEXT("Hello"), Field))
129   Вызывает TestEqual(TEXT("Packet Deserialize"), TEXT("World"), Field)
131   Операция — ++PacketsDeserialized
134 Возвращает true
```

<a id="sym-477938"></a>

## TMetaHumanControlPacketSerializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 138 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlPacketSerializeOneTest,"MetaHumanCaptureProtocolStack.Control.ControlPacket.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlPacketSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 138–164

```
140 Объявляет — FDataSender DataReceiver;
143 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
144 Объявляет — const uint16 Version = 1;
145 Объявляет — const FString Payload = TEXT("{\"Hello\":\"World\"}");
146 Объявляет — const uint32 Length = Payload.Len();
148 Объявляет — TArray<uint8> PayloadData;
149 Вызывает PayloadData.Append(Payload)
151 Объявляет — TArray<uint8> Packet;
152 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
153 Вызывает Packet.Append(Header)
154 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
155 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
156 Вызывает Packet.Append(PayloadData)
158 Объявляет — FControlPacket ControlPacket(Version, MoveTemp(PayloadData));
160 Вызывает TestTrue(TEXT("Packet Serialize"), FControlPacket::Serialize(ControlPacket, DataReceiver).IsValid())
161 Вызывает TestEqual(TEXT("Packet Serialize"), Packet, DataReceiver.GetData())
163 Возвращает true
```

<a id="sym-477939"></a>

## TMetaHumanControlPacketSerializeOneTestFailed::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 167 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanControlPacketSerializeOneTestFailed,"MetaHumanCaptureProtocolStack.Control.ControlPacket.SerializeOne.Failure",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanControlPacketSerializeOneTestFailed::RunTest(const FString & InParameters)
```

AST · строки 167–192

```
169 Объявляет — FFailedDataSender DataReceiver;
172 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
173 Объявляет — const uint16 Version = 1;
174 Объявляет — const FString Payload = TEXT("{\"Hello\":\"World\"}");
175 Объявляет — const uint32 Length = Payload.Len();
177 Объявляет — TArray<uint8> PayloadData;
178 Вызывает PayloadData.Append(Payload)
180 Объявляет — TArray<uint8> Packet;
181 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
182 Вызывает Packet.Append(Header)
183 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
184 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
185 Вызывает Packet.Append(PayloadData)
187 Объявляет — FControlPacket ControlPacket(Version, MoveTemp(PayloadData));
189 Вызывает TestTrue(TEXT("Packet Serialize"), FControlPacket::Serialize(ControlPacket, DataReceiver).IsError())
191 Возвращает true
```

<a id="sym-477940"></a>

## TMetaHumanGetServerInformationTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 15 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetServerInformationTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.GetServerInformation.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetServerInformationTest::RunTest(const FString & InParameters)
```

AST · строки 15–23

```
17 Объявляет — FGetServerInformationRequest Request;
19 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GGetServerInformation)
20 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
22 Возвращает true
```

<a id="sym-477941"></a>

## TMetaHumanKeepAliveRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 26 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanKeepAliveRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.KeepAlive.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanKeepAliveRequestTest::RunTest(const FString & InParameters)
```

AST · строки 26–34

```
28 Объявляет — FKeepAliveRequest Request;
30 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GKeepAlive)
31 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
33 Возвращает true
```

<a id="sym-477942"></a>

## TMetaHumanStartSessionRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 37 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStartSessionRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.StartSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStartSessionRequestTest::RunTest(const FString & InParameters)
```

AST · строки 37–45

```
39 Объявляет — FStartSessionRequest Request;
41 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GStartSession)
42 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
44 Возвращает true
```

<a id="sym-477943"></a>

## TMetaHumanStopSessionRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 48 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStopSessionRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.StopSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStopSessionRequestTest::RunTest(const FString & InParameters)
```

AST · строки 48–56

```
50 Объявляет — FStopSessionRequest Request;
52 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GStopSession)
53 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
55 Возвращает true
```

<a id="sym-477944"></a>

## TMetaHumanSubscribeRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 59 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanSubscribeRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.Subscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanSubscribeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 59–67

```
61 Объявляет — FSubscribeRequest Request;
63 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GSubscribe)
64 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
66 Возвращает true
```

<a id="sym-477945"></a>

## TMetaHumanUnsubscribeRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanUnsubscribeRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.Unsubscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanUnsubscribeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 70–78

```
72 Объявляет — FUnsubscribeRequest Request;
74 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GUnsubscribe)
75 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
77 Возвращает true
```

<a id="sym-477946"></a>

## TMetaHumanGetStateRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 81 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetStateRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.GetState.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetStateRequestTest::RunTest(const FString & InParameters)
```

AST · строки 81–89

```
83 Объявляет — FGetStateRequest Request;
85 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GGetState)
86 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
88 Возвращает true
```

<a id="sym-477947"></a>

## TMetaHumanStartRecordingTakeRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStartRecordingTakeRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.StartRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStartRecordingTakeRequestTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 92–123

```
94 Объявляет — FString String = TEXT("{\
        \"slateName\": \"Slate\",\
        \"takeNumber\": 0,\
        \"subject\": \"Subject\",\
        \"scenario\": \"Scenario\",\
        \"tags\": [\"Tag1\", \"Tag2\", \"Tag3\"]\
    }");
102 Вызывает String.ConvertTabsToSpacesInline(2)
103 Вызывает String.RemoveSpacesInline()
105 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(*String);
107 Объявляет — FString SlateName = TEXT("Slate");
108 Объявляет — FString Subject = TEXT("Subject");
109 Объявляет — FString Scenario = TEXT("Scenario");
110 Объявляет — TArray<FString> Tags = { TEXT("Tag1"), TEXT("Tag2"), TEXT("Tag3") };
112 Объявляет — FStartRecordingTakeRequest Request(SlateName, 0, Subject, Scenario, Tags);
114 Объявляет — TArray<uint8> Body;
115 Вызывает TestTrue(TEXT("CreateDataFromJson"), FJsonUtility::CreateUTF8DataFromJson(Request.GetBody(), Body))
117 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GStartRecordingTake)
119 Объявляет — TArray<uint8> BodyExpected(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
120 Вызывает TestEqual(TEXT("GetBody"), Body, BodyExpected)
122 Возвращает true
```

<a id="sym-477948"></a>

## TMetaHumanStopRecordingTakeRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 126 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStopRecordingTakeRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.StopRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStopRecordingTakeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 126–134

```
128 Объявляет — FStopRecordingTakeRequest Request;
130 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GStopRecordingTake)
131 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
133 Возвращает true
```

<a id="sym-477949"></a>

## TMetaHumanAbortRecordingTakeRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 137 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanAbortRecordingTakeRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.AbortRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanAbortRecordingTakeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 137–145

```
139 Объявляет — FAbortRecordingTakeRequest Request;
141 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GAbortRecordingTake)
142 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
144 Возвращает true
```

<a id="sym-477950"></a>

## TMetaHumanGetTakeListRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 148 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetTakeListRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.GetTakeList.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetTakeListRequestTest::RunTest(const FString & InParameters)
```

AST · строки 148–156

```
150 Объявляет — FGetTakeListRequest Request;
152 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GGetTakeList)
153 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
155 Возвращает true
```

<a id="sym-477951"></a>

## TMetaHumanGetTakeMetadataRequestTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 159 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetTakeMetadataRequestTest,"MetaHumanCaptureProtocolStack.Control.ControlRequest.GetTakeMetadata.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetTakeMetadataRequestTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 159–182

```
161 Объявляет — FString String = TEXT("{\
        \"names\": [\"TakeName1\", \"TakeName2\", \"TakeName3\"]\
    }");
165 Вызывает String.ConvertTabsToSpacesInline(2)
166 Вызывает String.RemoveSpacesInline()
168 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(*String);
170 Объявляет — TArray<FString> Takes = { TEXT("TakeName1"), TEXT("TakeName2"), TEXT("TakeName3") };
171 Объявляет — FGetTakeMetadataRequest Request(Takes);
173 Объявляет — TArray<uint8> Body;
174 Вызывает TestTrue(TEXT("CreateDataFromJson"), FJsonUtility::CreateUTF8DataFromJson(Request.GetBody(), Body))
176 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), UE::CPS::AddressPaths::GGetTakeMetadata)
178 Объявляет — TArray<uint8> BodyExpected(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
179 Вызывает TestEqual(TEXT("GetBody"), Body, BodyExpected)
181 Возвращает true
```

<a id="sym-477952"></a>

## TMetaHumanKeepAliveResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanKeepAliveResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.KeepAlive.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanKeepAliveResponseTest::RunTest(const FString & InParameters)
```

AST · строки 16–26

```
18 Объявляет — TSharedPtr<FJsonObject> Body;
20 Объявляет — FKeepAliveResponse Response;
22 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GKeepAlive)
23 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
25 Возвращает true
```

<a id="sym-477953"></a>

## TMetaHumanStartSessionResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 29 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStartSessionResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.StartSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStartSessionResponseTest::RunTest(const FString & InParameters)
```

AST · строки 29–42

```
31 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
32 Вызывает Body->SetStringField(UE::CPS::Properties::GSessionId, TEXT("SessionId"))
34 Объявляет — FStartSessionResponse Response;
36 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GStartSession)
37 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
39 Вызывает TestEqual(TEXT("Parse"), Response.GetSessionId(), TEXT("SessionId"))
41 Возвращает true
```

<a id="sym-477954"></a>

## TMetaHumanStopSessionResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 45 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStopSessionResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.StopSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStopSessionResponseTest::RunTest(const FString & InParameters)
```

AST · строки 45–55

```
47 Объявляет — TSharedPtr<FJsonObject> Body;
49 Объявляет — FStopSessionResponse Response;
51 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GStopSession)
52 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
54 Возвращает true
```

<a id="sym-477955"></a>

## TMetaHumanGetServerInformationResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 58 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetServerInformationResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.GetServerInformation.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetServerInformationResponseTest::RunTest(const FString & InParameters)
```

AST · строки 58–85

```
60 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
61 Вызывает Body->SetStringField(UE::CPS::Properties::GId, TEXT("Id"))
62 Вызывает Body->SetStringField(UE::CPS::Properties::GName, TEXT("Name"))
63 Вызывает Body->SetStringField(UE::CPS::Properties::GModel, TEXT("Model"))
64 Вызывает Body->SetStringField(UE::CPS::Properties::GPlatformName, TEXT("PlatformName"))
65 Вызывает Body->SetStringField(UE::CPS::Properties::GPlatformVersion, TEXT("PlatformVersion"))
66 Вызывает Body->SetStringField(UE::CPS::Properties::GSoftwareName, TEXT("SoftwareName"))
67 Вызывает Body->SetStringField(UE::CPS::Properties::GSoftwareVersion, TEXT("SoftwareVersion"))
68 Вызывает Body->SetNumberField(UE::CPS::Properties::GExportPort, 12345)
70 Объявляет — FGetServerInformationResponse Response;
72 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GGetServerInformation)
73 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
75 Вызывает TestEqual(TEXT("Parse"), Response.GetId(), TEXT("Id"))
76 Вызывает TestEqual(TEXT("Parse"), Response.GetName(), TEXT("Name"))
77 Вызывает TestEqual(TEXT("Parse"), Response.GetModel(), TEXT("Model"))
78 Вызывает TestEqual(TEXT("Parse"), Response.GetPlatformName(), TEXT("PlatformName"))
79 Вызывает TestEqual(TEXT("Parse"), Response.GetPlatformVersion(), TEXT("PlatformVersion"))
80 Вызывает TestEqual(TEXT("Parse"), Response.GetSoftwareName(), TEXT("SoftwareName"))
81 Вызывает TestEqual(TEXT("Parse"), Response.GetSoftwareVersion(), TEXT("SoftwareVersion"))
82 Вызывает TestEqual(TEXT("Parse"), Response.GetExportPort(), 12345)
84 Возвращает true
```

<a id="sym-477956"></a>

## TMetaHumanSubscribeResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 88 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanSubscribeResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.Subscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanSubscribeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 88–98

```
90 Объявляет — TSharedPtr<FJsonObject> Body;
92 Объявляет — FSubscribeResponse Response;
94 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GSubscribe)
95 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
97 Возвращает true
```

<a id="sym-477957"></a>

## TMetaHumanUnsubscribeResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 101 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanUnsubscribeResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.Unsubscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanUnsubscribeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 101–111

```
103 Объявляет — TSharedPtr<FJsonObject> Body;
105 Объявляет — FUnsubscribeResponse Response;
107 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GUnsubscribe)
108 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
110 Возвращает true
```

<a id="sym-477958"></a>

## TMetaHumanGetStateResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 114 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetStateResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.GetState.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetStateResponseTest::RunTest(const FString & InParameters)
```

AST · строки 114–140

```
116 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
117 Вызывает Body->SetBoolField(UE::CPS::Properties::GIsRecording, true)
119 Объявляет — TSharedPtr<FJsonObject> IOSSpecific = MakeShared<FJsonObject>();
120 Вызывает IOSSpecific->SetNumberField(UE::CPS::Properties::GTotalCapacity, 100)
121 Вызывает IOSSpecific->SetNumberField(UE::CPS::Properties::GRemainingCapacity, 100)
122 Вызывает IOSSpecific->SetNumberField(UE::CPS::Properties::GBatteryLevel, 100.0)
123 Вызывает IOSSpecific->SetStringField(UE::CPS::Properties::GThermalState, UE::CPS::Properties::GNominal)
125 Вызывает Body->SetObjectField(UE::CPS::Properties::GPlatformState, IOSSpecific)
127 Объявляет — FGetStateResponse Response;
129 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GGetState)
130 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
132 Вызывает TestEqual(TEXT("Parse"), Response.IsRecording(), true)
134 Объявляет — FJsonValueObject PlatformStateObj(Response.GetPlatformState());
135 Объявляет — FJsonValueObject IOSSpecificObj(IOSSpecific);
137 Вызывает TestTrue(TEXT("Parse"), FJsonValue::CompareEqual(PlatformStateObj, IOSSpecificObj))
139 Возвращает true
```

<a id="sym-477959"></a>

## TMetaHumanStartRecordingTakeResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 143 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStartRecordingTakeResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.StartRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStartRecordingTakeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 143–153

```
145 Объявляет — TSharedPtr<FJsonObject> Body;
147 Объявляет — FStartRecordingTakeResponse Response;
149 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GStartRecordingTake)
150 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
152 Возвращает true
```

<a id="sym-477960"></a>

## TMetaHumanStopRecordingTakeResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 156 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanStopRecordingTakeResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.StopRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanStopRecordingTakeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 156–169

```
158 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
159 Вызывает Body->SetStringField(UE::CPS::Properties::GName, TEXT("TakeName"))
161 Объявляет — FStopRecordingTakeResponse Response;
163 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GStopRecordingTake)
164 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
166 Вызывает TestEqual(TEXT("Parse"), Response.GetTakeName(), TEXT("TakeName"))
168 Возвращает true
```

<a id="sym-477961"></a>

## TMetaHumanAbortRecordingTakeResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 172 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanAbortRecordingTakeResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.AbortRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanAbortRecordingTakeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 172–182

```
174 Объявляет — TSharedPtr<FJsonObject> Body;
176 Объявляет — FAbortRecordingTakeResponse Response;
178 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GAbortRecordingTake)
179 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
181 Возвращает true
```

<a id="sym-477962"></a>

## TMetaHumanGetTakeListResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 185 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetTakeListResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.GetTakeList.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetTakeListResponseTest::RunTest(const FString & InParameters)
```

AST · строки 185–208

```
187 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
189 Объявляет — TArray<TSharedPtr<FJsonValue>> NamesJson = { MakeShared<FJsonValueString>(TEXT("Name1")), MakeShared<FJsonValueString>(TEXT("Name2")), MakeShared<FJsonValueString>(TEXT("Name3")), };
195 Вызывает Body->SetArrayField(UE::CPS::Properties::GNames, NamesJson)
197 Объявляет — FGetTakeListResponse Response;
199 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GGetTakeList)
200 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
202 Объявляет — const TArray<FString>& Names = Response.GetNames();
203 Вызывает TestEqual(TEXT("Parse"), Names[0], TEXT("Name1"))
204 Вызывает TestEqual(TEXT("Parse"), Names[1], TEXT("Name2"))
205 Вызывает TestEqual(TEXT("Parse"), Names[2], TEXT("Name3"))
207 Возвращает true
```

<a id="sym-477963"></a>

## TMetaHumanGetTakeMetadataResponseTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 211 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanGetTakeMetadataResponseTest,"MetaHumanCaptureProtocolStack.Control.ControlResponse.GetTakeMetadata.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanGetTakeMetadataResponseTest::RunTest(const FString & InParameters)
```

AST · строки 211–313

```
214 Объявляет — FString Date = FDateTime::Now().ToIso8601();
215 Объявляет — TSharedPtr<FJsonObject> TakeJson = MakeShared<FJsonObject>();
216 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GName, TEXT("Name"))
217 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GSlateName, TEXT("Slate"))
218 Вызывает TakeJson->SetNumberField(UE::CPS::Properties::GTakeNumber, 0)
219 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GDateTime, Date)
220 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GAppVersion, TEXT("AppVersion"))
221 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GModel, TEXT("Model"))
222 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GSubject, TEXT("Subject"))
223 Вызывает TakeJson->SetStringField(UE::CPS::Properties::GScenario, TEXT("Scenario"))
225 Объявляет — TArray<TSharedPtr<FJsonValue>> TagsJson = { MakeShared<FJsonValueString>(TEXT("Tag1")), MakeShared<FJsonValueString>(TEXT("Tag2")), MakeShared<FJsonValueString>(TEXT("Tag3")), };
231 Вызывает TakeJson->SetArrayField(UE::CPS::Properties::GTags, TagsJson)
233 Объявляет — TSharedPtr<FJsonObject> FileJson1 = MakeShared<FJsonObject>();
234 Вызывает FileJson1->SetStringField(UE::CPS::Properties::GName, TEXT("File1"))
235 Вызывает FileJson1->SetNumberField(UE::CPS::Properties::GLength, 1024)
237 Объявляет — TSharedPtr<FJsonObject> FileJson2 = MakeShared<FJsonObject>();
238 Вызывает FileJson2->SetStringField(UE::CPS::Properties::GName, TEXT("File2"))
239 Вызывает FileJson2->SetNumberField(UE::CPS::Properties::GLength, 1024)
241 Объявляет — TSharedPtr<FJsonObject> FileJson3 = MakeShared<FJsonObject>();
242 Вызывает FileJson3->SetStringField(UE::CPS::Properties::GName, TEXT("File3"))
243 Вызывает FileJson3->SetNumberField(UE::CPS::Properties::GLength, 1024)
245 Объявляет — TArray<TSharedPtr<FJsonValue>> FilesJson = { MakeShared<FJsonValueObject>(FileJson1), MakeShared<FJsonValueObject>(FileJson2), MakeShared<FJsonValueObject>(FileJson3) };
251 Вызывает TakeJson->SetArrayField(UE::CPS::Properties::GFiles, FilesJson)
253 Объявляет — TSharedPtr<FJsonObject> VideoMetadataJson = MakeShared<FJsonObject>();
254 Вызывает VideoMetadataJson->SetNumberField(UE::CPS::Properties::GFrames, 600)
255 Вызывает VideoMetadataJson->SetNumberField(UE::CPS::Properties::GFrameRate, 60)
256 Вызывает VideoMetadataJson->SetNumberField(UE::CPS::Properties::GHeight, 1024)
257 Вызывает VideoMetadataJson->SetNumberField(UE::CPS::Properties::GWidth, 1024)
259 Вызывает TakeJson->SetObjectField(UE::CPS::Properties::GVideo, VideoMetadataJson)
261 Объявляет — TSharedPtr<FJsonObject> AudioMetadataJson = MakeShared<FJsonObject>();
262 Вызывает AudioMetadataJson->SetNumberField(UE::CPS::Properties::GChannels, 2)
263 Вызывает AudioMetadataJson->SetNumberField(UE::CPS::Properties::GSampleRate, 44100)
264 Вызывает AudioMetadataJson->SetNumberField(UE::CPS::Properties::GBitsPerChannel, 8)
266 Вызывает TakeJson->SetObjectField(UE::CPS::Properties::GAudio, AudioMetadataJson)
268 Объявляет — TArray<TSharedPtr<FJsonValue>> TakesJson = { MakeShared<FJsonValueObject>(TakeJson) };
272 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
273 Вызывает Body->SetArrayField(UE::CPS::Properties::GTakes, TakesJson)
275 Объявляет — FGetTakeMetadataResponse Response;
277 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), UE::CPS::AddressPaths::GGetTakeMetadata)
278 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).IsValid())
280 Объявляет — const TArray<FGetTakeMetadataResponse::FTakeObject>& Takes = Response.GetTakes();
281 Объявляет — const FGetTakeMetadataResponse::FTakeObject& Take = Takes[0];
283 Вызывает TestEqual(TEXT("Parse"), Take.Name, TEXT("Name"))
284 Вызывает TestEqual(TEXT("Parse"), Take.Slate, TEXT("Slate"))
285 Вызывает TestEqual(TEXT("Parse"), Take.TakeNumber, (uint16) 0)
286 Вызывает TestEqual(TEXT("Parse"), Take.DateTime, Date)
287 Вызывает TestEqual(TEXT("Parse"), Take.AppVersion, TEXT("AppVersion"))
288 Вызывает TestEqual(TEXT("Parse"), Take.Model, TEXT("Model"))
289 Вызывает TestEqual(TEXT("Parse"), Take.Subject, TEXT("Subject"))
290 Вызывает TestEqual(TEXT("Parse"), Take.Scenario, TEXT("Scenario"))
292 Вызывает TestEqual(TEXT("Parse"), Take.Tags[0], TEXT("Tag1"))
293 Вызывает TestEqual(TEXT("Parse"), Take.Tags[1], TEXT("Tag2"))
294 Вызывает TestEqual(TEXT("Parse"), Take.Tags[2], TEXT("Tag3"))
296 Вызывает TestEqual(TEXT("Parse"), Take.Files[0].Name, TEXT("File1"))
297 Вызывает TestEqual(TEXT("Parse"), Take.Files[0].Length, (uint64) 1024)
298 Вызывает TestEqual(TEXT("Parse"), Take.Files[1].Name, TEXT("File2"))
299 Вызывает TestEqual(TEXT("Parse"), Take.Files[1].Length, (uint64) 1024)
300 Вызывает TestEqual(TEXT("Parse"), Take.Files[2].Name, TEXT("File3"))
301 Вызывает TestEqual(TEXT("Parse"), Take.Files[2].Length, (uint64) 1024)
303 Вызывает TestEqual(TEXT("Parse"), Take.Video.Frames, (uint64) 600)
304 Вызывает TestEqual(TEXT("Parse"), Take.Video.FrameRate, (uint16) 60)
305 Вызывает TestEqual(TEXT("Parse"), Take.Video.Height, (uint32) 1024)
306 Вызывает TestEqual(TEXT("Parse"), Take.Video.Width, (uint32) 1024)
308 Вызывает TestEqual(TEXT("Parse"), Take.Audio.Channels, (uint8) 2)
309 Вызывает TestEqual(TEXT("Parse"), Take.Audio.SampleRate, (uint32) 44100)
310 Вызывает TestEqual(TEXT("Parse"), Take.Audio.BitsPerChannel, (uint8) 8)
312 Возвращает true
```

<a id="sym-477964"></a>

## TMetaHumanSessionStoppedUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 15 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanSessionStoppedUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.SessionStopped.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanSessionStoppedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 15–25

```
17 Объявляет — TSharedPtr<FJsonObject> Body;
19 Объявляет — FSessionStopped Update;
21 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GSessionStopped)
22 Вызывает TestTrue(TEXT("Parse"), Update.Parse(Body).IsValid())
24 Возвращает true
```

<a id="sym-477965"></a>

## TMetaHumanTakeAddedUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 28 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanTakeAddedUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.TakeAdded.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanTakeAddedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 28–42

```
30 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
31 Вызывает Body->SetStringField(UE::CPS::Properties::GName, TEXT("TakeName"))
33 Объявляет — FTakeAddedUpdate Update;
35 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GTakeAdded)
37 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
38 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
39 Вызывает TestEqual(TEXT("Parse"), Update.GetTakeName(), TEXT("TakeName"))
41 Возвращает true
```

<a id="sym-477966"></a>

## TMetaHumanTakeRemovedUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 45 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanTakeRemovedUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.TakeRemoved.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanTakeRemovedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 45–59

```
47 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
48 Вызывает Body->SetStringField(UE::CPS::Properties::GName, TEXT("TakeName"))
50 Объявляет — FTakeRemovedUpdate Update;
52 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GTakeRemoved)
54 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
55 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
56 Вызывает TestEqual(TEXT("Parse"), Update.GetTakeName(), TEXT("TakeName"))
58 Возвращает true
```

<a id="sym-477967"></a>

## TMetaHumanTakeUpdatedUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 62 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanTakeUpdatedUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.TakeUpdated.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanTakeUpdatedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 62–76

```
64 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
65 Вызывает Body->SetStringField(UE::CPS::Properties::GName, TEXT("TakeName"))
67 Объявляет — FTakeUpdatedUpdate Update;
69 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GTakeUpdated)
71 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
72 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
73 Вызывает TestEqual(TEXT("Parse"), Update.GetTakeName(), TEXT("TakeName"))
75 Возвращает true
```

<a id="sym-477968"></a>

## TMetaHumanRecordingStatusUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 79 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanRecordingStatusUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.RecordingStatus.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanRecordingStatusUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 79–93

```
81 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
82 Вызывает Body->SetBoolField(UE::CPS::Properties::GIsRecording, true)
84 Объявляет — FRecordingStatusUpdate Update;
86 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GRecordingStatus)
88 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
89 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
90 Вызывает TestEqual(TEXT("Parse"), Update.IsRecording(), true)
92 Возвращает true
```

<a id="sym-477969"></a>

## TMetaHumanDiskCapacityUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 96 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiskCapacityUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.DiskCapacity.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiskCapacityUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 96–112

```
98 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
99 Вызывает Body->SetNumberField(UE::CPS::Properties::GTotal, 1024)
100 Вызывает Body->SetNumberField(UE::CPS::Properties::GRemaining, 512)
102 Объявляет — FDiskCapacityUpdate Update;
104 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GDiskCapacity)
106 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
107 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
108 Вызывает TestEqual(TEXT("Parse"), Update.GetTotal(), (uint64)1024)
109 Вызывает TestEqual(TEXT("Parse"), Update.GetRemaining(), (uint64)512)
111 Возвращает true
```

<a id="sym-477970"></a>

## TMetaHumanBatteryPercentageUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 115 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanBatteryPercentageUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.BatteryPercentage.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanBatteryPercentageUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 115–129

```
117 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
118 Вызывает Body->SetNumberField(UE::CPS::Properties::GLevel, 100.0)
120 Объявляет — FBatteryPercentageUpdate Update;
122 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GBattery)
124 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
125 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
126 Вызывает TestEqual(TEXT("Parse"), Update.GetLevel(), (float) 100.0)
128 Возвращает true
```

<a id="sym-477971"></a>

## TMetaHumanThermalStateUpdateTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 132 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanThermalStateUpdateTest,"MetaHumanCaptureProtocolStack.Control.ControlUpdate.ThermalState.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanThermalStateUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 132–147

```
134 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
136 Вызывает Body->SetStringField(UE::CPS::Properties::GState, TEXT("nominal"))
138 Объявляет — FThermalStateUpdate Update;
140 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), UE::CPS::AddressPaths::GThermalState)
142 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
143 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.IsValid())
144 Вызывает TestEqual(TEXT("Parse"), Update.GetState(), FThermalStateUpdate::EState::Nominal)
146 Возвращает true
```

<a id="sym-477972"></a>

## TMetaHumanDiscoveryNotifyDeserializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryNotifyDeserializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryNotifyDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 12–47

```
15 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
16 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
17 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
18 Объявляет — const uint16 ControlPort = 8000;
19 Объявляет — const FDiscoveryNotify::EConnectionState ConnectionState = FDiscoveryNotify::EConnectionState::Online;
20 Объявляет — const TArray<uint16> SupportedVersions = { 1, 2, 3 };
22 Объявляет — TArray<uint8> Packet;
23 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType) + ServerId.Num() + sizeof(ControlPort) + SupportedVersions.Num() * sizeof(uint16))
24 Вызывает Packet.Append(Header)
25 Вызывает Packet.Add(static_cast<uint8>(MessageType))
26 Вызывает Packet.Append(ServerId)
27 Вызывает Packet.Append((uint8*) &ControlPort, sizeof(ControlPort))
28 Вызывает Packet.Add(static_cast<uint8>(ConnectionState))
29 Вызывает Packet.Append((uint8*)SupportedVersions.GetData(), SupportedVersions.Num() * sizeof(uint16))
32 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
33 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
35 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
36 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
37 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.IsValid())
39 Объявляет — FDiscoveryNotify Notify = NotifyResult.ClaimResult();
40 Объявляет — int32 ServerIdCompareResult = FMemory::Memcmp(Notify.GetServerId().GetData(), ServerId.GetData(), ServerId.Num());
41 Вызывает TestTrue(TEXT("Notify Deserialize"), (ServerIdCompareResult == 0))
42 Вызывает TestEqual(TEXT("Notify Deserialize"), Notify.GetControlPort(), ControlPort)
43 Вызывает TestEqual(TEXT("Notify Deserialize"), Notify.GetConnectionState(), ConnectionState)
44 Вызывает TestEqual(TEXT("Notify Deserialize"), Notify.GetSupportedVersions(), SupportedVersions)
46 Возвращает true
```

<a id="sym-477973"></a>

## TMetaHumanDiscoveryNotifyDeserializeTestInvalidMessageType::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 50 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryNotifyDeserializeTestInvalidMessageType,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryNotifyDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 50–70

```
53 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
54 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
56 Объявляет — TArray<uint8> Packet;
57 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
58 Вызывает Packet.Append(Header)
59 Вызывает Packet.Add(static_cast<uint8>(MessageType))
62 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
63 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
65 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
66 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
67 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.IsError())
69 Возвращает true
```

<a id="sym-477974"></a>

## TMetaHumanDiscoveryNotifyDeserializeTestInvalidSize::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 73 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryNotifyDeserializeTestInvalidSize,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryNotifyDeserializeTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 73–95

```
76 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
77 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
78 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
80 Объявляет — TArray<uint8> Packet;
81 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
82 Вызывает Packet.Append(Header)
83 Вызывает Packet.Add(static_cast<uint8>(MessageType))
84 Вызывает Packet.Append(ServerId)
87 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
88 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
90 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
91 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
92 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.IsError())
94 Возвращает true
```

<a id="sym-477975"></a>

## TMetaHumanDiscoveryNotifyDeserializeTestInvalidConnectionState::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 98 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryNotifyDeserializeTestInvalidConnectionState,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.InvalidConnectionState",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryNotifyDeserializeTestInvalidConnectionState::RunTest(const FString & InParameters)
```

AST · строки 98–126

```
101 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
102 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
103 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
104 Объявляет — const uint16 ControlPort = 8000;
105 Объявляет — const FDiscoveryNotify::EConnectionState ConnectionState = FDiscoveryNotify::EConnectionState::Invalid;
106 Объявляет — const TArray<uint16> SupportedVersions = { 1, 2, 3 };
108 Объявляет — TArray<uint8> Packet;
109 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType) + ServerId.Num() + sizeof(ControlPort) + SupportedVersions.Num() * sizeof(uint16))
110 Вызывает Packet.Append(Header)
111 Вызывает Packet.Add(static_cast<uint8>(MessageType))
112 Вызывает Packet.Append(ServerId)
113 Вызывает Packet.Append((uint8*) &ControlPort, sizeof(ControlPort))
114 Вызывает Packet.Add(static_cast<uint8>(ConnectionState))
115 Вызывает Packet.Append((uint8*)SupportedVersions.GetData(), SupportedVersions.Num() * sizeof(uint16))
118 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
119 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
121 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
122 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
123 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.IsError())
125 Возвращает true
```

<a id="sym-477976"></a>

## TMetaHumanDiscoveryNotifySerializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 129 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryNotifySerializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryNotify.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryNotifySerializeTest::RunTest(const FString & InParameters)
```

AST · строки 129–160

```
132 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
134 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
135 Объявляет — const uint16 ControlPort = 8000;
136 Объявляет — const FDiscoveryNotify::EConnectionState ConnectionState = FDiscoveryNotify::EConnectionState::Online;
137 Объявляет — const TArray<uint16> SupportedVersions = { 1 };
139 Объявляет — TArray<uint8> Payload;
140 Вызывает Payload.Reserve(ServerId.Num() + sizeof(ControlPort) + sizeof(ConnectionState) + SupportedVersions.Num() * sizeof(uint16))
141 Вызывает Payload.Append(ServerId)
142 Вызывает Payload.Append((uint8*) &ControlPort, sizeof(ControlPort))
143 Вызывает Payload.Add(static_cast<uint8>(ConnectionState))
144 Вызывает Payload.Append((uint8*) SupportedVersions.GetData(), SupportedVersions.Num() * sizeof(uint16))
146 Объявляет — FDiscoveryNotify::FServerId ServerIdStatic;
147 Вызывает FMemory::Memcpy(ServerIdStatic.GetData(), ServerId.GetData(), ServerId.Num())
149 Объявляет — FDiscoveryNotify Notify(MoveTemp(ServerIdStatic), ControlPort, ConnectionState, SupportedVersions);
152 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryNotify::Serialize(Notify);
153 Вызывает TestTrue(TEXT("Packet Serialize"), PacketResult.IsValid())
155 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
156 Вызывает TestEqual(TEXT("Notify Serialize"), DiscoveryPacket.GetMessageType(), MessageType)
157 Вызывает TestEqual(TEXT("Notify Serialize"), DiscoveryPacket.GetPayload(), Payload)
159 Возвращает true
```

<a id="sym-477977"></a>

## TMetaHumanDiscoveryPacketDeserializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryPacketDeserializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryPacketDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 12–35

```
15 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
16 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
17 Объявляет — const TArray<uint8> Payload = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x00 };
19 Объявляет — TArray<uint8> Packet;
20 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType) + Payload.Num())
21 Вызывает Packet.Append(Header)
22 Вызывает Packet.Add(static_cast<uint8>(MessageType))
23 Вызывает Packet.Append(Payload)
26 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
27 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
29 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
30 Вызывает TestEqual(TEXT("Packet Deserialize"), DiscoveryPacket.GetMessageType(), MessageType)
31 Вызывает TestEqual(TEXT("Packet Deserialize"), DiscoveryPacket.GetPayload().Num(), Payload.Num())
32 Вызывает TestEqual(TEXT("Packet Deserialize"), DiscoveryPacket.GetPayload(), Payload)
34 Возвращает true
```

<a id="sym-477978"></a>

## TMetaHumanDiscoveryPacketDeserializeTestInvalidHeaderSize::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 38 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryPacketDeserializeTestInvalidHeaderSize,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidHeaderSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryPacketDeserializeTestInvalidHeaderSize::RunTest(const FString & InParameters)
```

AST · строки 38–54

```
41 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', '\0' };
42 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
44 Объявляет — TArray<uint8> Packet;
45 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
46 Вызывает Packet.Append(Header)
47 Вызывает Packet.Add(static_cast<uint8>(MessageType))
50 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
51 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsError())
53 Возвращает true
```

<a id="sym-477979"></a>

## TMetaHumanDiscoveryPacketDeserializeTestInvalidHeader::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 57 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryPacketDeserializeTestInvalidHeader,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidHeader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryPacketDeserializeTestInvalidHeader::RunTest(const FString & InParameters)
```

AST · строки 57–73

```
60 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', '\0' };
61 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
63 Объявляет — TArray<uint8> Packet;
64 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
65 Вызывает Packet.Append(Header)
66 Вызывает Packet.Add(static_cast<uint8>(MessageType))
69 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
70 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsError())
72 Возвращает true
```

<a id="sym-477980"></a>

## TMetaHumanDiscoveryPacketDeserializeTestInvalidMessageType::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 76 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryPacketDeserializeTestInvalidMessageType,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryPacketDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 76–92

```
79 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
80 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Invalid;
82 Объявляет — TArray<uint8> Packet;
83 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
84 Вызывает Packet.Append(Header)
85 Вызывает Packet.Add(static_cast<uint8>(MessageType))
88 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
89 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsError())
91 Возвращает true
```

<a id="sym-477981"></a>

## TMetaHumanDiscoveryPacketSerializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 95 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryPacketSerializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryPacket.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryPacketSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 95–116

```
98 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
99 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
101 Объявляет — TArray<uint8> Packet;
102 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
103 Вызывает Packet.Append(Header)
104 Вызывает Packet.Add(static_cast<uint8>(MessageType))
106 Объявляет — FDiscoveryPacket DiscoveryPacket(MessageType, TArray<uint8>());
109 Объявляет — TProtocolResult<TArray<uint8>> DataResult = FDiscoveryPacket::Serialize(DiscoveryPacket);
110 Вызывает TestTrue(TEXT("Packet Serialize"), DataResult.IsValid())
112 Объявляет — TArray<uint8> Data = DataResult.ClaimResult();
113 Вызывает TestEqual(TEXT("Packet Serialize"), Packet, Data)
115 Возвращает true
```

<a id="sym-477982"></a>

## TMetaHumanDiscoveryRequestDeserializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryRequest.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryRequestDeserializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryRequest.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryRequestDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 12–32

```
15 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
16 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
18 Объявляет — TArray<uint8> Packet;
19 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
20 Вызывает Packet.Append(Header)
21 Вызывает Packet.Add(static_cast<uint8>(MessageType))
24 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
25 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
27 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
28 Объявляет — TProtocolResult<FDiscoveryRequest> RequestResult = FDiscoveryRequest::Deserialize(DiscoveryPacket);
29 Вызывает TestTrue(TEXT("Request Deserialize"), RequestResult.IsValid())
31 Возвращает true
```

<a id="sym-477983"></a>

## TMetaHumanDiscoveryRequestDeserializeTestInvalidMessageType::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryRequest.cpp, строка 35 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryRequestDeserializeTestInvalidMessageType,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryRequest.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryRequestDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 35–56

```
38 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
39 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
41 Объявляет — TArray<uint8> Packet;
42 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
43 Вызывает Packet.Append(Header)
44 Вызывает Packet.Add(static_cast<uint8>(MessageType))
47 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
48 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
50 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
52 Объявляет — TProtocolResult<FDiscoveryRequest> RequestResult = FDiscoveryRequest::Deserialize(DiscoveryPacket);
53 Вызывает TestTrue(TEXT("Request Deserialize"), RequestResult.IsError())
55 Возвращает true
```

<a id="sym-477984"></a>

## TMetaHumanDiscoveryRequestSerializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryRequest.cpp, строка 59 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryRequestSerializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryRequest.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryRequestSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 59–75

```
62 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
64 Объявляет — FDiscoveryRequest Request;
67 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryRequest::Serialize(Request);
68 Вызывает TestTrue(TEXT("Request Serialize"), PacketResult.IsValid())
70 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
71 Вызывает TestEqual(TEXT("Request Serialize"), DiscoveryPacket.GetMessageType(), MessageType)
72 Вызывает TestTrue(TEXT("Request Serialize"), DiscoveryPacket.GetPayload().IsEmpty())
74 Возвращает true
```

<a id="sym-477985"></a>

## TMetaHumanDiscoveryResponseDeserializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryResponseDeserializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryResponse.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryResponseDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 12–44

```
15 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
16 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
17 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
18 Объявляет — const uint16 ControlPort = 8000;
19 Объявляет — const TArray<uint16> SupportedVersions = { 1, 2, 3 };
21 Объявляет — TArray<uint8> Packet;
22 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType) + ServerId.Num() + sizeof(ControlPort) + SupportedVersions.Num() * sizeof(uint16))
23 Вызывает Packet.Append(Header)
24 Вызывает Packet.Add(static_cast<uint8>(MessageType))
25 Вызывает Packet.Append(ServerId)
26 Вызывает Packet.Append((uint8*) &ControlPort, sizeof(ControlPort))
27 Вызывает Packet.Append((uint8*)SupportedVersions.GetData(), SupportedVersions.Num() * sizeof(uint16))
30 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
31 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
33 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
34 Объявляет — TProtocolResult<FDiscoveryResponse> ResponseResult = FDiscoveryResponse::Deserialize(DiscoveryPacket);
35 Вызывает TestTrue(TEXT("Response Deserialize"), ResponseResult.IsValid())
37 Объявляет — FDiscoveryResponse Response = ResponseResult.ClaimResult();
38 Объявляет — int32 ServerIdCompareResult = FMemory::Memcmp(Response.GetServerId().GetData(), ServerId.GetData(), ServerId.Num());
39 Вызывает TestTrue(TEXT("Response Deserialize"), (ServerIdCompareResult == 0))
40 Вызывает TestEqual(TEXT("Response Deserialize"), Response.GetControlPort(), ControlPort)
41 Вызывает TestEqual(TEXT("Response Deserialize"), Response.GetSupportedVersions(), SupportedVersions)
43 Возвращает true
```

<a id="sym-477986"></a>

## TMetaHumanDiscoveryResponseDeserializeTestInvalidMessageType::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 47 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryResponseDeserializeTestInvalidMessageType,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryResponse.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryResponseDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 47–67

```
50 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
51 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
53 Объявляет — TArray<uint8> Packet;
54 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
55 Вызывает Packet.Append(Header)
56 Вызывает Packet.Add(static_cast<uint8>(MessageType))
59 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
60 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
62 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
63 Объявляет — TProtocolResult<FDiscoveryResponse> ResponseResult = FDiscoveryResponse::Deserialize(DiscoveryPacket);
64 Вызывает TestTrue(TEXT("Response Deserialize"), ResponseResult.IsError())
66 Возвращает true
```

<a id="sym-477987"></a>

## TMetaHumanDiscoveryResponseDeserializeTestInvalidSize::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryResponseDeserializeTestInvalidSize,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryResponse.Deserialize.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryResponseDeserializeTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 70–92

```
73 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
74 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
75 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
77 Объявляет — TArray<uint8> Packet;
78 Вызывает Packet.Reserve(Header.Num() + sizeof(MessageType))
79 Вызывает Packet.Append(Header)
80 Вызывает Packet.Add(static_cast<uint8>(MessageType))
81 Вызывает Packet.Append(ServerId)
84 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
85 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.IsValid())
87 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
88 Объявляет — TProtocolResult<FDiscoveryResponse> ResponseResult = FDiscoveryResponse::Deserialize(DiscoveryPacket);
89 Вызывает TestTrue(TEXT("Response Deserialize"), ResponseResult.IsError())
91 Возвращает true
```

<a id="sym-477988"></a>

## TMetaHumanDiscoveryResponseSerializeTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 95 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanDiscoveryResponseSerializeTest,"MetaHumanCaptureProtocolStack.Discovery.DiscoveryResponse.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanDiscoveryResponseSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 95–124

```
98 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
100 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
101 Объявляет — const uint16 ControlPort = 8000;
102 Объявляет — const TArray<uint16> SupportedVersions = { 1 };
104 Объявляет — TArray<uint8> Payload;
105 Вызывает Payload.Reserve(ServerId.Num() + sizeof(ControlPort) + SupportedVersions.Num() * sizeof(uint16))
106 Вызывает Payload.Append(ServerId)
107 Вызывает Payload.Append((uint8*) &ControlPort, sizeof(ControlPort))
108 Вызывает Payload.Append((uint8*) SupportedVersions.GetData(), SupportedVersions.Num() * sizeof(uint16))
110 Объявляет — FDiscoveryResponse::FServerId ServerIdStatic;
111 Вызывает FMemory::Memcpy(ServerIdStatic.GetData(), ServerId.GetData(), ServerId.Num())
113 Объявляет — FDiscoveryResponse Response(MoveTemp(ServerIdStatic), ControlPort, SupportedVersions);
116 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryResponse::Serialize(Response);
117 Вызывает TestTrue(TEXT("Packet Serialize"), PacketResult.IsValid())
119 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.ClaimResult();
120 Вызывает TestEqual(TEXT("Response Serialize"), DiscoveryPacket.GetMessageType(), MessageType)
121 Вызывает TestEqual(TEXT("Response Serialize"), DiscoveryPacket.GetPayload(), Payload)
123 Возвращает true
```

<a id="sym-477989"></a>

## TMetaHumanExportHeaderDeserializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportHeaderDeserializeOneTest,"MetaHumanCaptureProtocolStack.Export.ExportHeader.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportHeaderDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 14–38

```
17 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
18 Объявляет — const uint16 Version = 1;
19 Объявляет — const uint32 TransactionId = 11223344;
21 Объявляет — TArray<uint8> Data;
22 Вызывает Data.Append(Header)
23 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
24 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
26 Объявляет — FDataProvider DataProvider(MoveTemp(Data));
29 Объявляет — TProtocolResult<FExportHeader> ExportHeaderResult = FExportHeader::Deserialize(DataProvider);
30 Вызывает TestTrue(TEXT("Header Deserialize"), ExportHeaderResult.IsValid())
32 Объявляет — FExportHeader ExportHeader = ExportHeaderResult.ClaimResult();
34 Вызывает TestEqual(TEXT("Header Deserialize"), ExportHeader.GetVersion(), Version)
35 Вызывает TestEqual(TEXT("Header Deserialize"), ExportHeader.GetTransactionId(), TransactionId)
37 Возвращает true
```

<a id="sym-477990"></a>

## TMetaHumanExportHeaderDeserializeOneTestInvalidHeader::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 41 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportHeaderDeserializeOneTestInvalidHeader,"MetaHumanCaptureProtocolStack.Export.ExportHeader.DeserializeOne.InvalidHeader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportHeaderDeserializeOneTestInvalidHeader::RunTest(const FString & InParameters)
```

AST · строки 41–60

```
44 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', '\0' };
45 Объявляет — const uint16 Version = 1;
46 Объявляет — const uint32 TransactionId = 11223344;
48 Объявляет — TArray<uint8> Data;
49 Вызывает Data.Append(Header)
50 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
51 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
53 Объявляет — FDataProvider DataProvider(MoveTemp(Data));
56 Объявляет — TProtocolResult<FExportHeader> ExportHeaderResult = FExportHeader::Deserialize(DataProvider);
57 Вызывает TestTrue(TEXT("Header Deserialize"), ExportHeaderResult.IsError())
59 Возвращает true
```

<a id="sym-477991"></a>

## TMetaHumanExportHeaderDeserializeOneTestInvalidSize::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 63 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportHeaderDeserializeOneTestInvalidSize,"MetaHumanCaptureProtocolStack.Export.ExportHeader.DeserializeOne.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportHeaderDeserializeOneTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 63–79

```
66 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
68 Объявляет — TArray<uint8> Data;
69 Вызывает Data.Reserve(Header.Num())
70 Вызывает Data.Append(Header)
72 Объявляет — FDataProvider DataProvider(MoveTemp(Data));
75 Объявляет — TProtocolResult<FExportHeader> ExportHeaderResult = FExportHeader::Deserialize(DataProvider);
76 Вызывает TestTrue(TEXT("Header Deserialize"), ExportHeaderResult.IsError())
78 Возвращает true
```

<a id="sym-477992"></a>

## TMetaHumanExportHeaderSerializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 82 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportHeaderSerializeOneTest,"MetaHumanCaptureProtocolStack.Export.ExportHeader.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportHeaderSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 82–104

```
85 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
86 Объявляет — const uint16 Version = 1;
87 Объявляет — const uint32 TransactionId = 11223344;
89 Объявляет — TArray<uint8> Data;
90 Вызывает Data.Append(Header)
91 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
92 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
94 Объявляет — FDataSender DataSender;
97 Объявляет — FExportHeader ExportHeader(Version, TransactionId);
98 Объявляет — TProtocolResult<void> ExportHeaderResult = FExportHeader::Serialize(ExportHeader, DataSender);
99 Вызывает TestTrue(TEXT("Header Serialize"), ExportHeaderResult.IsValid())
101 Вызывает TestEqual(TEXT("Header Serialize"), DataSender.GetData(), Data)
103 Возвращает true
```

<a id="sym-477993"></a>

## TMetaHumanExportHeaderSerializeOneTestError::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 107 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportHeaderSerializeOneTestError,"MetaHumanCaptureProtocolStack.Export.ExportHeader.SerializeOne.Error",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportHeaderSerializeOneTestError::RunTest(const FString & InParameters)
```

AST · строки 107–127

```
110 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
111 Объявляет — const uint16 Version = 1;
112 Объявляет — const uint32 TransactionId = 11223344;
114 Объявляет — TArray<uint8> Data;
115 Вызывает Data.Append(Header)
116 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
117 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
119 Объявляет — FFailedDataSender DataSender;
122 Объявляет — FExportHeader ExportHeader(Version, TransactionId);
123 Объявляет — TProtocolResult<void> ExportHeaderResult = FExportHeader::Serialize(ExportHeader, DataSender);
124 Вызывает TestTrue(TEXT("Header Serialize"), ExportHeaderResult.IsError())
126 Возвращает true
```

<a id="sym-477994"></a>

## TMetaHumanExportRequestDeserializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportRequestDeserializeOneTest,"MetaHumanCaptureProtocolStack.Export.ExportRequest.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportRequestDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 14–44

```
17 Объявляет — const FString TakeName = TEXT("TakeName");
18 Объявляет — const FString FileName = TEXT("FileName");
19 Объявляет — const uint16 TakeNameLen = TakeName.Len();
20 Объявляет — const uint16 FileNameLen = FileName.Len();
22 Объявляет — const uint64 Offset = 0;
24 Объявляет — TArray<uint8> Packet;
25 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
26 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*TakeName)), TakeName.Len())
27 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
28 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*FileName)), FileName.Len())
29 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
31 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
34 Объявляет — TProtocolResult<FExportRequest> ExportRequestResult = FExportRequest::Deserialize(DataProvider);
35 Вызывает TestTrue(TEXT("Request Deserialize"), ExportRequestResult.IsValid())
37 Объявляет — FExportRequest ExportRequest = ExportRequestResult.ClaimResult();
39 Вызывает TestEqual(TEXT("Request Deserialize"), ExportRequest.GetTakeName(), TakeName)
40 Вызывает TestEqual(TEXT("Request Deserialize"), ExportRequest.GetFileName(), FileName)
41 Вызывает TestEqual(TEXT("Request Deserialize"), ExportRequest.GetOffset(), Offset)
43 Возвращает true
```

<a id="sym-477995"></a>

## TMetaHumanExportRequestDeserializeOneTestInvalidSize::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 47 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportRequestDeserializeOneTestInvalidSize,"MetaHumanCaptureProtocolStack.Export.ExportRequest.DeserializeOne.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportRequestDeserializeOneTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 47–59

```
50 Объявляет — TArray<uint8> Packet;
52 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
55 Объявляет — TProtocolResult<FExportRequest> ExportRequestResult = FExportRequest::Deserialize(DataProvider);
56 Вызывает TestTrue(TEXT("Request Deserialize"), ExportRequestResult.IsError())
58 Возвращает true
```

<a id="sym-477996"></a>

## TMetaHumanExportRequestSerializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 62 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportRequestSerializeOneTest,"MetaHumanCaptureProtocolStack.Export.ExportRequest.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportRequestSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 62–90

```
65 Объявляет — const FString TakeName = TEXT("TakeName");
66 Объявляет — const FString FileName = TEXT("FileName");
67 Объявляет — const uint16 TakeNameLen = TakeName.Len();
68 Объявляет — const uint16 FileNameLen = FileName.Len();
70 Объявляет — const uint64 Offset = 0;
72 Объявляет — TArray<uint8> Packet;
73 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
74 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*TakeName)), TakeName.Len())
75 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
76 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*FileName)), FileName.Len())
77 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
79 Объявляет — FDataSender DataSender;
81 Объявляет — FExportRequest Request(TakeName, FileName, Offset);
84 Объявляет — TProtocolResult<void> ExportRequestResult = FExportRequest::Serialize(Request, DataSender);
85 Вызывает TestTrue(TEXT("Request Serialize"), ExportRequestResult.IsValid())
87 Вызывает TestEqual(TEXT("Request Serialize"), DataSender.GetData(), Packet)
89 Возвращает true
```

<a id="sym-477997"></a>

## TMetaHumanExportRequestSerializeOneTestError::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 93 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportRequestSerializeOneTestError,"MetaHumanCaptureProtocolStack.Export.ExportRequest.SerializeOne.Error",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportRequestSerializeOneTestError::RunTest(const FString & InParameters)
```

AST · строки 93–119

```
96 Объявляет — const FString TakeName = TEXT("TakeName");
97 Объявляет — const FString FileName = TEXT("FileName");
98 Объявляет — const uint16 TakeNameLen = TakeName.Len();
99 Объявляет — const uint16 FileNameLen = FileName.Len();
101 Объявляет — const uint64 Offset = 0;
103 Объявляет — TArray<uint8> Packet;
104 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
105 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*TakeName)), TakeName.Len())
106 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
107 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*FileName)), FileName.Len())
108 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
110 Объявляет — FFailedDataSender DataSender;
112 Объявляет — FExportRequest Request(TakeName, FileName, Offset);
115 Объявляет — TProtocolResult<void> ExportRequestResult = FExportRequest::Serialize(Request, DataSender);
116 Вызывает TestTrue(TEXT("Request Serialize"), ExportRequestResult.IsError())
118 Возвращает true
```

<a id="sym-477998"></a>

## TMetaHumanExportResponseDeserializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportResponseDeserializeOneTest,"MetaHumanCaptureProtocolStack.Export.ExportResponse.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportResponseDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 14–36

```
17 Объявляет — const FExportResponse::EStatus Status = FExportResponse::EStatus::Success;
18 Объявляет — const uint64 Length = 50;
20 Объявляет — TArray<uint8> Packet;
21 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Status), sizeof(Status))
22 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
24 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
27 Объявляет — TProtocolResult<FExportResponse> ExportResponseResult = FExportResponse::Deserialize(DataProvider);
28 Вызывает TestTrue(TEXT("Response Deserialize"), ExportResponseResult.IsValid())
30 Объявляет — FExportResponse ExportResponse = ExportResponseResult.ClaimResult();
32 Вызывает TestEqual(TEXT("Response Deserialize"), ExportResponse.GetStatus(), Status)
33 Вызывает TestEqual(TEXT("Response Deserialize"), ExportResponse.GetLength(), Length)
35 Возвращает true
```

<a id="sym-477999"></a>

## TMetaHumanExportResponseDeserializeOneTestInvalidSize::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 39 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportResponseDeserializeOneTestInvalidSize,"MetaHumanCaptureProtocolStack.Export.ExportResponse.DeserializeOne.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportResponseDeserializeOneTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 39–51

```
42 Объявляет — TArray<uint8> Packet;
44 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
47 Объявляет — TProtocolResult<FExportResponse> ExportResponseResult = FExportResponse::Deserialize(DataProvider);
48 Вызывает TestTrue(TEXT("Response Deserialize"), ExportResponseResult.IsError())
50 Возвращает true
```

<a id="sym-478000"></a>

## TMetaHumanExportResponseSerializeOneTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 54 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportResponseSerializeOneTest,"MetaHumanCaptureProtocolStack.Export.ExportResponse.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportResponseSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 54–75

```
57 Объявляет — const FExportResponse::EStatus Status = FExportResponse::EStatus::Success;
58 Объявляет — const uint64 Length = 50;
60 Объявляет — TArray<uint8> Packet;
61 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Status), sizeof(Status))
62 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
64 Объявляет — FDataSender DataSender;
66 Объявляет — FExportResponse Response(Status, Length);
69 Объявляет — TProtocolResult<void> ExportResponseResult = FExportResponse::Serialize(Response, DataSender);
70 Вызывает TestTrue(TEXT("Response Serialize"), ExportResponseResult.IsValid())
72 Вызывает TestEqual(TEXT("Response Serialize"), DataSender.GetData(), Packet)
74 Возвращает true
```

