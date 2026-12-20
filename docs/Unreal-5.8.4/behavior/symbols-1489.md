# Записи 1488001–1489000

[По модулям](README.md) · [Предыдущий том](symbols-1488.md) · [Следующий том](symbols-1490.md)

<a id="sym-1488001"></a>

## FNetTraceEventScope::~FNetTraceEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 149 · prototype

```
FNetTraceEventScope::~FNetTraceEventScope()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488087)

<a id="sym-1488002"></a>

## FNetTraceEventScope::SetEventName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 151 · prototype

```
void FNetTraceEventScope::SetEventName(UE::Net::FNetDebugNameId NetTraceNameId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488089)

<a id="sym-1488003"></a>

## FNetTraceEventScope::SetEventObjectId

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 152 · prototype

```
void FNetTraceEventScope::SetEventObjectId(uint64 ObjectId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488090)

<a id="sym-1488004"></a>

## FNetTraceEventScope::ExitScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 153 · prototype

```
void FNetTraceEventScope::ExitScope()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488088)

<a id="sym-1488005"></a>

## FNetTraceEventScope::IsValid

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 154 · prototype

```
bool FNetTraceEventScope::IsValid() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488091)

<a id="sym-1488006"></a>

## FNetTraceNullEventScope::FNetTraceNullEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 172 · function

```
FNetTraceNullEventScope::FNetTraceNullEventScope(SinkT,T & InStream,FNetTraceCollector * InCollector,uint32 Verbosity)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1488007"></a>

## FNetTraceNullEventScope::~FNetTraceNullEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 173 · prototype

```
FNetTraceNullEventScope::~FNetTraceNullEventScope()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1488008"></a>

## FNetTraceNullEventScope::SetEventName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 175 · function

```
void FNetTraceNullEventScope::SetEventName(UE::Net::FNetDebugNameId NetTraceNameId)
```

Границы Ctags · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1488009"></a>

## FNetTraceNullEventScope::SetEventObjectId

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 176 · function

```
void FNetTraceNullEventScope::SetEventObjectId(uint64 ObjectId)
```

Границы Ctags · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1488010"></a>

## FNetTraceNullEventScope::ExitScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 177 · function

```
void FNetTraceNullEventScope::ExitScope()
```

Границы Ctags · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1488011"></a>

## FNetTraceNullEventScope::IsValid

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 178 · function

```
bool FNetTraceNullEventScope::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–178

```
178 Возвращает false
```

<a id="sym-1488012"></a>

## FNetTrace::IsEnabled

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 186 · function

```
bool FNetTrace::IsEnabled()
```

AST · строки 186–186

```
186 Возвращает GetTraceVerbosity() > 0U
```

<a id="sym-1488013"></a>

## FNetTrace::SetTraceVerbosity

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 189 · prototype

```
void FNetTrace::SetTraceVerbosity(uint32 Verbosity)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487033)

Комментарий исходника

```
Sets the runtime trace verbosity level, Verbosity == 0 means that it is disabled
```

<a id="sym-1488014"></a>

## FNetTrace::OnTraceConnected

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 191 · prototype

```
void FNetTrace::OnTraceConnected()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487031)

<a id="sym-1488015"></a>

## FNetTrace::OnTraceStopped

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 193 · prototype

```
void FNetTrace::OnTraceStopped(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487032)

<a id="sym-1488016"></a>

## FNetTrace::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 195 · prototype

```
FNetTrace::DECLARE_TS_MULTICAST_DELEGATE(FOnNetTraceStarted)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1488017"></a>

## FNetTrace::TraceEndSession

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 199 · prototype

```
void FNetTrace::TraceEndSession(uint32 GameInstanceId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487036)

Комментарий исходника

```
Trace end of session for a GameInstance
```

<a id="sym-1488018"></a>

## FNetTrace::TraceInstanceUpdated

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 202 · prototype

```
void FNetTrace::TraceInstanceUpdated(uint32 GameInstanceId,bool bIsServer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487037)

Комментарий исходника

```
Trace that information about the current GameInstance has been updated
```

<a id="sym-1488019"></a>

## FNetTrace::GetTraceVerbosity

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 205 · function

```
uint32 FNetTrace::GetTraceVerbosity()
```

AST · строки 205–205

```
205 Возвращает GNetTraceRuntimeVerbosity
```

<a id="sym-1488020"></a>

## FNetTrace::CreateTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 208 · prototype

```
FNetTraceCollector * FNetTrace::CreateTraceCollector()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487038)

Комментарий исходника

```
Create a new trace collector if tracing is enabled
```

<a id="sym-1488021"></a>

## FNetTrace::CreateTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 211 · prototype

```
FNetTraceCollector * FNetTrace::CreateTraceCollector(uint32 Verbosity)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488083)

Комментарий исходника

```
Create a new trace collector if tracing is enabled
```

<a id="sym-1488022"></a>

## FNetTrace::DestroyTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 214 · prototype

```
void FNetTrace::DestroyTraceCollector(FNetTraceCollector * Collector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487039)

Комментарий исходника

```
Destroy trace collector without reporting the collected events
```

<a id="sym-1488023"></a>

## FNetTrace::FoldTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 217 · prototype

```
void FNetTrace::FoldTraceCollector(FNetTraceCollector * DstCollector,const FNetTraceCollector * SrcCollector,uint32 Offset,uint32 LevelOffset=0U)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487040)

Комментарий исходника

```
Folds events into DstCollector
```

<a id="sym-1488024"></a>

## FNetTrace::FoldBunchCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 220 · prototype

```
void FNetTrace::FoldBunchCollector(FNetTraceCollector * DstCollector,const FNetTraceCollector * SrcCollector)
```

Комментарий исходника

```
Folds bunch into DstCollector, if the src and dst are the same bunch it is assumed that a bunch already is open and that it will be closed
```

<a id="sym-1488025"></a>

## FNetTrace::PushStreamOffset

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 223 · prototype

```
void FNetTrace::PushStreamOffset(FNetTraceCollector * Collector,uint32 Offset)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487041)

Комментарий исходника

```
Events will be offset by the provided offset, useful when doing partial reads using separate bitstreams, Does not support nesting
```

<a id="sym-1488026"></a>

## FNetTrace::PopStreamOffset

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 224 · prototype

```
void FNetTrace::PopStreamOffset(FNetTraceCollector * Collector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487042)

<a id="sym-1488027"></a>

## FNetTrace::BeginPacketContentEvent

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 227 · prototype

```
uint32 FNetTrace::BeginPacketContentEvent(FNetTraceCollector & Collector,ENetTracePacketContentEventType EventType,uint32 Pos)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487043)

Комментарий исходника

```
Begin a new PacketContentEvent
```

<a id="sym-1488028"></a>

## FNetTrace::EndPacketContentEvent

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 230 · prototype

```
void FNetTrace::EndPacketContentEvent(FNetTraceCollector & Collector,uint32 EventIndex,uint32 Pos)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487044)

Комментарий исходника

```
End a PacketContent event
```

<a id="sym-1488029"></a>

## FNetTrace::TracePacketContentEvent

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 233 · prototype

```
void FNetTrace::TracePacketContentEvent(FNetTraceCollector & Collector,UE::Net::FNetDebugNameId InNetTraceNameId,uint32 StartPos,uint32 EndPos,uint32 Verbosity)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487045)

Комментарий исходника

```
Trace PacketContent event
```

<a id="sym-1488030"></a>

## FNetTrace::BeginBunch

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 236 · prototype

```
void FNetTrace::BeginBunch(FNetTraceCollector & Collector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487046)

Комментарий исходника

```
Mark the beginning of a new Bunch
```

<a id="sym-1488031"></a>

## FNetTrace::DiscardBunch

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 239 · prototype

```
void FNetTrace::DiscardBunch(FNetTraceCollector & Collector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487047)

Комментарий исходника

```
Discard any events Collected since BeginBunch
```

<a id="sym-1488032"></a>

## FNetTrace::EndBunch

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 242 · prototype

```
void FNetTrace::EndBunch(FNetTraceCollector & DstCollector,UE::Net::FNetDebugNameId BunchName,uint32 StartPos,uint32 HeaderBits,uint32 BunchBits,const FNetTraceBunchInfo & BunchInfo)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487048)

Комментарий исходника

```
Trace end of a bunch, all events recorded between BeginBunch/EndBunch will be part of the bunch
```

<a id="sym-1488033"></a>

## FNetTrace::TraceBunch

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 245 · prototype

```
void FNetTrace::TraceBunch(FNetTraceCollector & DstCollector,const FNetTraceBunchInfo & BunchInfo,FName BunchName,uint32 StartPos,uint32 HeaderBits,uint32 BunchBits,const FNetTraceCollector * BunchCollector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487049)

Комментарий исходника

```
TraceBunch, Commits all events in BunchCollector to DstCollector, if DstCollector == BunchCollector it is assumed that we are Ending the bunch
```

<a id="sym-1488034"></a>

## FNetTrace::TraceBunch

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 248 · prototype

```
void FNetTrace::TraceBunch(FNetTraceCollector & DstCollector,const FNetTraceBunchInfo & BunchInfo,const TCHAR * BunchName,uint32 StartPos,uint32 HeaderBits,uint32 BunchBits,const FNetTraceCollector * BunchCollector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487050)

Комментарий исходника

```
TraceBunch, Commits all events in BunchCollector to DstCollector, if DstCollector == BunchCollector it is assumed that we are Ending the bunch
```

<a id="sym-1488035"></a>

## FNetTrace::PopSendBunch

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 251 · prototype

```
void FNetTrace::PopSendBunch(FNetTraceCollector & Collector)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487051)

Комментарий исходника

```
PopSendBunch, last send bunch is considered to be merged with the next one, mark this by zeroing out the BunchHeaderSize
```

<a id="sym-1488036"></a>

## FNetTrace::TraceCollectedEvents

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 254 · prototype

```
void FNetTrace::TraceCollectedEvents(FNetTraceCollector & Collector,uint32 GameInstanceId,uint32 ConnectionId,ENetTracePacketType PacketType)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487054)

Комментарий исходника

```
Trace all events in the bunch
```

<a id="sym-1488037"></a>

## FNetTrace::TracePacketDropped

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 257 · prototype

```
void FNetTrace::TracePacketDropped(uint32 GameInstanceId,uint32 ConnectionId,uint32 PacketSequenceNumber,ENetTracePacketType PacketType)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487055)

Комментарий исходника

```
Trace if the packet was dropped
```

<a id="sym-1488038"></a>

## FNetTrace::TracePacket

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 260 · prototype

```
void FNetTrace::TracePacket(uint32 GameInstanceId,uint32 ConnectionId,uint32 PacketSequenceNumber,uint32 PacketBits,ENetTracePacketType PacketType)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487056)

Комментарий исходника

```
Trace incoming or outgoing packet
```

<a id="sym-1488039"></a>

## FNetTrace::TraceObjectCreated

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 263 · prototype

```
void FNetTrace::TraceObjectCreated(uint32 GameInstanceId,uint64 NetObjectId,const UE::Net::FNetDebugName * Name,uint64 TypeIdentifier,uint32 OwnerId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487057)

Комментарий исходника

```
Trace that we have created a new object with the given ObjectId
```

<a id="sym-1488040"></a>

## FNetTrace::TraceObjectCreated

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 266 · prototype

```
void FNetTrace::TraceObjectCreated(uint32 GameInstanceId,uint64 NetObjectId,const FName Name,uint64 TypeIdentifier,uint32 OwnerId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487058)

Комментарий исходника

```
Trace that we have created a new object with the given ObjectId
```

<a id="sym-1488041"></a>

## FNetTrace::TraceObjectDestroyed

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 269 · prototype

```
void FNetTrace::TraceObjectDestroyed(uint32 GameInstanceId,uint64 NetObjectId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487059)

Комментарий исходника

```
Trace that a handle has been destroyed, the handle contains required info
```

<a id="sym-1488042"></a>

## FNetTrace::TraceConnectionCreated

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 272 · prototype

```
void FNetTrace::TraceConnectionCreated(uint32 GameInstanceId,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487060)

Комментарий исходника

```
Trace that we have added a new connection for the given GameInstanceId
```

<a id="sym-1488043"></a>

## FNetTrace::TraceConnectionStateUpdated

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 275 · prototype

```
void FNetTrace::TraceConnectionStateUpdated(uint32 GameInstanceId,uint32 ConnectionId,uint8 ConnectionStateValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487061)

Комментарий исходника

```
Trace that the Connection State the given connection has been set
```

<a id="sym-1488044"></a>

## FNetTrace::TraceConnectionUpdated

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 278 · prototype

```
void FNetTrace::TraceConnectionUpdated(uint32 GameInstanceId,uint32 ConnectionId,const TCHAR * AddressString,const TCHAR * OwningActor)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487062)

Комментарий исходника

```
Trace additional information related to the given connection
```

<a id="sym-1488045"></a>

## FNetTrace::TraceConnectionClosed

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 281 · prototype

```
void FNetTrace::TraceConnectionClosed(uint32 GameInstanceId,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487063)

Комментарий исходника

```
Trace that we have removed a connection for the given GameInstanceId
```

<a id="sym-1488046"></a>

## FNetTrace::TracePacketStatsCounter

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 284 · prototype

```
void FNetTrace::TracePacketStatsCounter(uint32 GameInstanceId,uint32 ConnectionId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487064)

Комментарий исходника

```
Trace stats counters for networking
```

<a id="sym-1488047"></a>

## FNetTrace::TracePacketStatsCounter

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 285 · prototype

```
void FNetTrace::TracePacketStatsCounter(uint32 GameInstanceId,uint32 ConnectionId,const UE::Net::FNetDebugName * CounterName,uint32 StatValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487065)

<a id="sym-1488048"></a>

## FNetTrace::TraceFrameStatsCounter

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 286 · prototype

```
void FNetTrace::TraceFrameStatsCounter(uint32 GameInstanceId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487066)

<a id="sym-1488049"></a>

## FNetTrace::TraceFrameStatsCounter

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 287 · prototype

```
void FNetTrace::TraceFrameStatsCounter(uint32 GameInstanceId,const UE::Net::FNetDebugName * CounterNameId,uint32 StatValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487067)

<a id="sym-1488050"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 290 · prototype

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487068)

Комментарий исходника

```
Trace the name
```

<a id="sym-1488051"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 293 · prototype

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(FName Name)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487069)

Комментарий исходника

```
Trace the FName
```

<a id="sym-1488052"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 296 · prototype

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(const UE::Net::FNetDebugName * Name)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487070)

Комментарий исходника

```
Trace the FNetDebugName
```

<a id="sym-1488053"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 299 · function

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(const FString & Name)
```

AST · строки 299–299

```
299 Возвращает TraceName(ToCStr(Name))
```

<a id="sym-1488054"></a>

## FNetTrace::TraceObjectPolled

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 301 · prototype

```
void FNetTrace::TraceObjectPolled(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles,bool bIsDirty)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487071)

<a id="sym-1488055"></a>

## FNetTrace::TraceObjectQuantized

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 303 · prototype

```
void FNetTrace::TraceObjectQuantized(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487072)

<a id="sym-1488056"></a>

## FNetTrace::TraceObjectWritten

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 305 · prototype

```
void FNetTrace::TraceObjectWritten(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487073)

<a id="sym-1488057"></a>

## FNetTrace::TraceSubObject

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 307 · prototype

```
void FNetTrace::TraceSubObject(uint32 GameInstanceId,uint64 ParentNetObjectId,uint64 SubObjectNetObjectId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487074)

<a id="sym-1488058"></a>

## FNetTrace::SetupInstanceForNetTraceId

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 309 · prototype

```
void FNetTrace::SetupInstanceForNetTraceId(uint32 InNetTraceId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487030)

<a id="sym-1488059"></a>

## FNetTrace::FinishConnectionTick

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 311 · prototype

```
void FNetTrace::FinishConnectionTick(const uint32 GameInstanceId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487075)

<a id="sym-1488060"></a>

## FNetTrace::GetNetTraceVerbosityEnabled

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 313 · function

```
bool  FNetTrace::GetNetTraceVerbosityEnabled(const uint32 V)
```

AST · строки 313–313

```
313 Возвращает (uint32)UE_NET_TRACE_COMPILETIME_VERBOSITY >= V
```

<a id="sym-1488061"></a>

## FNetTrace::GetCollectorAtVerbosity

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 315 · prototype

```
FNetTraceCollector * FNetTrace::GetCollectorAtVerbosity(FNetTraceCollector * Collector,uint32 CollectorVerbosity)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488084)

<a id="sym-1488062"></a>

## GetObjectIdForNetTrace

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 325 · function

```
uint64 GetObjectIdForNetTrace(const T &)
```

AST · строки 325–329

```
327 Операция — static_assert(sizeof(T) == 0, "Not supported type for NetTraceObjectID, implement uint64 GetObjectIdForNetTrace(const T&)");
328 Возвращает 0
```

<a id="sym-1488063"></a>

## GetObjectIdForNetTrace

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 331 · function

```
uint64 GetObjectIdForNetTrace(const FNetworkGUID & NetGUID)
```

AST · строки 331–334

```
333 Возвращает NetGUID.ObjectId
```

<a id="sym-1488064"></a>

## MakeBunchInfo

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 337 · function

```
FNetTraceBunchInfo MakeBunchInfo(const T & Bunch)
```

AST с фрагментами · строки 337–359

```
339 Объявляет — FNetTraceBunchInfo BunchInfo;
340 Записывает в BunchInfo.Value значение uint64(0)
341 Записывает в BunchInfo.ChannelIndex значение Bunch.ChIndex
342 Записывает в BunchInfo.Seq значение Bunch.ChSequence
343 Записывает в BunchInfo.ChannelCloseReason значение uint64(Bunch.CloseReason)
344 Записывает в BunchInfo.bPartial значение Bunch.bPartial
345 Записывает в BunchInfo.bPartialInitial значение Bunch.bPartialInitial
346 Записывает в BunchInfo.bPartialCustomExportsFinal значение Bunch.bPartialCustomExportsFinal
347 Записывает в BunchInfo.bPartialFinal значение Bunch.bPartialFinal
348 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BunchInfo.bIsReplicationPaused = Bunch.bIsReplicationPaused;
350 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS BunchInfo.bOpen = Bunch.bOpen;
352 Записывает в BunchInfo.bClose значение Bunch.bClose
353 Записывает в BunchInfo.bReliable значение Bunch.bReliable
354 Записывает в BunchInfo.bHasPackageMapExports значение Bunch.bHasPackageMapExports
355 Записывает в BunchInfo.bHasMustBeMappedGUIDs значение Bunch.bHasMustBeMappedGUIDs
356 Записывает в BunchInfo.Padding значение 0
358 Возвращает BunchInfo
```

<a id="sym-1488065"></a>

## FNetTraceCollector::FNetTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 371 · function

```
FNetTraceCollector::FNetTraceCollector(uint32 InitialEventCount)
```

AST · строки 371–371

```
371 Вызывает Events.SetNumUninitialized(InitialEventCount)
371 Вызывает Reset()
```

<a id="sym-1488066"></a>

## FNetTraceCollector::FNetTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 372 · function

```
FNetTraceCollector::FNetTraceCollector()
```

AST · строки 372–372

```
372 Инициализирует — : FNetTraceCollector(InlinedEventCount)
372 Пустое тело функции.
```

<a id="sym-1488067"></a>

## FNetTraceCollector::Reset

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 374 · prototype

```
void FNetTraceCollector::Reset()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488096)

<a id="sym-1488068"></a>

## FNetTraceCollector::EditEvent

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 376 · function

```
FNetTracePacketContentEvent & FNetTraceCollector::EditEvent(uint32 Index)
```

Возвращает результат индексирования Events значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Events.

Границы Ctags · строки 376–376

```
376 Возвращает Events[Index]
```

<a id="sym-1488069"></a>

## FNetTraceCollector::EditEventNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 377 · function

```
FNetTracePacketContentEvent & FNetTraceCollector::EditEventNoCheck(uint32 Index)
```

Границы Ctags · строки 377–377

```
377 Возвращает Events.GetData()[Index]
```

<a id="sym-1488070"></a>

## FNetTraceCollector::AddReferencedObjectId

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 378 · function

```
void FNetTraceCollector::AddReferencedObjectId(uint64 ObjectId)
```

Передаёт управление ReferencedObjectIds.Add с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 378–378

```
378 Вызывает ReferencedObjectIds.Add(ObjectId)
```

<a id="sym-1488071"></a>

## FNetTraceCollector::CanBeginPacketContentEvent

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 379 · function

```
bool FNetTraceCollector::CanBeginPacketContentEvent() const
```

AST · строки 379–379

```
379 Возвращает CurrentNestingLevel < (MaxNestingLevel - 1)
```

<a id="sym-1488072"></a>

## FNetTraceBunchScope::FNetTraceBunchScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 412 · prototype

```
FNetTraceBunchScope::FNetTraceBunchScope(T & InBunch,uint32 InStartPos,uint32 InHeaderBits,FNetTraceCollector * InCollector)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488092)

<a id="sym-1488073"></a>

## FNetTraceBunchScope::~FNetTraceBunchScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 413 · prototype

```
FNetTraceBunchScope::~FNetTraceBunchScope()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488093)

<a id="sym-1488074"></a>

## FNetTraceOffsetScope::FNetTraceOffsetScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 429 · prototype

```
FNetTraceOffsetScope::FNetTraceOffsetScope(uint32 Offset,FNetTraceCollector * InCollector)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488094)

<a id="sym-1488075"></a>

## FNetTraceOffsetScope::~FNetTraceOffsetScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 430 · prototype

```
FNetTraceOffsetScope::~FNetTraceOffsetScope()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488095)

<a id="sym-1488076"></a>

## FNetTraceObjectTimer::FNetTraceObjectTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 438 · function

```
FNetTraceObjectTimer::FNetTraceObjectTimer(const UE::Net::Private::FNetTimer & InTimer,uint32 InGameInstanceId,uint64 InNetObjectId)
```

AST · строки 438–442

```
439 Инициализирует — : Timer(InTimer) , NetObjectId(InNetObjectId) , GameInstanceId(InGameInstanceId)
442 Пустое тело функции.
```

<a id="sym-1488077"></a>

## FNetTraceObjectPollTimer::FNetTraceObjectPollTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 451 · function

```
FNetTraceObjectPollTimer::FNetTraceObjectPollTimer(const UE::Net::Private::FNetTimer & InTimer,uint32 InGameInstanceId,uint64 InNetObjectId)
```

AST · строки 451–453

```
452 Инициализирует — : FNetTraceObjectTimer(InTimer, InGameInstanceId, InNetObjectId) , bIsWaste(false)
453 Пустое тело функции.
```

<a id="sym-1488078"></a>

## FNetTraceObjectPollTimer::~FNetTraceObjectPollTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 455 · function

```
FNetTraceObjectPollTimer::~FNetTraceObjectPollTimer()
```

AST · строки 455–461

```
457 Если (GameInstanceId != -1)
459   Вызывает FNetTrace::TraceObjectPolled(GameInstanceId, NetObjectId, Timer.GetCyclesSinceStart(), bIsWaste)
```

<a id="sym-1488079"></a>

## FNetTraceObjectQuantizeTimer::FNetTraceObjectQuantizeTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 468 · function

```
FNetTraceObjectQuantizeTimer::FNetTraceObjectQuantizeTimer(const UE::Net::Private::FNetTimer & InTimer,uint32 InGameInstanceId,uint64 InNetObjectId)
```

AST · строки 468–470

```
469 Инициализирует — : FNetTraceObjectTimer(InTimer, InGameInstanceId, InNetObjectId)
470 Пустое тело функции.
```

<a id="sym-1488080"></a>

## FNetTraceObjectQuantizeTimer::~FNetTraceObjectQuantizeTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 472 · function

```
FNetTraceObjectQuantizeTimer::~FNetTraceObjectQuantizeTimer()
```

AST · строки 472–478

```
474 Если (GameInstanceId != -1)
476   Вызывает FNetTrace::TraceObjectQuantized(GameInstanceId, NetObjectId, Timer.GetCyclesSinceStart())
```

<a id="sym-1488081"></a>

## FNetTraceObjectWriteTimer::FNetTraceObjectWriteTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 483 · function

```
FNetTraceObjectWriteTimer::FNetTraceObjectWriteTimer(const UE::Net::Private::FNetTimer & InTimer,uint32 InGameInstanceId,uint64 InNetObjectId)
```

AST · строки 483–485

```
484 Инициализирует — : FNetTraceObjectTimer(InTimer, InGameInstanceId, InNetObjectId)
485 Пустое тело функции.
```

<a id="sym-1488082"></a>

## FNetTraceObjectWriteTimer::~FNetTraceObjectWriteTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 487 · function

```
FNetTraceObjectWriteTimer::~FNetTraceObjectWriteTimer()
```

AST · строки 487–493

```
489 Если (GameInstanceId != -1)
491   Вызывает FNetTrace::TraceObjectWritten(GameInstanceId, NetObjectId, Timer.GetCyclesSinceStart())
```

<a id="sym-1488083"></a>

## FNetTrace::CreateTraceCollector

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 497 · function

```
FNetTraceCollector * FNetTrace::CreateTraceCollector(uint32 Verbosity)
```

AST · строки 497–507

```
499 Если (FNetTrace::GetNetTraceVerbosityEnabled(Verbosity))
501   Возвращает GNetTraceRuntimeVerbosity >= Verbosity ? FNetTrace::CreateTraceCollector() : nullptr
503 Иначе
505   Возвращает nullptr
```

<a id="sym-1488084"></a>

## FNetTrace::GetCollectorAtVerbosity

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 509 · function

```
FNetTraceCollector * FNetTrace::GetCollectorAtVerbosity(FNetTraceCollector * Collector,uint32 CollectorVerbosity)
```

AST · строки 509–519

```
511 Если (GetNetTraceVerbosityEnabled(CollectorVerbosity))
513   Возвращает (FNetTrace::GetTraceVerbosity() >= CollectorVerbosity) ? Collector : nullptr
515 Иначе
517   Возвращает nullptr
```

<a id="sym-1488085"></a>

## FNetTraceEventScope::FNetTraceEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 523 · function

```
FNetTraceEventScope::FNetTraceEventScope(uint64 InObjectId,T & InStream,FNetTraceCollector * InCollector,uint32 Verbosity)
```

AST · строки 523–537

```
524 Инициализирует — : Collector(FNetTrace::GetCollectorAtVerbosity(InCollector, Verbosity)) , Stream(InStream) , EventIndex(FNetTrace::InvalidEventIndex)
528 Если (Collector && Collector->CanBeginPacketContentEvent())
530   Записывает в EventIndex значение FNetTrace::BeginPacketContentEvent(*Collector, ENetTracePacketContentEventType::Object, GetBitStreamPositionForNetTrace(Stream))
531   Записывает в Collector->EditEventNoCheck(EventIndex).ObjectId значение InObjectId
532   Если (InObjectId != 0)
534     Вызывает Collector->AddReferencedObjectId(InObjectId)
```

<a id="sym-1488086"></a>

## FNetTraceEventScope::FNetTraceEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 541 · function

```
FNetTraceEventScope::FNetTraceEventScope(TraceNameFunctor && TraceNameFunc,T & InStream,FNetTraceCollector * InCollector,uint32 Verbosity)
```

AST · строки 541–551

```
542 Инициализирует — : Collector(FNetTrace::GetCollectorAtVerbosity(InCollector, Verbosity)) , Stream(InStream) , EventIndex(FNetTrace::InvalidEventIndex)
546 Если (Collector && Collector->CanBeginPacketContentEvent())
548   Записывает в EventIndex значение FNetTrace::BeginPacketContentEvent(*Collector, ENetTracePacketContentEventType::NameId, GetBitStreamPositionForNetTrace(Stream))
549   Записывает в Collector->EditEventNoCheck(EventIndex).DebugNameId значение TraceNameFunc()
```

<a id="sym-1488087"></a>

## FNetTraceEventScope::~FNetTraceEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 554 · function

```
FNetTraceEventScope::~FNetTraceEventScope()
```

AST · строки 554–560

```
556 Если (EventIndex != FNetTrace::InvalidEventIndex)
558   Вызывает FNetTrace::EndPacketContentEvent(*Collector, EventIndex, GetBitStreamPositionForNetTrace(Stream))
```

<a id="sym-1488088"></a>

## FNetTraceEventScope::ExitScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 563 · function

```
void FNetTraceEventScope::ExitScope()
```

AST · строки 563–570

```
565 Если (EventIndex != FNetTrace::InvalidEventIndex)
567   Вызывает FNetTrace::EndPacketContentEvent(*Collector, EventIndex, GetBitStreamPositionForNetTrace(Stream))
568   Записывает в EventIndex значение FNetTrace::InvalidEventIndex
```

<a id="sym-1488089"></a>

## FNetTraceEventScope::SetEventName

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 573 · function

```
void FNetTraceEventScope::SetEventName(UE::Net::FNetDebugNameId NetTraceNameId)
```

AST · строки 573–579

```
575 Если (EventIndex != FNetTrace::InvalidEventIndex)
577   Записывает в Collector->EditEventNoCheck(EventIndex).DebugNameId значение NetTraceNameId
```

<a id="sym-1488090"></a>

## FNetTraceEventScope::SetEventObjectId

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 582 · function

```
void FNetTraceEventScope::SetEventObjectId(uint64 ObjectId)
```

AST · строки 582–589

```
584 Если (EventIndex != FNetTrace::InvalidEventIndex)
586   Записывает в Collector->EditEventNoCheck(EventIndex).ObjectId значение ObjectId
587   Вызывает Collector->AddReferencedObjectId(ObjectId)
```

<a id="sym-1488091"></a>

## FNetTraceEventScope::IsValid

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 592 · function

```
bool FNetTraceEventScope::IsValid() const
```

Результат определяет оператор != для левого операнда EventIndex и правого операнда FNetTrace::InvalidEventIndex.

AST · строки 592–595

```
594 Возвращает EventIndex != FNetTrace::InvalidEventIndex
```

<a id="sym-1488092"></a>

## FNetTraceBunchScope::FNetTraceBunchScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 599 · function

```
FNetTraceBunchScope::FNetTraceBunchScope(T & InBunch,uint32 InStartPos,uint32 InHeaderBits,FNetTraceCollector * InCollector)
```

AST · строки 599–609

```
600 Инициализирует — : Collector(InCollector) , Bunch(InBunch) , StartPos(InStartPos) , HeaderBits(InHeaderBits)
605 Если (InCollector)
607   Вызывает FNetTrace::BeginBunch(*InCollector)
```

<a id="sym-1488093"></a>

## FNetTraceBunchScope::~FNetTraceBunchScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 612 · function

```
FNetTraceBunchScope::~FNetTraceBunchScope()
```

AST · строки 612–619

```
615 Если (Collector)
617   Вызывает FNetTrace::EndBunch(*Collector, FNetTrace::TraceName(Bunch.ChName), StartPos, HeaderBits, (uint32)Bunch.GetNumBits(), MakeBunchInfo(Bunch))
```

<a id="sym-1488094"></a>

## FNetTraceOffsetScope::FNetTraceOffsetScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 622 · function

```
FNetTraceOffsetScope::FNetTraceOffsetScope(uint32 Offset,FNetTraceCollector * InCollector)
```

AST · строки 622–629

```
623 Инициализирует — : Collector(InCollector)
625 Если (Collector)
627   Вызывает FNetTrace::PushStreamOffset(Collector, Offset)
```

<a id="sym-1488095"></a>

## FNetTraceOffsetScope::~FNetTraceOffsetScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 631 · function

```
FNetTraceOffsetScope::~FNetTraceOffsetScope()
```

AST · строки 631–637

```
633 Если (Collector)
635   Вызывает FNetTrace::PopStreamOffset(Collector)
```

<a id="sym-1488096"></a>

## FNetTraceCollector::Reset

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 640 · function

```
void FNetTraceCollector::Reset()
```

AST · строки 640–650

```
642 Записывает в EventCount значение 0U
643 Записывает в CurrentNestingLevel значение 0U
644 Записывает в LastBunchEventIndex значение 0U
645 Записывает в BunchEventCount значение 0U
646 Записывает в PendingBunchEventIndex значение ~0U
647 Записывает в OffsetStackLevel значение 0U
648 Записывает в OffsetStack[0] значение 0U
649 Вызывает ReferencedObjectIds.Reset()
```

<a id="sym-1488097"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 17 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfig(FName UniqueConfigName,const FString & FilePath)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488114)

<a id="sym-1488098"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 18 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,const FString & ConfigContents)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488115)

<a id="sym-1488099"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 19 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,FUtf8StringView ConfigContents)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488116)

<a id="sym-1488100"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::UnregisterDynamicConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 20 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::UnregisterDynamicConfig(FName UniqueConfigName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488117)

<a id="sym-1488101"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::GetSection

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 22 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::GetSection(const TCHAR * SectionName,TArray<FString> & OutKeyValuePairs)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488118)

<a id="sym-1488102"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::GetArray

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 23 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::GetArray(const TCHAR * SectionName,const TCHAR * ArrayName,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488119)

<a id="sym-1488103"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::OnAppPreExit

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 28 · prototype

```
void UE::Net::Private::FIrisDynamicConfigImpl::OnAppPreExit()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488112)

<a id="sym-1488104"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::GetOrCreateConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 29 · prototype

```
FConfigBranch * UE::Net::Private::FIrisDynamicConfigImpl::GetOrCreateConfig()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488113)

<a id="sym-1488105"></a>

## UE::Net::FIrisDynamicConfig::RegisterDynamicConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 47 · function

```
void UE::Net::FIrisDynamicConfig::RegisterDynamicConfig(FName UniqueConfigName,const FString & FilePath)
```

Передаёт управление Private::IrisDynamicConfig.RegisterDynamicConfig с аргументами UniqueConfigName, FilePath. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Private::IrisDynamicConfig.RegisterDynamicConfig(UniqueConfigName, FilePath)
```

<a id="sym-1488106"></a>

## UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 52 · function

```
void UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,const FString & ConfigContents)
```

Передаёт управление Private::IrisDynamicConfig.RegisterDynamicConfigBuffer с аргументами UniqueConfigName, VirtualFilePath, ConfigContents. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Private::IrisDynamicConfig.RegisterDynamicConfigBuffer(UniqueConfigName, VirtualFilePath, ConfigContents)
```

<a id="sym-1488107"></a>

## UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 57 · function

```
void UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,FUtf8StringView ConfigContents)
```

Передаёт управление Private::IrisDynamicConfig.RegisterDynamicConfigBuffer с аргументами UniqueConfigName, VirtualFilePath, ConfigContents. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Private::IrisDynamicConfig.RegisterDynamicConfigBuffer(UniqueConfigName, VirtualFilePath, ConfigContents)
```

<a id="sym-1488108"></a>

## UE::Net::FIrisDynamicConfig::UnregisterDynamicConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 62 · function

```
void UE::Net::FIrisDynamicConfig::UnregisterDynamicConfig(FName UniqueConfigName)
```

Передаёт управление Private::IrisDynamicConfig.UnregisterDynamicConfig с аргументами UniqueConfigName. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Private::IrisDynamicConfig.UnregisterDynamicConfig(UniqueConfigName)
```

<a id="sym-1488109"></a>

## UE::Net::FIrisDynamicConfig::OnIrisDynamicConfigChange

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 67 · function

```
FIrisDynamicConfig::FOnIrisDynamicConfigChange::RegistrationType & UE::Net::FIrisDynamicConfig::OnIrisDynamicConfigChange()
```

Границы Ctags · строки 67–70

```
69 Возвращает Private::IrisDynamicConfig.OnIrisDynamicConfigChange
```

<a id="sym-1488110"></a>

## UE::Net::FIrisDynamicConfig::GetSection

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 72 · function

```
void UE::Net::FIrisDynamicConfig::GetSection(const TCHAR * SectionName,TArray<FString> & OutKeyValuePairs)
```

Передаёт управление Private::IrisDynamicConfig.GetSection с аргументами SectionName, OutKeyValuePairs. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Private::IrisDynamicConfig.GetSection(SectionName, OutKeyValuePairs)
```

<a id="sym-1488111"></a>

## UE::Net::FIrisDynamicConfig::GetArray

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 77 · function

```
void UE::Net::FIrisDynamicConfig::GetArray(const TCHAR * SectionName,const TCHAR * ArrayName,TArray<FString> & OutValues)
```

Передаёт управление Private::IrisDynamicConfig.GetArray с аргументами SectionName, ArrayName, OutValues. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Private::IrisDynamicConfig.GetArray(SectionName, ArrayName, OutValues)
```

<a id="sym-1488112"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::OnAppPreExit

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 88 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::OnAppPreExit()
```

AST · строки 88–92

```
90 Записывает в IrisConfig значение nullptr
91 Вызывает ConfigCache.Reset()
```

<a id="sym-1488113"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::GetOrCreateConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 94 · function

```
FConfigBranch * UE::Net::Private::FIrisDynamicConfigImpl::GetOrCreateConfig()
```

AST · строки 94–106

```
96 Если (IrisConfig == nullptr)
98   Вызывает ConfigCache.Emplace(EConfigCacheType::Temporary)
99   Записывает в IrisConfig значение &ConfigCache->AddNewBranch(VirtualBranchFileName)
101   Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FIrisDynamicConfigImpl::OnAppPreExit)
104 Вызывает UE_ASSUME(IrisConfig != nullptr)
105 Возвращает IrisConfig
```

<a id="sym-1488114"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 108 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfig(FName UniqueConfigName,const FString & FilePath)
```

AST · строки 108–135

```
110 Если (IsEngineExitRequested())
112   Завершает вызов без значения
115 Если (!ensure(IsInGameThread()))
117   Вызывает UE_LOGF(LogIris, Error, "FIrisDynamicConfig::RegisterDynamicConfig called from non-game thread. IGNORING dynamic config named '%ls'.", ToCStr(UniqueConfigName.ToString()))
118   Завершает вызов без значения
121 Если (ensureMsgf(!ConfigNameToFilePath.Find(UniqueConfigName), TEXT("FIrisDynamicConfig::RegisterDynamicConfig A dynamic config named '%s' has already been registered. IGNORING it."), ToCStr(UniqueConfigName.ToString())))
123   Вызывает ConfigNameToFilePath.Add(UniqueConfigName, FilePath)
126   Объявляет — FConfigModificationTracker ModTracker;
127   Вызывает GetOrCreateConfig()->AddDynamicLayerToHierarchy(FilePath, &ModTracker)
130   Если (const TPair<FName, TSet<FString>>* ModifiedSections = ModTracker.ModifiedSectionsPerBranch.FindArbitraryElement())
132     Вызывает OnIrisDynamicConfigChange.Broadcast(ModifiedSections->Value)
```

<a id="sym-1488115"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 137 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,const FString & ConfigContents)
```

AST · строки 137–172

```
139 Если (IsEngineExitRequested())
141   Завершает вызов без значения
144 Если (!ensure(IsInGameThread()))
146   Вызывает UE_LOGF(LogIris, Error, "FIrisDynamicConfig::RegisterDynamicConfigBuffer called from non-game thread. IGNORING dynamic config named '%ls'.", ToCStr(UniqueConfigName.ToString()))
147   Завершает вызов без значения
150 Если (ConfigContents.IsEmpty())
152   Вызывает UE_LOGF(LogIris, Verbose, "FIrisDynamicConfig::RegisterDynamicConfigBuffer Ignoring empty config named '%ls'", ToCStr(UniqueConfigName.ToString()))
153   Завершает вызов без значения
156 Если (ensureMsgf(!ConfigNameToFilePath.Find(UniqueConfigName), TEXT("FIrisDynamicConfig::RegisterDynamicConfigBuffer A dynamic config named '%s' has already been registered. IGNORING it."), ToCStr(UniqueConfigName.ToString())))
158   Вызывает ConfigNameToFilePath.Add(UniqueConfigName, VirtualFilePath)
161   Объявляет — constexpr EName Tag = NAME_None;
162   Объявляет — constexpr DynamicLayerPriority LayerPriority = DynamicLayerPriority::Unknown;
163   Объявляет — FConfigModificationTracker ModTracker;
164   Вызывает GetOrCreateConfig()->AddDynamicLayerStringToHierarchy(VirtualFilePath, ConfigContents, Tag, LayerPriority, &ModTracker)
167   Если (const TPair<FName, TSet<FString>>* ModifiedSections = ModTracker.ModifiedSectionsPerBranch.FindArbitraryElement())
169     Вызывает OnIrisDynamicConfigChange.Broadcast(ModifiedSections->Value)
```

<a id="sym-1488116"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 174 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,FUtf8StringView ConfigContents)
```

AST · строки 174–178

```
176 Объявляет — const FString ContentsAsString(ConfigContents);
177 Возвращает RegisterDynamicConfigBuffer(UniqueConfigName, VirtualFilePath, ContentsAsString)
```

<a id="sym-1488117"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::UnregisterDynamicConfig

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 180 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::UnregisterDynamicConfig(FName UniqueConfigName)
```

AST · строки 180–207

```
182 Если (IsEngineExitRequested())
184   Завершает вызов без значения
187 Если (!ensure(IsInGameThread()))
189   Вызывает UE_LOGF(LogIris, Error, "FIrisDynamicConfig::UnregisterDynamicConfig called from non-game thread. IGNORING unregistering config named '%ls'.", ToCStr(UniqueConfigName.ToString()))
190   Завершает вызов без значения
193 Объявляет — FString FilePath;
194 Если (!ConfigNameToFilePath.RemoveAndCopyValue(UniqueConfigName, FilePath))
196   Завершает вызов без значения
199 Объявляет — FConfigModificationTracker ModTracker;
200 Вызывает GetOrCreateConfig()->RemoveDynamicLayerFromHierarchy(FilePath, &ModTracker)
203 Если (const TPair<FName,TSet<FString>>* ModifiedSections = ModTracker.ModifiedSectionsPerBranch.FindArbitraryElement())
205   Вызывает OnIrisDynamicConfigChange.Broadcast(ModifiedSections->Value)
```

<a id="sym-1488118"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::GetSection

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 209 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::GetSection(const TCHAR * SectionName,TArray<FString> & OutKeyValuePairs)
```

AST · строки 209–215

```
211 Если (FConfigCacheIni* Config = ConfigCache.GetPtrOrNull())
213   Вызывает Config->GetSection(SectionName, OutKeyValuePairs, VirtualBranchFileName)
```

<a id="sym-1488119"></a>

## UE::Net::Private::FIrisDynamicConfigImpl::GetArray

Source/Runtime/Net/Iris/Private/Iris/Config/IrisDynamicConfig.cpp, строка 217 · function

```
void UE::Net::Private::FIrisDynamicConfigImpl::GetArray(const TCHAR * SectionName,const TCHAR * ArrayName,TArray<FString> & OutValues)
```

AST · строки 217–223

```
219 Если (FConfigCacheIni* Config = ConfigCache.GetPtrOrNull())
221   Вызывает Config->GetArray(SectionName, ArrayName, OutValues, VirtualBranchFileName)
```

<a id="sym-1488120"></a>

## UE::Net::IrisDebugHelper::IrisDebugHelperInternal::__anonf232b6300102

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 47 · function

```
UE::Net::IrisDebugHelper::IrisDebugHelperInternal::__anonf232b6300102(const TArray<FString>& Args)
```

Лямбда AST · строки 47–58

```
46 Захват лямбды — []
48 Если (Args.Num() > 0)
50   Объявляет — uint32 NetId = 0;
51   Вызывает LexFromString(NetId, *Args[0])
52   Записывает в GIrisDebugNetRefHandle значение Private::FNetRefHandleManager::MakeNetRefHandleFromId(NetId)
54 Иначе
56   Записывает в GIrisDebugNetRefHandle значение FNetRefHandle()
```

<a id="sym-1488121"></a>

## UE::Net::IrisDebugHelper::IrisDebugHelperInternal::__anonf232b6300202

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 65 · function

```
UE::Net::IrisDebugHelper::IrisDebugHelperInternal::__anonf232b6300202(const TArray<FString>& Args)
```

Лямбда AST · строки 65–76

```
64 Захват лямбды — []
66 Если (Args.Num() > 0)
68   Объявляет — uint32 InternalIndex = 0;
69   Вызывает LexFromString(InternalIndex, *Args[0])
70   Записывает в GIrisDebugInternalIndex значение InternalIndex
72 Иначе
74   Записывает в GIrisDebugInternalIndex значение 0
```

<a id="sym-1488122"></a>

## UE::Net::IrisDebugHelper::BreakOnObjectName

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 79 · function

```
bool UE::Net::IrisDebugHelper::BreakOnObjectName(UObject * Object)
```

AST · строки 79–88

```
81 Если (IrisDebugHelperInternal::GIrisDebugName.IsEmpty() == false && GetNameSafe(Object).Contains(IrisDebugHelperInternal::GIrisDebugName))
83   Вызывает UE_DEBUG_BREAK()
84   Возвращает true
87 Возвращает false
```

<a id="sym-1488123"></a>

## UE::Net::IrisDebugHelper::FilterDebuggedObject

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 90 · function

```
bool UE::Net::IrisDebugHelper::FilterDebuggedObject(UObject * Object)
```

AST · строки 90–98

```
92 Если (IrisDebugHelperInternal::GIrisDebugName.IsEmpty() || GetNameSafe(Object).Contains(IrisDebugHelperInternal::GIrisDebugName))
94   Возвращает true
97 Возвращает false
```

<a id="sym-1488124"></a>

## UE::Net::IrisDebugHelper::BreakOnNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 100 · function

```
bool UE::Net::IrisDebugHelper::BreakOnNetRefHandle(FNetRefHandle NetRefHandle)
```

AST · строки 100–109

```
102 Если (IrisDebugHelperInternal::GIrisDebugNetRefHandle.IsValid() && IrisDebugHelperInternal::GIrisDebugNetRefHandle == NetRefHandle)
104   Вызывает UE_DEBUG_BREAK()
105   Возвращает true
108 Возвращает false
```

<a id="sym-1488125"></a>

## UE::Net::IrisDebugHelper::BreakOnRPCName

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 111 · function

```
bool UE::Net::IrisDebugHelper::BreakOnRPCName(FName RPCName)
```

AST · строки 111–120

```
113 Если (IrisDebugHelperInternal::GIrisDebugRPCName.IsEmpty() == false && RPCName.GetPlainNameString().Contains(IrisDebugHelperInternal::GIrisDebugRPCName))
115   Вызывает UE_DEBUG_BREAK()
116   Возвращает true
119 Возвращает false
```

<a id="sym-1488126"></a>

## UE::Net::IrisDebugHelper::BreakOnInternalNetRefIndex

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 123 · function

```
bool UE::Net::IrisDebugHelper::BreakOnInternalNetRefIndex(UE::Net::FInternalNetRefIndex InternalIndex)
```

AST · строки 123–132

```
125 Если (IrisDebugHelperInternal::GIrisDebugInternalIndex != 0 && IrisDebugHelperInternal::GIrisDebugInternalIndex == InternalIndex)
127   Вызывает UE_DEBUG_BREAK()
128   Возвращает true
131 Возвращает false
```

<a id="sym-1488127"></a>

## UE::Net::IrisDebugHelper::GetDebugInternalNetRefIndex

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 134 · function

```
UE::Net::FInternalNetRefIndex UE::Net::IrisDebugHelper::GetDebugInternalNetRefIndex()
```

AST · строки 134–137

```
136 Возвращает IrisDebugHelperInternal::GIrisDebugInternalIndex
```

<a id="sym-1488128"></a>

## UE::Net::IrisDebugHelper::GetDebugNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 139 · function

```
FNetRefHandle UE::Net::IrisDebugHelper::GetDebugNetRefHandle()
```

AST · строки 139–142

```
141 Возвращает IrisDebugHelperInternal::GIrisDebugNetRefHandle
```

<a id="sym-1488129"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugObjectName

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 144 · function

```
void UE::Net::IrisDebugHelper::SetIrisDebugObjectName(const ANSICHAR * NameBuffer)
```

AST · строки 144–154

```
146 Если (NameBuffer)
148   Записывает в IrisDebugHelperInternal::GIrisDebugName значение ANSI_TO_TCHAR(NameBuffer)
150 Иначе
152   Записывает в IrisDebugHelperInternal::GIrisDebugName значение FString()
```

<a id="sym-1488130"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 156 · function

```
void UE::Net::IrisDebugHelper::SetIrisDebugNetRefHandle(uint64 NetRefHandleId)
```

AST · строки 156–159

```
158 Записывает в IrisDebugHelperInternal::GIrisDebugNetRefHandle значение Private::FNetRefHandleManager::MakeNetRefHandleFromId(NetRefHandleId)
```

<a id="sym-1488131"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugRPCName

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 161 · function

```
void UE::Net::IrisDebugHelper::SetIrisDebugRPCName(const ANSICHAR * NameBuffer)
```

AST · строки 161–171

```
163 Если (NameBuffer)
165   Записывает в IrisDebugHelperInternal::GIrisDebugRPCName значение ANSI_TO_TCHAR(NameBuffer)
167 Иначе
169   Записывает в IrisDebugHelperInternal::GIrisDebugRPCName значение FString()
```

<a id="sym-1488132"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndex

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 173 · function

```
void UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndex(UE::Net::FInternalNetRefIndex InternalIndex)
```

Выполняет присваивание IrisDebugHelperInternal::GIrisDebugInternalIndex из InternalIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в IrisDebugHelperInternal::GIrisDebugInternalIndex значение InternalIndex
```

<a id="sym-1488133"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaNetHandle

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 178 · function

```
void UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaNetHandle(FNetRefHandle RefHandle)
```

AST · строки 178–206

```
180 Объявляет — using namespace UE::Net::Private;
182 Если (!RefHandle.IsValid())
184   Записывает в IrisDebugHelperInternal::GIrisDebugNetRefHandle значение RefHandle
185   Записывает в IrisDebugHelperInternal::GIrisDebugInternalIndex значение InvalidInternalNetRefIndex
186   Завершает вызов без значения
189 Объявляет — UReplicationSystem* ReplicationSystem = GetReplicationSystem(RefHandle.GetReplicationSystemId());
190 Если (!ReplicationSystem)
192   Завершает вызов без значения
195 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = ReplicationSystem->GetReplicationSystemInternal();
196 Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
198 Объявляет — const FInternalNetRefIndex InternalNetRefIndex = NetRefHandleManager.GetInternalIndex(RefHandle);
199 Если (!InternalNetRefIndex)
201   Завершает вызов без значения
204 Записывает в IrisDebugHelperInternal::GIrisDebugNetRefHandle значение RefHandle
205 Записывает в IrisDebugHelperInternal::GIrisDebugInternalIndex значение InternalNetRefIndex
```

<a id="sym-1488134"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaObject

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 208 · function

```
void UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaObject(UObject * Instance)
```

AST · строки 208–239

```
210 Объявляет — using namespace UE::Net::Private;
212 Если (!Instance)
214   Записывает в IrisDebugHelperInternal::GIrisDebugNetRefHandle значение FNetRefHandle()
215   Записывает в IrisDebugHelperInternal::GIrisDebugInternalIndex значение InvalidInternalNetRefIndex
216   Завершает вызов без значения
220 Перебор — for (const UReplicationSystem* ReplicationSystem : FReplicationSystemFactory::GetAllReplicationSystems())
222   Если (ReplicationSystem)
224     Если (const UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>())
226       Объявляет — FNetRefHandle Handle = Bridge->GetReplicatedRefHandle(Instance);
227       Если (Handle.IsValid())
229         Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
230         Объявляет — FInternalNetRefIndex InternalIndex = NetRefHandleManager.GetInternalIndex(Handle);
232         Записывает в IrisDebugHelperInternal::GIrisDebugNetRefHandle значение Handle
233         Записывает в IrisDebugHelperInternal::GIrisDebugInternalIndex значение InternalIndex
234         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1488135"></a>

## UE::Net::IrisDebugHelper::GetReplicationSystemForDebug

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 242 · function

```
UReplicationSystem * UE::Net::IrisDebugHelper::GetReplicationSystemForDebug(uint32 Id)
```

Возвращает результат GetReplicationSystem с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает GetReplicationSystem(Id)
```

<a id="sym-1488136"></a>

## UE::Net::IrisDebugHelper::Init

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 249 · function

```
uint64 UE::Net::IrisDebugHelper::Init()
```

AST · строки 249–271

```
251 Объявляет — uint64 FunctionReferenceAccumulator = uint64(0);
253 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(GetReplicationSystemForDebug)
254 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugOutputNetObjectState)
255 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugNetObjectStateToString)
256 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugOutputNetObjectProtocolReferences)
257 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugNetObject)
258 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugNetObjectById)
259 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugNetRefHandle)
260 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugNetRefHandleById)
261 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugInternalNetRefIndex)
262 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(DebugNetObjectProtocolReferencesToString)
263 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(SetIrisDebugObjectName)
264 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(SetIrisDebugNetRefHandle)
265 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(SetIrisDebugInternalNetRefIndex)
266 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(SetIrisDebugInternalNetRefIndexViaNetHandle)
267 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(SetIrisDebugInternalNetRefIndexViaObject)
268 Вызывает UE_NET_FORCE_REFERENCE_DEBUGFUNCTION(SetIrisDebugRPCName)
270 Возвращает FunctionReferenceAccumulator
```

<a id="sym-1488137"></a>

## UE::Net::IrisDebugHelper::NetObjectStateToString

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 275 · function

```
void UE::Net::IrisDebugHelper::NetObjectStateToString(FStringBuilderBase & StringBuilder,FNetRefHandle RefHandle)
```

AST · строки 275–331

```
277 Объявляет — using namespace UE::Net::Private;
279 Если (!RefHandle.IsValid())
281   Завершает вызов без значения
284 Объявляет — UReplicationSystem* ReplicationSystem = GetReplicationSystem(RefHandle.GetReplicationSystemId());
285 Если (!ReplicationSystem)
287   Завершает вызов без значения
290 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = ReplicationSystem->GetReplicationSystemInternal();
291 Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
293 Объявляет — const FInternalNetRefIndex InternalNetRefIndex = NetRefHandleManager.GetInternalIndex(RefHandle);
294 Если (!InternalNetRefIndex)
296   Завершает вызов без значения
299 Объявляет — const bool bIsServer = ReplicationSystem->IsServer();
300 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalNetRefIndex);
301 Объявляет — const uint8* InternalStateBuffer = bIsServer ? NetRefHandleManager.GetReplicatedObjectStateBufferNoCheck(InternalNetRefIndex) : ReplicatedObjectData.ReceiveStateBuffer;
302 Если (ReplicatedObjectData.InstanceProtocol == nullptr || InternalStateBuffer == nullptr)
304   Завершает вызов без значения
307 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
311 Объявляет — FReplicationConnections& Connections = ReplicationSystemInternal->GetConnections();
312 Объявляет — const uint32 FirstValidConnectionId = Connections.GetValidConnections().FindFirstOne();
315 Объявляет — FInternalNetSerializationContext InternalContext;
316 Объявляет — FInternalNetSerializationContext::FInitParameters InternalContextInitParams;
317 Записывает в InternalContextInitParams.ReplicationSystem значение ReplicationSystem
318 Записывает в InternalContextInitParams.PackageMap значение ReplicationSystemInternal->GetIrisObjectReferencePackageMap()
319 Записывает в InternalContextInitParams.ObjectResolveContext.RemoteNetTokenStoreState значение FirstValidConnectionId == FNetBitArray::InvalidIndex ? nullptr :ReplicationSystem->GetNetTokenStore()->GetRemoteNetTokenStoreState(FirstValidConnectionId)
320 Записывает в InternalContextInitParams.ObjectResolveContext.ConnectionId значение (FirstValidConnectionId == FNetBitArray::InvalidIndex ? InvalidConnectionId : FirstValidConnectionId)
321 Вызывает InternalContext.Init(InternalContextInitParams)
323 Объявляет — FNetSerializationContext NetSerializationContext;
324 Вызывает NetSerializationContext.SetInternalContext(&InternalContext)
325 Вызывает NetSerializationContext.SetLocalConnectionId(InternalContextInitParams.ObjectResolveContext.ConnectionId)
327 Операция — StringBuilder << TEXT("State for ") << RefHandle
328 Вызывает StringBuilder.Appendf(TEXT(" of type %s\n"), Protocol->DebugName->Name)
330 Вызывает FReplicationInstanceOperations::OutputInternalStateToString(NetSerializationContext, StringBuilder, nullptr, InternalStateBuffer, ReplicatedObjectData.InstanceProtocol, ReplicatedObjectData.Protocol)
```

<a id="sym-1488138"></a>

## UE::Net::IrisDebugHelper::DebugOutputNetObjectState

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 333 · function

```
void UE::Net::IrisDebugHelper::DebugOutputNetObjectState(uint64 NetRefHandleId,uint32 ReplicationSystemId)
```

AST · строки 333–342

```
335 Объявляет — const FNetRefHandle RefHandle = Private::FNetRefHandleManager::MakeNetRefHandle(NetRefHandleId, ReplicationSystemId);
337 Объявляет — TStringBuilder<4096> StringBuilder;
339 Вызывает NetObjectStateToString(StringBuilder, RefHandle)
341 Вызывает FPlatformMisc::LowLevelOutputDebugString(StringBuilder.ToString())
```

<a id="sym-1488139"></a>

## UE::Net::IrisDebugHelper::DebugNetObjectStateToString

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 344 · function

```
const TCHAR * UE::Net::IrisDebugHelper::DebugNetObjectStateToString(uint32 NetRefHandleId,uint32 ReplicationSystemId)
```

AST · строки 344–353

```
346 Объявляет — static TStringBuilder<4096> StringBuilder;
348 Вызывает StringBuilder.Reset()
349 Объявляет — const FNetRefHandle RefHandle = Private::FNetRefHandleManager::MakeNetRefHandle(NetRefHandleId, ReplicationSystemId);
350 Вызывает NetObjectStateToString(StringBuilder, RefHandle)
352 Возвращает StringBuilder.ToString()
```

<a id="sym-1488140"></a>

## UE::Net::IrisDebugHelper::DebugNetObject

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 355 · function

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetObject(UObject * Instance)
```

AST · строки 355–388

```
357 Объявляет — using namespace UE::Net::Private;
358 Объявляет — FNetReplicatedObjectDebugInfo Info = {};
361 Перебор — for (const UReplicationSystem* ReplicationSystem : FReplicationSystemFactory::GetAllReplicationSystems())
363   Если (ReplicationSystem)
365     Если (const UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>())
367       Объявляет — FNetRefHandle Handle = Bridge->GetReplicatedRefHandle(Instance);
368       Если (Handle.IsValid())
370         Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
371         Записывает в Info.InternalNetRefIndex значение NetRefHandleManager.GetInternalIndex(Handle)
373         Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(Info.InternalNetRefIndex);
375         Записывает в Info.RefHandle значение &ObjectData.RefHandle
376         Записывает в Info.Protocol значение ObjectData.Protocol
377         Записывает в Info.InstanceProtocol значение ObjectData.InstanceProtocol
378         Записывает в Info.ReplicationSystem значение ReplicationSystem
379         Записывает в Info.Object значение NetRefHandleManager.GetReplicatedInstances()[Info.InternalNetRefIndex]
381         Возвращает Info
387 Возвращает Info
```

<a id="sym-1488141"></a>

## UE::Net::IrisDebugHelper::DebugNetObjectById

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 390 · function

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetObjectById(UObject * Instance,uint32 ReplicationSystemId)
```

AST · строки 390–420

```
392 Объявляет — using namespace UE::Net::Private;
393 Объявляет — FNetReplicatedObjectDebugInfo Info = {};
395 Объявляет — const UReplicationSystem* ReplicationSystem = GetReplicationSystemForDebug(ReplicationSystemId);
396 Если (ReplicationSystem)
398   Если (const UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>())
400     Объявляет — FNetRefHandle Handle = Bridge->GetReplicatedRefHandle(Instance);
401     Если (Handle.IsValid())
403       Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
404       Записывает в Info.InternalNetRefIndex значение NetRefHandleManager.GetInternalIndex(Handle)
406       Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(Info.InternalNetRefIndex);
408       Записывает в Info.RefHandle значение &ObjectData.RefHandle
409       Записывает в Info.Protocol значение ObjectData.Protocol
410       Записывает в Info.InstanceProtocol значение ObjectData.InstanceProtocol
411       Записывает в Info.ReplicationSystem значение ReplicationSystem
412       Записывает в Info.Object значение NetRefHandleManager.GetReplicatedInstances()[Info.InternalNetRefIndex]
414       Возвращает Info
419 Возвращает Info
```

<a id="sym-1488142"></a>

## UE::Net::IrisDebugHelper::DebugNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 422 · function

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetRefHandle(FNetRefHandle Handle)
```

AST · строки 422–425

```
424 Возвращает DebugNetRefHandleById(Handle.GetId(), Handle.GetReplicationSystemId())
```

<a id="sym-1488143"></a>

## UE::Net::IrisDebugHelper::DebugNetRefHandleById

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 427 · function

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetRefHandleById(uint64 NetRefHandleId,uint32 ReplicationSystemId)
```

AST · строки 427–459

```
429 Объявляет — using namespace UE::Net::Private;
430 Объявляет — FNetReplicatedObjectDebugInfo Info = {};
434 Объявляет — const UReplicationSystem* ReplicationSystem = GetReplicationSystemForDebug(ReplicationSystemId);
435 Если (ReplicationSystem)
437   Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
438   Объявляет — FNetRefHandle IncompleteHandle = FNetRefHandleManager::MakeNetRefHandle(NetRefHandleId, ReplicationSystemId);
439   Объявляет — const uint32 InternalNetRefIndex = Info.InternalNetRefIndex = NetRefHandleManager.GetInternalIndex(IncompleteHandle);
440   Если (InternalNetRefIndex != InvalidInternalNetRefIndex)
442     Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalNetRefIndex);
443     Если (ObjectData.RefHandle == IncompleteHandle)
445       Записывает в Info.RefHandle значение &ObjectData.RefHandle
446       Записывает в Info.InternalNetRefIndex значение InternalNetRefIndex
447       Записывает в Info.Protocol значение ObjectData.Protocol
448       Записывает в Info.InstanceProtocol значение ObjectData.InstanceProtocol
449       Записывает в Info.ReplicationSystem значение ReplicationSystem
450       Записывает в Info.Object значение NetRefHandleManager.GetReplicatedInstances()[InternalNetRefIndex]
452       Возвращает Info
458 Возвращает Info
```

<a id="sym-1488144"></a>

## UE::Net::IrisDebugHelper::DebugInternalNetRefIndex

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 461 · function

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugInternalNetRefIndex(uint32 InternalIndex,uint32 ReplicationSystemId)
```

AST · строки 461–492

```
463 Объявляет — using namespace UE::Net::Private;
464 Объявляет — FNetReplicatedObjectDebugInfo Info = {};
468 Объявляет — const UReplicationSystem* ReplicationSystem = GetReplicationSystemForDebug(ReplicationSystemId);
469 Если (ReplicationSystem)
471   Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
472   Если (InternalIndex != InvalidInternalNetRefIndex)
474     Объявляет — FNetRefHandle ObjectHandle = NetRefHandleManager.GetNetRefHandleFromInternalIndex(InternalIndex);
475     Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalIndex);
476     Если (ObjectData.RefHandle == ObjectHandle)
478       Записывает в Info.RefHandle значение &ObjectData.RefHandle
479       Записывает в Info.InternalNetRefIndex значение InternalIndex
480       Записывает в Info.Protocol значение ObjectData.Protocol
481       Записывает в Info.InstanceProtocol значение ObjectData.InstanceProtocol
482       Записывает в Info.ReplicationSystem значение ReplicationSystem
483       Записывает в Info.Object значение NetRefHandleManager.GetReplicatedInstances()[InternalIndex]
485       Возвращает Info
491 Возвращает Info
```

<a id="sym-1488145"></a>

## UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 494 · function

```
void UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString(FStringBuilderBase & StringBuilder,FReplicationProtocolIdentifier ProtocolId,uint32 ReplicationSystemId)
```

AST · строки 494–526

```
496 Объявляет — using namespace UE::Net::Private;
498 Объявляет — UReplicationSystem* ReplicationSystem = GetReplicationSystem(ReplicationSystemId);
499 Если (!ReplicationSystem)
501   Завершает вызов без значения
504 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = ReplicationSystem->GetReplicationSystemInternal();
505 Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
506 Объявляет — const FReplicationProtocolManager& ProtocolManager = ReplicationSystemInternal->GetReplicationProtocolManager();
509 Вызывает ProtocolManager.ForEachProtocol(ProtocolId, [&StringBuilder, &NetRefHandleManager](const FReplicationProtocol* Protocol, const FObjectKey TemplateKey) { StringBuilder << TEXT("Protocol: ") << ToCStr(Protocol->DebugName); StringBuilder.Appendf(TEXT("Id: 0x%x Created From : 0x%p"), Protocol->ProtocolIdentifier, TemplateKey.ResolveObjectPtrEvenIfGarbage()) << TEXT(" Used by : \n"); auto FindMatchingProtocol = [&StringBuilder, &Protocol, &NetRefHandleManager](uint32 InternalObjectIndex) { const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex); if (ObjectData.Protocol == Protocol) { StringBuilder << ObjectData.RefHandle << TEXT(" ( InternalIndex: ") << InternalObjectIndex << TEXT(", )\n"); } }; NetRefHandleManager.GetAssignedInternalIndicesView().ForAllSetBits(FindMatchingProtocol); } )
```

<a id="sym-1488146"></a>

## UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString::__anonf232b6300302

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 510 · function

```
UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString::__anonf232b6300302(const FReplicationProtocol* Protocol, const FObjectKey TemplateKey)
```

Лямбда AST · строки 510–524

```
509 Захват лямбды — [&StringBuilder, &NetRefHandleManager]
511 Операция — StringBuilder << TEXT("Protocol: ") << ToCStr(Protocol->DebugName)
512 Операция — StringBuilder.Appendf(TEXT("Id: 0x%x Created From : 0x%p"), Protocol->ProtocolIdentifier, TemplateKey.ResolveObjectPtrEvenIfGarbage()) << TEXT(" Used by : \n")
514 Объявляет — auto FindMatchingProtocol = [&StringBuilder, &Protocol, &NetRefHandleManager](uint32 InternalObjectIndex) { const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex); if (ObjectData.Protocol == Protocol) { StringBuilder << ObjectData.RefHandle << TEXT(" ( InternalIndex: ") << InternalObjectIndex << TEXT(", )\n"); } };
523 Вызывает NetRefHandleManager.GetAssignedInternalIndicesView().ForAllSetBits(FindMatchingProtocol)
```

<a id="sym-1488147"></a>

## UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString::__anonf232b6300302::__anonf232b6300402

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 515 · function

```
UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString::__anonf232b6300302::__anonf232b6300402(uint32 InternalObjectIndex)
```

Лямбда AST · строки 515–521

```
514 Захват лямбды — [&StringBuilder, &Protocol, &NetRefHandleManager]
516 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex);
517 Если (ObjectData.Protocol == Protocol)
519   Операция — StringBuilder << ObjectData.RefHandle << TEXT(" ( InternalIndex: ") << InternalObjectIndex << TEXT(", )\n")
```

<a id="sym-1488148"></a>

## UE::Net::IrisDebugHelper::DebugOutputNetObjectProtocolReferences

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 528 · function

```
void UE::Net::IrisDebugHelper::DebugOutputNetObjectProtocolReferences(FReplicationProtocolIdentifier ProtocolId,uint32 ReplicationSystemId)
```

AST · строки 528–536

```
530 Объявляет — TStringBuilder<4096> StringBuilder;
531 Вызывает StringBuilder.Reset()
533 Вызывает NetObjectProtocolReferencesToString(StringBuilder, ProtocolId, ReplicationSystemId)
535 Вызывает FPlatformMisc::LowLevelOutputDebugString(StringBuilder.ToString())
```

<a id="sym-1488149"></a>

## UE::Net::IrisDebugHelper::DebugNetObjectProtocolReferencesToString

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDebugging.cpp, строка 538 · function

```
const TCHAR * UE::Net::IrisDebugHelper::DebugNetObjectProtocolReferencesToString(FReplicationProtocolIdentifier ProtocolId,uint32 ReplicationSystemId)
```

AST · строки 538–546

```
540 Объявляет — static TStringBuilder<4096> StringBuilder;
541 Вызывает StringBuilder.Reset()
543 Вызывает NetObjectProtocolReferencesToString(StringBuilder, ProtocolId, ReplicationSystemId)
545 Возвращает StringBuilder.ToString()
```

<a id="sym-1488150"></a>

## UE::Net::FIrisDelegates::GetCriticalErrorDetectedDelegate

Source/Runtime/Net/Iris/Private/Iris/Core/IrisDelegates.cpp, строка 9 · function

```
FIrisCriticalErrorDetected & UE::Net::FIrisDelegates::GetCriticalErrorDetectedDelegate()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FIrisCriticalErrorDetected CriticalErrorDelegate;
12 Возвращает CriticalErrorDelegate
```

<a id="sym-1488151"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogIris)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1488152"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogIrisFiltering)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1488153"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogIrisNetCull)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1488154"></a>

## UE::Net::FIrisLogOnceTracker::ShouldLog

Source/Runtime/Net/Iris/Private/Iris/Core/IrisLogUtils.cpp, строка 10 · function

```
bool UE::Net::FIrisLogOnceTracker::ShouldLog(uint32 Hash) const
```

AST · строки 10–15

```
12 Объявляет — bool bAlreadySet = false;
13 Вызывает LoggedHashes.Emplace(Hash, &bAlreadySet)
14 Возвращает !bAlreadySet
```

<a id="sym-1488155"></a>

## UE::Net::FIrisLogOnceTracker::ShouldLog

Source/Runtime/Net/Iris/Private/Iris/Core/IrisLogUtils.cpp, строка 17 · function

```
bool UE::Net::FIrisLogOnceTracker::ShouldLog(const FName & Name) const
```

AST · строки 17–20

```
19 Возвращает ShouldLog(::GetTypeHashHelper(Name))
```

<a id="sym-1488156"></a>

## LLM_DEFINE_TAG

Source/Runtime/Net/Iris/Private/Iris/Core/IrisMemoryTracker.cpp, строка 13 · prototype

```
LLM_DEFINE_TAG(Iris,NAME_None,NAME_None,GET_STATFNAME (STAT_IrisLLM),GET_STATFNAME (STAT_NetworkingSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

Комментарий исходника

```
Tag name, display name, parent tag name, stat name, summary stat name
```

<a id="sym-1488157"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 6 · prototype

```
CSV_DEFINE_CATEGORY(IrisClient,IRIS_CLIENT_PROFILER_ENABLE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1488158"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 7 · prototype

```
CSV_DEFINE_CATEGORY(IrisClientDetailObjectCreate,IRIS_CLIENT_PROFILER_ENABLE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1488159"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 8 · prototype

```
CSV_DEFINE_CATEGORY(IrisClientDetailRepNotify,IRIS_CLIENT_PROFILER_ENABLE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1488160"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 9 · prototype

```
CSV_DEFINE_CATEGORY(IrisClientDetailRPC,IRIS_CLIENT_PROFILER_ENABLE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1488161"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 10 · prototype

```
CSV_DEFINE_CATEGORY(IrisClientBlockedByAsyncLoading,IRIS_CLIENT_PROFILER_ENABLE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1488162"></a>

## UE::Net::FClientProfiler::RecordObjectCreate

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 32 · function

```
void UE::Net::FClientProfiler::RecordObjectCreate(FName ObjectName,bool bIsSubObject)
```

AST · строки 32–49

```
34 Вызывает FCsvProfiler::RecordCustomStat("ClientObjectCreate", CSV_CATEGORY_INDEX(IrisClient), 1, ECsvCustomStatOp::Accumulate)
35 Если (!bIsSubObject)
37   Вызывает FCsvProfiler::RecordCustomStat("ClientObjectCreateRoot", CSV_CATEGORY_INDEX(IrisClient), 1, ECsvCustomStatOp::Accumulate)
40 Ветка препроцессора — #if IRIS_CLIENT_PROFILER_DETAILED
41   Если (UE::Net::Private::bEnableDetailedClientProfiler)
43     Если (!bIsSubObject)
45       Вызывает FCsvProfiler::RecordCustomStat(ObjectName, CSV_CATEGORY_INDEX(IrisClientDetailObjectCreate), 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1488163"></a>

## UE::Net::FClientProfiler::RecordRepNotify

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 51 · function

```
void UE::Net::FClientProfiler::RecordRepNotify(FName RepNotifyName)
```

AST · строки 51–61

```
53 Вызывает FCsvProfiler::RecordCustomStat("RepNotifyCount", CSV_CATEGORY_INDEX(IrisClient), 1, ECsvCustomStatOp::Accumulate)
55 Ветка препроцессора — #if IRIS_CLIENT_PROFILER_DETAILED
56   Если (UE::Net::Private::bEnableDetailedClientProfiler)
58     Вызывает FCsvProfiler::RecordCustomStat(RepNotifyName, CSV_CATEGORY_INDEX(IrisClientDetailRepNotify), 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1488164"></a>

## UE::Net::FClientProfiler::RecordRPC

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 63 · function

```
void UE::Net::FClientProfiler::RecordRPC(FName RPCName)
```

AST · строки 63–73

```
65 Вызывает FCsvProfiler::RecordCustomStat("CallCountRPC", CSV_CATEGORY_INDEX(IrisClient), 1, ECsvCustomStatOp::Accumulate)
67 Ветка препроцессора — #if IRIS_CLIENT_PROFILER_DETAILED
68   Если (UE::Net::Private::bEnableDetailedClientProfiler)
70     Вызывает FCsvProfiler::RecordCustomStat(RPCName, CSV_CATEGORY_INDEX(IrisClientDetailRPC), 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1488165"></a>

## UE::Net::FClientProfiler::RecordBlockedReplication

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 75 · function

```
void UE::Net::FClientProfiler::RecordBlockedReplication(const TCHAR * BlockedObject,int32 NumBlockedAssets,float BlockedTime)
```

AST · строки 75–78

```
77 Вызывает FCsvProfiler::RecordEventf(CSV_CATEGORY_INDEX(IrisClientBlockedByAsyncLoading), TEXT("ReplicatedObject: %s has been blocked waiting for async loading of %d assets for %f secs"), BlockedObject, NumBlockedAssets, BlockedTime)
```

<a id="sym-1488166"></a>

## UE::Net::FClientProfiler::IsCapturing

Source/Runtime/Net/Iris/Private/Iris/Core/IrisProfiler.cpp, строка 80 · function

```
bool UE::Net::FClientProfiler::IsCapturing()
```

AST · строки 80–83

```
82 Возвращает FCsvProfiler::Get()->IsCapturing()
```

<a id="sym-1488167"></a>

## FMemoryLayoutUtil::GetTotalSizeIncludingAlignment

Source/Runtime/Net/Iris/Private/Iris/Core/MemoryLayoutUtil.h, строка 30 · function

```
SIZE_T FMemoryLayoutUtil::GetTotalSizeIncludingAlignment(const FLayout & Layout)
```

Возвращает результат Align с аргументами Layout.CurrentOffset, Layout.MaxAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Align(Layout.CurrentOffset, Layout.MaxAlignment)
```

<a id="sym-1488168"></a>

## FMemoryLayoutUtil::AddToLayout

Source/Runtime/Net/Iris/Private/Iris/Core/MemoryLayoutUtil.h, строка 33 · function

```
void FMemoryLayoutUtil::AddToLayout(FLayout & Layout,FOffsetAndSize & OutOffsetAndSize,SIZE_T ItemSize,SIZE_T ItemAlignment,SIZE_T ItemCount)
```

AST · строки 33–43

```
35 Объявляет — const SIZE_T CurrentAlignedOffset = Align(Layout.CurrentOffset, ItemAlignment);
36 Объявляет — const SIZE_T TotalItemSize = ItemSize * ItemCount;
38 Записывает в OutOffsetAndSize.Offset значение CurrentAlignedOffset
39 Записывает в OutOffsetAndSize.Size значение TotalItemSize
41 Записывает в Layout.CurrentOffset значение CurrentAlignedOffset + TotalItemSize
42 Записывает в Layout.MaxAlignment значение FMath::Max<SIZE_T>(ItemAlignment, Layout.MaxAlignment)
```

<a id="sym-1488169"></a>

## FMemoryLayoutUtil::AddToLayout

Source/Runtime/Net/Iris/Private/Iris/Core/MemoryLayoutUtil.h, строка 47 · function

```
void FMemoryLayoutUtil::AddToLayout(FLayout & Layout,FOffsetAndSize & OutOffsetAndSize,SIZE_T Count)
```

AST · строки 47–47

```
47 Вызывает AddToLayout(Layout, OutOffsetAndSize, sizeof(T), alignof(T), Count)
```

<a id="sym-1488170"></a>

## UDataStream::~UDataStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 8 · function

```
UDataStream::~UDataStream()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1488171"></a>

## UDataStream::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 12 · function

```
UDataStream::EWriteResult UDataStream::BeginWrite(const FBeginWriteParameters & Params)
```

AST · строки 12–15

```
14 Возвращает EWriteResult::HasMoreData
```

<a id="sym-1488172"></a>

## UDataStream::EndWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 17 · function

```
void UDataStream::EndWrite()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1488173"></a>

## UDataStream::Init

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 21 · function

```
void UDataStream::Init(const FInitParameters & Params)
```

Выполняет присваивание DataStreamInitParameters из Params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в DataStreamInitParameters значение Params
```

<a id="sym-1488174"></a>

## UDataStream::Deinit

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 26 · function

```
void UDataStream::Deinit()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1488175"></a>

## UDataStream::Update

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 30 · function

```
void UDataStream::Update(const FUpdateParameters & Params)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1488176"></a>

## UDataStream::HasDebugDataToSend

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 34 · function

```
bool UDataStream::HasDebugDataToSend() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1488177"></a>

## LexToString

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 39 · function

```
const TCHAR * LexToString(const UDataStream::EDataStreamState State)
```

AST · строки 39–52

```
41 Объявляет — static const TCHAR* Names[] = { TEXT("Invalid"), TEXT("PendingCreate"), TEXT("WaitOnCreateConfirmation"), TEXT("Open"), TEXT("PendingClose"), TEXT("WaitOnCloseConfirmation"), };
49 Операция — static_assert(UE_ARRAY_COUNT(Names) == uint32(UDataStream::EDataStreamState::Count), "Missing names for one or more values of EDataStreamState.");
51 Возвращает State < UDataStream::EDataStreamState::Count ? Names[(uint32)State] : TEXT("")
```

<a id="sym-1488178"></a>

## UDataStream::GetState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 54 · function

```
const UDataStream::EDataStreamState UDataStream::GetState() const
```

AST · строки 54–64

```
56 Если (DataStreamInitParameters.DataStreamManager)
58   Возвращает DataStreamInitParameters.DataStreamManager->GetStreamState(GetDataStreamName())
60 Иначе
62   Возвращает EDataStreamState::Invalid
```

<a id="sym-1488179"></a>

## UDataStream::RequestClose

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStream.cpp, строка 66 · function

```
void UDataStream::RequestClose()
```

AST · строки 66–72

```
68 Если (DataStreamInitParameters.DataStreamManager)
70   Вызывает DataStreamInitParameters.DataStreamManager->CloseStream(GetDataStreamName())
```

<a id="sym-1488180"></a>

## UDataStreamDefinitions::UDataStreamDefinitions

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 10 · function

```
UDataStreamDefinitions::UDataStreamDefinitions()
```

AST · строки 10–13

```
11 Инициализирует — : bFixupComplete(false)
12 Пустое тело функции.
```

<a id="sym-1488181"></a>

## UDataStreamDefinitions::FixupDefinitions

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 15 · function

```
void UDataStreamDefinitions::FixupDefinitions()
```

AST · строки 15–36

```
17 Если (bFixupComplete)
19   Завершает вызов без значения
22 Объявляет — int32 CurrentStreamIndex = 0;
23 Перебор — for (FDataStreamDefinition& Definition : DataStreamDefinitions)
25   Вызывает UE_CLOGF(DataStreamDefinitions.ContainsByPredicate([Name = Definition.DataStreamName, &Definition](const FDataStreamDefinition& ExistingDefinition) { return Name == ExistingDefinition.DataStreamName && &Definition != &ExistingDefinition; }), LogIris, Error, "DataStream name is defined multiple times: %ls.", *Definition.DataStreamName.GetPlainNameString())
26   Вызывает UE_CLOGF(!StaticEnum<EDataStreamSendStatus>()->IsValidEnumValue(int8(Definition.DefaultSendStatus)), LogIris, Error, "Invalid DataStreamSendStatus %u for DataStream %ls.", unsigned(Definition.DefaultSendStatus), *Definition.DataStreamName.GetPlainNameString())
28   Записывает в Definition.Class значение StaticLoadClass(UDataStream::StaticClass(), nullptr, *Definition.ClassName.ToString(), nullptr, LOAD_Quiet)
30   Вызывает UE_CLOGF(Definition.Class == nullptr, LogIris, Error, "DataStream class could not be loaded: %ls", *Definition.ClassName.GetPlainNameString())
32   Записывает в Definition.StreamIndex значение CurrentStreamIndex++
35 Записывает в bFixupComplete значение true
```

<a id="sym-1488182"></a>

## UDataStreamDefinitions::FixupDefinitions::__anondcbc6cac0102

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 25 · function

```
UDataStreamDefinitions::FixupDefinitions::__anondcbc6cac0102(const FDataStreamDefinition& ExistingDefinition)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — [Name = Definition.DataStreamName, &Definition]
25 Возвращает Name == ExistingDefinition.DataStreamName && &Definition != &ExistingDefinition
```

<a id="sym-1488183"></a>

## UDataStreamDefinitions::GetStreamIndex

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 38 · function

```
int32 UDataStreamDefinitions::GetStreamIndex(const FDataStreamDefinition & Definition)
```

AST · строки 38–41

```
40 Возвращает Definition.StreamIndex
```

<a id="sym-1488184"></a>

## UDataStreamDefinitions::FindDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 43 · function

```
const FDataStreamDefinition * UDataStreamDefinitions::FindDefinition(const FName Name) const
```

AST · строки 43–46

```
45 Возвращает DataStreamDefinitions.FindByPredicate([Name](const FDataStreamDefinition& Definition) { return Name == Definition.DataStreamName; })
```

<a id="sym-1488185"></a>

## UDataStreamDefinitions::FindDefinition::__anondcbc6cac0202

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 45 · function

```
UDataStreamDefinitions::FindDefinition::__anondcbc6cac0202(const FDataStreamDefinition& Definition)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [Name]
45 Возвращает Name == Definition.DataStreamName
```

<a id="sym-1488186"></a>

## UDataStreamDefinitions::FindDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 48 · function

```
const FDataStreamDefinition * UDataStreamDefinitions::FindDefinition(int32 StreamIndex) const
```

AST · строки 48–51

```
50 Возвращает DataStreamDefinitions.FindByPredicate([StreamIndex](const FDataStreamDefinition& Definition) { return StreamIndex == Definition.StreamIndex; })
```

<a id="sym-1488187"></a>

## UDataStreamDefinitions::FindDefinition::__anondcbc6cac0302

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 50 · function

```
UDataStreamDefinitions::FindDefinition::__anondcbc6cac0302(const FDataStreamDefinition& Definition)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [StreamIndex]
50 Возвращает StreamIndex == Definition.StreamIndex
```

<a id="sym-1488188"></a>

## UDataStreamDefinitions::GetStreamNamesToAutoCreateOrRegister

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.cpp, строка 53 · function

```
void UDataStreamDefinitions::GetStreamNamesToAutoCreateOrRegister(TArray<FName> & OutStreamNames) const
```

AST · строки 53–62

```
55 Перебор — for (const FDataStreamDefinition& Definition : DataStreamDefinitions)
57   Если (Definition.bAutoCreate || Definition.bDynamicCreate)
59     Вызывает OutStreamNames.Add(Definition.DataStreamName)
```

<a id="sym-1488189"></a>

## FDataStreamDefinition::GetStreamIndex

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 40 · prototype

```
int32 FDataStreamDefinition::GetStreamIndex() const
```

Комментарий исходника

```
Get the assigned stream index
```

<a id="sym-1488190"></a>

## UDataStreamDefinitions::UDataStreamDefinitions

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 53 · prototype

```
UDataStreamDefinitions::UDataStreamDefinitions()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488180)

<a id="sym-1488191"></a>

## UDataStreamDefinitions::FixupDefinitions

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 58 · prototype

```
void UDataStreamDefinitions::FixupDefinitions()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488181)

<a id="sym-1488192"></a>

## UDataStreamDefinitions::FindDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 59 · prototype

```
const FDataStreamDefinition * UDataStreamDefinitions::FindDefinition(const FName Name) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488184)

<a id="sym-1488193"></a>

## UDataStreamDefinitions::FindDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 60 · prototype

```
const FDataStreamDefinition * UDataStreamDefinitions::FindDefinition(int32 StreamIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488186)

<a id="sym-1488194"></a>

## UDataStreamDefinitions::GetStreamIndex

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 61 · prototype

```
int32 UDataStreamDefinitions::GetStreamIndex(const FDataStreamDefinition & Definition)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488183)

<a id="sym-1488195"></a>

## UDataStreamDefinitions::GetStreamNamesToAutoCreateOrRegister

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 62 · prototype

```
void UDataStreamDefinitions::GetStreamNamesToAutoCreateOrRegister(TArray<FName> & OutStreamNames) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488188)

<a id="sym-1488196"></a>

## UDataStreamDefinitions::ReadWriteDataStreamDefinitions

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 73 · function

```
TArray<FDataStreamDefinition> & UDataStreamDefinitions::ReadWriteDataStreamDefinitions()
```

Границы Ctags · строки 73–73

```
73 Возвращает DataStreamDefinitions
```

<a id="sym-1488197"></a>

## UDataStreamDefinitions::ReadWriteFixupComplete

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamDefinitions.h, строка 74 · function

```
bool & UDataStreamDefinitions::ReadWriteFixupComplete()
```

Границы Ctags · строки 74–74

```
74 Возвращает bFixupComplete
```

<a id="sym-1488198"></a>

## UDataStreamManager::FImpl::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 31 · prototype

```
UDataStreamManager::FImpl::FRIEND_ENUM_CLASS_FLAGS(ECreateDataStreamFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1488199"></a>

## UDataStreamManager::FImpl::FImpl

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 34 · prototype

```
UDataStreamManager::FImpl::FImpl()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488255)

<a id="sym-1488200"></a>

## UDataStreamManager::FImpl::~FImpl

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 35 · prototype

```
UDataStreamManager::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488256)

<a id="sym-1488201"></a>

## UDataStreamManager::FImpl::Init

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 37 · prototype

```
void UDataStreamManager::FImpl::Init(const UDataStream::FInitParameters & InitParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488202"></a>

## UDataStreamManager::FImpl::Deinit

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 38 · prototype

```
void UDataStreamManager::FImpl::Deinit()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488258)

<a id="sym-1488203"></a>

## UDataStreamManager::FImpl::Update

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 40 · prototype

```
void UDataStreamManager::FImpl::Update(const FUpdateParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488259)

<a id="sym-1488204"></a>

## UDataStreamManager::FImpl::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 42 · prototype

```
EWriteResult UDataStreamManager::FImpl::BeginWrite(const UDataStream::FBeginWriteParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488261)

<a id="sym-1488205"></a>

## UDataStreamManager::FImpl::WriteData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 43 · prototype

```
UDataStream::EWriteResult UDataStreamManager::FImpl::WriteData(UE::Net::FNetSerializationContext & context,FDataStreamRecord const * & OutRecord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488206"></a>

## UDataStreamManager::FImpl::EndWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 44 · prototype

```
void UDataStreamManager::FImpl::EndWrite()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488262)

<a id="sym-1488207"></a>

## UDataStreamManager::FImpl::ReadData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 45 · prototype

```
void UDataStreamManager::FImpl::ReadData(UE::Net::FNetSerializationContext & context)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488269)

<a id="sym-1488208"></a>

## UDataStreamManager::FImpl::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 46 · prototype

```
void UDataStreamManager::FImpl::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488270)

<a id="sym-1488209"></a>

## UDataStreamManager::FImpl::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 47 · prototype

```
bool UDataStreamManager::FImpl::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488272)

<a id="sym-1488210"></a>

## UDataStreamManager::FImpl::HasDebugDataToSend

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 48 · prototype

```
bool UDataStreamManager::FImpl::HasDebugDataToSend() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488271)

<a id="sym-1488211"></a>

## UDataStreamManager::FImpl::CreateStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 50 · prototype

```
ECreateDataStreamResult UDataStreamManager::FImpl::CreateStream(const FName StreamName,ECreateDataStreamFlags Flags=ECreateDataStreamFlags::None)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488275)

<a id="sym-1488212"></a>

## UDataStreamManager::FImpl::CloseStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 51 · prototype

```
void UDataStreamManager::FImpl::CloseStream(const FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488273)

<a id="sym-1488213"></a>

## UDataStreamManager::FImpl::GetStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 53 · prototype

```
const UDataStream * UDataStreamManager::FImpl::GetStream(const FName StreamName) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488277)

<a id="sym-1488214"></a>

## UDataStreamManager::FImpl::GetStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 54 · prototype

```
UDataStream * UDataStreamManager::FImpl::GetStream(const FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488278)

<a id="sym-1488215"></a>

## UDataStreamManager::FImpl::SetSendStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 56 · prototype

```
void UDataStreamManager::FImpl::SetSendStatus(const FName StreamName,EDataStreamSendStatus Status)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488279)

<a id="sym-1488216"></a>

## UDataStreamManager::FImpl::GetSendStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 57 · prototype

```
EDataStreamSendStatus UDataStreamManager::FImpl::GetSendStatus(const FName StreamName) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488280)

<a id="sym-1488217"></a>

## UDataStreamManager::FImpl::GetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 59 · prototype

```
EDataStreamState UDataStreamManager::FImpl::GetStreamState(const FName StreamName) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488281)

<a id="sym-1488218"></a>

## UDataStreamManager::FImpl::GetNetExports

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 61 · prototype

```
UE::Net::Private::FNetExports & UDataStreamManager::FImpl::GetNetExports()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488285)

<a id="sym-1488219"></a>

## UDataStreamManager::FImpl::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 63 · prototype

```
void UDataStreamManager::FImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488286)

<a id="sym-1488220"></a>

## UDataStreamManager::FImpl::FindStreamByName::FindStreamByName

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 68 · function

```
UDataStreamManager::FImpl::FindStreamByName::FindStreamByName(FName InName)
```

AST · строки 68–68

```
68 Инициализирует — : Name(InName)
68 Пустое тело функции.
```

<a id="sym-1488221"></a>

## UDataStreamManager::FImpl::FindStreamByName::operator ()

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 70 · function

```
bool UDataStreamManager::FImpl::FindStreamByName::operator ()(const UDataStream * Stream) const
```

AST · строки 70–70

```
70 Возвращает Stream && Name.IsEqual(Stream->GetFName(), ENameCase::IgnoreCase, false)
```

<a id="sym-1488222"></a>

## UDataStreamManager::FImpl::FindStreamByName::operator ()

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 71 · function

```
bool UDataStreamManager::FImpl::FindStreamByName::operator ()(const FDataStreamDefinition & Definition) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Definition.DataStreamName.

AST · строки 71–71

```
71 Возвращает Name == Definition.DataStreamName
```

<a id="sym-1488223"></a>

## UDataStreamManager::FImpl::InitRecordStorage

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 85 · prototype

```
void UDataStreamManager::FImpl::InitRecordStorage()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488282)

<a id="sym-1488224"></a>

## UDataStreamManager::FImpl::InitStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 86 · prototype

```
void UDataStreamManager::FImpl::InitStream(UDataStream * Stream,FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488283)

<a id="sym-1488225"></a>

## UDataStreamManager::FImpl::InitStreams

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 87 · prototype

```
void UDataStreamManager::FImpl::InitStreams()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488284)

<a id="sym-1488226"></a>

## UDataStreamManager::FImpl::DestroyStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 88 · prototype

```
void UDataStreamManager::FImpl::DestroyStream(uint32 StreamIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488260)

<a id="sym-1488227"></a>

## UDataStreamManager::FImpl::SetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 89 · prototype

```
void UDataStreamManager::FImpl::SetStreamState(uint32 StreamIndex,EDataStreamState NewState)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488266)

<a id="sym-1488228"></a>

## UDataStreamManager::FImpl::GetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 90 · prototype

```
EDataStreamState UDataStreamManager::FImpl::GetStreamState(uint32 StreamIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488265)

<a id="sym-1488229"></a>

## UDataStreamManager::FImpl::CreateStreamFromDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 91 · prototype

```
ECreateDataStreamResult UDataStreamManager::FImpl::CreateStreamFromDefinition(const FDataStreamDefinition & Definition,ECreateDataStreamFlags Flags)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488274)

<a id="sym-1488230"></a>

## UDataStreamManager::FImpl::CreateStreamFromIndex

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 92 · prototype

```
ECreateDataStreamResult UDataStreamManager::FImpl::CreateStreamFromIndex(int32 StreamIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488276)

<a id="sym-1488231"></a>

## UDataStreamManager::FImpl::MarkStreamStateDirty

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 93 · prototype

```
void UDataStreamManager::FImpl::MarkStreamStateDirty(uint32 StreamIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488264)

<a id="sym-1488232"></a>

## UDataStreamManager::FImpl::HandleReceivedStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 94 · prototype

```
void UDataStreamManager::FImpl::HandleReceivedStreamState(UE::Net::FNetSerializationContext & Context,uint32 StreamIndex,EDataStreamState RecvdState)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488267)

<a id="sym-1488233"></a>

## UDataStreamManager::UDataStreamManager

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 115 · function

```
UDataStreamManager::UDataStreamManager()
```

AST · строки 115–121

```
117 Если (!HasAnyFlags(RF_ClassDefaultObject))
119   Записывает в Impl значение MakePimpl<FImpl>()
```

<a id="sym-1488234"></a>

## UDataStreamManager::~UDataStreamManager

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 123 · function

```
UDataStreamManager::~UDataStreamManager()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1488235"></a>

## UDataStreamManager::Init

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 127 · function

```
void UDataStreamManager::Init(const UDataStream::FInitParameters & InitParams)
```

AST · строки 127–131

```
129 Объявляет — UDataStream::FInitParameters Params(this, InitParams);
130 Вызывает Impl->Init(Params)
```

<a id="sym-1488236"></a>

## UDataStreamManager::Deinit

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 133 · function

```
void UDataStreamManager::Deinit()
```

Передаёт управление Impl->Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Impl->Deinit()
```

<a id="sym-1488237"></a>

## UDataStreamManager::Update

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 138 · function

```
void UDataStreamManager::Update(const FUpdateParameters & Params)
```

Передаёт управление Impl->Update с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Impl->Update(Params)
```

<a id="sym-1488238"></a>

## UDataStreamManager::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 143 · function

```
UDataStream::EWriteResult UDataStreamManager::BeginWrite(const UDataStream::FBeginWriteParameters & Params)
```

Возвращает результат Impl->BeginWrite с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Impl->BeginWrite(Params)
```

<a id="sym-1488239"></a>

## UDataStreamManager::EndWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 148 · function

```
void UDataStreamManager::EndWrite()
```

Передаёт управление Impl->EndWrite без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Impl->EndWrite()
```

<a id="sym-1488240"></a>

## UDataStreamManager::WriteData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 153 · function

```
UDataStream::EWriteResult UDataStreamManager::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

Возвращает результат Impl->WriteData с аргументами Context, OutRecord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает Impl->WriteData(Context, OutRecord)
```

<a id="sym-1488241"></a>

## UDataStreamManager::ReadData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 158 · function

```
void UDataStreamManager::ReadData(UE::Net::FNetSerializationContext & Context)
```

Возвращает результат Impl->ReadData с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Impl->ReadData(Context)
```

<a id="sym-1488242"></a>

## UDataStreamManager::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 163 · function

```
void UDataStreamManager::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

Возвращает результат Impl->ProcessPacketDeliveryStatus с аргументами Status, Record. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает Impl->ProcessPacketDeliveryStatus(Status, Record)
```

<a id="sym-1488243"></a>

## UDataStreamManager::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 168 · function

```
bool UDataStreamManager::HasAcknowledgedAllReliableData() const
```

Возвращает результат Impl->HasAcknowledgedAllReliableData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает Impl->HasAcknowledgedAllReliableData()
```

<a id="sym-1488244"></a>

## UDataStreamManager::HasDebugDataToSend

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 173 · function

```
bool UDataStreamManager::HasDebugDataToSend() const
```

Возвращает результат Impl->HasDebugDataToSend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает Impl->HasDebugDataToSend()
```

<a id="sym-1488245"></a>

## UDataStreamManager::IsKnownStreamDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 178 · function

```
bool UDataStreamManager::IsKnownStreamDefinition(const FName StreamName)
```

AST · строки 178–182

```
180 Объявляет — const UDataStreamDefinitions* StreamDefinitions = GetDefault<UDataStreamDefinitions>();
181 Возвращает StreamDefinitions->FindDefinition(StreamName) != nullptr
```

<a id="sym-1488246"></a>

## UDataStreamManager::CreateStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 184 · function

```
ECreateDataStreamResult UDataStreamManager::CreateStream(const FName StreamName)
```

Возвращает результат Impl->CreateStream с аргументами StreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Impl->CreateStream(StreamName)
```

<a id="sym-1488247"></a>

## UDataStreamManager::GetStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 189 · function

```
UDataStream * UDataStreamManager::GetStream(const FName StreamName)
```

Возвращает результат Impl->GetStream с аргументами StreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает Impl->GetStream(StreamName)
```

<a id="sym-1488248"></a>

## UDataStreamManager::GetStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 194 · function

```
const UDataStream * UDataStreamManager::GetStream(const FName StreamName) const
```

Возвращает результат Impl->GetStream с аргументами StreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает Impl->GetStream(StreamName)
```

<a id="sym-1488249"></a>

## UDataStreamManager::CloseStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 199 · function

```
void UDataStreamManager::CloseStream(const FName StreamName)
```

Передаёт управление Impl->CloseStream с аргументами StreamName. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает Impl->CloseStream(StreamName)
```

<a id="sym-1488250"></a>

## UDataStreamManager::GetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 204 · function

```
UDataStream::EDataStreamState UDataStreamManager::GetStreamState(const FName StreamName) const
```

Возвращает результат Impl->GetStreamState с аргументами StreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Impl->GetStreamState(StreamName)
```

<a id="sym-1488251"></a>

## UDataStreamManager::SetSendStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 209 · function

```
void UDataStreamManager::SetSendStatus(const FName StreamName,EDataStreamSendStatus Status)
```

Возвращает результат Impl->SetSendStatus с аргументами StreamName, Status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Impl->SetSendStatus(StreamName, Status)
```

<a id="sym-1488252"></a>

## UDataStreamManager::GetSendStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 214 · function

```
EDataStreamSendStatus UDataStreamManager::GetSendStatus(const FName StreamName) const
```

Возвращает результат Impl->GetSendStatus с аргументами StreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает Impl->GetSendStatus(StreamName)
```

<a id="sym-1488253"></a>

## UDataStreamManager::GetNetExports

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 219 · function

```
UE::Net::Private::FNetExports & UDataStreamManager::GetNetExports()
```

Возвращает результат Impl->GetNetExports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–222

```
221 Возвращает Impl->GetNetExports()
```

<a id="sym-1488254"></a>

## UDataStreamManager::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 224 · function

```
void UDataStreamManager::AddReferencedObjects(UObject * Object,FReferenceCollector & Collector)
```

AST · строки 224–233

```
226 Вызывает Super::AddReferencedObjects(Object, Collector)
228 Объявляет — UDataStreamManager* StreamManager = CastChecked<UDataStreamManager>(Object);
229 Если (FImpl* Impl = StreamManager->Impl.Get())
231   Вызывает Impl->AddReferencedObjects(Collector)
```

<a id="sym-1488255"></a>

## UDataStreamManager::FImpl::FImpl

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 236 · function

```
UDataStreamManager::FImpl::FImpl()
```

Границы Ctags · строки 236–238

```
237 Пустое тело функции.
```

<a id="sym-1488256"></a>

## UDataStreamManager::FImpl::~FImpl

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 240 · function

```
UDataStreamManager::FImpl::~FImpl()
```

Границы Ctags · строки 240–242

```
241 Пустое тело функции.
```

<a id="sym-1488257"></a>

## UDataStreamManager::FImpl::Init

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 244 · function

```
void UDataStreamManager::FImpl::Init(const UDataStreamManager::FInitParameters & InitParams)
```

Границы Ctags · строки 244–251

```
246 Записывает в InitParameters значение InitParams
247 Записывает в InitParameters.NetExports значение &NetExports
249 Вызывает InitRecordStorage()
250 Вызывает InitStreams()
```

<a id="sym-1488258"></a>

## UDataStreamManager::FImpl::Deinit

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 253 · function

```
void UDataStreamManager::FImpl::Deinit()
```

Границы Ctags · строки 253–274

```
256 Цикл — for (SIZE_T RecordIt = 0, RecordEndIt = Records.Count(); RecordIt != RecordEndIt; ++RecordIt)
258   Объявляет — const FDataStreamRecord* const Record = Records.Peek();
259   Вызывает ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus::Discard, Record)
262 Перебор — for (UDataStream* Stream : Streams)
264   Если (IsValid(Stream))
266     Вызывает Stream->Deinit()
267     Вызывает Stream->MarkAsGarbage()
271 Вызывает Streams.Reset()
272 Вызывает StreamSendStatus.Reset()
273 Вызывает StreamState.Reset()
```

<a id="sym-1488259"></a>

## UDataStreamManager::FImpl::Update

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 276 · function

```
void UDataStreamManager::FImpl::Update(const FUpdateParameters & Params)
```

Границы Ctags · строки 276–285

```
278 Перебор — for (UDataStream* Stream : Streams)
280   Если (IsValid(Stream))
282     Вызывает Stream->Update(Params)
```

<a id="sym-1488260"></a>

## UDataStreamManager::FImpl::DestroyStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 287 · function

```
void UDataStreamManager::FImpl::DestroyStream(uint32 StreamIndex)
```

Границы Ctags · строки 287–298

```
289 Объявляет — UDataStream* Stream = Streams[StreamIndex];
290 Если (IsValid(Stream))
292   Вызывает Stream->Deinit()
293   Вызывает Stream->MarkAsGarbage()
294   Записывает в Streams[StreamIndex] значение nullptr
295   Записывает в StreamState[StreamIndex] значение EDataStreamState::Invalid
296   Записывает в StreamSendStatus[StreamIndex] значение EDataStreamSendStatus::Pause
```

<a id="sym-1488261"></a>

## UDataStreamManager::FImpl::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 300 · function

```
UDataStreamManager::EWriteResult UDataStreamManager::FImpl::BeginWrite(const UDataStream::FBeginWriteParameters & Params)
```

Границы Ctags · строки 300–328

```
302 Объявляет — const SIZE_T StreamCount = Streams.Num();
303 Если (StreamCount == 0)
305   Возвращает EWriteResult::NoData
308 Объявляет — TObjectPtr<UDataStream>* StreamData = Streams.GetData();
309 Объявляет — const EDataStreamSendStatus* SendStatusData = StreamSendStatus.GetData();
310 Объявляет — const EDataStreamState* StreamStateData = StreamState.GetData();
312 Объявляет — UDataStream::EWriteResult CombinedWriteResult = DirtyStreamsMask == 0U ? UDataStream::EWriteResult::NoData : UDataStream::EWriteResult::HasMoreData;
314 Цикл — for (SIZE_T StreamIt = 0, StreamEndIt = StreamCount; StreamIt != StreamEndIt; ++StreamIt)
316   Объявляет — UDataStream* Stream = StreamData[StreamIt];
317   Объявляет — const EDataStreamSendStatus SendStatus = SendStatusData[StreamIt];
318   Если (SendStatus == EDataStreamSendStatus::Pause)
320     Переходит к следующей итерации — continue;
323   Объявляет — const EWriteResult WriteResult = Stream->BeginWrite(Params);
324   Записывает в CombinedWriteResult значение (CombinedWriteResult == EWriteResult::HasMoreData || WriteResult == EWriteResult::HasMoreData) ? EWriteResult::HasMoreData : WriteResult
327 Возвращает CombinedWriteResult
```

<a id="sym-1488262"></a>

## UDataStreamManager::FImpl::EndWrite

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 330 · function

```
void UDataStreamManager::FImpl::EndWrite()
```

Границы Ctags · строки 330–348

```
332 Объявляет — const SIZE_T StreamCount = Streams.Num();
334 Объявляет — TObjectPtr<UDataStream>* StreamData = Streams.GetData();
335 Объявляет — const EDataStreamSendStatus* SendStatusData = StreamSendStatus.GetData();
337 Цикл — for (SIZE_T StreamIt = 0, StreamEndIt = StreamCount; StreamIt != StreamEndIt; ++StreamIt)
339   Объявляет — UDataStream* Stream = StreamData[StreamIt];
340   Объявляет — const EDataStreamSendStatus SendStatus = SendStatusData[StreamIt];
341   Если (SendStatus == EDataStreamSendStatus::Pause)
343     Переходит к следующей итерации — continue;
346   Вызывает Stream->EndWrite()
```

<a id="sym-1488263"></a>

## UDataStreamManager::FImpl::WriteData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 350 · function

```
UDataStreamManager::EWriteResult UDataStreamManager::FImpl::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

Границы Ctags с фрагментами · строки 350–536

```
352 Объявляет — using namespace UE::Net;
353 Объявляет — using namespace UE::Net::Private;
355 Объявляет — const int32 StreamCount = Streams.Num();
356 Если (StreamCount <= 0)
358   Возвращает EWriteResult::NoData
362 Если (Records.Count() == Records.AllocatedCapacity())
364   Вызывает ensureMsgf(false, TEXT("DataStreamManager record storage is full."))
365   Возвращает EWriteResult::NoData
368 Объявляет — FRecord TempRecord;
369 Вызывает TempRecord.DataStreamRecords.SetNumZeroed(StreamCount)
370 Объявляет — FDataStreamRecord const** TempStreamRecords = TempRecord.DataStreamRecords.GetData();
372 Объявляет — FNetBitStreamWriter ManagerStream = Context.GetBitStreamWriter()->CreateSubstream();
374 Вызывает ManagerStream.WriteBits(0U, StreamCountBitCount)
376 Вызывает ManagerStream.WriteBits(0U, StreamCount)
378 Объявляет — const bool bHasStreamsWithDirtyState = DirtyStreamsMask != 0U;
379 Если (ManagerStream.WriteBool(bHasStreamsWithDirtyState))
381   Вызывает ManagerStream.WriteBits(DirtyStreamsMask, StreamCount)
384 Объявляет — TObjectPtr<UDataStream>* StreamData = Streams.GetData();
385 Объявляет — const EDataStreamSendStatus* SendStatusData = StreamSendStatus.GetData();
387 Объявляет — UDataStream::EWriteResult CombinedWriteResult = bHasStreamsWithDirtyState ? UDataStream::EWriteResult::Ok : UDataStream::EWriteResult::NoData;
390 Если (bHasStreamsWithDirtyState)
392   Объявляет — TArray<EDataStreamState> OldStreamState = StreamState;
393   Цикл — for (uint32 StreamIt = 0U, StreamEndIt = StreamCount, CurrentStreamMask = 1U; StreamIt != StreamEndIt; ++StreamIt, CurrentStreamMask += CurrentStreamMask)
395     Если (DirtyStreamsMask & CurrentStreamMask)
397       Объявляет — const EDataStreamState State = GetStreamState(StreamIt);
399       Вызывает ManagerStream.WriteBits((uint32)State, StreamStateBitCount)
400       Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("WriteStreamState for StreamIndex: %u, State: %s"), StreamIt, LexToString(State))
401       Выбор ветви — switch (State)
403         Ветка EDataStreamState::PendingCreate
406           Вызывает SetStreamState(StreamIt, EDataStreamState::WaitOnCreateConfirmation)
407           Выходит из ближайшего цикла или switch — break;
409         Ветка EDataStreamState::PendingClose
412           Объявляет — UDataStream* Stream = Streams[StreamIt];
413           Если (Stream->HasAcknowledgedAllReliableData())
415             Вызывает SetStreamState(StreamIt, EDataStreamState::WaitOnCloseConfirmation)
417           Выходит из ближайшего цикла или switch — break;
419         Ветка default
421           Выходит из ближайшего цикла или switch — break;
429 Если (ManagerStream.IsOverflown())
431   Вызывает Context.GetBitStreamWriter()->DiscardSubstream(ManagerStream)
432   Возвращает EWriteResult::NoData
437 Вызывает NetExports.InitExportRecordForPacket()
440 Объявляет — FNetExportContext::FBatchExports CurrentPacketBatchExports;
441 Объявляет — FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(Context, CurrentPacketBatchExports);
443 Объявляет — uint32 DataStreamMask = 0;
444 Цикл — for (uint32 StreamIt = 0U, StreamEndIt = StreamCount, CurrentStreamMask = 1U; StreamIt != StreamEndIt; ++StreamIt, CurrentStreamMask += CurrentStreamMask)
446   Объявляет — UDataStream* Stream = StreamData[StreamIt];
447   Объявляет — const EDataStreamSendStatus SendStatus = SendStatusData[StreamIt];
448   Если (SendStatus == EDataStreamSendStatus::Pause)
450     Переходит к следующей итерации — continue;
454   Объявляет — const EDataStreamState State = StreamState[StreamIt];
455   Если (!(State == EDataStreamState::Open || State == EDataStreamState::PendingClose))
457     Переходит к следующей итерации — continue;
460   Объявляет — FNetBitStreamWriter SubBitStream = ManagerStream.CreateSubstream();
461   Объявляет — FNetSerializationContext SubContext = Context.MakeSubContext(&SubBitStream);
463   Объявляет — const FDataStreamRecord* SubRecord = nullptr;
464   Объявляет — const EWriteResult WriteResult = Stream->WriteData(SubContext, SubRecord);
465   Если (WriteResult == EWriteResult::NoData || SubContext.HasError())
467     Вызывает checkf(SubRecord == nullptr, TEXT("DataStream '%s' provided a record despite errors or returning NoData."), ToCStr(Stream->GetFName().GetPlainNameString()))
468     Вызывает ManagerStream.DiscardSubstream(SubBitStream)
470     Если (SubContext.HasError())
472       Вызывает Context.SetError(SubContext.GetError(), false)
473       Выходит из ближайшего цикла или switch — break;
475     Иначе
477       Переходит к следующей итерации — continue;
482   Если (SubBitStream.GetPosBits() > 0U)
484     Обновляет DataStreamMask операцией |= с CurrentStreamMask
485     Записывает в TempStreamRecords[StreamIt] значение SubRecord
487   Иначе
489     Вызывает ensureMsgf(SubRecord == nullptr, TEXT("DataStream '%s' provided a record despite not writing any data."), ToCStr(Stream->GetFName().GetPlainNameString()))
492   Вызывает ManagerStream.CommitSubstream(SubBitStream)
495   Записывает в CombinedWriteResult значение (CombinedWriteResult == EWriteResult::HasMoreData || WriteResult == EWriteResult::HasMoreData) ? EWriteResult::HasMoreData : WriteResult
498 Если (!(DataStreamMask || bHasStreamsWithDirtyState))
500   Вызывает Context.GetBitStreamWriter()->DiscardSubstream(ManagerStream)
502   Записывает в CombinedWriteResult значение EWriteResult::NoData
504 Иначе
508   Объявляет — const uint32 CurrentBitPos = ManagerStream.GetPosBits();
509   Вызывает ManagerStream.Seek(0)
510   Вызывает ManagerStream.WriteBits(StreamCount - 1U, StreamCountBitCount)
511   Вызывает ManagerStream.WriteBits(DataStreamMask, StreamCount)
512   Вызывает ManagerStream.Seek(CurrentBitPos)
513   Вызывает Context.GetBitStreamWriter()->CommitSubstream(ManagerStream)
517   Записывает в TempRecord.DataStreamMask значение DataStreamMask
518   Записывает в TempRecord.DataStreamStateMask значение DirtyStreamsMask
519   Записывает в DirtyStreamsMask значение 0U
521   Объявляет — FRecord*& Record = Records.Enqueue_GetRef();
522   Записывает в *Record значение MoveTemp(TempRecord)
524   Записывает в OutRecord значение Record
527   Вызывает NetExports.CommitExportsToRecord(ExportScope)
528   Вызывает NetExports.PushExportRecordForPacket()
534 Объявляет — UE_CLANG_SUPPRESS return CombinedWriteResult;
```

<a id="sym-1488264"></a>

## UDataStreamManager::FImpl::MarkStreamStateDirty

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 538 · function

```
void UDataStreamManager::FImpl::MarkStreamStateDirty(uint32 StreamIndex)
```

Границы Ctags · строки 538–541

```
540 Обновляет DirtyStreamsMask операцией |= с 1U << StreamIndex
```

<a id="sym-1488265"></a>

## UDataStreamManager::FImpl::GetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 543 · function

```
UDataStream::EDataStreamState UDataStreamManager::FImpl::GetStreamState(uint32 StreamIndex) const
```

Возвращает результат индексирования StreamState значением StreamIndex. Проверка допустимости индекса внутри оператора [] зависит от типа StreamState.

Границы Ctags · строки 543–546

```
545 Возвращает StreamState[StreamIndex]
```

<a id="sym-1488266"></a>

## UDataStreamManager::FImpl::SetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 548 · function

```
void UDataStreamManager::FImpl::SetStreamState(uint32 StreamIndex,EDataStreamState NewState)
```

Границы Ctags · строки 548–680

```
550 Объявляет — const EDataStreamState CurrentState = StreamState[StreamIndex];
552 Выбор ветви — switch (CurrentState)
554   Ветка EDataStreamState::Invalid
556     Если (NewState == EDataStreamState::Invalid)
559       Переходит к метке — goto AcceptStateChange;
561     Иначе
561       Если (NewState == EDataStreamState::PendingCreate)
564         Переходит к метке — goto AcceptStateChange;
567     Выходит из ближайшего цикла или switch — break;
569   Ветка EDataStreamState::PendingCreate
571     Если (NewState == EDataStreamState::Invalid)
574       Переходит к метке — goto AcceptStateChange;
576     Иначе
576       Если (NewState == EDataStreamState::WaitOnCreateConfirmation)
579         Переходит к метке — goto AcceptStateChange;
582     Выходит из ближайшего цикла или switch — break;
584   Ветка EDataStreamState::WaitOnCreateConfirmation
586     Если (NewState == EDataStreamState::PendingCreate)
589       Переходит к метке — goto AcceptStateChange;
591     Иначе
591       Если (NewState == EDataStreamState::PendingClose)
594         Переходит к метке — goto AcceptStateChange;
596       Иначе
596         Если (NewState == EDataStreamState::Open)
599           Переходит к метке — goto AcceptStateChange;
602         Иначе
602           Если (NewState == EDataStreamState::Invalid)
605             Переходит к метке — goto AcceptStateChange;
608     Выходит из ближайшего цикла или switch — break;
610   Ветка EDataStreamState::Open
612     Если (NewState == EDataStreamState::PendingClose)
615       Переходит к метке — goto AcceptStateChange;
617     Иначе
617       Если (NewState == EDataStreamState::Open)
621         Завершает вызов без значения
624     Выходит из ближайшего цикла или switch — break;
626   Ветка EDataStreamState::PendingClose
628     Если (NewState == EDataStreamState::PendingClose)
631       Переходит к метке — goto AcceptStateChange;
633     Иначе
633       Если (NewState == EDataStreamState::WaitOnCloseConfirmation)
636         Переходит к метке — goto AcceptStateChange;
638       Иначе
638         Если (NewState == EDataStreamState::Open)
642           Завершает вызов без значения
645     Выходит из ближайшего цикла или switch — break;
647   Ветка EDataStreamState::WaitOnCloseConfirmation
649     Если (NewState == EDataStreamState::PendingClose)
652       Переходит к метке — goto AcceptStateChange;
654     Иначе
654       Если (NewState == EDataStreamState::WaitOnCloseConfirmation)
657         Переходит к метке — goto AcceptStateChange;
659       Иначе
659         Если (NewState == EDataStreamState::Invalid)
662           Переходит к метке — goto AcceptStateChange;
665     Выходит из ближайшего цикла или switch — break;
667   Ветка default
668     Выходит из ближайшего цикла или switch — break;
669 Операция — ;
671 Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("SetDataStreamState Reject: for StreamIndex: %u, CurrentState: %s, NewState: %s"), StreamIndex, LexToString(CurrentState), LexToString(NewState))
672 Вызывает ensure(false)
673 Завершает вызов без значения
675 Операция — AcceptStateChange: UE_LOG_DATASTREAM_CONN(Verbose, TEXT("SetDataStreamState Accept: for StreamIndex: %u, CurrentState: %s, NewState: %s"), StreamIndex, LexToString(CurrentState), LexToString(NewState));
677 Записывает в StreamState[StreamIndex] значение NewState
678 Вызывает MarkStreamStateDirty(StreamIndex)
679 Завершает вызов без значения
```

<a id="sym-1488267"></a>

## UDataStreamManager::FImpl::HandleReceivedStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 682 · function

```
void UDataStreamManager::FImpl::HandleReceivedStreamState(UE::Net::FNetSerializationContext & Context,uint32 StreamIndex,EDataStreamState RecvdState)
```

Границы Ctags · строки 682–839

```
684 Объявляет — UDataStream* DataStream = Streams[StreamIndex];
685 Объявляет — const EDataStreamState CurrentState = GetStreamState(StreamIndex);
687 Объявляет — auto HandleUnexpectedState = [&CurrentState, &RecvdState, &StreamIndex, &Context, this]() { UE_LOG_DATASTREAM_CONN(Error, TEXT("Received invalid DataStream State: %s for StreamIndex: %u, while in State: %s"), LexToString(RecvdState), StreamIndex, LexToString(CurrentState)); Context.SetError(TEXT("Invalid DataStreamState")); // Just for log attention ensure(false); };
695 Выбор ветви — switch (RecvdState)
697   Ветка EDataStreamState::PendingCreate
700     Если (CurrentState == EDataStreamState::Invalid)
703       Если (CreateStreamFromIndex(StreamIndex) != ECreateDataStreamResult::Success)
706         Вызывает SetStreamState(StreamIndex, EDataStreamState::Invalid)
709     Иначе
709       Если (CurrentState == EDataStreamState::WaitOnCreateConfirmation)
712         Вызывает SetStreamState(StreamIndex, EDataStreamState::Open)
714       Иначе
716         Вызывает HandleUnexpectedState()
719     Выходит из ближайшего цикла или switch — break;
721   Ветка EDataStreamState::Open
724     Если (CurrentState == EDataStreamState::WaitOnCreateConfirmation)
727       Вызывает SetStreamState(StreamIndex, EDataStreamState::Open)
729     Иначе
729       Если (CurrentState == EDataStreamState::Open)
733       Иначе
735         Вызывает HandleUnexpectedState()
738     Выходит из ближайшего цикла или switch — break;
740   Ветка EDataStreamState::PendingClose
742     Если (CurrentState == EDataStreamState::PendingCreate)
745       Вызывает SetStreamState(StreamIndex, EDataStreamState::WaitOnCreateConfirmation)
746       Вызывает SetStreamState(StreamIndex, EDataStreamState::PendingClose)
748     Иначе
748       Если (CurrentState == EDataStreamState::WaitOnCreateConfirmation || CurrentState == EDataStreamState::Open)
752         Вызывает SetStreamState(StreamIndex, EDataStreamState::PendingClose)
754       Иначе
754         Если (CurrentState == EDataStreamState::PendingClose)
756           Объявляет — UDataStream* Stream = Streams[StreamIndex];
757           Если (Stream->HasAcknowledgedAllReliableData())
759             Вызывает SetStreamState(StreamIndex, EDataStreamState::WaitOnCloseConfirmation)
761           Иначе
763             Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("Flushing DataStream StreamIndex: %u in State: %s"), StreamIndex, LexToString(CurrentState))
764             Вызывает MarkStreamStateDirty(StreamIndex)
767         Иначе
767           Если (CurrentState == EDataStreamState::WaitOnCloseConfirmation)
770             Вызывает MarkStreamStateDirty(StreamIndex)
772           Иначе
774             Вызывает HandleUnexpectedState()
777     Выходит из ближайшего цикла или switch — break;
779   Ветка EDataStreamState::WaitOnCloseConfirmation
781     Если (CurrentState == EDataStreamState::WaitOnCloseConfirmation)
783       Вызывает SetStreamState(StreamIndex, EDataStreamState::Invalid)
784       Вызывает DestroyStream(StreamIndex)
786     Иначе
786       Если (CurrentState == EDataStreamState::PendingClose)
788         Если (DataStream->HasAcknowledgedAllReliableData())
790           Вызывает SetStreamState(StreamIndex, EDataStreamState::WaitOnCloseConfirmation)
792         Иначе
795           Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("Flushing DataStream StreamIndex: %u in State: %s"), StreamIndex, LexToString(CurrentState))
796           Вызывает MarkStreamStateDirty(StreamIndex)
799       Иначе
801         Вызывает HandleUnexpectedState()
804     Выходит из ближайшего цикла или switch — break;
806   Ветка EDataStreamState::Invalid
809     Если (CurrentState == EDataStreamState::Invalid)
813     Иначе
813       Если (CurrentState == EDataStreamState::WaitOnCreateConfirmation)
816         Вызывает SetStreamState(StreamIndex, EDataStreamState::PendingClose)
817         Вызывает SetStreamState(StreamIndex, EDataStreamState::WaitOnCloseConfirmation)
819         Вызывает SetStreamState(StreamIndex, EDataStreamState::Invalid)
820         Вызывает DestroyStream(StreamIndex)
822       Иначе
822         Если (CurrentState == EDataStreamState::WaitOnCloseConfirmation)
825           Вызывает SetStreamState(StreamIndex, EDataStreamState::Invalid)
826           Вызывает DestroyStream(StreamIndex)
828         Иначе
830           Вызывает HandleUnexpectedState()
833     Выходит из ближайшего цикла или switch — break;
835   Ветка default
836     Вызывает HandleUnexpectedState()
837     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1488268"></a>

## UDataStreamManager::FImpl::HandleReceivedStreamState::__anon0e010b8b0102

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 688 · function

```
UDataStreamManager::FImpl::HandleReceivedStreamState::__anon0e010b8b0102()
```

Лямбда AST · строки 688–693

```
687 Захват лямбды — [&CurrentState, &RecvdState, &StreamIndex, &Context, this]
689 Вызывает UE_LOG_DATASTREAM_CONN(Error, TEXT("Received invalid DataStream State: %s for StreamIndex: %u, while in State: %s"), LexToString(RecvdState), StreamIndex, LexToString(CurrentState))
690 Вызывает Context.SetError(TEXT("Invalid DataStreamState"))
692 Вызывает ensure(false)
```

<a id="sym-1488269"></a>

## UDataStreamManager::FImpl::ReadData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 841 · function

```
void UDataStreamManager::FImpl::ReadData(UE::Net::FNetSerializationContext & Context)
```

Границы Ctags · строки 841–905

```
843 Объявляет — using namespace UE::Net;
845 Объявляет — FNetBitStreamReader* Stream = Context.GetBitStreamReader();
846 Объявляет — const uint32 StreamCount = 1U + Stream->ReadBits(StreamCountBitCount);
847 Объявляет — const uint32 DataStreamMask = Stream->ReadBits(StreamCount);
850 Объявляет — const bool bHasDataStreamStateChanges = Stream->ReadBool();
851 Объявляет — const uint32 DataStreamsWithChangedStateMask = bHasDataStreamStateChanges ? Stream->ReadBits(StreamCount) : 0U;
853 Если (Context.HasErrorOrOverflow())
855   Завершает вызов без значения
859 Если (StreamCount > uint32(Streams.Num()) || (DataStreamMask == 0U && !bHasDataStreamStateChanges))
861   Вызывает Context.SetError(GNetError_BitStreamError)
862   Завершает вызов без значения
865 Объявляет — TObjectPtr<UDataStream>* StreamData = Streams.GetData();
867 Если (bHasDataStreamStateChanges)
869   Цикл — for (uint32 StreamIt = 0, StreamEndIt = StreamCount, Mask = 1U; StreamIt != StreamEndIt; ++StreamIt, Mask += Mask)
871     Если (DataStreamsWithChangedStateMask & Mask)
874       Объявляет — EDataStreamState RcvdState = (EDataStreamState)Stream->ReadBits(StreamStateBitCount);
877       Если (Context.HasErrorOrOverflow())
879         Завершает вызов без значения
882       Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("ReadStreamState for StreamIndex: %u, State: %s"), StreamIt, LexToString(RcvdState))
883       Вызывает HandleReceivedStreamState(Context, StreamIt, RcvdState)
888 Цикл — for (uint32 StreamIt = 0, StreamEndIt = StreamCount, Mask = 1U; StreamIt != StreamEndIt; ++StreamIt, Mask += Mask)
890   Если (DataStreamMask & Mask)
893     Объявляет — UDataStream* DataStream = StreamData[StreamIt];
894     Если (ensure(DataStream))
896       Вызывает DataStream->ReadData(Context)
899     Если (Context.HasErrorOrOverflow())
901       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1488270"></a>

## UDataStreamManager::FImpl::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 907 · function

```
void UDataStreamManager::FImpl::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * InRecord)
```

Границы Ctags · строки 907–955

```
909 Объявляет — const FRecord* Record = Records.Peek();
910 Вызывает check(Record == InRecord)
913 Вызывает NetExports.ProcessPacketDeliveryStatus(Status)
916 Объявляет — const uint32 DataStreamMask = Record->DataStreamMask;
917 Объявляет — const uint32 DataStreamStateMask = Record->DataStreamStateMask;
918 Объявляет — const uint32 StreamCount = Streams.Num();
920 Объявляет — TObjectPtr<UDataStream>* StreamData = Streams.GetData();
921 Цикл — for (uint32 StreamIt = 0, StreamEndIt = StreamCount, Mask = 1U; StreamIt != StreamEndIt; ++StreamIt, Mask += Mask)
923   Если (DataStreamStateMask & Mask)
926     Если (Status == UE::Net::EPacketDeliveryStatus::Lost)
928       Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("ProcessPacketDeliveryStatus Handle Lost DataStream State for StreamIndex: %u CurrentState: %s "), StreamIt, LexToString(StreamState[StreamIt]))
931       Если (StreamState[StreamIt] == EDataStreamState::WaitOnCreateConfirmation)
933         Вызывает SetStreamState(StreamIt, EDataStreamState::PendingCreate)
935       Иначе
935         Если (StreamState[StreamIt] == EDataStreamState::WaitOnCloseConfirmation)
937           Вызывает SetStreamState(StreamIt, EDataStreamState::PendingClose)
939       Вызывает MarkStreamStateDirty(StreamIt)
943   Если (DataStreamMask & Mask)
945     Объявляет — UDataStream* DataStream = StreamData[StreamIt];
947     Если (ensure(DataStream))
949       Вызывает DataStream->ProcessPacketDeliveryStatus(Status, Record->DataStreamRecords[StreamIt])
954 Вызывает Records.Pop()
```

<a id="sym-1488271"></a>

## UDataStreamManager::FImpl::HasDebugDataToSend

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 957 · function

```
bool UDataStreamManager::FImpl::HasDebugDataToSend() const
```

Границы Ctags · строки 957–968

```
959 Перебор — for (TObjectPtr<const UDataStream> Stream : Streams)
961   Если (Stream && Stream->HasDebugDataToSend())
963     Возвращает true
967 Возвращает false
```

<a id="sym-1488272"></a>

## UDataStreamManager::FImpl::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 970 · function

```
bool UDataStreamManager::FImpl::HasAcknowledgedAllReliableData() const
```

Границы Ctags · строки 970–981

```
972 Перебор — for (TObjectPtr<const UDataStream> Stream : Streams)
974   Если (Stream && !Stream->HasAcknowledgedAllReliableData())
976     Возвращает false
980 Возвращает true
```

<a id="sym-1488273"></a>

## UDataStreamManager::FImpl::CloseStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 983 · function

```
void UDataStreamManager::FImpl::CloseStream(const FName StreamName)
```

Границы Ctags · строки 983–1034

```
986 Объявляет — const UDataStreamDefinitions* StreamDefinitions = GetDefault<UDataStreamDefinitions>();
987 Объявляет — const FDataStreamDefinition* Definition = StreamDefinitions->FindDefinition(StreamName);
989 Если (!Definition)
991   Вызывает UE_LOG_DATASTREAM_CONN(Warning, TEXT("UDataStreamManager::FImpl::CloseStream No DataStreamDefinition exists for name '%s' exists."), ToCStr(StreamName.GetPlainNameString()))
992   Завершает вызов без значения
995 Если (!Definition->bDynamicCreate)
997   Вызывает UE_LOG_DATASTREAM_CONN(Warning, TEXT("UDataStreamManager::FImpl::CloseStream cannot request DataStream'%s' to be closed as it is not marked as bDynamicCreate."), ToCStr(StreamName.GetPlainNameString()))
998   Завершает вызов без значения
1001 Если (!Streams.ContainsByPredicate(FindStreamByName(StreamName)))
1003   Вызывает UE_LOG_DATASTREAM_CONN(Warning, TEXT("UDataStreamManager::FImpl::CloseStream No DataStream with name '%s' exists."), ToCStr(StreamName.GetPlainNameString()))
1004   Завершает вызов без значения
1007 Объявляет — const uint32 StreamIndex = StreamDefinitions->GetStreamIndex(*Definition);
1008 Объявляет — const EDataStreamState CurrentState = GetStreamState(StreamIndex);
1009 Выбор ветви — switch (CurrentState)
1011   Ветка EDataStreamState::PendingCreate
1014     Вызывает SetStreamState(StreamIndex, EDataStreamState::Invalid)
1015     Вызывает DestroyStream(StreamIndex)
1016     Выходит из ближайшего цикла или switch — break;
1018   Ветка EDataStreamState::WaitOnCreateConfirmation
1021     Вызывает SetStreamState(StreamIndex, EDataStreamState::PendingClose)
1022     Выходит из ближайшего цикла или switch — break;
1024   Ветка EDataStreamState::Open
1026     Вызывает SetStreamState(StreamIndex, EDataStreamState::PendingClose)
1027     Выходит из ближайшего цикла или switch — break;
1029   Ветка default
1031     Выходит из ближайшего цикла или switch — break;
1033 Операция — ;
```

<a id="sym-1488274"></a>

## UDataStreamManager::FImpl::CreateStreamFromDefinition

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1036 · function

```
ECreateDataStreamResult UDataStreamManager::FImpl::CreateStreamFromDefinition(const FDataStreamDefinition & Definition,ECreateDataStreamFlags Flags)
```

Границы Ctags · строки 1036–1096

```
1038 Если (Definition.Class == nullptr)
1040   Возвращает ECreateDataStreamResult::Error_InvalidDefinition
1043 Объявляет — const int32 WantedStreamIndex = UDataStreamDefinitions::GetStreamIndex(Definition);
1044 Если (WantedStreamIndex == -1)
1046   Возвращает ECreateDataStreamResult::Error_InvalidDefinition
1050 Если (WantedStreamIndex >= MaxStreamCount)
1052   Возвращает ECreateDataStreamResult::Error_TooManyStreams
1056 Объявляет — const int32 RequiredStreamCount = WantedStreamIndex + 1;
1057 Если (Streams.Num() < RequiredStreamCount)
1059   Вызывает Streams.SetNum(RequiredStreamCount, EAllowShrinking::No)
1060   Вызывает StreamSendStatus.SetNumZeroed(RequiredStreamCount, EAllowShrinking::No)
1061   Вызывает StreamState.SetNumZeroed(RequiredStreamCount, EAllowShrinking::No)
1064 Объявляет — UDataStream* Stream = nullptr;
1066 Объявляет — bool bIsDynamic = Definition.bDynamicCreate;
1067 Объявляет — bool bShouldCreate = !bIsDynamic || !EnumHasAnyFlags(Flags, ECreateDataStreamFlags::RegisterIfStreamIsDynamic);
1068 Если (bShouldCreate)
1070   Записывает в Stream значение NewObject<UDataStream>(GetTransientPackage(), ToRawPtr(Definition.Class), MakeUniqueObjectName(nullptr, Definition.Class, Definition.DataStreamName))
1072   Записывает в Streams[WantedStreamIndex] значение Stream
1073   Записывает в StreamSendStatus[WantedStreamIndex] значение Definition.DefaultSendStatus
1076   Записывает в StreamState[WantedStreamIndex] значение bIsDynamic ? EDataStreamState::PendingCreate : EDataStreamState::Open
1077   Если (bIsDynamic)
1079     Вызывает MarkStreamStateDirty(WantedStreamIndex)
1081   Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("Created DataStream with name '%s' with streamindex: %d State:%s"), ToCStr(Definition.DataStreamName.ToString()), WantedStreamIndex, LexToString(StreamState[WantedStreamIndex]))
1083 Иначе
1085   Записывает в Streams[WantedStreamIndex] значение nullptr
1086   Записывает в StreamSendStatus[WantedStreamIndex] значение EDataStreamSendStatus::Pause
1087   Записывает в StreamState[WantedStreamIndex] значение EDataStreamState::Invalid
1089   Вызывает UE_LOG_DATASTREAM_CONN(Verbose, TEXT("Registered DataStream with name '%s' with streamindex: %d State:%s"), ToCStr(Definition.DataStreamName.ToString()), WantedStreamIndex, LexToString(StreamState[WantedStreamIndex]))
1093 Вызывает InitStream(Stream, Definition.DataStreamName)
1095 Возвращает ECreateDataStreamResult::Success
```

<a id="sym-1488275"></a>

## UDataStreamManager::FImpl::CreateStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1098 · function

```
ECreateDataStreamResult UDataStreamManager::FImpl::CreateStream(const FName StreamName,ECreateDataStreamFlags Flags)
```

Границы Ctags · строки 1098–1113

```
1100 Если (Streams.ContainsByPredicate(FindStreamByName(StreamName)))
1102   Вызывает UE_LOG_DATASTREAM_CONN(Warning, TEXT("A DataStream with name '%s' already exists."), ToCStr(StreamName.GetPlainNameString()))
1103   Возвращает ECreateDataStreamResult::Error_Duplicate
1106 Объявляет — const UDataStreamDefinitions* StreamDefinitions = GetDefault<UDataStreamDefinitions>();
1107 Если (const FDataStreamDefinition* Definition = StreamDefinitions->FindDefinition(StreamName))
1109   Возвращает CreateStreamFromDefinition(*Definition, Flags)
1112 Возвращает ECreateDataStreamResult::Error_MissingDefinition
```

<a id="sym-1488276"></a>

## UDataStreamManager::FImpl::CreateStreamFromIndex

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1115 · function

```
ECreateDataStreamResult UDataStreamManager::FImpl::CreateStreamFromIndex(int32 StreamIndex)
```

Границы Ctags · строки 1115–1130

```
1117 Объявляет — const UDataStreamDefinitions* StreamDefinitions = GetDefault<UDataStreamDefinitions>();
1118 Если (!StreamDefinitions->bFixupComplete)
1120   Вызывает UE_LOG_DATASTREAM_CONN(Warning, TEXT("Cannot create datastream by index if DataStreamDefinitions are not FixedUp."))
1121   Возвращает ECreateDataStreamResult::Error_MissingDefinition
1124 Если (const FDataStreamDefinition* Definition = StreamDefinitions->FindDefinition(StreamIndex))
1126   Возвращает CreateStreamFromDefinition(*Definition, ECreateDataStreamFlags::None)
1129 Возвращает ECreateDataStreamResult::Error_MissingDefinition
```

<a id="sym-1488277"></a>

## UDataStreamManager::FImpl::GetStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1132 · function

```
const UDataStream * UDataStreamManager::FImpl::GetStream(const FName StreamName) const
```

Границы Ctags · строки 1132–1136

```
1134 Объявляет — const TObjectPtr<UDataStream>* Stream = Streams.FindByPredicate(FindStreamByName(StreamName));
1135 Возвращает Stream != nullptr ? *Stream : nullptr
```

<a id="sym-1488278"></a>

## UDataStreamManager::FImpl::GetStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1138 · function

```
UDataStream * UDataStreamManager::FImpl::GetStream(const FName StreamName)
```

Границы Ctags · строки 1138–1142

```
1140 Объявляет — TObjectPtr<UDataStream>* Stream = Streams.FindByPredicate(FindStreamByName(StreamName));
1141 Возвращает Stream != nullptr ? *Stream : nullptr
```

<a id="sym-1488279"></a>

## UDataStreamManager::FImpl::SetSendStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1144 · function

```
void UDataStreamManager::FImpl::SetSendStatus(const FName StreamName,EDataStreamSendStatus Status)
```

Границы Ctags · строки 1144–1154

```
1146 Объявляет — const int32 Index = Streams.IndexOfByPredicate(FindStreamByName(StreamName));
1147 Если (Index == INDEX_NONE)
1149   Вызывает UE_LOG_DATASTREAM_CONN(Display, TEXT("Cannot set send status for DataStream '%s' that hasn't been created."), ToCStr(StreamName.GetPlainNameString()))
1150   Завершает вызов без значения
1153 Записывает в StreamSendStatus[Index] значение Status
```

<a id="sym-1488280"></a>

## UDataStreamManager::FImpl::GetSendStatus

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1156 · function

```
EDataStreamSendStatus UDataStreamManager::FImpl::GetSendStatus(const FName StreamName) const
```

Границы Ctags · строки 1156–1166

```
1158 Объявляет — const int32 Index = Streams.IndexOfByPredicate(FindStreamByName(StreamName));
1159 Если (Index == INDEX_NONE)
1161   Вызывает UE_LOG_DATASTREAM_CONN(Display, TEXT("Cannot retrieve send status for DataStream '%s' that hasn't been created. Returning Pause."), ToCStr(StreamName.GetPlainNameString()))
1162   Возвращает EDataStreamSendStatus::Pause
1165 Возвращает StreamSendStatus[Index]
```

<a id="sym-1488281"></a>

## UDataStreamManager::FImpl::GetStreamState

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1168 · function

```
UDataStream::EDataStreamState UDataStreamManager::FImpl::GetStreamState(const FName StreamName) const
```

Границы Ctags · строки 1168–1176

```
1170 Объявляет — const int32 Index = Streams.IndexOfByPredicate(FindStreamByName(StreamName));
1171 Если (Index == INDEX_NONE)
1173   Возвращает UDataStream::EDataStreamState::Invalid
1175 Возвращает GetStreamState(Index)
```

<a id="sym-1488282"></a>

## UDataStreamManager::FImpl::InitRecordStorage

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1178 · function

```
void UDataStreamManager::FImpl::InitRecordStorage()
```

Границы Ctags · строки 1178–1192

```
1180 Объявляет — const uint32 PacketWindowSize = InitParameters.PacketWindowSize;
1181 Вызывает RecordStorage.SetNum(PacketWindowSize)
1183 Записывает в Records значение TResizableCircularQueue<FRecord*>(PacketWindowSize)
1184 Цикл — for (uint32 It = 0, EndIt = PacketWindowSize; It != EndIt; ++It)
1186   Объявляет — FRecord*& Record = Records.Enqueue();
1187   Записывает в Record значение &RecordStorage[It]
1191 Вызывает Records.Reset()
```

<a id="sym-1488283"></a>

## UDataStreamManager::FImpl::InitStream

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1194 · function

```
void UDataStreamManager::FImpl::InitStream(UDataStream * Stream,FName DataStreamName)
```

Границы Ctags · строки 1194–1206

```
1196 Если (IsValid(Stream))
1198   Объявляет — UDataStream::FInitParameters StreamInitParameters(InitParameters);
1199   Записывает в StreamInitParameters.Name значение DataStreamName
1201   Вызывает Stream->Init(StreamInitParameters)
1204   Вызывает ensureMsgf(Stream->GetDataStreamName() == DataStreamName, TEXT("DataStream %s did not call Super::Init"), *DataStreamName.ToString())
```

<a id="sym-1488284"></a>

## UDataStreamManager::FImpl::InitStreams

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1208 · function

```
void UDataStreamManager::FImpl::InitStreams()
```

Границы Ctags · строки 1208–1221

```
1210 Объявляет — UDataStreamDefinitions* StreamDefinitions = GetMutableDefault<UDataStreamDefinitions>();
1211 Вызывает StreamDefinitions->FixupDefinitions()
1213 Объявляет — TArray<FName> StreamsToAutoCreateOrRegister;
1214 Вызывает StreamsToAutoCreateOrRegister.Reserve(MaxStreamCount)
1215 Вызывает StreamDefinitions->GetStreamNamesToAutoCreateOrRegister(StreamsToAutoCreateOrRegister)
1217 Перебор — for (const FName& StreamName : StreamsToAutoCreateOrRegister)
1219   Вызывает CreateStream(StreamName, ECreateDataStreamFlags::RegisterIfStreamIsDynamic)
```

<a id="sym-1488285"></a>

## UDataStreamManager::FImpl::GetNetExports

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1223 · function

```
UE::Net::Private::FNetExports & UDataStreamManager::FImpl::GetNetExports()
```

Границы Ctags · строки 1223–1226

```
1225 Возвращает NetExports
```

<a id="sym-1488286"></a>

## UDataStreamManager::FImpl::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/DataStream/DataStreamManager.cpp, строка 1228 · function

```
void UDataStreamManager::FImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами Streams. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1228–1231

```
1230 Вызывает Collector.AddReferencedObjects(Streams)
```

<a id="sym-1488287"></a>

## UE::Net::ShouldUseIrisReplication

Source/Runtime/Net/Iris/Private/Iris/IrisConfig.cpp, строка 23 · function

```
bool UE::Net::ShouldUseIrisReplication()
```

Результат определяет оператор > для левого операнда Private::CVars::GUseIrisReplication и правого операнда 0.

AST · строки 23–26

```
25 Возвращает Private::CVars::GUseIrisReplication > 0
```

<a id="sym-1488288"></a>

## UE::Net::SetUseIrisReplication

Source/Runtime/Net/Iris/Private/Iris/IrisConfig.cpp, строка 28 · function

```
void UE::Net::SetUseIrisReplication(bool EnableIrisReplication)
```

AST · строки 28–31

```
30 Записывает в Private::CVars::GUseIrisReplication значение EnableIrisReplication ? 1 : 0
```

<a id="sym-1488289"></a>

## UE::Net::GetUseIrisReplicationCmdlineValue

Source/Runtime/Net/Iris/Private/Iris/IrisConfig.cpp, строка 33 · function

```
EReplicationSystem UE::Net::GetUseIrisReplicationCmdlineValue()
```

AST · строки 33–44

```
35 Объявляет — int32 UseIrisReplication=0;
36 Если (FParse::Value(FCommandLine::Get(), TEXT("-UseIrisReplication="), UseIrisReplication))
39   Возвращает UseIrisReplication > 0 ? EReplicationSystem::Iris : EReplicationSystem::Generic
43 Возвращает EReplicationSystem::Default
```

<a id="sym-1488290"></a>

## UE::Net::IsSchedulingCreationDependenciesFirst

Source/Runtime/Net/Iris/Private/Iris/IrisConfig.cpp, строка 46 · function

```
bool UE::Net::IsSchedulingCreationDependenciesFirst()
```

AST · строки 46–49

```
48 Возвращает Private::CVars::bScheduleCreationDependenciesFirst
```

<a id="sym-1488291"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/IrisConfig.cpp, строка 55 · prototype

```
CSV_DEFINE_CATEGORY(Iris,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```
Enable Iris category by default on servers
```

<a id="sym-1488292"></a>

## FIrisCoreModule::RegisterPropertyNetSerializerSelectorTypes

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 29 · function

```
void FIrisCoreModule::RegisterPropertyNetSerializerSelectorTypes()
```

AST · строки 29–41

```
31 Объявляет — using namespace UE::Net;
32 Объявляет — using namespace UE::Net::Private;
34 Вызывает FPropertyNetSerializerInfoRegistry::Reset()
36 Вызывает FInternalNetSerializerDelegates::BroadcastPreFreezeNetSerializerRegistry()
37 Вызывает RegisterDefaultPropertyNetSerializerInfos()
39 Вызывает FPropertyNetSerializerInfoRegistry::Freeze()
40 Вызывает FInternalNetSerializerDelegates::BroadcastPostFreezeNetSerializerRegistry()
```

<a id="sym-1488293"></a>

## FIrisCoreModule::StartupModule

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 43 · function

```
void FIrisCoreModule::StartupModule()
```

AST · строки 43–75

```
46 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>("NetCore")
48 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FIrisCoreModule::OnAllModuleLoadingPhasesComplete)
51 Объявляет — const EReplicationSystem CmdlineRepSystem = UE::Net::GetUseIrisReplicationCmdlineValue();
52 Если (CmdlineRepSystem != EReplicationSystem::Default)
54   Объявляет — const bool bEnableIris = CmdlineRepSystem == EReplicationSystem::Iris;
55   Вызывает UE::Net::SetUseIrisReplication(bEnableIris)
58 Вызывает RegisterPropertyNetSerializerSelectorTypes()
60 Вызывает UE_NET_IRIS_INIT_LEGACY_PUSH_MODEL()
62 Ветка препроцессора — #if UE_NET_ENABLE_IRISCREATIONFLOWLOG
63   Вызывает UE::Net::CreationFlowLog::Init()
66 Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FIrisCoreModule::OnModulesChanged)
67 Записывает в RepSysCreatedHandle значение UE::Net::FReplicationSystemFactory::GetReplicationSystemCreatedDelegate().AddRaw(this, &FIrisCoreModule::OnRepSystemCreated)
68 Записывает в RepSysDestroyedHandle значение UE::Net::FReplicationSystemFactory::GetReplicationSystemDestroyedDelegate().AddRaw(this, &FIrisCoreModule::OnRepSystemDestroyed)
71 Перебор — for (TArrayView<UReplicationSystem*> RepSystems = UE::Net::FReplicationSystemFactory::GetAllReplicationSystems(); const UReplicationSystem* RepSystem : RepSystems)
73   Обновляет RepSystemCount операцией += с (RepSystem != nullptr ? 1 : 0)
```

<a id="sym-1488294"></a>

## FIrisCoreModule::ShutdownModule

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 77 · function

```
void FIrisCoreModule::ShutdownModule()
```

AST · строки 77–96

```
79 Если (ModulesChangedHandle.IsValid())
81   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModulesChangedHandle)
82   Вызывает ModulesChangedHandle.Reset()
86 Вызывает UE::Net::FReplicationSystemFactory::GetReplicationSystemCreatedDelegate().Remove(RepSysCreatedHandle)
87 Вызывает UE::Net::FReplicationSystemFactory::GetReplicationSystemDestroyedDelegate().Remove(RepSysDestroyedHandle)
88 Вызывает RepSysCreatedHandle.Reset()
89 Вызывает RepSysDestroyedHandle.Reset()
91 Ветка препроцессора — #if UE_NET_ENABLE_IRISCREATIONFLOWLOG
92   Вызывает UE::Net::CreationFlowLog::Shutdown()
95 Вызывает UE_NET_IRIS_SHUTDOWN_LEGACY_PUSH_MODEL()
```

<a id="sym-1488295"></a>

## FIrisCoreModule::SupportsDynamicReloading

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 98 · function

```
bool FIrisCoreModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–101

```
100 Возвращает false
```

<a id="sym-1488296"></a>

## FIrisCoreModule::OnAllModuleLoadingPhasesComplete

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 103 · function

```
void FIrisCoreModule::OnAllModuleLoadingPhasesComplete()
```

AST · строки 103–112

```
105 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
107 Записывает в bAllowLoadedModulesUpdatedCallback значение true
108 Если (RepSystemCount > 0 && ShouldBroadcastLoadedModulesUpdated())
110   Вызывает ForceBroadcastLoadedModulesUpdated()
```

<a id="sym-1488297"></a>

## FIrisCoreModule::OnModulesChanged

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 114 · function

```
void FIrisCoreModule::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

AST · строки 114–140

```
116 Выбор ветви — switch (ReasonForChange)
118   Ветка EModuleChangeReason::ModuleLoaded
120     Операция — ++LoadedModulesCount
121     Если (bAllowLoadedModulesUpdatedCallback && (RepSystemCount > 0))
123       Если (!BroadcastModulesUpdatedHandle.IsValid())
125         Записывает в LoadedModulesCountAtTickerCreation значение LoadedModulesCount
126         Записывает в BroadcastModulesUpdatedHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIrisCoreModule::BroadcastLoadedModulesUpdated))
130     Вызывает UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPreFreezeNetSerializerRegistry()
131     Вызывает UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPostFreezeNetSerializerRegistry()
133     Выходит из ближайшего цикла или switch — break;
135   Ветка default
138     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1488298"></a>

## FIrisCoreModule::BroadcastLoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 142 · function

```
bool FIrisCoreModule::BroadcastLoadedModulesUpdated(float)
```

AST · строки 142–165

```
145 Если (LoadedModulesCountAtTickerCreation != LoadedModulesCount)
147   Записывает в LoadedModulesCountAtTickerCreation значение LoadedModulesCount
148   Возвращает true
150 Иначе
152   Если (RepSystemCount > 0)
154     Вызывает UE_LOGF(LogIris, Warning, "FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated() called while there are %d active ReplicationSystems. If polymorphic types are registered we may have corrupt data. A restart of the ReplicationSystem or NetDriver is recommended. Total loaded modules: %u.", RepSystemCount, LoadedModulesCount)
156   Иначе
158     Вызывает UE_LOGF(LogIris, Display, "FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated() called while there are %d active ReplicationSystems. This is %ls. Total loaded modules: %u.", RepSystemCount, (RepSystemCount == 0 ? TEXT("good") : TEXT("unexpected")), LoadedModulesCount)
161   Вызывает BroadcastModulesUpdatedHandle.Reset()
162   Вызывает UE::Net::Private::FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated()
163   Возвращает false
```

<a id="sym-1488299"></a>

## FIrisCoreModule::ForceBroadcastLoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 167 · function

```
void FIrisCoreModule::ForceBroadcastLoadedModulesUpdated()
```

AST · строки 167–172

```
169 Вызывает ResetBroadcastLoadedModulesTicker()
170 Записывает в LoadedModulesCountAtTickerCreation значение LoadedModulesCount
171 Вызывает BroadcastLoadedModulesUpdated(0.0f)
```

<a id="sym-1488300"></a>

## FIrisCoreModule::ShouldBroadcastLoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 174 · function

```
bool FIrisCoreModule::ShouldBroadcastLoadedModulesUpdated() const
```

AST · строки 174–177

```
176 Возвращает BroadcastModulesUpdatedHandle.IsValid() || (LoadedModulesCountAtTickerCreation != LoadedModulesCount)
```

<a id="sym-1488301"></a>

## FIrisCoreModule::OnRepSystemCreated

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 179 · function

```
void FIrisCoreModule::OnRepSystemCreated(UReplicationSystem *)
```

AST · строки 179–192

```
181 Если (ShouldBroadcastLoadedModulesUpdated())
183   Вызывает ForceBroadcastLoadedModulesUpdated()
185 Иначе
185   Если (RepSystemCount == 0)
187     Вызывает UE_LOGF(LogIris, Display, "FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated() not called when creating ReplicationSystem since no additional modules have been loaded since last broadcast. This is good. Total loaded modules: %u.", LoadedModulesCount)
191 Операция — ++RepSystemCount
```

<a id="sym-1488302"></a>

## FIrisCoreModule::OnRepSystemDestroyed

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 194 · function

```
void FIrisCoreModule::OnRepSystemDestroyed(UReplicationSystem *)
```

AST · строки 194–198

```
196 Операция — --RepSystemCount
197 Вызывает ensure(RepSystemCount >= 0)
```

<a id="sym-1488303"></a>

## FIrisCoreModule::ResetBroadcastLoadedModulesTicker

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 200 · function

```
void FIrisCoreModule::ResetBroadcastLoadedModulesTicker()
```

AST · строки 200–207

```
202 Если (BroadcastModulesUpdatedHandle.IsValid())
204   Вызывает FTSTicker::RemoveTicker(BroadcastModulesUpdatedHandle)
205   Вызывает BroadcastModulesUpdatedHandle.Reset()
```

<a id="sym-1488304"></a>

## IMPLEMENT_MODULE

Source/Runtime/Net/Iris/Private/Iris/IrisCoreModule.cpp, строка 219 · prototype

```
IMPLEMENT_MODULE(FIrisCoreModule,IrisCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1488305"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 20 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FInt8Property,FInt8NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

Комментарий исходника

```
Primitive types defaults, remember to bind them as well in RegisterDefaultPropertyNetSerializerInfos
```

<a id="sym-1488306"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 21 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FInt16Property,FInt16NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488307"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 22 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FIntProperty,FPackedInt32NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488308"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 24 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FInt64Property,FInt64NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

Комментарий исходника

```
UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(IntProperty, FInt32NetSerializer);
```

<a id="sym-1488309"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 27 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FUInt16Property,FUint16NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

Комментарий исходника

```
ByteProperty is special as it also handles EnumAsByte
UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FByteProperty, FUint8NetSerializer);
```

<a id="sym-1488310"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 28 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FUInt32Property,FPackedUint32NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488311"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 30 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FUInt64Property,FUint64NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

Комментарий исходника

```
UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FUInt32Property, FUint32NetSerializer);
```

<a id="sym-1488312"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 31 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FFloatProperty,FFloatNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488313"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 32 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FDoubleProperty,FDoubleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488314"></a>

## UE::Net::Private::FObjectPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 44 · function

```
const FFieldClass * UE::Net::Private::FObjectPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FObjectProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FObjectProperty::StaticClass()
```

<a id="sym-1488315"></a>

## UE::Net::Private::FObjectPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 49 · function

```
bool UE::Net::Private::FObjectPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 49–53

```
52 Возвращает !Property->HasAnyPropertyFlags(CPF_TObjectPtr)
```

<a id="sym-1488316"></a>

## UE::Net::Private::FObjectPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 55 · function

```
const FNetSerializer * UE::Net::Private::FObjectPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 55–58

```
57 Возвращает &UE_NET_GET_SERIALIZER(FObjectNetSerializer)
```

<a id="sym-1488317"></a>

## UE::Net::Private::FObjectPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 60 · function

```
bool UE::Net::Private::FObjectPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-1488318"></a>

## UE::Net::Private::FObjectPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 62 · function

```
FNetSerializerConfig * UE::Net::Private::FObjectPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 62–68

```
64 Объявляет — FObjectNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FObjectNetSerializerConfig();
65 Объявляет — const FObjectPropertyBase* ObjectPtrPropertyBase = static_cast<const FObjectPropertyBase*>(Property);
66 Записывает в Config->PropertyClass значение ObjectPtrPropertyBase->PropertyClass
67 Возвращает Config
```

<a id="sym-1488319"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 70 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FObjectPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488320"></a>

## UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 75 · function

```
const FFieldClass * UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FObjectProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FObjectProperty::StaticClass()
```

<a id="sym-1488321"></a>

## UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 80 · function

```
bool UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

Возвращает результат Property->HasAnyPropertyFlags с аргументами CPF_TObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–84

```
83 Возвращает Property->HasAnyPropertyFlags(CPF_TObjectPtr)
```

<a id="sym-1488322"></a>

## UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 86 · function

```
const FNetSerializer * UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 86–89

```
88 Возвращает &UE_NET_GET_SERIALIZER(FObjectPtrNetSerializer)
```

<a id="sym-1488323"></a>

## UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 91 · function

```
bool UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1488324"></a>

## UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 93 · function

```
FNetSerializerConfig * UE::Net::Private::FObjectPtrPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 93–99

```
95 Объявляет — FObjectPtrNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FObjectPtrNetSerializerConfig();
96 Объявляет — const FObjectPropertyBase* ObjectPtrPropertyBase = static_cast<const FObjectPropertyBase*>(Property);
97 Записывает в Config->PropertyClass значение ObjectPtrPropertyBase->PropertyClass
98 Возвращает Config
```

<a id="sym-1488325"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 101 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FObjectPtrPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488326"></a>

## UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 105 · function

```
const FFieldClass * UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FWeakObjectProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FWeakObjectProperty::StaticClass()
```

<a id="sym-1488327"></a>

## UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 110 · function

```
bool UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–113

```
112 Возвращает true
```

<a id="sym-1488328"></a>

## UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 115 · function

```
const FNetSerializer * UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 115–118

```
117 Возвращает &UE_NET_GET_SERIALIZER(FWeakObjectNetSerializer)
```

<a id="sym-1488329"></a>

## UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 120 · function

```
bool UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-1488330"></a>

## UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 122 · function

```
FNetSerializerConfig * UE::Net::Private::FWeakObjectPtrPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 122–128

```
124 Объявляет — FWeakObjectNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FWeakObjectNetSerializerConfig();
125 Объявляет — const FObjectPropertyBase* ObjectPtrPropertyBase = static_cast<const FObjectPropertyBase*>(Property);
126 Записывает в Config->PropertyClass значение ObjectPtrPropertyBase->PropertyClass
127 Возвращает Config
```

<a id="sym-1488331"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 130 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FWeakObjectPtrPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488332"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 133 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FSoftObjectProperty,FSoftObjectNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488333"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 134 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FSoftClassProperty,FSoftObjectNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488334"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 135 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FFieldPathProperty,FFieldPathNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

<a id="sym-1488335"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 136 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_SoftObjectPath,FSoftObjectPathNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488336"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 137 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_SoftClassPath,FSoftClassPathNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488337"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 138 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RemoteObjectReference,FRemoteObjectReferenceNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488338"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 139 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RemoteServerId,FRemoteServerIdNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488339"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 140 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RemoteObjectId,FRemoteObjectIdNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488340"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 143 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FStrProperty,FStringNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

Комментарий исходника

```
Strings
```

<a id="sym-1488341"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 146 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FNameProperty,FNameAsNetTokenNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1966)

Комментарий исходника

```
UE_NET_IMPLEMENT_SIMPLE_NETSERIALIZER_INFO(FNameProperty, FNameNetSerializer);
Use NetTokens instead of strings when serializing FNames
```

<a id="sym-1488342"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 150 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Guid,FGuidNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488343"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 151 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Vector,FVectorNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488344"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 152 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Vector3f,FVector3fNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488345"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 153 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Vector3d,FVector3dNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488346"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 154 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Rotator,FRotatorNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488347"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 155 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Rotator3f,FRotator3fNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488348"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 156 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Rotator3d,FRotator3dNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488349"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 157 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Quat,FUnitQuatNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488350"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 158 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Quat4f,FUnitQuat4fNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488351"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 159 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_Quat4d,FUnitQuat4dNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488352"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 169 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantize100,FVectorNetQuantize100NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488353"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 170 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantize10,FVectorNetQuantize10NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488354"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 171 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantize,FVectorNetQuantizeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488355"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 172 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantizeNormal,FVectorNetQuantizeNormalNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488356"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 173 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_DateTime,FDateTimeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1488357"></a>

## UE::Net::Private::FUint8PropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 180 · function

```
const FFieldClass * UE::Net::Private::FUint8PropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FByteProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает FByteProperty::StaticClass()
```

<a id="sym-1488358"></a>

## UE::Net::Private::FUint8PropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 181 · function

```
bool UE::Net::Private::FUint8PropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 181–185

```
183 Объявляет — const FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(Property);
184 Возвращает !ByteProperty->IsEnum()
```

<a id="sym-1488359"></a>

## UE::Net::Private::FUint8PropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 186 · function

```
const FNetSerializer * UE::Net::Private::FUint8PropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 186–186

```
186 Возвращает &UE_NET_GET_SERIALIZER(FUint8NetSerializer)
```

<a id="sym-1488360"></a>

## UE::Net::Private::FUint8PropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 187 · function

```
FNetSerializerConfig * UE::Net::Private::FUint8PropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 187–187

```
187 Вызывает checkf(false, TEXT("%s"), TEXT("Internal error. uint8s should use default NetSerializerConfig"))
187 Возвращает nullptr
```

<a id="sym-1488361"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 189 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FUint8PropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488362"></a>

## UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 196 · function

```
const FFieldClass * UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FBoolProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает FBoolProperty::StaticClass()
```

<a id="sym-1488363"></a>

## UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 197 · function

```
bool UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 197–197

```
197 Объявляет — const FBoolProperty* BoolProperty = CastFieldChecked<const FBoolProperty>(Property);
197 Возвращает BoolProperty->IsNativeBool()
```

<a id="sym-1488364"></a>

## UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 198 · function

```
const FNetSerializer * UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 198–198

```
198 Возвращает &UE_NET_GET_SERIALIZER(FBoolNetSerializer)
```

<a id="sym-1488365"></a>

## UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 199 · function

```
FNetSerializerConfig * UE::Net::Private::FNativeBoolPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 199–199

```
199 Вызывает checkf(false, TEXT("%s"), TEXT("Internal error. Bools should use default NetSerializerConfig"))
199 Возвращает nullptr
```

<a id="sym-1488366"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 201 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FNativeBoolPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488367"></a>

## UE::Net::Private::FBitFieldPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 208 · function

```
const FFieldClass * UE::Net::Private::FBitFieldPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FBoolProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает FBoolProperty::StaticClass()
```

<a id="sym-1488368"></a>

## UE::Net::Private::FBitFieldPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 209 · function

```
bool UE::Net::Private::FBitFieldPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 209–209

```
209 Объявляет — const FBoolProperty* BoolProperty = CastFieldChecked<const FBoolProperty>(Property);
209 Возвращает !BoolProperty->IsNativeBool()
```

<a id="sym-1488369"></a>

## UE::Net::Private::FBitFieldPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 210 · function

```
const FNetSerializer * UE::Net::Private::FBitFieldPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 210–210

```
210 Возвращает &UE_NET_GET_SERIALIZER(FBitfieldNetSerializer)
```

<a id="sym-1488370"></a>

## UE::Net::Private::FBitFieldPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 211 · function

```
bool UE::Net::Private::FBitFieldPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 211–211

```
211 Возвращает false
```

<a id="sym-1488371"></a>

## UE::Net::Private::FBitFieldPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 212 · function

```
FNetSerializerConfig * UE::Net::Private::FBitFieldPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 212–219

```
214 Объявляет — FBitfieldNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FBitfieldNetSerializerConfig();
216 Вызывает InitBitfieldNetSerializerConfigFromProperty(*Config, CastFieldChecked<FBoolProperty>(Property))
218 Возвращает Config
```

<a id="sym-1488372"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 221 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FBitFieldPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488373"></a>

## UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 228 · function

```
const FFieldClass * UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FInterfaceProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает FInterfaceProperty::StaticClass()
```

<a id="sym-1488374"></a>

## UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 229 · function

```
const FNetSerializer * UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::GetNetSerializer(const FProperty *) const
```

AST · строки 229–229

```
229 Возвращает &UE_NET_GET_SERIALIZER(FScriptInterfaceNetSerializer)
```

<a id="sym-1488375"></a>

## UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 230 · function

```
bool UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1488376"></a>

## UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 231 · function

```
FNetSerializerConfig * UE::Net::Private::FScriptInterfacePropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 231–237

```
233 Объявляет — FScriptInterfaceNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FScriptInterfaceNetSerializerConfig();
234 Объявляет — const FInterfaceProperty* InterfaceProperty = static_cast<const FInterfaceProperty*>(Property);
235 Записывает в Config->PropertyClass значение InterfaceProperty->InterfaceClass
236 Возвращает Config
```

<a id="sym-1488377"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 239 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FScriptInterfacePropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488378"></a>

## UE::Net::Private::FTextPropertyNetSerializerInfo::FTextPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 246 · function

```
UE::Net::Private::FTextPropertyNetSerializerInfo::FTextPropertyNetSerializerInfo()
```

AST · строки 246–249

```
246 Инициализирует — : FLastResortPropertyNetSerializerInfo()
248 Записывает в bExcludeFromDefaultStateHash значение true
```

<a id="sym-1488379"></a>

## UE::Net::Private::FTextPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 251 · function

```
const FFieldClass * UE::Net::Private::FTextPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FTextProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает FTextProperty::StaticClass()
```

<a id="sym-1488380"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 256 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FTextPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488381"></a>

## UE::Net::Private::RegisterDefaultPropertyNetSerializerInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.cpp, строка 265 · function

```
void UE::Net::Private::RegisterDefaultPropertyNetSerializerInfos()
```

AST · строки 265–327

```
269 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FInt8Property)
270 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FInt16Property)
271 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FIntProperty)
272 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FInt64Property)
273 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FUint8PropertyNetSerializerInfo)
274 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FUInt16Property)
275 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FUInt32Property)
276 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FUInt64Property)
279 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FEnumAsBytePropertyNetSerializerInfo)
280 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FEnumPropertyNetSerializerInfo)
281 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FNetRoleNetSerializerInfo)
284 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FFloatProperty)
285 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FDoubleProperty)
288 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FObjectPropertyNetSerializerInfo)
289 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FObjectPtrPropertyNetSerializerInfo)
290 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FWeakObjectPtrPropertyNetSerializerInfo)
291 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FScriptInterfacePropertyNetSerializerInfo)
292 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FSoftObjectProperty)
293 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FFieldPathProperty)
294 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_SoftObjectPath)
295 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_SoftClassPath)
296 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RemoteObjectReference)
297 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RemoteServerId)
298 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_RemoteObjectId)
301 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FNameProperty)
302 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FStrProperty)
305 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FTextPropertyNetSerializerInfo)
308 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FNativeBoolPropertyNetSerializerInfo)
309 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FBitFieldPropertyNetSerializerInfo)
312 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Guid)
313 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Vector)
314 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Vector3f)
315 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Vector3d)
316 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Rotator)
317 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Rotator3f)
318 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Rotator3d)
319 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Quat)
320 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Quat4f)
321 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_Quat4d)
322 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantize100)
323 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantize10)
324 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantize)
325 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_Vector_NetQuantizeNormal)
326 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_DateTime)
```

<a id="sym-1488382"></a>

## UE::Net::Private::RegisterDefaultPropertyNetSerializerInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/DefaultPropertyNetSerializerInfos.h, строка 11 · prototype

```
void UE::Net::Private::RegisterDefaultPropertyNetSerializerInfos()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488381)

Комментарий исходника

```
Register supported property types and their default NetSerializers
```

<a id="sym-1488383"></a>

## UE::Net::Private::PropertyNetSerializerInfo_ShouldUseNetRoleSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 13 · function

```
bool UE::Net::Private::PropertyNetSerializerInfo_ShouldUseNetRoleSerializer(const FByteProperty * Property)
```

AST · строки 13–41

```
16 Объявляет — const FName PropertyName = Property->GetFName();
17 Если (PropertyName != NAME_Role && PropertyName != NAME_RemoteRole)
19   Возвращает false
23 Объявляет — const UEnum* Enum = Property->Enum;
24 Если (Enum == nullptr)
26   Возвращает false
29 Если (Enum->GetFName() != PropertyNetSerializerRegistry_NAME_NetRole)
31   Возвращает false
35 Если (const UClass* Class = Cast<UClass>(Property->GetOwner<UObject>()))
37   Возвращает true
40 Возвращает false
```

<a id="sym-1488384"></a>

## UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 48 · function

```
const FFieldClass * UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FByteProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FByteProperty::StaticClass()
```

<a id="sym-1488385"></a>

## UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 50 · function

```
bool UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 50–59

```
52 Объявляет — const FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(Property);
53 Если (PropertyNetSerializerInfo_ShouldUseNetRoleSerializer(ByteProperty))
55   Возвращает false
58 Возвращает ByteProperty->IsEnum()
```

<a id="sym-1488386"></a>

## UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 61 · function

```
const FNetSerializer * UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 61–61

```
61 Возвращает &UE_NET_GET_SERIALIZER(FEnumUint8NetSerializer)
```

<a id="sym-1488387"></a>

## UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 63 · function

```
bool UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1488388"></a>

## UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 65 · function

```
FNetSerializerConfig * UE::Net::Private::FEnumAsBytePropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 65–72

```
67 Объявляет — FEnumUint8NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumUint8NetSerializerConfig();
69 Вызывает Private::InitEnumNetSerializerConfig(*Config, CastFieldChecked<FByteProperty>(Property)->Enum)
71 Возвращает Config
```

<a id="sym-1488389"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 74 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FEnumAsBytePropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488390"></a>

## UE::Net::Private::FNetRoleNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 81 · function

```
const FFieldClass * UE::Net::Private::FNetRoleNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FByteProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает FByteProperty::StaticClass()
```

<a id="sym-1488391"></a>

## UE::Net::Private::FNetRoleNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 83 · function

```
bool UE::Net::Private::FNetRoleNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 83–87

```
85 Объявляет — const FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(Property);
86 Возвращает PropertyNetSerializerInfo_ShouldUseNetRoleSerializer(ByteProperty)
```

<a id="sym-1488392"></a>

## UE::Net::Private::FNetRoleNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 89 · function

```
const FNetSerializer * UE::Net::Private::FNetRoleNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 89–89

```
89 Возвращает &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer)
```

<a id="sym-1488393"></a>

## UE::Net::Private::FNetRoleNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 91 · function

```
bool UE::Net::Private::FNetRoleNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1488394"></a>

## UE::Net::Private::FNetRoleNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 93 · function

```
FNetSerializerConfig * UE::Net::Private::FNetRoleNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 93–100

```
95 Объявляет — FNetRoleNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FNetRoleNetSerializerConfig();
97 Вызывает PartialInitNetRoleSerializerConfig(*Config, CastFieldChecked<FByteProperty>(Property)->Enum)
99 Возвращает Config
```

<a id="sym-1488395"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 102 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FNetRoleNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488396"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::FEnumPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 110 · function

```
UE::Net::Private::FEnumPropertyNetSerializerInfo::FEnumPropertyNetSerializerInfo()
```

AST · строки 110–120

```
110 Инициализирует — : FPropertyNetSerializerInfo()
112 Записывает в Serializers[0] значение &UE_NET_GET_SERIALIZER(FEnumUint8NetSerializer)
113 Записывает в Serializers[1] значение &UE_NET_GET_SERIALIZER(FEnumUint16NetSerializer)
114 Записывает в Serializers[2] значение &UE_NET_GET_SERIALIZER(FEnumUint32NetSerializer)
115 Записывает в Serializers[3] значение &UE_NET_GET_SERIALIZER(FEnumUint64NetSerializer)
116 Записывает в Serializers[4] значение &UE_NET_GET_SERIALIZER(FEnumInt8NetSerializer)
117 Записывает в Serializers[5] значение &UE_NET_GET_SERIALIZER(FEnumInt16NetSerializer)
118 Записывает в Serializers[6] значение &UE_NET_GET_SERIALIZER(FEnumInt32NetSerializer)
119 Записывает в Serializers[7] значение &UE_NET_GET_SERIALIZER(FEnumInt64NetSerializer)
```

<a id="sym-1488397"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 123 · function

```
const FFieldClass * UE::Net::Private::FEnumPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FEnumProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает FEnumProperty::StaticClass()
```

<a id="sym-1488398"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 125 · function

```
bool UE::Net::Private::FEnumPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 125–131

```
127 Объявляет — const FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(Property);
128 Объявляет — const FProperty* UnderlyingType = EnumProperty->GetUnderlyingProperty();
129 Объявляет — const int32 SerializerIndex = PropertyToSerializerIndex(UnderlyingType);
130 Возвращает SerializerIndex >= 0
```

<a id="sym-1488399"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 133 · function

```
const FNetSerializer * UE::Net::Private::FEnumPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 133–139

```
135 Объявляет — const FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(Property);
136 Объявляет — const FProperty* UnderlyingType = EnumProperty->GetUnderlyingProperty();
137 Объявляет — const int32 SerializerIndex = PropertyToSerializerIndex(UnderlyingType);
138 Возвращает Serializers[SerializerIndex]
```

<a id="sym-1488400"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 141 · function

```
bool UE::Net::Private::FEnumPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1488401"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 143 · function

```
FNetSerializerConfig * UE::Net::Private::FEnumPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 143–208

```
145 Объявляет — using namespace UE::Net::Private;
147 Объявляет — const FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(Property);
148 Объявляет — const FProperty* UnderlyingType = EnumProperty->GetUnderlyingProperty();
149 Объявляет — const int32 SerializerIndex = PropertyToSerializerIndex(UnderlyingType);
151 Выбор ветви — switch (SerializerIndex)
153   Ветка 0
155     Объявляет — FEnumUint8NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumUint8NetSerializerConfig();
156     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
157     Возвращает Config
159   Ветка 1
161     Объявляет — FEnumUint16NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumUint16NetSerializerConfig();
162     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
163     Возвращает Config
165   Ветка 2
167     Объявляет — FEnumUint32NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumUint32NetSerializerConfig();
168     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
169     Возвращает Config
171   Ветка 3
173     Объявляет — FEnumUint64NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumUint64NetSerializerConfig();
174     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
175     Возвращает Config
177   Ветка 4
179     Объявляет — FEnumInt8NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumInt8NetSerializerConfig();
180     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
181     Возвращает Config
183   Ветка 5
185     Объявляет — FEnumInt16NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumInt16NetSerializerConfig();
186     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
187     Возвращает Config
189   Ветка 6
191     Объявляет — FEnumInt32NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumInt32NetSerializerConfig();
192     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
193     Возвращает Config
195   Ветка 7
197     Объявляет — FEnumInt64NetSerializerConfig* Config = new (NetSerializerConfigBuffer) FEnumInt64NetSerializerConfig();
198     Вызывает InitEnumNetSerializerConfig(*Config, EnumProperty->GetEnum())
199     Возвращает Config
202   Ветка default
203     Выходит из ближайшего цикла или switch — break;
204 Операция — ;
207 Возвращает nullptr
```

<a id="sym-1488402"></a>

## UE::Net::Private::FEnumPropertyNetSerializerInfo::PropertyToSerializerIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 210 · function

```
int32 UE::Net::Private::FEnumPropertyNetSerializerInfo::PropertyToSerializerIndex(const FProperty * Property) const
```

AST · строки 210–246

```
212 Если (CastField<FByteProperty>(Property) != nullptr)
214   Возвращает 0
216 Если (CastField<FUInt16Property>(Property) != nullptr)
218   Возвращает 1
220 Если (CastField<FUInt32Property>(Property) != nullptr)
222   Возвращает 2
224 Если (CastField<FUInt64Property>(Property) != nullptr)
226   Возвращает 3
228 Если (CastField<FInt8Property>(Property) != nullptr)
230   Возвращает 4
232 Если (CastField<FInt16Property>(Property) != nullptr)
234   Возвращает 5
236 Если (CastField<FIntProperty>(Property) != nullptr)
238   Возвращает 6
240 Если (CastField<FInt64Property>(Property) != nullptr)
242   Возвращает 7
245 Возвращает -1
```

<a id="sym-1488403"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.cpp, строка 251 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FEnumPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488404"></a>

## UE::Net::Private::UE_NET_DECLARE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.h, строка 11 · prototype

```
FEnumAsBytePropertyNetSerializerInfo UE::Net::Private::UE_NET_DECLARE_NETSERIALIZER_INFO(FEnumPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1952)

<a id="sym-1488405"></a>

## UE::Net::Private::UE_NET_DECLARE_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/EnumPropertyNetSerializerInfo.h, строка 12 · prototype

```
UE::Net::Private::UE_NET_DECLARE_NETSERIALIZER_INFO(FNetRoleNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1952)

<a id="sym-1488406"></a>

## UE::Net::Private::InitReplicationStateInternals

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 14 · function

```
void UE::Net::Private::InitReplicationStateInternals(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 14–29

```
17 Операция — new (StateBuffer) FReplicationStateHeader()
20 Объявляет — FNetBitArrayView DirtyStates = GetMemberChangeMask(StateBuffer, Descriptor);
21 Вызывает DirtyStates.ClearAllBits()
24 Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals))
26   Объявляет — FNetBitArrayView ConditionalChangeMask = GetMemberConditionalChangeMask(StateBuffer, Descriptor);
27   Вызывает ConditionalChangeMask.SetAllBits()
```

<a id="sym-1488407"></a>

## UE::Net::Private::CopyPropertyReplicationStateInternals

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 31 · function

```
void UE::Net::Private::CopyPropertyReplicationStateInternals(uint8 * RESTRICT DstStateBuffer,uint8 * RESTRICT SrcStateBuffer,const FReplicationStateDescriptor * Descriptor,bool bOverwriteChangeMask=true)
```

Границы Ctags · строки 31–60

```
33 Объявляет — FNetBitArrayView DstChangeMask = GetMemberChangeMask(DstStateBuffer, Descriptor);
34 Объявляет — FNetBitArrayView SrcChangeMask = GetMemberChangeMask(SrcStateBuffer, Descriptor);
36 Если (bOverwriteChangeMask)
38   Вызывает DstChangeMask.Copy(SrcChangeMask)
40 Иначе
42   Вызывает DstChangeMask.Combine(SrcChangeMask, FNetBitArrayView::OrOp)
46 Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals))
48   Объявляет — FNetBitArrayView DstConditionalChangeMask = GetMemberConditionalChangeMask(DstStateBuffer, Descriptor);
49   Объявляет — FNetBitArrayView SrcConditionalChangeMask = GetMemberConditionalChangeMask(SrcStateBuffer, Descriptor);
51   Если (bOverwriteChangeMask)
53     Вызывает DstConditionalChangeMask.Copy(SrcConditionalChangeMask)
55   Иначе
57     Вызывает DstConditionalChangeMask.Combine(SrcConditionalChangeMask, FNetBitArrayView::OrOp)
```

<a id="sym-1488408"></a>

## UE::Net::Private::ConstructPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 62 · function

```
void UE::Net::Private::ConstructPropertyReplicationState(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 62–85

```
64 Вызывает check(IsAligned(StateBuffer, Descriptor->ExternalAlignment))
66 Вызывает InitReplicationStateInternals(StateBuffer, Descriptor)
68 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
69 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
70 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
71 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
73 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
75   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
78   Если (MemberPropertyDescriptor.ArrayIndex == 0)
80     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
81     Объявляет — const FProperty* Property = MemberProperties[MemberIt];
82     Вызывает Property->InitializeValue(StateBuffer + MemberDescriptor.ExternalMemberOffset)
```

<a id="sym-1488409"></a>

## UE::Net::Private::DestructPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 87 · function

```
void UE::Net::Private::DestructPropertyReplicationState(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 87–112

```
89 Вызывает check(IsAligned(StateBuffer, Descriptor->ExternalAlignment))
90 Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsSourceTriviallyDestructible))
92   Завершает вызов без значения
95 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
96 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
97 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
98 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
100 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
102   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
105   Если (MemberPropertyDescriptor.ArrayIndex == 0)
107     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
108     Объявляет — const FProperty* Property = MemberProperties[MemberIt];
109     Вызывает Property->DestroyValue(StateBuffer + MemberDescriptor.ExternalMemberOffset)
```

<a id="sym-1488410"></a>

## UE::Net::Private::CopyPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 114 · function

```
void UE::Net::Private::CopyPropertyReplicationState(uint8 * RESTRICT DstStateBuffer,uint8 * RESTRICT SrcStateBuffer,const FReplicationStateDescriptor * Descriptor)
```

Границы Ctags · строки 114–137

```
116 Вызывает check(IsAligned(DstStateBuffer, Descriptor->ExternalAlignment) && IsAligned(SrcStateBuffer, Descriptor->ExternalAlignment))
119 Вызывает CopyPropertyReplicationStateInternals(DstStateBuffer, SrcStateBuffer, Descriptor)
122 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
123 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
124 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
125 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
127 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
129   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
130   Если (MemberPropertyDescriptor.ArrayIndex == 0)
132     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
133     Объявляет — const FProperty* Property = MemberProperties[MemberIt];
134     Вызывает Property->CopyCompleteValue(DstStateBuffer + MemberDescriptor.ExternalMemberOffset, SrcStateBuffer + MemberDescriptor.ExternalMemberOffset)
```

<a id="sym-1488411"></a>

## UE::Net::Private::CopyDirtyMembers

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 139 · function

```
void UE::Net::Private::CopyDirtyMembers(uint8 * RESTRICT DstStateBuffer,uint8 * RESTRICT SrcStateBuffer,const FReplicationStateDescriptor * Descriptor)
```

Границы Ctags · строки 139–170

```
141 Вызывает check(IsAligned(DstStateBuffer, Descriptor->ExternalAlignment) && IsAligned(SrcStateBuffer, Descriptor->ExternalAlignment))
144 Объявляет — const bool bOverwriteChangeMask = false;
145 Вызывает CopyPropertyReplicationStateInternals(DstStateBuffer, SrcStateBuffer, Descriptor, bOverwriteChangeMask)
148 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
149 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
150 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
151 Объявляет — FNetBitArrayView DirtyStates = GetMemberChangeMask(SrcStateBuffer, Descriptor);
153 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
155 Объявляет — const bool bIsInitState = Descriptor->IsInitState();
157 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
159   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
160   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[MemberIt];
162   Объявляет — const bool bShouldCopyProperty = bIsInitState || DirtyStates.IsAnyBitSet(ChangeMaskInfo.BitOffset, ChangeMaskInfo.BitCount);
163   Если (bShouldCopyProperty && MemberPropertyDescriptor.ArrayIndex == 0)
165     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
166     Объявляет — const FProperty* Property = MemberProperties[MemberIt];
167     Вызывает Property->CopyCompleteValue(DstStateBuffer + MemberDescriptor.ExternalMemberOffset, SrcStateBuffer + MemberDescriptor.ExternalMemberOffset)
```

<a id="sym-1488412"></a>

## UE::Net::Private::InternalCompareMember

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 180 · function

```
bool UE::Net::Private::InternalCompareMember(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,const void * RESTRICT ValueA,const void * RESTRICT ValueB)
```

AST · строки 180–224

```
182 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[MemberIndex];
184 Если (EnumHasAnyFlags(MemberSerializerDescriptor.Serializer->Traits, ENetSerializerTraits::UseSerializerIsEqual))
186   Объявляет — FNetSerializationContext Context;
187   Объявляет — FNetIsEqualArgs Args;
188   Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
189   Записывает в Args.Source0 значение NetSerializerValuePointer(ValueA)
190   Записывает в Args.Source1 значение NetSerializerValuePointer(ValueB)
191   Записывает в Args.bStateIsQuantized значение false
193   Возвращает MemberSerializerDescriptor.Serializer->IsEqual(Context, Args)
195 Иначе
195   Если (IsUsingStructNetSerializer(MemberSerializerDescriptor))
197     Объявляет — const FStructNetSerializerConfig* StructConfig = static_cast<const FStructNetSerializerConfig*>(MemberSerializerDescriptor.SerializerConfig);
198     Объявляет — const FReplicationStateDescriptor* StructDescriptor = StructConfig->StateDescriptor;
199     Если (!EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
201       Возвращает InternalCompareStructProperty(StructDescriptor, ValueA, ValueB)
204   Иначе
204     Если (IsUsingArrayPropertyNetSerializer(MemberSerializerDescriptor))
206       Объявляет — const FArrayPropertyNetSerializerConfig* ArrayConfig = static_cast<const FArrayPropertyNetSerializerConfig*>(MemberSerializerDescriptor.SerializerConfig);
207       Объявляет — const FReplicationStateDescriptor* StructDescriptor = ArrayConfig->StateDescriptor;
208       Если (!EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
210         Объявляет — FNetSerializationContext Context;
211         Объявляет — FNetIsEqualArgs Args;
212         Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
213         Записывает в Args.Source0 значение NetSerializerValuePointer(ValueA)
214         Записывает в Args.Source1 значение NetSerializerValuePointer(ValueB)
215         Записывает в Args.bStateIsQuantized значение false
217         Возвращает MemberSerializerDescriptor.Serializer->IsEqual(Context, Args)
222 Объявляет — const FProperty* Property = Descriptor->MemberProperties[MemberIndex];
223 Возвращает Property->Identical(ValueA, ValueB)
```

<a id="sym-1488413"></a>

## UE::Net::Private::InternalCompareStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 226 · function

```
bool UE::Net::Private::InternalCompareStructProperty(const FReplicationStateDescriptor * StructDescriptor,const void * RESTRICT ValueA,const void * RESTRICT ValueB)
```

AST · строки 226–268

```
228 Объявляет — uint32 FirstStructMemberForCompare = 0U;
230 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = StructDescriptor->MemberDescriptors;
231 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = StructDescriptor->MemberSerializerDescriptors;
232 Объявляет — const FProperty** MemberProperties = StructDescriptor->MemberProperties;
233 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = StructDescriptor->MemberPropertyDescriptors;
236 Если (EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
238   Записывает в FirstStructMemberForCompare значение 1U
240   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[0];
241   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[0];
243   Объявляет — FNetSerializationContext Context;
244   Объявляет — FNetIsEqualArgs IsEqualArgs;
245   Записывает в IsEqualArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
246   Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(ValueA) + MemberDescriptor.ExternalMemberOffset
247   Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(ValueB) + MemberDescriptor.ExternalMemberOffset
248   Записывает в IsEqualArgs.bStateIsQuantized значение false
249   Если (!MemberSerializerDescriptor.Serializer->IsEqual(Context, IsEqualArgs))
251     Возвращает false
255 Цикл — for (uint32 StructMemberIt = FirstStructMemberForCompare, StructMemberEndIt = StructDescriptor->MemberCount; StructMemberIt < StructMemberEndIt; ++StructMemberIt)
257   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[StructMemberIt];
258   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[StructMemberIt];
259   Объявляет — const FProperty* MemberProperty = MemberProperties[StructMemberIt];
260   Объявляет — const SIZE_T MemberOffset = MemberProperty->GetOffset_ForGC() + MemberProperty->GetElementSize()*MemberPropertyDescriptor.ArrayIndex;
261   Если (!InternalCompareMember(StructDescriptor, StructMemberIt, static_cast<const uint8*>(ValueA) + MemberOffset, static_cast<const uint8*>(ValueB) + MemberOffset))
263     Возвращает false
267 Возвращает true
```

<a id="sym-1488414"></a>

## UE::Net::Private::InternalApplyStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 270 · function

```
void UE::Net::Private::InternalApplyStructProperty(const FReplicationStateDescriptor * StructDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

AST · строки 270–308

```
272 Объявляет — uint32 FirstStructMemberForApply = 0U;
273 Если (EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsStructWithCustomSerializer | EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
276   Записывает в FirstStructMemberForApply значение 1U
279   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = StructDescriptor->MemberSerializerDescriptors[0];
280   Если (EnumHasAnyFlags(MemberSerializerDescriptor.Serializer->Traits, ENetSerializerTraits::HasApply))
282     Объявляет — FNetSerializationContext Context;
283     Объявляет — FNetApplyArgs ApplyArgs;
284     Записывает в ApplyArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
285     Записывает в ApplyArgs.Source значение NetSerializerValuePointer(Src)
286     Записывает в ApplyArgs.Target значение NetSerializerValuePointer(Dst)
287     Вызывает MemberSerializerDescriptor.Serializer->Apply(Context, ApplyArgs)
289   Иначе
292     Объявляет — const UScriptStruct* BaseStruct = StructDescriptor->BaseStruct;
293     Вызывает BaseStruct->CopyScriptStruct(Dst, Src, 1)
297 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = StructDescriptor->MemberDescriptors;
298 Объявляет — const FProperty** MemberProperties = StructDescriptor->MemberProperties;
299 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = StructDescriptor->MemberPropertyDescriptors;
300 Цикл — for (uint32 StructMemberIt = FirstStructMemberForApply, StructMemberEndIt = StructDescriptor->MemberCount; StructMemberIt < StructMemberEndIt; ++StructMemberIt)
302   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[StructMemberIt];
303   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[StructMemberIt];
304   Объявляет — const FProperty* MemberProperty = MemberProperties[StructMemberIt];
305   Объявляет — const SIZE_T MemberOffset = MemberProperty->GetOffset_ForGC() + MemberProperty->GetElementSize()*MemberPropertyDescriptor.ArrayIndex;
306   Вызывает InternalApplyPropertyValue(StructDescriptor, StructMemberIt, static_cast<uint8*>(Dst) + MemberOffset, static_cast<const uint8*>(Src) + MemberOffset)
```

<a id="sym-1488415"></a>

## UE::Net::Private::InternalApplyPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 310 · function

```
void UE::Net::Private::InternalApplyPropertyValue(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,void * RESTRICT Dst,const void * RESTRICT Src)
```

AST · строки 310–390

```
312 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[MemberIndex];
315 Если (EnumHasAnyFlags(MemberSerializerDescriptor.Serializer->Traits, ENetSerializerTraits::HasApply))
317   Объявляет — FNetSerializationContext Context;
318   Объявляет — FNetApplyArgs ApplyArgs;
319   Записывает в ApplyArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
320   Записывает в ApplyArgs.Source значение NetSerializerValuePointer(Src)
321   Записывает в ApplyArgs.Target значение NetSerializerValuePointer(Dst)
322   Вызывает MemberSerializerDescriptor.Serializer->Apply(Context, ApplyArgs)
323   Завершает вызов без значения
326 Если (IsUsingStructNetSerializer(MemberSerializerDescriptor))
328   Объявляет — const FStructNetSerializerConfig* StructConfig = static_cast<const FStructNetSerializerConfig*>(MemberSerializerDescriptor.SerializerConfig);
329   Объявляет — const FReplicationStateDescriptor* StructDescriptor = StructConfig->StateDescriptor;
330   Если (!EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
332     Вызывает InternalApplyStructProperty(StructDescriptor, Dst, Src)
333     Завершает вызов без значения
336 Иначе
336   Если (IsUsingArrayPropertyNetSerializer(MemberSerializerDescriptor))
338     Объявляет — const FArrayPropertyNetSerializerConfig* ArrayConfig = static_cast<const FArrayPropertyNetSerializerConfig*>(MemberSerializerDescriptor.SerializerConfig);
339     Объявляет — const FReplicationStateDescriptor* ElementStateDescriptor = ArrayConfig->StateDescriptor;
340     Объявляет — const FReplicationStateMemberSerializerDescriptor& ElementSerializerDescriptor = ElementStateDescriptor->MemberSerializerDescriptors[0];
342     Объявляет — const bool bSerializerHasApply = EnumHasAnyFlags(ElementSerializerDescriptor.Serializer->Traits, ENetSerializerTraits::HasApply);
343     Объявляет — const bool bIsStructWithNotReplicatedProps = IsUsingStructNetSerializer(ElementSerializerDescriptor) && !EnumHasAnyFlags(ElementStateDescriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated);
344     Если (bSerializerHasApply || bIsStructWithNotReplicatedProps)
346       Объявляет — const FReplicationStateDescriptor* StructDescriptor = static_cast<const FStructNetSerializerConfig*>(ElementSerializerDescriptor.SerializerConfig)->StateDescriptor;
349       Объявляет — FScriptArrayHelper ScriptArrayHelperSrc(ArrayConfig->Property.Get(), reinterpret_cast<const void*>(Src));
350       Объявляет — FScriptArrayHelper ScriptArrayHelperDst(ArrayConfig->Property.Get(), reinterpret_cast<void*>(Dst));
353       Объявляет — const uint32 ElementCount = ScriptArrayHelperSrc.Num();
354       Вызывает ScriptArrayHelperDst.Resize(ElementCount)
357       Если (bSerializerHasApply)
359         Цикл — for (uint32 ElementIt = 0, ElementEndIt = ElementCount; ElementIt < ElementEndIt; ++ElementIt)
361           Объявляет — const uint8* ArraySrc = ScriptArrayHelperSrc.GetRawPtr(ElementIt);
362           Объявляет — uint8* ArrayDst = ScriptArrayHelperDst.GetRawPtr(ElementIt);
364           Объявляет — FNetSerializationContext Context;
365           Объявляет — FNetApplyArgs ApplyArgs;
366           Записывает в ApplyArgs.NetSerializerConfig значение ElementSerializerDescriptor.SerializerConfig
367           Записывает в ApplyArgs.Source значение NetSerializerValuePointer(ArraySrc)
368           Записывает в ApplyArgs.Target значение NetSerializerValuePointer(ArrayDst)
369           Вызывает ElementSerializerDescriptor.Serializer->Apply(Context, ApplyArgs)
372       Иначе
374         Цикл — for (uint32 ElementIt = 0, ElementEndIt = ElementCount; ElementIt < ElementEndIt; ++ElementIt)
376           Объявляет — const uint8* ArraySrc = ScriptArrayHelperSrc.GetRawPtr(ElementIt);
377           Объявляет — uint8* ArrayDst = ScriptArrayHelperDst.GetRawPtr(ElementIt);
379           Вызывает InternalApplyStructProperty(StructDescriptor, ArrayDst, ArraySrc)
383       Завершает вызов без значения
388 Объявляет — const FProperty* Property = Descriptor->MemberProperties[MemberIndex];
389 Вызывает Property->CopySingleValue(Dst, Src)
```

<a id="sym-1488416"></a>

## UE::Net::Private::InternalCopyStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 392 · function

```
void UE::Net::Private::InternalCopyStructProperty(const FReplicationStateDescriptor * StructDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

AST · строки 392–417

```
394 Объявляет — uint32 FirstStructMemberForCopy = 0U;
395 Если (EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
398   Объявляет — const UScriptStruct* BaseStruct = StructDescriptor->BaseStruct;
399   Вызывает BaseStruct->CopyScriptStruct(Dst, Src, 1)
402   Записывает в FirstStructMemberForCopy значение 1U
405 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = StructDescriptor->MemberDescriptors;
406 Объявляет — const FProperty** MemberProperties = StructDescriptor->MemberProperties;
407 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = StructDescriptor->MemberPropertyDescriptors;
409 Цикл — for (uint32 StructMemberIt = FirstStructMemberForCopy, StructMemberEndIt = StructDescriptor->MemberCount; StructMemberIt < StructMemberEndIt; ++StructMemberIt)
411   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[StructMemberIt];
412   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[StructMemberIt];
413   Объявляет — const FProperty* MemberProperty = MemberProperties[StructMemberIt];
414   Объявляет — const SIZE_T MemberOffset = MemberProperty->GetOffset_ForGC() + MemberProperty->GetElementSize()*MemberPropertyDescriptor.ArrayIndex;
415   Вызывает InternalCopyPropertyValue(StructDescriptor, StructMemberIt, static_cast<uint8*>(Dst) + MemberOffset, static_cast<const uint8*>(Src) + MemberOffset)
```

<a id="sym-1488417"></a>

## UE::Net::Private::InternalCopyPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 419 · function

```
void UE::Net::Private::InternalCopyPropertyValue(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,void * RESTRICT Dst,const void * RESTRICT Src)
```

AST · строки 419–466

```
421 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[MemberIndex];
422 Если (IsUsingStructNetSerializer(MemberSerializerDescriptor))
424   Объявляет — const FStructNetSerializerConfig* StructConfig = static_cast<const FStructNetSerializerConfig*>(MemberSerializerDescriptor.SerializerConfig);
425   Объявляет — const FReplicationStateDescriptor* StructDescriptor = StructConfig->StateDescriptor;
426   Если (!EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
428     Вызывает InternalCopyStructProperty(StructDescriptor, Dst, Src)
429     Завершает вызов без значения
432 Иначе
432   Если (IsUsingArrayPropertyNetSerializer(MemberSerializerDescriptor))
434     Объявляет — const FArrayPropertyNetSerializerConfig* ArrayConfig = static_cast<const FArrayPropertyNetSerializerConfig*>(MemberSerializerDescriptor.SerializerConfig);
435     Объявляет — const FReplicationStateDescriptor* ElementStateDescriptor = ArrayConfig->StateDescriptor;
436     Объявляет — const FReplicationStateMemberSerializerDescriptor& ElementSerializerDescriptor = ElementStateDescriptor->MemberSerializerDescriptors[0];
438     Если (IsUsingStructNetSerializer(ElementSerializerDescriptor) && !EnumHasAnyFlags(ElementStateDescriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
440       Объявляет — const FReplicationStateDescriptor* StructDescriptor = static_cast<const FStructNetSerializerConfig*>(ElementSerializerDescriptor.SerializerConfig)->StateDescriptor;
443       Объявляет — FScriptArrayHelper ScriptArrayHelperSrc(ArrayConfig->Property.Get(), reinterpret_cast<const void*>(Src));
444       Объявляет — FScriptArrayHelper ScriptArrayHelperDst(ArrayConfig->Property.Get(), reinterpret_cast<void*>(Dst));
447       Объявляет — const uint32 ElementCount = ScriptArrayHelperSrc.Num();
448       Вызывает ScriptArrayHelperDst.Resize(ElementCount)
451       Цикл — for (uint32 ElementIt = 0, ElementEndIt = ElementCount; ElementIt < ElementEndIt; ++ElementIt)
453         Объявляет — const uint8* ArraySrc = ScriptArrayHelperSrc.GetRawPtr(ElementIt);
454         Объявляет — uint8* ArrayDst = ScriptArrayHelperDst.GetRawPtr(ElementIt);
456         Вызывает InternalCopyStructProperty(StructDescriptor, ArrayDst, ArraySrc)
459       Завершает вызов без значения
464 Объявляет — const FProperty* Property = Descriptor->MemberProperties[MemberIndex];
465 Вызывает Property->CopySingleValue(Dst, Src)
```

<a id="sym-1488418"></a>

## UE::Net::Private::InternalCompareAndCopyArrayWithElementChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.cpp, строка 468 · function

```
bool UE::Net::Private::InternalCompareAndCopyArrayWithElementChangeMask(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,const void * RESTRICT DstArray,const void * RESTRICT SrcArray,UE::Net::FNetBitArrayView & ChangeMask)
```

AST · строки 468–520

```
470 Объявляет — bool bArrayIsEqual = true;
472 Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[MemberIndex];
474 Объявляет — const FReplicationStateMemberSerializerDescriptor& ArrayDescriptor = Descriptor->MemberSerializerDescriptors[MemberIndex];
475 Объявляет — const FArrayPropertyNetSerializerConfig* ArrayConfig = static_cast<const FArrayPropertyNetSerializerConfig*>(ArrayDescriptor.SerializerConfig);
477 Объявляет — FScriptArrayHelper SrcScriptArray(ArrayConfig->Property.Get(), SrcArray);
478 Объявляет — FScriptArrayHelper DstScriptArray(ArrayConfig->Property.Get(), DstArray);
481 Объявляет — const uint32 SrcElementCount = SrcScriptArray.Num();
482 Объявляет — const uint32 DstElementCount = DstScriptArray.Num();
483 Если (SrcElementCount != DstElementCount)
485   Записывает в bArrayIsEqual значение false
487   Вызывает DstScriptArray.Resize(SrcElementCount)
490   Если (SrcElementCount < DstElementCount)
492     Если (SrcElementCount + 1U < ChangeMaskInfo.BitCount)
494       Объявляет — const uint32 BitOffsetToClear = ChangeMaskInfo.BitOffset + FPropertyReplicationState::TArrayElementChangeMaskBitOffset + SrcElementCount;
495       Объявляет — const uint32 BitCountToClear = ChangeMaskInfo.BitCount - 1U - SrcElementCount;
496       Вызывает ChangeMask.ClearBits(BitOffsetToClear, BitCountToClear)
501 Объявляет — const FReplicationStateDescriptor* ElementDescriptor = ArrayConfig->StateDescriptor;
502 Объявляет — const uint32 ElementChangeMaskBitOffset = ChangeMaskInfo.BitOffset + FPropertyReplicationState::TArrayElementChangeMaskBitOffset;
503 Цикл — for (uint32 ElementIt = 0, ElementEndIt = SrcElementCount; ElementIt < ElementEndIt; ++ElementIt)
505   Объявляет — const uint8* SrcElement = SrcScriptArray.GetRawPtr(ElementIt);
506   Объявляет — uint8* DstElement = DstScriptArray.GetRawPtr(ElementIt);
509   Объявляет — const bool bIsNewElement = ElementIt >= DstElementCount;
510   Если (bIsNewElement || !InternalCompareStructProperty(ElementDescriptor, DstElement, SrcElement))
512     Записывает в bArrayIsEqual значение false
513     Объявляет — const uint32 ElementBitOffset = ElementChangeMaskBitOffset + (ElementIt % FPropertyReplicationState::TArrayElementChangeMaskBits);
514     Вызывает ChangeMask.SetBit(ElementBitOffset)
515     Вызывает InternalCopyStructProperty(ElementDescriptor, DstElement, SrcElement)
519 Возвращает bArrayIsEqual
```

<a id="sym-1488419"></a>

## UE::Net::Private::ConstructPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 17 · prototype

```
void UE::Net::Private::ConstructPropertyReplicationState(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488408)

Комментарий исходника

```
Construct the external state described by the descriptor in the given Buffer
```

<a id="sym-1488420"></a>

## UE::Net::Private::DestructPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 20 · prototype

```
void UE::Net::Private::DestructPropertyReplicationState(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488409)

Комментарий исходника

```
Destruct the external state described by the descriptor in the given Buffer
```

<a id="sym-1488421"></a>

## UE::Net::Private::CopyPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 23 · prototype

```
void UE::Net::Private::CopyPropertyReplicationState(uint8 * RESTRICT DstStateBuffer,uint8 * RESTRICT SrcStateBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488410)

Комментарий исходника

```
Copy external state in SrcStateBuffer to external state DstStateBuffer including changemask
```

<a id="sym-1488422"></a>

## UE::Net::Private::CopyDirtyMembers

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 26 · prototype

```
void UE::Net::Private::CopyDirtyMembers(uint8 * RESTRICT DstStateBuffer,uint8 * RESTRICT SrcStateBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488411)

Комментарий исходника

```
Copy only properties from external state in SrcStateBuffer to external state DstStateBufferif dirty, destination changemask will also be updated
```

<a id="sym-1488423"></a>

## UE::Net::Private::InternalApplyPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 29 · prototype

```
void UE::Net::Private::InternalApplyPropertyValue(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488415)

Комментарий исходника

```
Copy property value to target. If the property is fully replicated we use the properties copy function, otherwise we do a per member copy of all replicated data. Members with NetSerializers with an Apply() function will call that.
```

<a id="sym-1488424"></a>

## UE::Net::Private::InternalApplyStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 32 · prototype

```
void UE::Net::Private::InternalApplyStructProperty(const FReplicationStateDescriptor * StructDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488414)

Комментарий исходника

```
Copy struct members to target using InternalApplyPropertyValue
```

<a id="sym-1488425"></a>

## UE::Net::Private::InternalCopyPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 35 · prototype

```
void UE::Net::Private::InternalCopyPropertyValue(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488417)

Комментарий исходника

```
Copy property value, if the property is fully replicated we use the properties copy function, otherwise we do a per member copy of all replicated data
```

<a id="sym-1488426"></a>

## UE::Net::Private::InternalCopyStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 38 · prototype

```
void UE::Net::Private::InternalCopyStructProperty(const FReplicationStateDescriptor * StructDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488416)

Комментарий исходника

```
Copy struct members using InternalCopyPropertyValue
```

<a id="sym-1488427"></a>

## UE::Net::Private::InternalCompareStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 41 · prototype

```
bool UE::Net::Private::InternalCompareStructProperty(const FReplicationStateDescriptor * StructDescriptor,const void * RESTRICT ValueA,const void * RESTRICT ValueB)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488413)

Комментарий исходника

```
Compare struct members using InternalCompareMember, this function will only compare replicated members of the struct
```

<a id="sym-1488428"></a>

## UE::Net::Private::InternalCompareMember

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 44 · prototype

```
bool UE::Net::Private::InternalCompareMember(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,const void * RESTRICT ValueA,const void * RESTRICT ValueB)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488412)

Комментарий исходника

```
CompareMembers, if data is not fully replicated we will use per member compare for structs and arrays
```

<a id="sym-1488429"></a>

## UE::Net::Private::InternalCompareAndCopyArrayWithElementChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalPropertyReplicationState.h, строка 51 · prototype

```
bool UE::Net::Private::InternalCompareAndCopyArrayWithElementChangeMask(const FReplicationStateDescriptor * Descriptor,uint32 MemberIndex,const void * RESTRICT DstArray,const void * RESTRICT SrcArray,UE::Net::FNetBitArrayView & ChangeMask)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488418)

Комментарий исходника

```
Compare array elements and mark dirty indices in the changemask. The resulting DstArray will be identical to the SrcArray after calling this function.
@param ChangeMask needs to be big enough for the entire descriptor. The member's change mask descriptor will be modified for dirty array indices. The bit which indicates the array is dirty is left unmodified.
@return false if the DstArray was modified in anyway, including size changes, and true if the arrays were already identical.
```

<a id="sym-1488430"></a>

## UE::Net::IsUsingStructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalReplicationStateDescriptorUtils.h, строка 11 · prototype

```
bool UE::Net::IsUsingStructNetSerializer(const FReplicationStateMemberSerializerDescriptor & MemberDescriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488432)

<a id="sym-1488431"></a>

## UE::Net::IsUsingArrayPropertyNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalReplicationStateDescriptorUtils.h, строка 12 · prototype

```
bool UE::Net::IsUsingArrayPropertyNetSerializer(const FReplicationStateMemberSerializerDescriptor & MemberDescriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488433)

<a id="sym-1488432"></a>

## UE::Net::IsUsingStructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalReplicationStateDescriptorUtils.h, строка 19 · function

```
bool UE::Net::IsUsingStructNetSerializer(const FReplicationStateMemberSerializerDescriptor & MemberDescriptor)
```

Возвращает результат IsStructNetSerializer с аргументами MemberDescriptor.Serializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает IsStructNetSerializer(MemberDescriptor.Serializer)
```

<a id="sym-1488433"></a>

## UE::Net::IsUsingArrayPropertyNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/InternalReplicationStateDescriptorUtils.h, строка 24 · function

```
bool UE::Net::IsUsingArrayPropertyNetSerializer(const FReplicationStateMemberSerializerDescriptor & MemberDescriptor)
```

Возвращает результат IsArrayPropertyNetSerializer с аргументами MemberDescriptor.Serializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает IsArrayPropertyNetSerializer(MemberDescriptor.Serializer)
```

<a id="sym-1488434"></a>

## FIrisFastArraySerializer::FIrisFastArraySerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 9 · function

```
FIrisFastArraySerializer::FIrisFastArraySerializer()
```

AST · строки 9–14

```
10 Инициализирует — : FFastArraySerializer()
12 Операция — static_assert(offsetof(FIrisFastArraySerializer, ChangeMaskStorage) - sizeof(UE::Net::FReplicationStateHeader) == offsetof(FIrisFastArraySerializer, ReplicationStateHeader), "GetReplicationStateHeader is no longer compatible with FIrisFastArraySerializer");
13 Вызывает InitChangeMask()
```

<a id="sym-1488435"></a>

## FIrisFastArraySerializer::FIrisFastArraySerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 16 · function

```
FIrisFastArraySerializer::FIrisFastArraySerializer(const FIrisFastArraySerializer & Other)
```

AST · строки 16–20

```
17 Инициализирует — : FFastArraySerializer(Other)
19 Вызывает InitChangeMask()
```

<a id="sym-1488436"></a>

## FIrisFastArraySerializer::FIrisFastArraySerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 22 · function

```
FIrisFastArraySerializer::FIrisFastArraySerializer(const FIrisFastArraySerializer && Other)
```

AST · строки 22–26

```
23 Инициализирует — : FFastArraySerializer(Other)
25 Вызывает InitChangeMask()
```

<a id="sym-1488437"></a>

## FIrisFastArraySerializer::operator =

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 28 · function

```
FIrisFastArraySerializer & FIrisFastArraySerializer::operator =(const FIrisFastArraySerializer & Other)
```

Границы Ctags · строки 28–41

```
30 Если (this != &Other)
32   Вызывает Super::operator=(Other)
34   Если (ReplicationStateHeader.IsBound())
36     Вызывает InternalMarkAllItemsChanged()
40 Возвращает *this
```

<a id="sym-1488438"></a>

## FIrisFastArraySerializer::operator =

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 43 · function

```
FIrisFastArraySerializer & FIrisFastArraySerializer::operator =(FIrisFastArraySerializer && Other)
```

Границы Ctags · строки 43–55

```
45 Если (this != &Other)
47   Вызывает Super::operator=(Other)
49   Если (ReplicationStateHeader.IsBound())
51     Вызывает InternalMarkAllItemsChanged()
54 Возвращает *this
```

<a id="sym-1488439"></a>

## FIrisFastArraySerializer::InitChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 57 · function

```
void FIrisFastArraySerializer::InitChangeMask()
```

AST · строки 57–72

```
60 Перебор — for (uint32& Storage : ChangeMaskStorage)
62   Объявляет — const SIZE_T Index = &Storage - &ChangeMaskStorage[0];
63   Если (Index < ConditionalChangeMaskStorageIndex)
65     Записывает в Storage значение 0U
67   Иначе
69     Записывает в Storage значение 0xFFFFFFFFU
```

<a id="sym-1488440"></a>

## FIrisFastArraySerializer::InternalMarkAllItemsChanged

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 74 · function

```
void FIrisFastArraySerializer::InternalMarkAllItemsChanged()
```

AST · строки 74–78

```
76 Вызывает checkSlow(ReplicationStateHeader.IsBound())
77 Вызывает UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkAllArrayItemsDirty(*this)
```

<a id="sym-1488441"></a>

## FIrisFastArraySerializer::InternalMarkArrayAsDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 80 · function

```
void FIrisFastArraySerializer::InternalMarkArrayAsDirty()
```

AST · строки 80–84

```
82 Вызывает checkSlow(ReplicationStateHeader.IsBound())
83 Вызывает UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayDirty(*this)
```

<a id="sym-1488442"></a>

## FIrisFastArraySerializer::InternalMarkItemChanged

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 86 · function

```
void FIrisFastArraySerializer::InternalMarkItemChanged(int32 ItemIdx)
```

AST · строки 86–90

```
88 Вызывает checkSlow(ReplicationStateHeader.IsBound())
89 Вызывает UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty(*this, ItemIdx)
```

<a id="sym-1488443"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 95 · function

```
FNetBitArrayView UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask(FIrisFastArraySerializer & Array)
```

Возвращает результат MakeNetBitArrayView с аргументами &Array.ChangeMaskStorage[FIrisFastArraySerializer::MemberChangeMaskStorageIndex], FIrisFastArraySerializer::IrisFastArrayChangeMaskBits + 1U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает MakeNetBitArrayView(&Array.ChangeMaskStorage[FIrisFastArraySerializer::MemberChangeMaskStorageIndex], FIrisFastArraySerializer::IrisFastArrayChangeMaskBits + 1U)
```

<a id="sym-1488444"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetConditionalChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 100 · function

```
FNetBitArrayView UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetConditionalChangeMask(FIrisFastArraySerializer & Array)
```

Возвращает результат MakeNetBitArrayView с аргументами &Array.ChangeMaskStorage[FIrisFastArraySerializer::ConditionalChangeMaskStorageIndex], FIrisFastArraySerializer::IrisFastArrayChangeMaskBits + 1U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает MakeNetBitArrayView(&Array.ChangeMaskStorage[FIrisFastArraySerializer::ConditionalChangeMaskStorageIndex], FIrisFastArraySerializer::IrisFastArrayChangeMaskBits + 1U)
```

<a id="sym-1488445"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkAllArrayItemsDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 105 · function

```
void UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkAllArrayItemsDirty(FIrisFastArraySerializer & Array,uint32 StartingIndex)
```

AST · строки 105–123

```
107 Вызывает checkSlow(Array.ReplicationStateHeader.IsBound())
109 Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask(Array);
110 Если (!MemberChangeMask.GetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex))
112   Вызывает MarkNetObjectStateHeaderDirty(Array.ReplicationStateHeader)
114 Если (StartingIndex == 0)
116   Вызывает MemberChangeMask.SetAllBits()
118 Иначе
120   Вызывает MemberChangeMask.SetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex)
121   Вызывает MemberChangeMask.SetBits(FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset + StartingIndex, FIrisFastArraySerializer::IrisFastArrayChangeMaskBits - StartingIndex)
```

<a id="sym-1488446"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 125 · function

```
void UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayDirty(FIrisFastArraySerializer & Array)
```

AST · строки 125–137

```
127 Вызывает checkSlow(Array.ReplicationStateHeader.IsBound())
129 Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask(Array);
132 Если (!MemberChangeMask.GetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex))
134   Вызывает MemberChangeMask.SetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex)
135   Вызывает MarkNetObjectStateHeaderDirty(Array.ReplicationStateHeader)
```

<a id="sym-1488447"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/IrisFastArraySerializer.cpp, строка 139 · function

```
void UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty(FIrisFastArraySerializer & Array,int32 ItemIdx)
```

AST · строки 139–154

```
141 Вызывает checkSlow(Array.ReplicationStateHeader.IsBound())
145 Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask(Array);
146 Вызывает MemberChangeMask.SetBit((ItemIdx % FIrisFastArraySerializer::IrisFastArrayChangeMaskBits) + FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset)
149 Если (!MemberChangeMask.GetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex))
151   Вызывает MemberChangeMask.SetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex)
152   Вызывает MarkNetObjectStateHeaderDirty(Array.ReplicationStateHeader)
```

<a id="sym-1488448"></a>

## UE::Net::Private::FNopNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 15 · function

```
const FFieldClass * UE::Net::Private::FNopNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 15–15

```
15 Возвращает nullptr
```

<a id="sym-1488449"></a>

## UE::Net::Private::FNopNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 16 · function

```
bool UE::Net::Private::FNopNetSerializerInfo::IsSupported(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1488450"></a>

## UE::Net::Private::FNopNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 17 · function

```
const FNetSerializer * UE::Net::Private::FNopNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 17–17

```
17 Возвращает &UE_NET_GET_SERIALIZER(FNopNetSerializer)
```

<a id="sym-1488451"></a>

## UE::Net::Private::FNopNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 18 · function

```
bool UE::Net::Private::FNopNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1488452"></a>

## UE::Net::Private::FNopNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 19 · function

```
const FNetSerializerConfig * UE::Net::Private::FNopNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-1488453"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 30 · function

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Register(const FPropertyNetSerializerInfo * Info)
```

AST · строки 30–41

```
32 Вызывает check(Info)
34 Объявляет — const FFieldClass* PropertyClass = Info->GetPropertyTypeClass();
36 Вызывает check(PropertyClass)
38 Вызывает Registry.AddUnique(MakeTuple<>(PropertyClass, Info))
40 Записывает в bRegistryIsDirty значение true
```

<a id="sym-1488454"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Unregister

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 43 · function

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Unregister(const FPropertyNetSerializerInfo * Info)
```

AST · строки 43–47

```
45 Вызывает Registry.RemoveAll([Info](const FRegistryEntry& Entry) { return Entry.Get<1>() == Info; })
46 Записывает в bRegistryIsDirty значение true
```

<a id="sym-1488455"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Unregister::__anonfacf096a0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 45 · function

```
UE::Net::FPropertyNetSerializerInfoRegistry::Unregister::__anonfacf096a0102(const FRegistryEntry& Entry)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [Info]
45 Возвращает Entry.Get<1>() == Info
```

<a id="sym-1488456"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Reset

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 49 · function

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Reset()
```

AST · строки 49–53

```
51 Вызывает Registry.Empty()
52 Записывает в bRegistryIsDirty значение false
```

<a id="sym-1488457"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Freeze

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 55 · function

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Freeze()
```

AST · строки 55–63

```
57 Если (bRegistryIsDirty)
60   Вызывает Registry.Sort([](const FRegistryEntry& A, const FRegistryEntry& B) { return A.Get<0>() < B.Get<0>();} )
61   Записывает в bRegistryIsDirty значение false
```

<a id="sym-1488458"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Freeze::__anonfacf096a0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 60 · function

```
UE::Net::FPropertyNetSerializerInfoRegistry::Freeze::__anonfacf096a0202(const FRegistryEntry& A, const FRegistryEntry& B)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает A.Get<0>() < B.Get<0>()
```

<a id="sym-1488459"></a>

## UE::Net::FDefaultStructPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 68 · function

```
const FFieldClass * UE::Net::FDefaultStructPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FStructProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает FStructProperty::StaticClass()
```

<a id="sym-1488460"></a>

## UE::Net::FDefaultStructPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 69 · function

```
bool UE::Net::FDefaultStructPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-1488461"></a>

## UE::Net::FDefaultStructPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 70 · function

```
const FNetSerializer * UE::Net::FDefaultStructPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 70–70

```
70 Возвращает &UE_NET_GET_SERIALIZER(FStructNetSerializer)
```

<a id="sym-1488462"></a>

## UE::Net::FDefaultStructPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 71 · function

```
bool UE::Net::FDefaultStructPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1488463"></a>

## UE::Net::FDefaultStructPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 72 · function

```
FNetSerializerConfig * UE::Net::FDefaultStructPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1488464"></a>

## UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 74 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FDefaultStructPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488465"></a>

## UE::Net::FDefaultArrayPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 79 · function

```
const FFieldClass * UE::Net::FDefaultArrayPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FArrayProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает FArrayProperty::StaticClass()
```

<a id="sym-1488466"></a>

## UE::Net::FDefaultArrayPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 80 · function

```
bool UE::Net::FDefaultArrayPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 80–80

```
80 Возвращает FPropertyNetSerializerInfoRegistry::FindSerializerInfo(CastFieldChecked<FArrayProperty>(Property)->Inner) != nullptr
```

<a id="sym-1488467"></a>

## UE::Net::FDefaultArrayPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 81 · function

```
const FNetSerializer * UE::Net::FDefaultArrayPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 81–81

```
81 Возвращает &UE_NET_GET_SERIALIZER(FArrayPropertyNetSerializer)
```

<a id="sym-1488468"></a>

## UE::Net::FDefaultArrayPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 82 · function

```
bool UE::Net::FDefaultArrayPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1488469"></a>

## UE::Net::FDefaultArrayPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 83 · function

```
FNetSerializerConfig * UE::Net::FDefaultArrayPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–83

```
83 Возвращает nullptr
```

<a id="sym-1488470"></a>

## UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 85 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FDefaultArrayPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488471"></a>

## UE::Net::FDefaultOptionalPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 89 · function

```
const FFieldClass * UE::Net::FDefaultOptionalPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FOptionalProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает FOptionalProperty::StaticClass()
```

<a id="sym-1488472"></a>

## UE::Net::FDefaultOptionalPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 90 · function

```
bool UE::Net::FDefaultOptionalPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 90–90

```
90 Возвращает FPropertyNetSerializerInfoRegistry::FindSerializerInfo(CastFieldChecked<FOptionalProperty>(Property)->GetValueProperty()) != nullptr
```

<a id="sym-1488473"></a>

## UE::Net::FDefaultOptionalPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 91 · function

```
const FNetSerializer * UE::Net::FDefaultOptionalPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 91–91

```
91 Возвращает &UE_NET_GET_SERIALIZER(FOptionalPropertyNetSerializer)
```

<a id="sym-1488474"></a>

## UE::Net::FDefaultOptionalPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 92 · function

```
bool UE::Net::FDefaultOptionalPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1488475"></a>

## UE::Net::FDefaultOptionalPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 93 · function

```
FNetSerializerConfig * UE::Net::FDefaultOptionalPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 93–93

```
93 Возвращает nullptr
```

<a id="sym-1488476"></a>

## UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 95 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FDefaultOptionalPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488477"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::FLastResortPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 98 · function

```
UE::Net::FLastResortPropertyNetSerializerInfo::FLastResortPropertyNetSerializerInfo(const FLastResortPropertyNetSerializerUserOptions & UserOptions)
```

AST · строки 98–104

```
99 Инициализирует — : FPropertyNetSerializerInfo() , CreateAndRegisterReplicationFragmentFunction(UserOptions.CreateAndRegisterReplicationFragmentFunction) , MaxQuantizedSizeBits(UserOptions.MaxQuantizedSizeBits) , bExcludeFromDefaultStateHash(UserOptions.bExcludeFromDefaultStateHash)
103 Пустое тело функции.
```

<a id="sym-1488478"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 106 · function

```
const FFieldClass * UE::Net::FLastResortPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FProperty::StaticClass()
```

<a id="sym-1488479"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 111 · function

```
bool UE::Net::FLastResortPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-1488480"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 116 · function

```
const FNetSerializer * UE::Net::FLastResortPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

AST · строки 116–119

```
118 Возвращает &UE_NET_GET_SERIALIZER(FLastResortPropertyNetSerializer)
```

<a id="sym-1488481"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 121 · function

```
bool UE::Net::FLastResortPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-1488482"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 126 · function

```
FNetSerializerConfig * UE::Net::FLastResortPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 126–134

```
128 Объявляет — FLastResortPropertyNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FLastResortPropertyNetSerializerConfig();
129 Вызывает InitLastResortPropertyNetSerializerConfigFromProperty(*Config, Property)
130 Записывает в Config->bExcludeFromDefaultStateHash значение bExcludeFromDefaultStateHash
131 Записывает в Config->MaxQuantizedSizeBits значение MaxQuantizedSizeBits > 0U ? MaxQuantizedSizeBits : FLastResortPropertyNetSerializerConfig::DefaultMaxQuantizedSizeBits
133 Возвращает Config
```

<a id="sym-1488483"></a>

## UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 135 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FLastResortPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1488484"></a>

## UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 137 · function

```
const FFieldClass * UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат FStructProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FStructProperty::StaticClass()
```

<a id="sym-1488485"></a>

## UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 142 · function

```
bool UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 142–146

```
144 Объявляет — const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(Property);
145 Возвращает IsSupportedStruct(StructProp->Struct->GetFName())
```

<a id="sym-1488486"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::FindSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 148 · function

```
const FPropertyNetSerializerInfo * UE::Net::FPropertyNetSerializerInfoRegistry::FindSerializerInfo(const FProperty * Property)
```

AST · строки 148–201

```
151 Вызывает Freeze()
154 Объявляет — int32 Index = Registry.IndexOfByPredicate([Property](const FRegistryEntry& Element) { return Property->IsA(Element.Get<0>());} );
156 Если (Index != INDEX_NONE)
160   Объявляет — const FFieldClass* ClassType = Registry[Index].Get<0>();
161   Цикл — for (; Index < Registry.Num() && Registry[Index].Get<0>() == ClassType; ++Index)
163     Объявляет — const FPropertyNetSerializerInfo* Info = Registry[Index].Get<1>();
164     Если (Info->IsSupported(Property))
166       Возвращает Info
174 Если (Property->IsA(FStructProperty::StaticClass()))
176   Возвращает &GetPropertyNetSerializerInfo_FDefaultStructPropertyNetSerializerInfo()
180 Если (Property->IsA(FArrayProperty::StaticClass()))
182   Объявляет — const FPropertyNetSerializerInfo& Info = GetPropertyNetSerializerInfo_FDefaultArrayPropertyNetSerializerInfo();
183   Если (Info.IsSupported(Property))
185     Возвращает &Info
190 Если (Property->IsA(FOptionalProperty::StaticClass()))
192   Объявляет — const FPropertyNetSerializerInfo& Info = GetPropertyNetSerializerInfo_FDefaultOptionalPropertyNetSerializerInfo();
193   Если (Info.IsSupported(Property))
195     Возвращает &Info
200 Возвращает &GetPropertyNetSerializerInfo_FLastResortPropertyNetSerializerInfo()
```

<a id="sym-1488487"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::FindSerializerInfo::__anonfacf096a0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 154 · function

```
UE::Net::FPropertyNetSerializerInfoRegistry::FindSerializerInfo::__anonfacf096a0302(const FRegistryEntry& Element)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [Property]
154 Возвращает Property->IsA(Element.Get<0>())
```

<a id="sym-1488488"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 203 · function

```
const FPropertyNetSerializerInfo * UE::Net::FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo(const FName Name)
```

AST · строки 203–228

```
206 Вызывает Freeze()
208 Объявляет — const FFieldClass* ClassType = FStructProperty::StaticClass();
211 Объявляет — int32 Index = Registry.IndexOfByPredicate([ClassType](const FRegistryEntry& Element) { return Element.Get<0>() == ClassType; } );
213 Если (Index != INDEX_NONE)
217   Цикл — for (; Index < Registry.Num() && Registry[Index].Get<0>() == ClassType; ++Index)
219     Объявляет — const FPropertyNetSerializerInfo* Info = Registry[Index].Get<1>();
220     Если (Info->IsSupportedStruct(Name))
222       Возвращает Info
227 Возвращает nullptr
```

<a id="sym-1488489"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo::__anonfacf096a0402

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 211 · function

```
UE::Net::FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo::__anonfacf096a0402(const FRegistryEntry& Element)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [ClassType]
211 Возвращает Element.Get<0>() == ClassType
```

<a id="sym-1488490"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::GetNopNetSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 230 · function

```
const FPropertyNetSerializerInfo * UE::Net::FPropertyNetSerializerInfoRegistry::GetNopNetSerializerInfo()
```

Применяет унарный оператор & к Private::NopNetSerializerInfo и возвращает результат.

AST · строки 230–233

```
232 Возвращает &Private::NopNetSerializerInfo
```

<a id="sym-1488491"></a>

## UE::Net::ValidateForwardingNetSerializerTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.cpp, строка 235 · function

```
void UE::Net::ValidateForwardingNetSerializerTraits(const FNetSerializer * Serializer,EReplicationStateTraits UsedReplicationStateTraits)
```

AST · строки 235–250

```
237 Объявляет — const ENetSerializerTraits SerializerTraits = Serializer->Traits;
238 Если (EnumHasAnyFlags(UsedReplicationStateTraits, EReplicationStateTraits::HasDynamicState) && !EnumHasAnyFlags(SerializerTraits, ENetSerializerTraits::HasDynamicState))
240   Вызывает LowLevelFatalError(TEXT("FNetSerializer: %s is using serializer(s) that HasDynamicState without setting trait: static constexpr bool bHasDynamicState = true; in the serializer declaration."), Serializer->Name)
242 Если (EnumHasAnyFlags(UsedReplicationStateTraits, EReplicationStateTraits::HasObjectReference) && !EnumHasAnyFlags(SerializerTraits, ENetSerializerTraits::HasCustomNetReference))
244   Вызывает LowLevelFatalError(TEXT("FNetSerializer: %s is using serializer(s) that has trait HasCustomNetReference without setting trait: static constexpr bool bHasCustomNetReference = true; in the serializer declaration."), Serializer->Name)
246 Если (EnumHasAnyFlags(UsedReplicationStateTraits, EReplicationStateTraits::HasConnectionSpecificSerialization) && !EnumHasAnyFlags(SerializerTraits, ENetSerializerTraits::HasConnectionSpecificSerialization))
248   Вызывает LowLevelFatalError(TEXT("FNetSerializer: %s is using serializer(s) that has HasConnectionSpecificSerialization without setting trait: static constexpr bool bHasConnectionSpecificSerialization = true; in the serializer declaration."), Serializer->Name)
```

<a id="sym-1488492"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIrisRepNotify,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1488493"></a>

## UE::Net::FPropertyReplicationState::FPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 26 · function

```
UE::Net::FPropertyReplicationState::FPropertyReplicationState(const FReplicationStateDescriptor * Descriptor,uint8 * InStateBuffer)
```

AST · строки 26–33

```
27 Инициализирует — : ReplicationStateDescriptor(Descriptor) , StateBuffer(nullptr) , bOwnState(0u)
31 Вызывает check(InStateBuffer)
32 Вызывает InjectState(Descriptor, InStateBuffer)
```

<a id="sym-1488494"></a>

## UE::Net::FPropertyReplicationState::FPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 35 · function

```
UE::Net::FPropertyReplicationState::FPropertyReplicationState(const FReplicationStateDescriptor * Descriptor)
```

AST · строки 35–41

```
36 Инициализирует — : ReplicationStateDescriptor(Descriptor) , StateBuffer(nullptr) , bOwnState(1u)
40 Вызывает ConstructStateInternal()
```

<a id="sym-1488495"></a>

## UE::Net::FPropertyReplicationState::FPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 44 · function

```
UE::Net::FPropertyReplicationState::FPropertyReplicationState(const FPropertyReplicationState & Other)
```

AST · строки 44–53

```
45 Инициализирует — : ReplicationStateDescriptor(Other.ReplicationStateDescriptor) , StateBuffer(nullptr) , bOwnState(1u)
49 Вызывает ConstructStateInternal()
52 Записывает в *this значение Other
```

<a id="sym-1488496"></a>

## UE::Net::FPropertyReplicationState::operator =

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 56 · function

```
FPropertyReplicationState & UE::Net::FPropertyReplicationState::operator =(const FPropertyReplicationState & Other)
```

AST · строки 56–71

```
58 Вызывает check(this != &Other && IsValid())
59 Вызывает check(ReplicationStateDescriptor.GetReference() == Other.ReplicationStateDescriptor.GetReference())
61 Если (!Private::IsReplicationStateBound(StateBuffer, ReplicationStateDescriptor.GetReference()))
63   Вызывает Private::CopyPropertyReplicationState(StateBuffer, Other.StateBuffer, ReplicationStateDescriptor.GetReference())
65 Иначе
67   Вызывает Set(Other)
70 Возвращает *this
```

<a id="sym-1488497"></a>

## UE::Net::FPropertyReplicationState::~FPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 73 · function

```
UE::Net::FPropertyReplicationState::~FPropertyReplicationState()
```

Передаёт управление DestructStateInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает DestructStateInternal()
```

<a id="sym-1488498"></a>

## UE::Net::FPropertyReplicationState::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 78 · function

```
bool UE::Net::FPropertyReplicationState::IsValid() const
```

AST · строки 78–81

```
80 Возвращает StateBuffer && ReplicationStateDescriptor
```

<a id="sym-1488499"></a>

## UE::Net::FPropertyReplicationState::IsInitState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 83 · function

```
bool UE::Net::FPropertyReplicationState::IsInitState() const
```

AST · строки 83–86

```
85 Возвращает IsValid() && ReplicationStateDescriptor->IsInitState()
```

<a id="sym-1488500"></a>

## UE::Net::FPropertyReplicationState::IsDirtyForPolling

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 88 · function

```
bool UE::Net::FPropertyReplicationState::IsDirtyForPolling() const
```

AST · строки 88–91

```
90 Возвращает IsDirty() || Private::GetMemberPollMask(StateBuffer, ReplicationStateDescriptor).IsAnyBitSet()
```

<a id="sym-1488501"></a>

## UE::Net::FPropertyReplicationState::IsDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 93 · function

```
bool UE::Net::FPropertyReplicationState::IsDirty() const
```

AST · строки 93–102

```
95 Если (IsValid())
97   Объявляет — const FReplicationStateHeader& Header = Private::GetReplicationStateHeader(StateBuffer, ReplicationStateDescriptor);
98   Возвращает Private::FReplicationStateHeaderAccessor::GetIsStateDirty(Header) || Private::FReplicationStateHeaderAccessor::GetIsInitStateDirty(Header)
101 Возвращает false
```

<a id="sym-1488502"></a>

## UE::Net::FPropertyReplicationState::ConstructStateInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 104 · function

```
void UE::Net::FPropertyReplicationState::ConstructStateInternal()
```

AST · строки 104–115

```
107 Вызывает check(StateBuffer == nullptr)
109 Записывает в StateBuffer значение (uint8*)FMemory::Malloc(ReplicationStateDescriptor->ExternalSize, ReplicationStateDescriptor->ExternalAlignment)
111 Вызывает FMemory::Memzero(StateBuffer, ReplicationStateDescriptor->ExternalSize)
114 Вызывает Private::ConstructPropertyReplicationState(StateBuffer, ReplicationStateDescriptor)
```

<a id="sym-1488503"></a>

## UE::Net::FPropertyReplicationState::DestructStateInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 117 · function

```
void UE::Net::FPropertyReplicationState::DestructStateInternal()
```

AST · строки 117–126

```
120 Если (bOwnState && StateBuffer)
122   Вызывает Private::DestructPropertyReplicationState(StateBuffer, ReplicationStateDescriptor)
123   Вызывает FMemory::Free(StateBuffer)
124   Записывает в StateBuffer значение nullptr
```

<a id="sym-1488504"></a>

## UE::Net::FPropertyReplicationState::InjectState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 128 · function

```
void UE::Net::FPropertyReplicationState::InjectState(const FReplicationStateDescriptor * Descriptor,uint8 * InStateBuffer)
```

AST · строки 128–136

```
131 Вызывает check(StateBuffer == nullptr)
132 Вызывает check(InStateBuffer != nullptr)
134 Записывает в ReplicationStateDescriptor значение Descriptor
135 Записывает в StateBuffer значение InStateBuffer
```

<a id="sym-1488505"></a>

## UE::Net::FPropertyReplicationState::Set

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 138 · function

```
void UE::Net::FPropertyReplicationState::Set(const FPropertyReplicationState & Other)
```

AST · строки 138–153

```
140 Если (IsValid() && this != &Other)
142   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
143   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
145   Объявляет — const uint8* SrcStateBuffer = Other.StateBuffer;
146   Цикл — for (uint32 MemberIt = 0, MemberEndIt = Descriptor->MemberCount; MemberIt < MemberEndIt; ++MemberIt)
148     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
149     Объявляет — const uint8* SrcValue = SrcStateBuffer + MemberDescriptor.ExternalMemberOffset;
150     Вызывает SetPropertyValue(MemberIt, SrcValue)
```

<a id="sym-1488506"></a>

## UE::Net::FPropertyReplicationState::PollPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 155 · function

```
void UE::Net::FPropertyReplicationState::PollPropertyValue(uint32 Index,const void * SrcValue)
```

AST · строки 155–185

```
157 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
158 Объявляет — void* DstValue = StateBuffer + Descriptor->MemberDescriptors[Index].ExternalMemberOffset;
161 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[Index];
162 Если (IsUsingArrayPropertyNetSerializer(MemberSerializerDescriptor))
164   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[Index];
165   Если (!IsInitState() && IsCustomConditionEnabled(Index) && ChangeMaskInfo.BitCount > 1U)
167     Объявляет — FNetBitArrayView MemberChangeMask = Private::GetMemberChangeMask(StateBuffer, Descriptor);
169     Объявляет — const bool bArraysAreEqual = Private::InternalCompareAndCopyArrayWithElementChangeMask(Descriptor, Index, DstValue, SrcValue, MemberChangeMask);
170     Если (!bArraysAreEqual && !MemberChangeMask.GetBit(ChangeMaskInfo.BitOffset + TArrayPropertyChangeMaskBitIndex))
172       Вызывает MarkArrayDirty(Index)
175     Завершает вызов без значения
179 Если (!IsDirty(Index) && IsCustomConditionEnabled(Index) && !Private::InternalCompareMember(Descriptor, Index, SrcValue, DstValue))
181   Вызывает MarkDirty(Index)
184 Вызывает Private::InternalCopyPropertyValue(Descriptor, Index, DstValue, SrcValue)
```

<a id="sym-1488507"></a>

## UE::Net::FPropertyReplicationState::SetPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 187 · function

```
void UE::Net::FPropertyReplicationState::SetPropertyValue(uint32 Index,const void * SrcValue)
```

Передаёт управление PollPropertyValue с аргументами Index, SrcValue. Сам вызов записан как отдельная инструкция.

AST · строки 187–191

```
190 Вызывает PollPropertyValue(Index, SrcValue)
```

<a id="sym-1488508"></a>

## UE::Net::FPropertyReplicationState::PushPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 193 · function

```
void UE::Net::FPropertyReplicationState::PushPropertyValue(uint32 Index,void * DstValue) const
```

AST · строки 193–197

```
195 Объявляет — void* SrcValue = StateBuffer + ReplicationStateDescriptor->MemberDescriptors[Index].ExternalMemberOffset;
196 Вызывает Private::InternalApplyPropertyValue(ReplicationStateDescriptor, Index, DstValue, SrcValue)
```

<a id="sym-1488509"></a>

## UE::Net::FPropertyReplicationState::GetPropertyValue

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 199 · function

```
void UE::Net::FPropertyReplicationState::GetPropertyValue(uint32 Index,void * DstValue) const
```

AST · строки 199–203

```
201 Объявляет — void* SrcValue = StateBuffer + ReplicationStateDescriptor->MemberDescriptors[Index].ExternalMemberOffset;
202 Вызывает Private::InternalCopyPropertyValue(ReplicationStateDescriptor, Index, DstValue, SrcValue)
```

<a id="sym-1488510"></a>

## UE::Net::FPropertyReplicationState::MarkDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 205 · function

```
void UE::Net::FPropertyReplicationState::MarkDirty(uint32 Index)
```

AST · строки 205–227

```
207 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
208 Объявляет — FReplicationStateHeader& Header = Private::GetReplicationStateHeader(StateBuffer, Descriptor);
210 Если (IsInitState())
212   Если (!Private::FReplicationStateHeaderAccessor::GetIsInitStateDirty(Header))
214     Вызывает Private::FReplicationStateHeaderAccessor::MarkInitStateDirty(Header)
215     Если (Header.IsBound())
217       Вызывает MarkNetObjectStateHeaderDirty(Header)
221 Иначе
223   Объявляет — FNetBitArrayView MemberChangeMask = Private::GetMemberChangeMask(StateBuffer, Descriptor);
224   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[Index];
225   Вызывает Private::MarkDirty(Header, MemberChangeMask, ChangeMaskInfo)
```

<a id="sym-1488511"></a>

## UE::Net::FPropertyReplicationState::IsDirtyForPolling

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 229 · function

```
bool UE::Net::FPropertyReplicationState::IsDirtyForPolling(uint32 Index) const
```

AST · строки 229–232

```
231 Возвращает IsDirty(Index) || Private::GetMemberPollMask(StateBuffer, ReplicationStateDescriptor).GetBit(Index)
```

<a id="sym-1488512"></a>

## UE::Net::FPropertyReplicationState::IsDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 234 · function

```
bool UE::Net::FPropertyReplicationState::IsDirty(uint32 Index) const
```

AST · строки 234–249

```
236 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
237 Если (IsInitState())
239   Объявляет — const FReplicationStateHeader& Header = Private::GetReplicationStateHeader(StateBuffer, Descriptor);
240   Возвращает Private::FReplicationStateHeaderAccessor::GetIsInitStateDirty(Header)
242 Иначе
244   Объявляет — FNetBitArrayView MemberChangeMask = Private::GetMemberChangeMask(StateBuffer, Descriptor);
245   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[Index];
247   Возвращает MemberChangeMask.IsAnyBitSet(ChangeMaskInfo.BitOffset, ChangeMaskInfo.BitCount)
```

<a id="sym-1488513"></a>

## UE::Net::FPropertyReplicationState::MarkArrayDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 251 · function

```
void UE::Net::FPropertyReplicationState::MarkArrayDirty(uint32 Index)
```

AST · строки 251–275

```
253 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
254 Объявляет — FReplicationStateHeader& Header = Private::GetReplicationStateHeader(StateBuffer, Descriptor);
256 Если (IsInitState())
258   Если (!Private::FReplicationStateHeaderAccessor::GetIsInitStateDirty(Header))
260     Вызывает Private::FReplicationStateHeaderAccessor::MarkInitStateDirty(Header)
261     Если (Header.IsBound())
263       Вызывает MarkNetObjectStateHeaderDirty(Header)
267 Иначе
269   Объявляет — FNetBitArrayView MemberChangeMask = Private::GetMemberChangeMask(StateBuffer, Descriptor);
270   Объявляет — FReplicationStateMemberChangeMaskDescriptor ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[Index];
271   Обновляет ChangeMaskInfo.BitOffset операцией += с TArrayPropertyChangeMaskBitIndex
272   Записывает в ChangeMaskInfo.BitCount значение 1
273   Вызывает Private::MarkDirty(Header, MemberChangeMask, ChangeMaskInfo)
```

<a id="sym-1488514"></a>

## UE::Net::FPropertyReplicationState::PollPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 277 · function

```
bool UE::Net::FPropertyReplicationState::PollPropertyReplicationState(const void * RESTRICT SrcStateData)
```

AST · строки 277–305

```
279 Если (IsValid())
281   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
282   Объявляет — const uint8* SrcBuffer = reinterpret_cast<const uint8*>(SrcStateData);
284   Ветка препроцессора — #if UE_NET_WITH_VERBOSE_POLL_PROFILING
285     Вызывает IRIS_PROFILER_PROTOCOL_NAME(ReplicationStateDescriptor->DebugName->Name)
288   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
289   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
290   Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
291   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
293   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
295     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
296     Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
297     Объявляет — const FProperty* Property = MemberProperties[MemberIt];
300     Вызывает PollPropertyValue(MemberIt, SrcBuffer + Property->GetOffset_ForGC() + Property->GetElementSize()*MemberPropertyDescriptor.ArrayIndex)
304 Возвращает IsDirty()
```

<a id="sym-1488515"></a>

## UE::Net::FPropertyReplicationState::PollPushBasedPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 307 · function

```
bool UE::Net::FPropertyReplicationState::PollPushBasedPropertyReplicationState(const void * RESTRICT SrcStateData,const FPollParameters & PollParameters)
```

AST · строки 307–343

```
309 Если (IsValid())
311   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
312   Объявляет — const uint8* SrcBuffer = reinterpret_cast<const uint8*>(SrcStateData);
314   Ветка препроцессора — #if UE_NET_WITH_VERBOSE_POLL_PROFILING
315     Вызывает IRIS_PROFILER_SCOPE_TEXT_CONDITIONAL(Descriptor->DebugName->Name, PollParameters.bEnableVerboseProfiling)
318   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
319   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
320   Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
321   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
322   Объявляет — const FReplicationStateMemberTraitsDescriptor* MemberTraits = Descriptor->MemberTraitsDescriptors;
323   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
325     Объявляет — const bool bForcePoll = (PollParameters.bForceRefreshObjectReferences && EnumHasAnyFlags(MemberTraits[MemberIt].Traits, EReplicationStateMemberTraits::HasObjectReference)) || !EnumHasAnyFlags(MemberTraits[MemberIt].Traits, EReplicationStateMemberTraits::HasPushBasedDirtiness);
326     Если (bForcePoll || IsDirtyForPolling(MemberIt))
328       Ветка препроцессора — #if UE_NET_WITH_VERBOSE_POLL_PROFILING
329         Вызывает IRIS_PROFILER_SCOPE_TEXT_CONDITIONAL(EnumHasAnyFlags(MemberTraits[MemberIt].Traits, EReplicationStateMemberTraits::HasPushBasedDirtiness) ? TEXT("PushBased") : TEXT("AlwaysPolled"), PollParameters.bEnableVerboseProfiling)
330         Вызывает IRIS_PROFILER_SCOPE_TEXT_CONDITIONAL(Descriptor->MemberDebugDescriptors[MemberIt].DebugName->Name, PollParameters.bEnableVerboseProfiling)
332       Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
333       Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
334       Объявляет — const FProperty* Property = MemberProperties[MemberIt];
337       Вызывает PollPropertyValue(MemberIt, SrcBuffer + Property->GetOffset_ForGC() + Property->GetElementSize()*MemberPropertyDescriptor.ArrayIndex)
342 Возвращает IsDirty()
```

<a id="sym-1488516"></a>

## UE::Net::FPropertyReplicationState::StoreCurrentPropertyReplicationStateForRepNotifies

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 345 · function

```
bool UE::Net::FPropertyReplicationState::StoreCurrentPropertyReplicationStateForRepNotifies(const void * RESTRICT SrcStateData,const FPropertyReplicationState * NewStateToBeApplied)
```

AST · строки 345–379

```
347 Если (IsValid())
349   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
350   Объявляет — const uint8* SrcBuffer = reinterpret_cast<const uint8*>(SrcStateData);
352   Вызывает IRIS_PROFILER_PROTOCOL_NAME(ReplicationStateDescriptor->DebugName->Name)
354   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
355   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
356   Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
357   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
360   Объявляет — const bool bCopyAll = IsInitState() || NewStateToBeApplied == nullptr;
361   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
363     Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
364     Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
366     Если (MemberPropertyDescriptor.RepNotifyFunction && (bCopyAll || NewStateToBeApplied->IsDirty(MemberIt)))
368       Объявляет — const FProperty* Property = MemberProperties[MemberIt];
370       Объявляет — void* DstValue = StateBuffer + Descriptor->MemberDescriptors[MemberIt].ExternalMemberOffset;
371       Объявляет — const void* SrcValue = SrcBuffer + Property->GetOffset_ForGC() + Property->GetElementSize()*MemberPropertyDescriptor.ArrayIndex;
373       Вызывает Private::InternalCopyPropertyValue(Descriptor, MemberIt, DstValue, SrcBuffer + Property->GetOffset_ForGC() + Property->GetElementSize()*MemberPropertyDescriptor.ArrayIndex)
378 Возвращает IsDirty()
```

<a id="sym-1488517"></a>

## UE::Net::FPropertyReplicationState::PushPropertyReplicationState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 381 · function

```
void UE::Net::FPropertyReplicationState::PushPropertyReplicationState(const UObject * Owner,void * RESTRICT DstData,bool bInPushAll) const
```

AST · строки 381–436

```
385 Если (IsValid())
387   Ветка препроцессора — #if WITH_PUSH_MODEL
388     Операция — using RepIndexType = decltype(FProperty::RepIndex);
389     Объявляет — TArray<RepIndexType, TInlineAllocator<128>> DirtyRepIndices;
392   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
393   Объявляет — uint8* DstBuffer = static_cast<uint8*>(DstData);
395   Ветка препроцессора — #if UE_NET_WITH_VERBOSE_POLL_PROFILING
396     Вызывает IRIS_PROFILER_PROTOCOL_NAME(ReplicationStateDescriptor->DebugName->Name)
399   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
400   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
401   Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
402   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
404   Объявляет — const bool bPushAll = bInPushAll || IsInitState();
405   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
409     Если (bPushAll || IsDirty(MemberIt))
411       Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
412       Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
413       Объявляет — const FProperty* Property = MemberProperties[MemberIt];
415       Вызывает PushPropertyValue(MemberIt, DstBuffer + Property->GetOffset_ForGC() + Property->GetElementSize()*MemberPropertyDescriptor.ArrayIndex)
417       Ветка препроцессора — #if WITH_PUSH_MODEL
418         Если (MemberPropertyDescriptor.ArrayIndex == 0)
420           Вызывает DirtyRepIndices.Add(Property->RepIndex)
426   Ветка препроцессора — #if WITH_PUSH_MODEL
427     Если (Owner != nullptr)
429       Перебор — for (RepIndexType RepIndex : DirtyRepIndices)
431         Вызывает MARK_PROPERTY_DIRTY_UNSAFE(Owner, RepIndex)
```

<a id="sym-1488518"></a>

## UE::Net::FPropertyReplicationState::CopyDirtyProperties

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 438 · function

```
void UE::Net::FPropertyReplicationState::CopyDirtyProperties(const FPropertyReplicationState & Other)
```

AST · строки 438–451

```
440 Вызывает check(this != &Other && IsValid())
441 Вызывает check(ReplicationStateDescriptor.GetReference() == Other.ReplicationStateDescriptor.GetReference())
443 Если (!Private::IsReplicationStateBound(StateBuffer, ReplicationStateDescriptor.GetReference()))
445   Вызывает Private::CopyDirtyMembers(StateBuffer, Other.StateBuffer, ReplicationStateDescriptor.GetReference())
447 Иначе
449   Вызывает Set(Other)
```

<a id="sym-1488519"></a>

## UE::Net::FPropertyReplicationState::PollObjectReferences

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 453 · function

```
bool UE::Net::FPropertyReplicationState::PollObjectReferences(const void * RESTRICT SrcStateData)
```

AST · строки 453–480

```
455 Если (IsValid())
457   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
458   Объявляет — const uint8* SrcBuffer = static_cast<const uint8*>(SrcStateData);
460   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
461   Объявляет — const FReplicationStateMemberTraitsDescriptor* MemberTraitsDescriptors = Descriptor->MemberTraitsDescriptors;
462   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
463   Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
464   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
466   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
468     Если (EnumHasAnyFlags(MemberTraitsDescriptors[MemberIt].Traits, EReplicationStateMemberTraits::HasObjectReference))
470       Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
471       Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
472       Объявляет — const FProperty* Property = MemberProperties[MemberIt];
474       Вызывает PollPropertyValue(MemberIt, SrcBuffer + Property->GetOffset_ForGC() + Property->GetElementSize()*MemberPropertyDescriptor.ArrayIndex)
479 Возвращает IsDirty()
```

<a id="sym-1488520"></a>

## UE::Net::FPropertyReplicationState::CallRepNotifies

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 482 · function

```
void UE::Net::FPropertyReplicationState::CallRepNotifies(void * RESTRICT DstData,const FCallRepNotifiesParameters & Params) const
```

AST · строки 482–559

```
486 Если (IsValid())
488   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
489   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
490   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
491   Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
492   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
494   Объявляет — const FProperty* LastPropertyWithRepNotify = nullptr;
496   Объявляет — const bool bIsInitState = IsInitState();
497   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
499     Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
500     Объявляет — const UFunction* RepNotifyFunction = MemberPropertyDescriptor.RepNotifyFunction;
501     Если (RepNotifyFunction && (bIsInitState || IsDirty(MemberIt)))
503       Объявляет — const FProperty* Property = MemberProperties[MemberIt];
505       Если (Property == LastPropertyWithRepNotify)
507         Вызывает checkSlow(MemberPropertyDescriptor.ArrayIndex > 0)
508         Переходит к следующей итерации — continue;
512       Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
513       Объявляет — const uint32 ExternalMemberOffset = MemberDescriptors[MemberIt].ExternalMemberOffset;
515       Объявляет — UObject* Object = reinterpret_cast<UObject*>(DstData);
516       Объявляет — const uint8* PrevValuePtr = Params.PreviousState ? Params.PreviousState->StateBuffer + ExternalMemberOffset : nullptr;
517       Объявляет — const uint8* ValuePtr = StateBuffer + ExternalMemberOffset;
519       Объявляет — bool bShouldCallRepNotify = false;
520       Если (Params.bOnlyCallIfDiffersFromLocal)
523         Записывает в bShouldCallRepNotify значение Params.bIsInit ? !Private::InternalCompareMember(Descriptor, MemberIt, ValuePtr, PrevValuePtr) : EnumHasAnyFlags(Descriptor->MemberTraitsDescriptors[MemberIt].Traits, EReplicationStateMemberTraits::HasRepNotifyAlways) || !Private::InternalCompareMember(Descriptor, MemberIt, ValuePtr, PrevValuePtr)
525       Иначе
528         Записывает в bShouldCallRepNotify значение !Params.bIsInit || !Private::InternalCompareMember(Descriptor, MemberIt, ValuePtr, PrevValuePtr)
531       Если (bShouldCallRepNotify)
533         Ветка препроцессора — #if IRIS_CLIENT_PROFILER_ENABLE
534           Вызывает UE::Net::FClientProfiler::RecordRepNotify(RepNotifyFunction->GetFName())
538         Записывает в LastPropertyWithRepNotify значение Property
539         Вызывает Object->ProcessEvent(const_cast<UFunction*>(RepNotifyFunction), const_cast<uint8*>(PrevValuePtr))
542       Ветка препроцессора — #if !UE_BUILD_SHIPPING
543         Если (UE_LOG_ACTIVE(LogIrisRepNotify, Verbose) && IrisDebugHelper::FilterDebuggedObject(Object))
545           Объявляет — const bool bIsRepNotifyAlways = EnumHasAnyFlags(Descriptor->MemberTraitsDescriptors[MemberIt].Traits, EReplicationStateMemberTraits::HasRepNotifyAlways);
546           Если (bShouldCallRepNotify)
548             Вызывает UE_LOGF(LogIrisRepNotify, Verbose, "Calling RepNotify. Object: %ls, Function: %ls IsInit: %d IsRepAlways: %d", *Object->GetFullName(), ToCStr(RepNotifyFunction->GetName()), Params.bIsInit, bIsRepNotifyAlways)
550           Иначе
552             Вызывает UE_LOGF(LogIrisRepNotify, VeryVerbose, "Skipping RepNotify. Object: %ls, Function: %ls IsInit: %d IsRepAlways: %d", *Object->GetFullName(), ToCStr(RepNotifyFunction->GetName()), Params.bIsInit, bIsRepNotifyAlways)
```

<a id="sym-1488521"></a>

## UE::Net::FPropertyReplicationState::ToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 561 · function

```
const TCHAR * UE::Net::FPropertyReplicationState::ToString(FStringBuilderBase & StringBuilder,bool bInIncludeAll) const
```

AST · строки 561–589

```
563 Если (IsValid())
565   Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
567   Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
568   Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
570   Вызывает StringBuilder.Appendf(TEXT("FPropertyReplicationState %s\n"), Descriptor->DebugName->Name)
572   Объявляет — const bool bIncludeAll = bInIncludeAll || Descriptor->IsInitState();
573   Объявляет — FString TempString;
574   Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
576     Объявляет — const FProperty* Property = MemberProperties[MemberIt];
578     Если (bIncludeAll || IsDirty(MemberIt))
580       Объявляет — void* PropertyData = StateBuffer + Descriptor->MemberDescriptors[MemberIt].ExternalMemberOffset;
581       Вызывает Property->ExportTextItem_Direct(TempString, PropertyData, PropertyData, nullptr, PPF_SimpleObjectText|PPF_IncludeTransient|PPF_UseDeprecatedProperties)
582       Вызывает StringBuilder.Appendf(TEXT("%u - %s : %s\n"), MemberIt, *Property->GetName(), ToCStr(TempString))
583       Вызывает TempString.Reset()
588 Возвращает StringBuilder.ToString()
```

<a id="sym-1488522"></a>

## UE::Net::FPropertyReplicationState::ToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 591 · function

```
FString UE::Net::FPropertyReplicationState::ToString(bool bIncludeAll) const
```

AST · строки 591–597

```
593 Объявляет — TStringBuilder<2048> Builder;
594 Вызывает ToString(Builder, bIncludeAll)
596 Возвращает FString(Builder.ToString())
```

<a id="sym-1488523"></a>

## UE::Net::FPropertyReplicationState::IsCustomConditionEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/PropertyReplicationState.cpp, строка 599 · function

```
bool UE::Net::FPropertyReplicationState::IsCustomConditionEnabled(uint32 Index) const
```

AST · строки 599–618

```
601 Объявляет — const EReplicationStateTraits Traits = ReplicationStateDescriptor->Traits;
602 Если (!EnumHasAnyFlags(Traits, EReplicationStateTraits::HasLifetimeConditionals))
604   Возвращает true
607 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
608 Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = Descriptor->MemberChangeMaskDescriptors[Index];
610 Если (ChangeMaskInfo.BitCount > 0)
612   Объявляет — FNetBitArrayView MemberConditionalChangeMask = Private::GetMemberConditionalChangeMask(StateBuffer, Descriptor);
613   Возвращает MemberConditionalChangeMask.GetBit(ChangeMaskInfo.BitOffset)
617 Возвращает true
```

<a id="sym-1488524"></a>

## UE::Net::__underlying_type

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptor.cpp, строка 17 · prototype

```
static_assert (static_cast<> (ELifetimeCondition::COND_Max-1)<=TNumericLimits<decltype(FReplicationStateMemberLifetimeConditionDescriptor::Condition) >::Max (),"FReplicationStateMemberLifetimeConditionDescriptor::Condition is not compatible with ELifetimeCondition") UE::Net::__underlying_type(ELifetimeCondition)
```

Комментарий исходника

```
static_assert(TIsSigned<__underlying_type(ELifetimeCondition)>::Value == TIsSigned<decltype(FReplicationStateMemberLifetimeConditionDescriptor::Condition)>::Value, "FReplicationStateMemberLifetimeConditionDescriptor::Condition is not compatible with ELifetimeCondition");
```

<a id="sym-1488525"></a>

## UE::Net::DescribeReplicationDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptor.cpp, строка 19 · function

```
void UE::Net::DescribeReplicationDescriptor(FString & OutString,const FReplicationStateDescriptor * Descriptor)
```

AST с фрагментами · строки 19–49

```
21 Объявляет — uint32 MemberCount = Descriptor->MemberCount;
23 Вызывает OutString.Append(FString::Printf(TEXT("FReplicationStateDescriptor : %" UINT64_FMT "\n"), Descriptor->DescriptorIdentifier.Value))
24 Вызывает OutString.Append(FString::Printf(TEXT("MemberCount : %u\n"), MemberCount))
25 Вызывает OutString.Append(FString::Printf(TEXT("ExternalBufferSize : %u\n"), Descriptor->ExternalSize))
26 Вызывает OutString.Append(FString::Printf(TEXT("ExternalAlignment : %u\n"), Descriptor->ExternalAlignment))
27 Вызывает OutString.Append(FString::Printf(TEXT("InternalBufferSize : %u\n"), Descriptor->InternalSize))
28 Вызывает OutString.Append(FString::Printf(TEXT("InternalAlignment : %u\n"), Descriptor->InternalAlignment))
30 Вызывает OutString.Append(FString::Printf(TEXT("ChangeMaskBitCount : %u\n"), Descriptor->ChangeMaskBitCount))
32 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
34   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = Descriptor->MemberDescriptors[MemberIt];
35   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializer = Descriptor->MemberSerializerDescriptors[MemberIt];
37   Объявляет — const uint32 ChangeMaskBitCount = Descriptor->MemberChangeMaskDescriptors ? Descriptor->MemberChangeMaskDescriptors[MemberIt].BitCount : 0u;
39   Если (Descriptor->MemberProperties)
41     Объявляет — const FProperty* Property = Descriptor->MemberProperties[MemberIt];
42     Вызывает OutString.Append(FString::Printf(TEXT("..%s Type: %s: Serializer: %s ExternalOffset %u, InternalOffset %u ChangeMaskBits: %u\n"), *Property->GetName(), *Property->GetCPPType(), MemberSerializer.Serializer->Name, MemberDescriptor.ExternalMemberOffset, MemberDescriptor.InternalMemberOffset, ChangeMaskBitCount))
44   Иначе
46     Вызывает OutString.Append(FString::Printf(TEXT("..Member:%u Serializer: %s: ExternalOffset %u, InternalOffset %u ChangeMaskBits: %u\n"), MemberIt, MemberSerializer.Serializer->Name, MemberDescriptor.ExternalMemberOffset, MemberDescriptor.InternalMemberOffset, ChangeMaskBitCount))
```

<a id="sym-1488526"></a>

## UE::Net::FReplicationStateDescriptor::AddRef

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptor.cpp, строка 51 · function

```
void UE::Net::FReplicationStateDescriptor::AddRef() const
```

AST с фрагментами · строки 51–64

```
53 Если (EnumHasAnyFlags(Traits, EReplicationStateTraits::NeedsRefCount))
55   Операция — UE_AUTORTFM_OPEN { ++RefCount; }
59   Вложенное определение — UE_AUTORTFM_ONABORT(this)
62   Операция — ;
```

<a id="sym-1488527"></a>

## UE::Net::FReplicationStateDescriptor::Release

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptor.cpp, строка 66 · function

```
void UE::Net::FReplicationStateDescriptor::Release() const
```

AST · строки 66–111

```
68 Объявляет — using namespace UE::Net::Private;
70 Если (EnumHasAnyFlags(Traits, EReplicationStateTraits::NeedsRefCount))
72   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
109   Операция — ;
```

<a id="sym-1488528"></a>

## UE::Net::Private::GetOrCreateIrisObjectReferencePackageMap

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 78 · function

```
UIrisObjectReferencePackageMap * UE::Net::Private::GetOrCreateIrisObjectReferencePackageMap()
```

AST · строки 78–85

```
80 Если (!s_IrisObjectReferencePackageMap.IsValid())
82   Записывает в s_IrisObjectReferencePackageMap значение TStrongObjectPtr<UIrisObjectReferencePackageMap>(NewObject<UIrisObjectReferencePackageMap>())
84 Возвращает s_IrisObjectReferencePackageMap.Get()
```

<a id="sym-1488529"></a>

## UE::Net::Private::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 110 · prototype

```
UE::Net::Private::ENUM_CLASS_FLAGS(EMemberPropertyTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1488530"></a>

## UE::Net::Private::FLazyGetPathNameHelper::GetPathName

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 124 · function

```
const FStringBuilderBase * UE::Net::Private::FLazyGetPathNameHelper::GetPathName(const UObject * Object)
```

AST · строки 124–137

```
126 Если (StringBuilder.Len() == 0)
128   Вызывает Object->GetPathName(nullptr, StringBuilder)
131   Вызывает StringBuilder.ToString()
134   Вызывает TCString<TCHAR>::Strupr(StringBuilder.GetData(), StringBuilder.Len())
136 Возвращает &StringBuilder
```

<a id="sym-1488531"></a>

## UE::Net::Private::FLazyGetPathNameHelper::Reset

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 139 · function

```
void UE::Net::Private::FLazyGetPathNameHelper::Reset()
```

Передаёт управление StringBuilder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает StringBuilder.Reset()
```

<a id="sym-1488532"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetSerializerTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 175 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetSerializerTraits(FMemberProperty & OutMemberProperty,const FProperty * Property,const FPropertyNetSerializerInfo * Info,bool bAllowFastArrayWithExtraProperties=false)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488636)

Комментарий исходника

```
Utility methods
```

<a id="sym-1488533"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 182 · prototype

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(FMemberProperty & OutMemberProperty,const FProperty * Property,const FIsSupportedPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488637)

<a id="sym-1488534"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 183 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(FMemberProperty & OutMemberProperty,const FProperty * Property)
```

AST · строки 183–183

```
183 Объявляет — FIsSupportedPropertyParams Params;
183 Возвращает IsSupportedProperty(OutMemberProperty, Property, Params)
```

<a id="sym-1488535"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedStructWithCustomSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 184 · prototype

```
EStructNetSerializerType UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedStructWithCustomSerializer(FMemberProperty & OutMemberProperty,const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488639)

<a id="sym-1488536"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsStructWithCustomSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 185 · prototype

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsStructWithCustomSerializer(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488640)

<a id="sym-1488537"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FindSuperStructWithCustomSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 186 · prototype

```
const UStruct * UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FindSuperStructWithCustomSerializer(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488638)

<a id="sym-1488538"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 188 · prototype

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer(FName StructName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488641)

<a id="sym-1488539"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetConnectionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 190 · prototype

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetConnectionFilterTrait(ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488631)

<a id="sym-1488540"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetInitOnlyTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 191 · prototype

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetInitOnlyTrait(ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488633)

<a id="sym-1488541"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayPropertyTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 192 · prototype

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayPropertyTraits(const FNetSerializer * NetSerializer,const FProperty * Property,bool bAllowFastArrayWithExtraProperties)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488647)

<a id="sym-1488542"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayChangeMaskOffset

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 193 · prototype

```
SIZE_T UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayChangeMaskOffset(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488646)

<a id="sym-1488543"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetHasObjectReferenceTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 194 · prototype

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetHasObjectReferenceTraits(const FNetSerializer * NetSerializer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488634)

<a id="sym-1488544"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetIrisPropertyTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 195 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetIrisPropertyTraits(FMemberProperty & OutMemberProperty,const FProperty * Property,const TArray<FLifetimeProperty> * LifeTimeProperties,UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488635)

<a id="sym-1488545"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ShouldValidateIsFullyPushModel

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 197 · prototype

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ShouldValidateIsFullyPushModel(const UClass * Class)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488596)

<a id="sym-1488546"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddMemberProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 223 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddMemberProperty(const FMemberProperty & Info)
```

Передаёт управление Members.Add с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 223–223

```
223 Вызывает Members.Add(Info)
```

<a id="sym-1488547"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddMemberFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 224 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddMemberFunction(const FMemberFunction & Info)
```

Передаёт управление Functions.Add с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает Functions.Add(Info)
```

<a id="sym-1488548"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::SetStructSizeAndAlignment

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 226 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::SetStructSizeAndAlignment(SIZE_T Size,SIZE_T Alignment)
```

AST · строки 226–230

```
228 Записывает в StructInfo.SizeAndAlignment.Size значение Size
229 Записывает в StructInfo.SizeAndAlignment.Alignment значение Alignment
```

<a id="sym-1488549"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::SetStruct

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 232 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::SetStruct(const UStruct * Struct)
```

Выполняет присваивание StructInfo.Struct из Struct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в StructInfo.Struct значение Struct
```

<a id="sym-1488550"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::SetStructSerializerType

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 237 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::SetStructSerializerType(EStructNetSerializerType SerializerType)
```

Выполняет присваивание StructInfo.SerializerType из SerializerType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в StructInfo.SerializerType значение SerializerType
```

<a id="sym-1488551"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::HasDataToBuild

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 242 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::HasDataToBuild() const
```

AST · строки 242–242

```
242 Возвращает (Members.Num() > 0) || (Functions.Num() > 0U)
```

<a id="sym-1488552"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::Build

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 243 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::Build(const FString & StateName,FReplicationStateDescriptorRegistry * DescriptorRegistry,const FBuildParameters & BuildParams)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488629)

<a id="sym-1488553"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FMemberCacheEntry::FMemberCacheEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 255 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FMemberCacheEntry::FMemberCacheEntry()
```

AST · строки 255–255

```
255 Инициализирует — : bUseSerializerDefaultConfig(0), bIsStruct(0), bIsDynamicArray(0), bHasCustomObjectReference(0)
255 Пустое тело функции.
```

<a id="sym-1488554"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FMemberTagCache::FMemberTagCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 281 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FMemberTagCache::FMemberTagCache()
```

AST · строки 281–281

```
281 Инициализирует — : TagCount(0)
281 Пустое тело функции.
```

<a id="sym-1488555"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FMemberReferenceCache::FMemberReferenceCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 295 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FMemberReferenceCache::FMemberReferenceCache()
```

AST · строки 295–295

```
295 Инициализирует — : ReferenceCount(0)
295 Пустое тело функции.
```

<a id="sym-1488556"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FBuilderContext::FBuilderContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 310 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FBuilderContext::FBuilderContext()
```

AST · строки 310–318

```
311 Инициализирует — : External({0, MinAlignment}) , Internal({0, MinAlignment}) , CombinedPropertyTraits(EMemberPropertyTraits::None) , SharedPropertyTraits(EMemberPropertyTraits::None) , BuildParams({}) , bGeneratePropertyDescriptors(true)
317 Пустое тело функции.
```

<a id="sym-1488557"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FBuilderContext::IsInitState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 320 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FBuilderContext::IsInitState() const
```

AST · строки 320–320

```
320 Возвращает BuildParams.bIsInitState
```

<a id="sym-1488558"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddSerializerConfigMemoryBlockToLayout

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 348 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddSerializerConfigMemoryBlockToLayout(FMemoryLayoutUtil::FLayout & Layout,FOffsetAndSize & OutOffsetAndSize,const FMemberCache & MemberCache) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488623)

<a id="sym-1488559"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 350 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberCache(FBuilderContext & Context,FReplicationStateDescriptorRegistry * DescriptorRegistry)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488602)

<a id="sym-1488560"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 351 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceCache(FMemberReferenceCache & MemberReferenceCache,const FMemberCache & MemberCache) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488604)

<a id="sym-1488561"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 352 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagCache(FMemberTagCache & MemberTagCache,const FMemberCache & MemberCache) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488603)

<a id="sym-1488562"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 353 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionCache(FBuilderContext & Context,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488605)

<a id="sym-1488563"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 355 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateInternal(FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488610)

<a id="sym-1488564"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 356 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptors(FReplicationStateMemberDescriptor * MemberDescriptors,FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488608)

<a id="sym-1488565"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptorsForStruct

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 357 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptorsForStruct(FReplicationStateMemberDescriptor * MemberDescriptors,FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488609)

<a id="sym-1488566"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberChangeMaskDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 358 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberChangeMaskDescriptors(FReplicationStateMemberChangeMaskDescriptor * MemberChangeMaskDescriptors,FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488611)

<a id="sym-1488567"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 359 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerDescriptors(FReplicationStateMemberSerializerDescriptor * MemberSerializerDescriptors,FReplicationStateDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488613)

<a id="sym-1488568"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTraitsDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 360 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTraitsDescriptors(FReplicationStateMemberTraitsDescriptor * MemberTraitsDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488614)

<a id="sym-1488569"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 361 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagDescriptors(FReplicationStateMemberTagDescriptor * MemberRepTagDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488615)

<a id="sym-1488570"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 362 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceDescriptors(FReplicationStateMemberReferenceDescriptor * MemberReferenceDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488616)

<a id="sym-1488571"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 363 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionDescriptors(FReplicationStateMemberFunctionDescriptor * MemberFunctionDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488617)

<a id="sym-1488572"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberProperties

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 364 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberProperties(const FProperty ** MemberProperties,FReplicationStateDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488618)

<a id="sym-1488573"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberPropertyDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 365 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberPropertyDescriptors(FReplicationStateMemberPropertyDescriptor * MemberPropertyDescriptors,FReplicationStateDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488619)

<a id="sym-1488574"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberLifetimeConditionDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 366 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberLifetimeConditionDescriptors(FReplicationStateMemberLifetimeConditionDescriptor * MemberLifetimeConditionDescriptors,FReplicationStateDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488620)

<a id="sym-1488575"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberRepIndexToMemberDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 367 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberRepIndexToMemberDescriptors(FReplicationStateMemberRepIndexToMemberIndexDescriptor * MemberRepIndexToMemberIndexDescriptors,FReplicationStateDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488621)

<a id="sym-1488576"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDebugDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 368 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDebugDescriptors(FReplicationStateMemberDebugDescriptor * MemberDebugDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488622)

<a id="sym-1488577"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 369 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerConfigs(uint8 * SerializerConfigBuffer,FReplicationStateDescriptor * Descriptor,const FMemberCache & MemberCache) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488624)

<a id="sym-1488578"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupNetRoleNetSerializerConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 370 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupNetRoleNetSerializerConfigs(FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488625)

<a id="sym-1488579"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupDescriptorForNativeFastArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 371 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupDescriptorForNativeFastArray(FReplicationStateDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488626)

<a id="sym-1488580"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AllocateAndInitializeDefaultInternalStateBuffer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 372 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AllocateAndInitializeDefaultInternalStateBuffer(const uint8 * RESTRICT SrcBuffer,const FReplicationStateDescriptor * Descriptor,UReplicationSystem * ReplicationSystem,const uint8 * & OutDefaultStateBuffer) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488606)

<a id="sym-1488581"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CalculateDefaultStateChecksum

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 373 · prototype

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CalculateDefaultStateChecksum(const FReplicationStateDescriptor * Descriptor,UReplicationSystem * ReplicationSystem,const uint8 * OutDefaultStateBuffer,uint64 & OutHashValue) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488607)

<a id="sym-1488582"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 375 · prototype

```
EReplicationStateTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateTraits(const FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488627)

<a id="sym-1488583"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepTagFromProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 377 · prototype

```
FRepTag UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepTagFromProperty(const FMemberCacheEntry & MemberCacheEntry,const FMemberProperty & Property)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488643)

<a id="sym-1488584"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepIndexCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 378 · prototype

```
uint32 UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepIndexCount(const TConstArrayView<FMemberProperty> & Members)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488644)

<a id="sym-1488585"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FinalizeDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 379 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FinalizeDescriptor(FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488628)

<a id="sym-1488586"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 381 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForStructProperty(const FMemberProperty & MemberProperty,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488594)

<a id="sym-1488587"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForArrayProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 382 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForArrayProperty(const FProperty * Property,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488598)

<a id="sym-1488588"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForOptionalProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 383 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForOptionalProperty(const FProperty * Property,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488599)

<a id="sym-1488589"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetOrCreateDescriptorForFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 384 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetOrCreateDescriptorForFunction(const UFunction * Function,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488600)

<a id="sym-1488590"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CreateDescriptorForProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 385 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CreateDescriptorForProperty(const FString & DescriptorName,const FProperty * Property,const FReplicationStateDescriptorBuilder::FParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488601)

<a id="sym-1488591"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateStructPropertyDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 387 · prototype

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateStructPropertyDescriptor(const FMemberProperty & MemberProperty,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488595)

<a id="sym-1488592"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateIsFullyPushModelClassDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 388 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateIsFullyPushModelClassDescriptor(const FBuilderContext & Context,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488597)

<a id="sym-1488593"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetPropertyPathName

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 391 · prototype

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetPropertyPathName(const FProperty * Property,FString & PathName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488645)

Комментарий исходника

```
Helpers
```

<a id="sym-1488594"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForStructProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 403 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForStructProperty(const FMemberProperty & MemberProperty,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

AST · строки 403–414

```
405 Объявляет — const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(MemberProperty.Property);
406 Объявляет — const UScriptStruct* Struct = StructProp->Struct;
408 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
409 Записывает в Params.DescriptorRegistry значение DescriptorRegistry
410 Записывает в Params.EnableFastArrayHandling значение EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsFastArray)
411 Записывает в Params.AllowFastArrayWithExtraReplicatedProperties значение EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsFastArrayWithExtraProperties)
413 Возвращает FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct, Params)
```

<a id="sym-1488595"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateStructPropertyDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 419 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateStructPropertyDescriptor(const FMemberProperty & MemberProperty,const FReplicationStateDescriptor * Descriptor)
```

AST с фрагментами · строки 419–478

```
421 Если (!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
423   Возвращает true
426 Объявляет — const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(MemberProperty.Property);
427 Объявляет — const UScriptStruct* Struct = StructProp->Struct;
429 Если (FPropertyReplicationStateDescriptorBuilder::IsStructWithCustomSerializer(Struct))
431   Возвращает true
434 Объявляет — SIZE_T CurrentExpectedOffset = 0;
435 Объявляет — SIZE_T PrevExpectedOffset = CurrentExpectedOffset;
437 Объявляет — const FProperty* PrevProperty = nullptr;
438 Перебор — for (const FProperty* Property : MakeArrayView(Descriptor->MemberProperties, Descriptor->MemberCount))
440   Объявляет — const SIZE_T MemberIndex = &Property - &Descriptor->MemberProperties[0];
442   Объявляет — const SIZE_T PropertySize = Property->GetSize();
443   Объявляет — const SIZE_T PropertyAlignment = Property->GetMinAlignment();
445   Записывает в CurrentExpectedOffset значение Align(CurrentExpectedOffset, PropertyAlignment)
447   Если (Property != PrevProperty)
449     Объявляет — const SIZE_T PropertyOffset = Property->GetOffset_ForGC();
450     Если ((PropertyOffset != CurrentExpectedOffset) && (PropertyOffset != PrevExpectedOffset))
452       Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("Found replicated struct %s that might contain members not covered by replication."), *(Struct->GetName()))
453       Возвращает false
456     Если (PrevExpectedOffset != PropertyOffset)
458       Записывает в PrevExpectedOffset значение CurrentExpectedOffset
460     Иначе
463       Записывает в CurrentExpectedOffset значение PrevExpectedOffset
466     Обновляет CurrentExpectedOffset операцией += с PropertySize
467     Записывает в PrevProperty значение Property
471 Если (Struct->GetPropertiesSize() != CurrentExpectedOffset)
473   Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("Found replicated struct %s that might contain members not covered by replication, Struct GetPropertiesSize(),%d accumulated size %" SIZE_T_FMT), *(Struct->GetName()), Struct->GetPropertiesSize(), CurrentExpectedOffset)
474   Возвращает false
477 Возвращает true
```

<a id="sym-1488596"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ShouldValidateIsFullyPushModel

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 480 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ShouldValidateIsFullyPushModel(const UClass * Class)
```

AST · строки 480–506

```
482 Ветка препроцессора — #if UE_BUILD_SHIPPING
483   Возвращает false
484   Ветка препроцессора — #else
486     Объявляет — bool bAlreadyInSet = false;
487     Вызывает UniqueClassNames.Emplace(Class->GetFName(), &bAlreadyInSet)
488     Если (bAlreadyInSet)
490       Возвращает false
493     Объявляет — const UReplicationStateDescriptorConfig* ReplicationStateDescriptorConfig = GetDefault<UReplicationStateDescriptorConfig>();
494     Если (ReplicationStateDescriptorConfig->EnsureAllClassesAreFullyPushModel())
496       Возвращает true
499     Если (const FReplicationStateDescriptorClassPushModelConfig* ClassConfig = ReplicationStateDescriptorConfig->GetEnsureFullyPushModelClassNames().FindByPredicate([ClassName = Class->GetFName()](const FReplicationStateDescriptorClassPushModelConfig& ClassConfig) { return ClassConfig.ClassName == ClassName; }))
501       Возвращает true
504     Возвращает false
```

<a id="sym-1488597"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateIsFullyPushModelClassDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 508 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::ValidateIsFullyPushModelClassDescriptor(const FBuilderContext & Context,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 508–550

```
510 Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
512   Завершает вызов без значения
516 Вызывает ensureAlwaysMsgf(false, TEXT("ReplicationStateDescriptor %s for class %s does not have the HasPushBasedDirtiness trait. This prevents the class from being fully push based. See log for additional details."), ToCStr(Descriptor->DebugName), *WriteToString<128>(Context.BuildParams.PathName ? Context.BuildParams.PathName->ToView() : TEXTVIEW("UNKNOWN")))
520 Если (!Members.IsEmpty())
522   Объявляет — TStringBuilder<2048> Message;
523   Вызывает Message.Appendf(TEXT("Members of ReplicationStateDescriptor %s lacking HasPushBasedDirtiness trait:\n"), ToCStr(Descriptor->DebugName))
524   Перебор — for (const FMemberProperty& Member : Members)
526     Если (!EnumHasAnyFlags(Member.Traits, EMemberPropertyTraits::HasPushBasedDirtiness))
528       Если (Member.Property)
530         Вызывает Message.Appendf(TEXT("Member property name: %s\n"), ToCStr(Member.Property->GetName()))
532       Иначе
532         Если (const FReplicationStateMemberDebugDescriptor* DebugDescriptor = Descriptor->MemberDebugDescriptors)
534           Объявляет — const SIZE_T MemberIndex = &Member - Members.GetData();
535           Вызывает Message.Appendf(TEXT("Member debug name: %s\n"), ToCStr(DebugDescriptor[MemberIndex].DebugName))
537         Иначе
539           Вызывает Message.Appendf(TEXT("Member index: %u\n"), unsigned(&Member - Members.GetData()))
543   Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("%s"), Message.ToString())
545 Иначе
547   Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("ReplicationStateDescriptor %s for class %s does not have the HasPushBasedDirtiness trait. No additional info."), ToCStr(Descriptor->DebugName), *WriteToString<128>(Context.BuildParams.PathName ? Context.BuildParams.PathName->ToView() : TEXTVIEW("")))
```

<a id="sym-1488598"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForArrayProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 553 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForArrayProperty(const FProperty * Property,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

AST · строки 553–565

```
555 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
556 Записывает в Params.DescriptorRegistry значение DescriptorRegistry
558 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Property);
559 Объявляет — const FProperty* InnerProperty = ArrayProperty->Inner;
561 Объявляет — FString DescriptorName;
562 Вызывает GetPropertyPathName(ArrayProperty, DescriptorName)
564 Возвращает CreateDescriptorForProperty(DescriptorName, InnerProperty, Params)
```

<a id="sym-1488599"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForOptionalProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 567 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetDescriptorForOptionalProperty(const FProperty * Property,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

AST · строки 567–579

```
569 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
570 Записывает в Params.DescriptorRegistry значение DescriptorRegistry
572 Объявляет — const FOptionalProperty* OptionalProperty = CastFieldChecked<FOptionalProperty>(Property);
573 Объявляет — const FProperty* ValueProperty = OptionalProperty->GetValueProperty();
575 Объявляет — FString DescriptorName;
576 Вызывает GetPropertyPathName(OptionalProperty, DescriptorName)
578 Возвращает CreateDescriptorForProperty(DescriptorName, ValueProperty, Params)
```

<a id="sym-1488600"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetOrCreateDescriptorForFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 581 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetOrCreateDescriptorForFunction(const UFunction * Function,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

AST · строки 581–587

```
583 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
584 Записывает в Params.DescriptorRegistry значение DescriptorRegistry
586 Возвращает FReplicationStateDescriptorBuilder::CreateDescriptorForFunction(Function, Params)
```

<a id="sym-1488601"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CreateDescriptorForProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 589 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CreateDescriptorForProperty(const FString & DescriptorName,const FProperty * Property,const FReplicationStateDescriptorBuilder::FParameters & Parameters) const
```

AST · строки 589–628

```
591 Вызывает IRIS_PROFILER_SCOPE(FPropertyReplicationStateDescriptorBuilder_CreateDescriptorForProperty)
594 Если (Parameters.DescriptorRegistry)
596   Если (const FReplicationStateDescriptorRegistry::FDescriptors* Result = Parameters.DescriptorRegistry->Find(Property))
599     Вызывает ensure(Result->Num() == 1)
601     Возвращает (*Result)[0]
605 Объявляет — FPropertyReplicationStateDescriptorBuilder Builder;
606 Объявляет — FPropertyReplicationStateDescriptorBuilder::FMemberProperty MemberProperty;
608 Объявляет — const bool bIsSupportedProperty = FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(MemberProperty, Property);
609 Если (!ensure(bIsSupportedProperty))
611   Возвращает nullptr
614 Вызывает Builder.AddMemberProperty(MemberProperty)
616 Объявляет — FPropertyReplicationStateDescriptorBuilder::FBuildParameters BuildParameters = {};
617 Записывает в BuildParameters.DescriptorType значение FPropertyReplicationStateDescriptorBuilder::EDescriptorType::SingleProperty
618 Записывает в BuildParameters.bIsInitState значение false
619 Записывает в BuildParameters.bAllMembersAreReplicated значение true
620 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor = Builder.Build(DescriptorName, Parameters.DescriptorRegistry, BuildParameters);
622 Если (Parameters.DescriptorRegistry && Descriptor.IsValid())
624   Вызывает Parameters.DescriptorRegistry->Register(Property, Descriptor)
627 Возвращает Descriptor
```

<a id="sym-1488602"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 630 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberCache(FBuilderContext & Context,FReplicationStateDescriptorRegistry * DescriptorRegistry)
```

AST · строки 630–796

```
632 Объявляет — EMemberPropertyTraits PropertyTraits = EMemberPropertyTraits::None;
633 Объявляет — EMemberPropertyTraits SharedPropertyTraits = (Members.Num() > 0 ? ~EMemberPropertyTraits(EMemberPropertyTraits::None) : EMemberPropertyTraits::None);
634 Объявляет — bool bAllMembersAreReplicated = Context.BuildParams.bAllMembersAreReplicated;
636 Объявляет — FMemberCache& MemberCache = Context.MemberCache;
637 Вызывает MemberCache.SetNum(Members.Num())
638 Объявляет — FMemberCacheEntry* CurrentCacheEntry = MemberCache.GetData();
640 Объявляет — bool bSomeMembersAreProperties = false;
641 Перебор — for (FMemberProperty& Member : Members)
643   Объявляет — const FNetSerializer* Serializer = Member.SerializerInfo->GetNetSerializer(Member.Property);
644   Записывает в CurrentCacheEntry->Serializer значение Serializer
647   Если (EnumHasAnyFlags(Serializer->Traits, ENetSerializerTraits::HasApply))
649     Записывает в bAllMembersAreReplicated значение false
653   Если (IsStructNetSerializer(Serializer))
655     Записывает в bSomeMembersAreProperties значение true
658     Записывает в CurrentCacheEntry->Descriptor значение GetDescriptorForStructProperty(Member, DescriptorRegistry)
660     Если (bWarnAboutStructPropertiesWithSuspectedNotReplicatedProperties)
662       Вызывает ValidateStructPropertyDescriptor(Member, CurrentCacheEntry->Descriptor)
665     Объявляет — const FReplicationStateDescriptor* Descriptor = CurrentCacheEntry->Descriptor.GetReference();
668     Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
670       Обновляет Member.Traits операцией |= с EMemberPropertyTraits::HasObjectReference
673     Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
675       Обновляет Member.Traits операцией |= с EMemberPropertyTraits::HasDynamicState
678     Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasConnectionSpecificSerialization))
680       Обновляет Member.Traits операцией |= с EMemberPropertyTraits::HasConnectionSpecificSerialization
683     Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::UseSerializerIsEqual))
685       Обновляет Member.Traits операцией |= с EMemberPropertyTraits::UseSerializerIsEqual
688     Если (!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
691       Записывает в bAllMembersAreReplicated значение false
698     Записывает в CurrentCacheEntry->ExternalSizeAndAlignment значение { (SIZE_T)Member.Property->GetElementSize(), (SIZE_T)Member.Property->GetMinAlignment() }
699     Записывает в CurrentCacheEntry->InternalSizeAndAlignment значение { Descriptor->InternalSize, Descriptor->InternalAlignment }
701     Записывает в CurrentCacheEntry->bIsStruct значение 1
703   Иначе
703     Если (IsArrayPropertyNetSerializer(Serializer))
705       Записывает в bSomeMembersAreProperties значение true
708       Записывает в CurrentCacheEntry->Descriptor значение GetDescriptorForArrayProperty(Member.Property, DescriptorRegistry)
710       Объявляет — const FReplicationStateDescriptor* Descriptor = CurrentCacheEntry->Descriptor.GetReference();
714       Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
716         Обновляет Member.Traits операцией |= с EMemberPropertyTraits::HasObjectReference
719       Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::UseSerializerIsEqual))
721         Обновляет Member.Traits операцией |= с EMemberPropertyTraits::UseSerializerIsEqual
725       Если (!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
728         Записывает в bAllMembersAreReplicated значение false
731       Записывает в CurrentCacheEntry->ExternalSizeAndAlignment значение { (SIZE_T)Member.Property->GetElementSize(), (SIZE_T)Member.Property->GetMinAlignment() }
732       Записывает в CurrentCacheEntry->InternalSizeAndAlignment значение { Serializer->QuantizedTypeSize, Serializer->QuantizedTypeAlignment }
734       Записывает в CurrentCacheEntry->bIsDynamicArray значение 1
736     Иначе
736       Если (IsOptionalPropertyNetSerializer(Serializer))
738         Записывает в bSomeMembersAreProperties значение true
741         Записывает в CurrentCacheEntry->Descriptor значение GetDescriptorForOptionalProperty(Member.Property, DescriptorRegistry)
743         Объявляет — const FReplicationStateDescriptor* Descriptor = CurrentCacheEntry->Descriptor.GetReference();
746         Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
748           Обновляет Member.Traits операцией |= с EMemberPropertyTraits::HasObjectReference
751         Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::UseSerializerIsEqual))
753           Обновляет Member.Traits операцией |= с EMemberPropertyTraits::UseSerializerIsEqual
757         Если (!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
759           Записывает в bAllMembersAreReplicated значение false
762         Записывает в CurrentCacheEntry->ExternalSizeAndAlignment значение { (SIZE_T)Member.Property->GetElementSize(), (SIZE_T)Member.Property->GetMinAlignment() }
763         Записывает в CurrentCacheEntry->InternalSizeAndAlignment значение { Serializer->QuantizedTypeSize, Serializer->QuantizedTypeAlignment }
765       Иначе
765         Если (Member.Property)
767           Записывает в bSomeMembersAreProperties значение true
769           Записывает в CurrentCacheEntry->ExternalSizeAndAlignment значение { (SIZE_T)Member.Property->GetElementSize(), (SIZE_T)Member.Property->GetMinAlignment() }
770           Записывает в CurrentCacheEntry->InternalSizeAndAlignment значение { Serializer->QuantizedTypeSize, Serializer->QuantizedTypeAlignment }
772         Иначе
774           Записывает в CurrentCacheEntry->ExternalSizeAndAlignment значение Member.ExternalSizeAndAlignment
775           Записывает в CurrentCacheEntry->InternalSizeAndAlignment значение { Serializer->QuantizedTypeSize, Serializer->QuantizedTypeAlignment }
778   Записывает в CurrentCacheEntry->SerializerConfigSizeAndAlignment значение { Serializer->ConfigTypeSize, Serializer->ConfigTypeAlignment }
779   Записывает в CurrentCacheEntry->bUseSerializerDefaultConfig значение Member.SerializerInfo->CanUseDefaultConfig(Member.Property)
782   Обновляет PropertyTraits операцией |= с Member.Traits
783   Обновляет SharedPropertyTraits операцией &= с Member.Traits
785   Операция — ++CurrentCacheEntry
788 Записывает в Context.CombinedPropertyTraits значение PropertyTraits
789 Записывает в Context.SharedPropertyTraits значение SharedPropertyTraits
792 Записывает в Context.bGeneratePropertyDescriptors значение bSomeMembersAreProperties
795 Записывает в Context.BuildParams.bAllMembersAreReplicated значение bAllMembersAreReplicated
```

<a id="sym-1488603"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 798 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagCache(FMemberTagCache & MemberTagCache,const FMemberCache & MemberCache) const
```

AST · строки 798–842

```
800 Объявляет — const FMemberProperty* MemberProperties = Members.GetData();
802 Объявляет — uint16 EntryIndex = 0;
803 Перебор — for (const FMemberCacheEntry& MemberCacheEntry : MemberCache)
805   Объявляет — const FMemberProperty& MemberProperty = MemberProperties[EntryIndex];
809   Объявляет — FRepTag Tag = GetRepTagFromProperty(MemberCacheEntry, MemberProperty);
810   Если (Tag != GetInvalidRepTag())
812     Объявляет — FMemberTagCacheEntry TagEntry;
813     Записывает в TagEntry.Tag значение Tag
814     Записывает в TagEntry.MemberIndex значение EntryIndex
815     Записывает в TagEntry.bInDescriptor значение false
817     Операция — ++MemberTagCache.TagCount
818     Вызывает MemberTagCache.CacheEntries.Add(TagEntry)
823   Если (const FReplicationStateDescriptor* Descriptor = MemberCacheEntry.Descriptor)
828     Если (!MemberCacheEntry.bIsDynamicArray && Descriptor->TagCount)
830       Объявляет — FMemberTagCacheEntry TagEntry;
831       Записывает в TagEntry.Tag значение 0
832       Записывает в TagEntry.MemberIndex значение EntryIndex
833       Записывает в TagEntry.bInDescriptor значение true
835       Обновляет MemberTagCache.TagCount операцией += с Descriptor->TagCount
836       Вызывает MemberTagCache.CacheEntries.Add(TagEntry)
840   Операция — ++EntryIndex
```

<a id="sym-1488604"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 844 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceCache(FMemberReferenceCache & MemberReferenceCache,const FMemberCache & MemberCache) const
```

AST · строки 844–896

```
846 Объявляет — const FMemberProperty* MemberProperties = Members.GetData();
848 Объявляет — uint32 EntryIndex = 0;
849 Перебор — for (const FMemberCacheEntry& MemberCacheEntry : MemberCache)
851   Объявляет — const FMemberProperty& MemberProperty = MemberProperties[EntryIndex];
854   Если (!EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::HasObjectReference))
856     Операция — ++EntryIndex
857     Переходит к следующей итерации — continue;
861   Если (MemberCacheEntry.bIsStruct)
863     Объявляет — const FReplicationStateDescriptor* Descriptor = MemberCacheEntry.Descriptor;
865     Объявляет — FMemberReferenceCacheEntry Entry;
867     Записывает в Entry.InMemberStateDescriptor значение 1U
868     Записывает в Entry.MemberIndex значение EntryIndex
870     Обновляет MemberReferenceCache.ReferenceCount операцией += с Descriptor->ObjectReferenceCount
871     Вызывает MemberReferenceCache.CacheEntries.Add(Entry)
874   Иначе
874     Если (MemberCacheEntry.bIsDynamicArray || EnumHasAnyFlags(MemberCacheEntry.Serializer->Traits, ENetSerializerTraits::HasCustomNetReference))
876       Объявляет — FMemberReferenceCacheEntry Entry;
878       Записывает в Entry.InMemberStateDescriptor значение 1U
879       Записывает в Entry.MemberIndex значение EntryIndex
881       Операция — ++MemberReferenceCache.ReferenceCount
882       Вызывает MemberReferenceCache.CacheEntries.Add(Entry)
884     Иначе
886       Объявляет — FMemberReferenceCacheEntry Entry;
888       Записывает в Entry.InMemberStateDescriptor значение 0U
889       Записывает в Entry.MemberIndex значение EntryIndex
891       Операция — ++MemberReferenceCache.ReferenceCount
892       Вызывает MemberReferenceCache.CacheEntries.Add(Entry)
894   Операция — ++EntryIndex
```

<a id="sym-1488605"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 898 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionCache(FBuilderContext & Context,FReplicationStateDescriptorRegistry * DescriptorRegistry) const
```

AST · строки 898–910

```
900 Объявляет — FMemberFunctionCache& MemberFunctionCache = Context.MemberFunctionCache;
901 Вызывает MemberFunctionCache.SetNum(Functions.Num())
903 Объявляет — FMemberFunctionCacheEntry* CurrentCacheEntry = MemberFunctionCache.GetData();
904 Перебор — for (const FMemberFunction& MemberFunction : Functions)
906   Записывает в CurrentCacheEntry->Function значение MemberFunction.Function
907   Записывает в CurrentCacheEntry->Descriptor значение GetOrCreateDescriptorForFunction(MemberFunction.Function, DescriptorRegistry)
908   Операция — ++CurrentCacheEntry
```

<a id="sym-1488606"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AllocateAndInitializeDefaultInternalStateBuffer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 912 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AllocateAndInitializeDefaultInternalStateBuffer(const uint8 * RESTRICT SrcBuffer,const FReplicationStateDescriptor * Descriptor,UReplicationSystem * ReplicationSystem,const uint8 * & OutDefaultStateBuffer) const
```

AST · строки 912–955

```
915 Объявляет — uint8* DstStateBuffer = static_cast<uint8*>(FMemory::MallocZeroed(Descriptor->InternalSize, Descriptor->InternalAlignment));
919 Объявляет — FNetSerializationContext Context;
920 Объявляет — FInternalNetSerializationContext InternalContext;
921 Если (ReplicationSystem)
923   Записывает в InternalContext значение FInternalNetSerializationContext(ReplicationSystem)
925 Иначе
927   Записывает в InternalContext.PackageMap значение GetOrCreateIrisObjectReferencePackageMap()
929 Вызывает Context.SetInternalContext(&InternalContext)
930 Вызывает Context.SetIsInitializingDefaultState(true)
932 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
933 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
934 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
935 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
936 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
938 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
940   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
941   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
942   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
943   Объявляет — const FProperty* Property = MemberProperties[MemberIt];
945   Объявляет — FNetQuantizeArgs Args;
946   Записывает в Args.Version значение 0
947   Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
948   Записывает в Args.Source значение reinterpret_cast<NetSerializerValuePointer>(SrcBuffer + Property->GetOffset_ForGC() + Property->GetElementSize() * MemberPropertyDescriptor.ArrayIndex)
949   Записывает в Args.Target значение reinterpret_cast<NetSerializerValuePointer>(DstStateBuffer + MemberDescriptor.InternalMemberOffset)
951   Вызывает MemberSerializerDescriptor.Serializer->Quantize(Context, Args)
954 Записывает в OutDefaultStateBuffer значение DstStateBuffer
```

<a id="sym-1488607"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CalculateDefaultStateChecksum

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 957 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CalculateDefaultStateChecksum(const FReplicationStateDescriptor * Descriptor,UReplicationSystem * ReplicationSystem,const uint8 * OutDefaultStateBuffer,uint64 & OutHashValue) const
```

AST · строки 957–1016

```
959 Объявляет — const UPartialNetObjectAttachmentHandlerConfig* PartialNetObjectAttachmentHandlerConfig = GetDefault<UPartialNetObjectAttachmentHandlerConfig>();
961 Объявляет — constexpr uint32 SmallBufferSize = 1024;
962 Объявляет — const uint64 MaxBufferSize = PartialNetObjectAttachmentHandlerConfig->GetTotalMaxPayloadBitCount()/8U;
963 Вызывает check(MaxBufferSize/4 < std::numeric_limits<int32>::max())
966 Объявляет — TArray<uint32, TInlineAllocator<SmallBufferSize/sizeof(uint32)>> TempBuffer;
967 Вызывает TempBuffer.SetNum(SmallBufferSize/sizeof(uint32))
970 Объявляет — FNetBitStreamWriter Writer;
971 Объявляет — FNetSerializationContext Context(&Writer);
972 Объявляет — FInternalNetSerializationContext InternalContext;
973 Если (ReplicationSystem)
975   Записывает в InternalContext значение FInternalNetSerializationContext(ReplicationSystem)
977 Иначе
979   Записывает в InternalContext.PackageMap значение GetOrCreateIrisObjectReferencePackageMap()
981 Вызывает Context.SetInternalContext(&InternalContext)
984 Вызывает Context.SetIsInitializingDefaultState(true)
987 Вызывает Writer.InitBytes((uint8*)TempBuffer.GetData(), SmallBufferSize)
988 Вызывает FReplicationStateOperations::Serialize(Context, Descriptor->DefaultStateBuffer, Descriptor)
991 Если (Writer.IsOverflown())
993   Вызывает TempBuffer.SetNum(static_cast<int32>(static_cast<int64>(MaxBufferSize/sizeof(uint32))))
994   Вызывает Writer.InitBytes((uint8*)TempBuffer.GetData(), static_cast<uint32>(MaxBufferSize))
995   Вызывает FReplicationStateOperations::Serialize(Context, Descriptor->DefaultStateBuffer, Descriptor)
999 Если (const uint32 BitsToFill = (8U - (Writer.GetPosBits() & 7U)) & 7U)
1001   Вызывает Writer.WriteBits(0U, BitsToFill)
1005 Если (Context.HasErrorOrOverflow())
1007   Возвращает false
1010 Вызывает Writer.CommitWrites()
1013 Записывает в OutHashValue значение CityHash64((const char*)TempBuffer.GetData(), Writer.GetPosBytes())
1015 Возвращает true
```

<a id="sym-1488608"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1018 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptors(FReplicationStateMemberDescriptor * MemberDescriptors,FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

AST · строки 1018–1066

```
1020 Объявляет — const FMemberCache& MemberCache = Context.MemberCache;
1022 Объявляет — SIZE_T ExternalOffset = Context.External.Size;
1023 Объявляет — SIZE_T ExternalBufferAlignment = Context.External.Alignment;
1025 Объявляет — SIZE_T InternalOffset = Context.Internal.Size;
1026 Объявляет — SIZE_T InternalBufferAlignment = Context.Internal.Alignment;
1028 Объявляет — FReplicationStateMemberDescriptor* CurrentMemberDescriptor = MemberDescriptors;
1030 Объявляет — const FMemberCacheEntry* MemberCacheEntry = MemberCache.GetData();
1031 Перебор — for (const FMemberProperty& Member : Members)
1034   Объявляет — const SIZE_T ExternalMemberAlignment = MemberCacheEntry->ExternalSizeAndAlignment.Alignment;
1035   Объявляет — const SIZE_T ExternalMemberSize = MemberCacheEntry->ExternalSizeAndAlignment.Size;
1037   Записывает в ExternalBufferAlignment значение FMath::Max(ExternalBufferAlignment, ExternalMemberAlignment)
1038   Записывает в ExternalOffset значение Align(ExternalOffset, ExternalMemberAlignment)
1039   Записывает в CurrentMemberDescriptor->ExternalMemberOffset значение static_cast<uint32>(ExternalOffset)
1040   Обновляет ExternalOffset операцией += с ExternalMemberSize
1043   Объявляет — const FNetSerializer* MemberSerializer = MemberCacheEntry->Serializer;
1044   Объявляет — const SIZE_T InternalMemberAlignment = MemberCacheEntry->InternalSizeAndAlignment.Alignment;
1045   Объявляет — const SIZE_T InternalMemberSize = MemberCacheEntry->InternalSizeAndAlignment.Size;
1047   Записывает в InternalBufferAlignment значение FMath::Max(InternalBufferAlignment, InternalMemberAlignment)
1048   Записывает в InternalOffset значение Align(InternalOffset, InternalMemberAlignment)
1049   Записывает в CurrentMemberDescriptor->InternalMemberOffset значение static_cast<uint32>(InternalOffset)
1050   Обновляет InternalOffset операцией += с InternalMemberSize
1052   Операция — ++CurrentMemberDescriptor
1053   Операция — ++MemberCacheEntry
1057 Записывает в Descriptor->MemberDescriptors значение MemberDescriptors
1058 Записывает в Descriptor->MemberCount значение static_cast<uint16>(Members.Num())
1061 Записывает в Context.External.Alignment значение ExternalBufferAlignment
1062 Записывает в Context.External.Size значение ExternalOffset
1064 Записывает в Context.Internal.Alignment значение InternalBufferAlignment
1065 Записывает в Context.Internal.Size значение InternalOffset
```

<a id="sym-1488609"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptorsForStruct

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1072 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDescriptorsForStruct(FReplicationStateMemberDescriptor * MemberDescriptors,FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

AST · строки 1072–1124

```
1074 Объявляет — const FMemberCache& MemberCache = Context.MemberCache;
1076 Объявляет — SIZE_T ExternalOffset = Context.External.Size;
1078 Объявляет — SIZE_T ExternalBufferAlignment = FMath::Max(Context.External.Alignment, StructInfo.SizeAndAlignment.Alignment);
1080 Объявляет — SIZE_T InternalOffset = Context.Internal.Size;
1081 Объявляет — SIZE_T InternalBufferAlignment = Context.Internal.Alignment;
1083 Объявляет — FReplicationStateMemberDescriptor* CurrentMemberDescriptor = MemberDescriptors;
1085 Объявляет — const FProperty* LastProperty = nullptr;
1086 Объявляет — uint16 ArrayIndex = 0;
1088 Объявляет — const FMemberCacheEntry* MemberCacheEntry = MemberCache.GetData();
1089 Перебор — for (const FMemberProperty& Member : Members)
1092   Объявляет — const FProperty* Property = Member.Property;
1094   Записывает в ArrayIndex значение (Property == LastProperty ? uint16(ArrayIndex + 1) : uint16(0))
1095   Записывает в LastProperty значение Property
1097   Записывает в ExternalBufferAlignment значение FMath::Max(ExternalBufferAlignment, MemberCacheEntry->ExternalSizeAndAlignment.Alignment)
1098   Записывает в CurrentMemberDescriptor->ExternalMemberOffset значение Property ? (Property->GetOffset_ForGC() + (ArrayIndex * (uint32)Property->GetElementSize())) : 0U
1101   Объявляет — const FNetSerializer* MemberSerializer = MemberCacheEntry->Serializer;
1102   Объявляет — const SIZE_T InternalMemberAlignment = MemberCacheEntry->InternalSizeAndAlignment.Alignment;
1103   Объявляет — const SIZE_T InternalMemberSize = MemberCacheEntry->InternalSizeAndAlignment.Size;
1105   Записывает в InternalBufferAlignment значение FMath::Max(InternalBufferAlignment, InternalMemberAlignment)
1106   Записывает в InternalOffset значение Align(InternalOffset, InternalMemberAlignment)
1107   Записывает в CurrentMemberDescriptor->InternalMemberOffset значение static_cast<uint32>(InternalOffset)
1108   Обновляет InternalOffset операцией += с InternalMemberSize
1110   Операция — ++CurrentMemberDescriptor
1111   Операция — ++MemberCacheEntry
1115 Записывает в Descriptor->MemberDescriptors значение MemberDescriptors
1116 Записывает в Descriptor->MemberCount значение static_cast<uint16>(Members.Num())
1119 Записывает в Context.External.Alignment значение FMath::Max(Context.External.Alignment, ExternalBufferAlignment)
1120 Обновляет Context.External.Size операцией += с StructInfo.SizeAndAlignment.Size
1122 Записывает в Context.Internal.Alignment значение InternalBufferAlignment
1123 Записывает в Context.Internal.Size значение InternalOffset
```

<a id="sym-1488610"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1126 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateInternal(FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

AST · строки 1126–1137

```
1129 Объявляет — const SIZE_T InternalStateAlignment = alignof(FReplicationStateHeader);
1130 Объявляет — const SIZE_T InternalStateOffset = Align(Context.External.Size, InternalStateAlignment);
1133 Вызывает check(InternalStateOffset == 0)
1135 Записывает в Context.External.Size значение InternalStateOffset + sizeof(FReplicationStateHeader)
1136 Записывает в Context.External.Alignment значение FMath::Max(Context.External.Alignment, InternalStateAlignment)
```

<a id="sym-1488611"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberChangeMaskDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1139 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberChangeMaskDescriptors(FReplicationStateMemberChangeMaskDescriptor * MemberChangeMaskDescriptors,FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

AST · строки 1139–1200

```
1141 Вызывает check(Descriptor->MemberDescriptors == nullptr)
1143 Объявляет — uint32 CurrentBitOffset = 0;
1145 Объявляет — FReplicationStateMemberChangeMaskDescriptor* CurrentMemberChangeMaskDescriptor = MemberChangeMaskDescriptors;
1146 Объявляет — const bool bIsInitState = Context.IsInitState();
1148 Операция — struct FChangeMaskGroupInfo { FName ChangeMaskGroupName; FReplicationStateMemberChangeMaskDescriptor ChangeMaskDescriptor; }
1153 Объявляет — TArray<FChangeMaskGroupInfo, TInlineAllocator<16>> ChangemaskGroups;
1155 Перебор — for (const FMemberProperty& Info : Members)
1157   Объявляет — const uint16 BitCount = (bIsInitState ? 0U : Info.ChangeMaskBits);
1158   Объявляет — const FName ChangeMaskGroupName = Info.ChangeMaskGroupName;
1160   Если (ChangeMaskGroupName.IsNone())
1162     Записывает в CurrentMemberChangeMaskDescriptor->BitCount значение BitCount
1163     Записывает в CurrentMemberChangeMaskDescriptor->BitOffset значение static_cast<uint16>(bIsInitState ? 0U : CurrentBitOffset)
1164     Обновляет CurrentBitOffset операцией += с BitCount
1166   Иначе
1166     Если (FChangeMaskGroupInfo* SharedChangeMaskGroupInfo = ChangemaskGroups.FindByPredicate([ChangeMaskGroupName](const FChangeMaskGroupInfo& GroupInfo) { return GroupInfo.ChangeMaskGroupName == ChangeMaskGroupName; }))
1168       Записывает в *CurrentMemberChangeMaskDescriptor значение SharedChangeMaskGroupInfo->ChangeMaskDescriptor
1170     Иначе
1172       Записывает в CurrentMemberChangeMaskDescriptor->BitCount значение BitCount
1173       Записывает в CurrentMemberChangeMaskDescriptor->BitOffset значение static_cast<uint16>(bIsInitState ? 0U : CurrentBitOffset)
1174       Обновляет CurrentBitOffset операцией += с BitCount
1176       Вызывает ChangemaskGroups.Add({ ChangeMaskGroupName, *CurrentMemberChangeMaskDescriptor })
1178   Операция — ++CurrentMemberChangeMaskDescriptor
1181 Записывает в Descriptor->MemberChangeMaskDescriptors значение MemberChangeMaskDescriptors
1184 Объявляет — const SIZE_T ChangeMaskMemberAlignment = alignof(FNetBitArrayView::StorageWordType);
1185 Объявляет — const SIZE_T ChangeMaskMemberSize = FNetBitArrayView::CalculateRequiredWordCount(CurrentBitOffset) * sizeof(FNetBitArrayView::StorageWordType);
1187 Объявляет — const SIZE_T ConditionalChangeMaskMemberSize = (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals) ? ChangeMaskMemberSize : 0U);
1189 Вызывает checkSlow(CurrentBitOffset <= std::numeric_limits<uint16>::max())
1191 Записывает в Descriptor->ChangeMaskBitCount значение static_cast<uint16>(CurrentBitOffset)
1192 Записывает в Descriptor->ChangeMasksExternalOffset значение static_cast<uint32>(Align(Context.External.Size, ChangeMaskMemberAlignment))
1195 Объявляет — const SIZE_T MemberPollMaskMemberSize = FNetBitArrayView::CalculateRequiredWordCount(Members.Num()) * sizeof(FNetBitArrayView::StorageWordType);
1198 Записывает в Context.External.Alignment значение FMath::Max(Context.External.Alignment, ChangeMaskMemberAlignment)
1199 Записывает в Context.External.Size значение Descriptor->ChangeMasksExternalOffset + ChangeMaskMemberSize + ConditionalChangeMaskMemberSize + MemberPollMaskMemberSize
```

<a id="sym-1488612"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberChangeMaskDescriptors::__anonc00a8e400102

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1166 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberChangeMaskDescriptors::__anonc00a8e400102(const FChangeMaskGroupInfo& GroupInfo)
```

Лямбда AST · строки 1166–1166

```
1166 Захват лямбды — [ChangeMaskGroupName]
1166 Возвращает GroupInfo.ChangeMaskGroupName == ChangeMaskGroupName
```

<a id="sym-1488613"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1202 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerDescriptors(FReplicationStateMemberSerializerDescriptor * MemberSerializerDescriptors,FReplicationStateDescriptor * Descriptor) const
```

AST · строки 1202–1219

```
1204 Вызывает check(Descriptor->MemberDescriptors)
1206 Объявляет — uint32 CurrentBitOffset = 0;
1208 Объявляет — FReplicationStateMemberSerializerDescriptor* CurrentMemberSerializerDescriptor = MemberSerializerDescriptors;
1209 Перебор — for (const FMemberProperty& Info : Members)
1211   Записывает в CurrentMemberSerializerDescriptor->Serializer значение Info.SerializerInfo->GetNetSerializer(Info.Property)
1213   Записывает в CurrentMemberSerializerDescriptor->SerializerConfig значение nullptr
1214   Операция — ++CurrentMemberSerializerDescriptor
1218 Записывает в Descriptor->MemberSerializerDescriptors значение MemberSerializerDescriptors
```

<a id="sym-1488614"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTraitsDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1221 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTraitsDescriptors(FReplicationStateMemberTraitsDescriptor * MemberTraitsDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

AST · строки 1221–1236

```
1223 Объявляет — FReplicationStateMemberTraitsDescriptor* CurrentMemberTraitsDescriptor = MemberTraitsDescriptors;
1224 Перебор — for (const FMemberProperty& Info : Members)
1226   Обновляет CurrentMemberTraitsDescriptor->Traits операцией |= с (EnumHasAnyFlags(Info.Traits, EMemberPropertyTraits::HasDynamicState) ? EReplicationStateMemberTraits::HasDynamicState : EReplicationStateMemberTraits::None)
1227   Обновляет CurrentMemberTraitsDescriptor->Traits операцией |= с (EnumHasAnyFlags(Info.Traits, EMemberPropertyTraits::HasObjectReference) ? EReplicationStateMemberTraits::HasObjectReference : EReplicationStateMemberTraits::None)
1228   Обновляет CurrentMemberTraitsDescriptor->Traits операцией |= с (EnumHasAnyFlags(Info.Traits, EMemberPropertyTraits::RepNotifyAlways) ? EReplicationStateMemberTraits::HasRepNotifyAlways : EReplicationStateMemberTraits::None)
1229   Обновляет CurrentMemberTraitsDescriptor->Traits операцией |= с (EnumHasAnyFlags(Info.Traits, EMemberPropertyTraits::UseSerializerIsEqual) ? EReplicationStateMemberTraits::UseSerializerIsEqual : EReplicationStateMemberTraits::None)
1230   Обновляет CurrentMemberTraitsDescriptor->Traits операцией |= с (EnumHasAnyFlags(Info.Traits, EMemberPropertyTraits::HasPushBasedDirtiness) ? EReplicationStateMemberTraits::HasPushBasedDirtiness : EReplicationStateMemberTraits::None)
1231   Операция — ++CurrentMemberTraitsDescriptor
1235 Записывает в Descriptor->MemberTraitsDescriptors значение MemberTraitsDescriptors
```

<a id="sym-1488615"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1238 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberTagDescriptors(FReplicationStateMemberTagDescriptor * MemberTagDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

AST · строки 1238–1275

```
1240 Вызывает check(Descriptor->MemberDescriptors)
1242 Объявляет — const FMemberCacheEntry* MemberCacheEntries = Context.MemberCache.GetData();
1243 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
1245 Объявляет — FReplicationStateMemberTagDescriptor* CurrentMemberTagDescriptor = MemberTagDescriptors;
1246 Перебор — for (const FMemberTagCacheEntry& TagEntry : Context.MemberTagCache.CacheEntries)
1248   Объявляет — const FMemberCacheEntry& MemberEntry = MemberCacheEntries[TagEntry.MemberIndex];
1249   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[TagEntry.MemberIndex];
1250   Если (TagEntry.bInDescriptor)
1253     Объявляет — const FReplicationStateDescriptor* MemberStateDescriptor = MemberEntry.Descriptor;
1254     Цикл — for (uint16 TagIt = 0, TagEndIt = MemberStateDescriptor->TagCount; TagIt != TagEndIt; ++TagIt)
1256       Записывает в CurrentMemberTagDescriptor->Tag значение MemberStateDescriptor->MemberTagDescriptors[TagIt].Tag
1257       Записывает в CurrentMemberTagDescriptor->MemberIndex значение TagEntry.MemberIndex
1258       Записывает в CurrentMemberTagDescriptor->InnerTagIndex значение TagIt
1259       Операция — ++CurrentMemberTagDescriptor
1262   Иначе
1264     Записывает в CurrentMemberTagDescriptor->Tag значение TagEntry.Tag
1265     Записывает в CurrentMemberTagDescriptor->MemberIndex значение TagEntry.MemberIndex
1266     Записывает в CurrentMemberTagDescriptor->InnerTagIndex значение MAX_uint16
1267     Операция — ++CurrentMemberTagDescriptor
1272 Вызывает ensureMsgf(Context.MemberTagCache.TagCount < MAX_uint16 - 1U, TEXT("Tag count cannot exceed %u. Building descriptor %s."), MAX_uint16 - 1U, ToCStr(Descriptor->DebugName))
1273 Записывает в Descriptor->MemberTagDescriptors значение MemberTagDescriptors
1274 Записывает в Descriptor->TagCount значение static_cast<uint16>(Context.MemberTagCache.TagCount)
```

<a id="sym-1488616"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1277 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberReferenceDescriptors(FReplicationStateMemberReferenceDescriptor * MemberReferenceDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

AST · строки 1277–1341

```
1279 Вызывает check(Descriptor->MemberDescriptors)
1281 Объявляет — const FMemberCacheEntry* MemberCacheEntries = Context.MemberCache.GetData();
1282 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
1284 Объявляет — FReplicationStateMemberReferenceDescriptor* CurrentMemberReferenceDescriptor = MemberReferenceDescriptors;
1285 Перебор — for (const FMemberReferenceCacheEntry& Entry : Context.ReferenceCache.CacheEntries)
1287   Объявляет — const FMemberCacheEntry& MemberEntry = MemberCacheEntries[Entry.MemberIndex];
1288   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[Entry.MemberIndex];
1289   Если (Entry.InMemberStateDescriptor)
1291     Если (MemberEntry.bIsStruct)
1294       Объявляет — const FReplicationStateDescriptor* MemberStateDescriptor = MemberEntry.Descriptor;
1295       Цикл — for (uint16 InnerIt = 0, InnerEndIt = MemberStateDescriptor->ObjectReferenceCount; InnerIt != InnerEndIt; ++InnerIt)
1298         Записывает в CurrentMemberReferenceDescriptor->Info значение MemberStateDescriptor->MemberReferenceDescriptors[InnerIt].Info
1301         Записывает в CurrentMemberReferenceDescriptor->Offset значение MemberDescriptors[Entry.MemberIndex].InternalMemberOffset + MemberStateDescriptor->MemberReferenceDescriptors[InnerIt].Offset
1303         Записывает в CurrentMemberReferenceDescriptor->MemberIndex значение static_cast<uint16>(Entry.MemberIndex)
1304         Записывает в CurrentMemberReferenceDescriptor->InnerReferenceIndex значение InnerIt
1306         Операция — ++CurrentMemberReferenceDescriptor
1309     Иначе
1309       Если (MemberEntry.bIsDynamicArray || EnumHasAnyFlags(MemberEntry.Serializer->Traits, ENetSerializerTraits::HasCustomNetReference))
1313         Записывает в CurrentMemberReferenceDescriptor->Info.ResolveType значение FNetReferenceInfo::EResolveType::Invalid
1316         Записывает в CurrentMemberReferenceDescriptor->Offset значение MemberDescriptors[Entry.MemberIndex].InternalMemberOffset
1318         Записывает в CurrentMemberReferenceDescriptor->MemberIndex значение static_cast<uint16>(Entry.MemberIndex)
1319         Записывает в CurrentMemberReferenceDescriptor->InnerReferenceIndex значение MAX_uint16
1321         Операция — ++CurrentMemberReferenceDescriptor
1324   Иначе
1326     Записывает в CurrentMemberReferenceDescriptor->Info.ResolveType значение FNetReferenceInfo::EResolveType::ResolveOnClient
1329     Записывает в CurrentMemberReferenceDescriptor->Offset значение MemberDescriptors[Entry.MemberIndex].InternalMemberOffset
1331     Записывает в CurrentMemberReferenceDescriptor->MemberIndex значение static_cast<uint16>(Entry.MemberIndex)
1332     Записывает в CurrentMemberReferenceDescriptor->InnerReferenceIndex значение MAX_uint16
1333     Операция — ++CurrentMemberReferenceDescriptor
1338 Вызывает ensureMsgf(Context.ReferenceCache.ReferenceCount < std::numeric_limits<uint16>::max(), TEXT("Object reference count cannot exceed %u. Building descriptor %s."), std::numeric_limits<uint16>::max(), ToCStr(Descriptor->DebugName))
1339 Записывает в Descriptor->MemberReferenceDescriptors значение MemberReferenceDescriptors
1340 Записывает в Descriptor->ObjectReferenceCount значение static_cast<uint16>(Context.ReferenceCache.ReferenceCount)
```

<a id="sym-1488617"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1343 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionDescriptors(FReplicationStateMemberFunctionDescriptor * MemberFunctionDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

AST · строки 1343–1360

```
1345 Объявляет — FReplicationStateMemberFunctionDescriptor* CurrentMemberFunctionDescriptor = MemberFunctionDescriptors;
1346 Перебор — for (const FMemberFunctionCacheEntry& MemberFunction : Context.MemberFunctionCache)
1348   Записывает в CurrentMemberFunctionDescriptor->Function значение MemberFunction.Function
1349   Записывает в CurrentMemberFunctionDescriptor->Descriptor значение MemberFunction.Descriptor
1351   Вызывает CurrentMemberFunctionDescriptor->Descriptor->AddRef()
1352   Операция — ++CurrentMemberFunctionDescriptor
1354   Вызывает UE_LOG_DESCRIPTORBUILDER(Verbose, TEXT("FPropertyReplicationStateDescriptorBuilder::BuildMemberFunctionDescriptors AddingFunction %s"), ToCStr(MemberFunction.Function->GetName()))
1357 Вызывает ensureMsgf(Context.MemberFunctionCache.Num() <= std::numeric_limits<uint16>::max(), TEXT("Function count cannot exceed %u. Building descriptor %s."), std::numeric_limits<uint16>::max(), ToCStr(Descriptor->DebugName))
1358 Записывает в Descriptor->FunctionCount значение static_cast<uint16>(Context.MemberFunctionCache.Num())
1359 Записывает в Descriptor->MemberFunctionDescriptors значение MemberFunctionDescriptors
```

<a id="sym-1488618"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberProperties

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1362 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberProperties(const FProperty ** MemberProperties,FReplicationStateDescriptor * Descriptor) const
```

AST · строки 1362–1374

```
1364 Объявляет — const FProperty** CurrentMemberProperty = MemberProperties;
1365 Перебор — for (const FMemberProperty& Info : Members)
1367   Записывает в *CurrentMemberProperty значение Info.Property
1369   Операция — ++CurrentMemberProperty
1373 Записывает в Descriptor->MemberProperties значение MemberProperties
```

<a id="sym-1488619"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberPropertyDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1376 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberPropertyDescriptors(FReplicationStateMemberPropertyDescriptor * MemberPropertyDescriptors,FReplicationStateDescriptor * Descriptor) const
```

AST · строки 1376–1394

```
1378 Объявляет — FReplicationStateMemberPropertyDescriptor* CurrentMemberPropertyDescriptor = MemberPropertyDescriptors;
1380 Объявляет — const FProperty* LastProperty = nullptr;
1381 Объявляет — uint16 ArrayIndex = 0;
1382 Перебор — for (const FMemberProperty& Info : Members)
1384   Записывает в ArrayIndex значение (LastProperty && Info.Property == LastProperty ? uint16(ArrayIndex + 1) : uint16(0))
1385   Записывает в LastProperty значение Info.Property
1387   Записывает в CurrentMemberPropertyDescriptor->RepNotifyFunction значение Info.PropertyRepNotifyFunction
1388   Записывает в CurrentMemberPropertyDescriptor->ArrayIndex значение ArrayIndex
1389   Операция — ++CurrentMemberPropertyDescriptor
1393 Записывает в Descriptor->MemberPropertyDescriptors значение MemberPropertyDescriptors
```

<a id="sym-1488620"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberLifetimeConditionDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1396 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberLifetimeConditionDescriptors(FReplicationStateMemberLifetimeConditionDescriptor * MemberLifetimeConditionDescriptors,FReplicationStateDescriptor * Descriptor) const
```

AST · строки 1396–1406

```
1398 Объявляет — FReplicationStateMemberLifetimeConditionDescriptor* CurrentMemberLifetimeConditionDescriptors = MemberLifetimeConditionDescriptors;
1399 Перебор — for (const FMemberProperty& Info : Members)
1401   Записывает в CurrentMemberLifetimeConditionDescriptors->Condition значение static_cast<int8>(Info.ReplicationCondition)
1402   Операция — ++CurrentMemberLifetimeConditionDescriptors
1405 Записывает в Descriptor->MemberLifetimeConditionDescriptors значение MemberLifetimeConditionDescriptors
```

<a id="sym-1488621"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberRepIndexToMemberDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1408 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberRepIndexToMemberDescriptors(FReplicationStateMemberRepIndexToMemberIndexDescriptor * MemberRepIndexToMemberIndexDescriptors,FReplicationStateDescriptor * Descriptor) const
```

AST · строки 1408–1434

```
1410 Объявляет — const uint32 RepIndexCount = GetRepIndexCount(MakeConstArrayView(Members));
1414 Операция — static_assert(FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry == 65535U, "");
1415 Вызывает FPlatformMemory::Memset(MemberRepIndexToMemberIndexDescriptors, 0xFF, RepIndexCount*sizeof(FReplicationStateMemberRepIndexToMemberIndexDescriptor))
1418 Объявляет — const FProperty* LastProperty = nullptr;
1419 Объявляет — uint16 ArrayIndex = 0;
1420 Перебор — for (const FMemberProperty& Info : Members)
1422   Записывает в ArrayIndex значение (LastProperty && Info.Property == LastProperty ? uint16(ArrayIndex + 1) : uint16(0))
1423   Записывает в LastProperty значение Info.Property
1424   Вызывает CA_ASSUME(Info.Property != nullptr)
1426   Объявляет — const SIZE_T MemberIndex = &Info - Members.GetData();
1427   Объявляет — const uint16 RepIndex = Info.Property->RepIndex + ArrayIndex;
1428   Вызывает checkSlow(RepIndex < RepIndexCount)
1429   Записывает в MemberRepIndexToMemberIndexDescriptors[RepIndex].MemberIndex значение static_cast<uint16>(MemberIndex)
1432 Записывает в Descriptor->MemberRepIndexToMemberIndexDescriptors значение MemberRepIndexToMemberIndexDescriptors
1433 Записывает в Descriptor->RepIndexCount значение static_cast<uint16>(RepIndexCount)
```

<a id="sym-1488622"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDebugDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1436 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberDebugDescriptors(FReplicationStateMemberDebugDescriptor * MemberDebugDescriptors,FReplicationStateDescriptor * Descriptor,const FBuilderContext & Context) const
```

AST · строки 1436–1461

```
1438 Объявляет — FReplicationStateMemberDebugDescriptor* CurrentMemberDebugDescriptor = MemberDebugDescriptors;
1440 Объявляет — TCHAR StringBuffer[FName::StringBufferSize];
1442 Перебор — for (const FMemberProperty& Info : Members)
1444   Если (const FProperty* Property = Info.Property)
1446     Вызывает Property->GetFName().ToString(StringBuffer)
1447     Записывает в CurrentMemberDebugDescriptor->DebugName значение CreatePersistentNetDebugName(StringBuffer)
1449   Иначе
1452     Записывает в CurrentMemberDebugDescriptor->DebugName значение Descriptor->DebugName
1456   Операция — ++CurrentMemberDebugDescriptor
1460 Записывает в Descriptor->MemberDebugDescriptors значение MemberDebugDescriptors
```

<a id="sym-1488623"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddSerializerConfigMemoryBlockToLayout

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1463 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::AddSerializerConfigMemoryBlockToLayout(FMemoryLayoutUtil::FLayout & Layout,FOffsetAndSize & OutOffsetAndSize,const FMemberCache & MemberCache) const
```

AST · строки 1463–1487

```
1465 Объявляет — SIZE_T OffsetOfFirstSerializerWithCustomConfig = ~SIZE_T(0);
1467 Объявляет — FOffsetAndSize DummyConfigOffsetAndSize;
1468 Перебор — for (const FMemberCacheEntry& MemberCacheEntry : MemberCache)
1470   Если (MemberCacheEntry.bUseSerializerDefaultConfig)
1472     Переходит к следующей итерации — continue;
1476   Если (OffsetOfFirstSerializerWithCustomConfig == ~SIZE_T(0))
1478     Записывает в OffsetOfFirstSerializerWithCustomConfig значение Align(Layout.CurrentOffset, MemberCacheEntry.SerializerConfigSizeAndAlignment.Alignment)
1481   Вызывает FMemoryLayoutUtil::AddToLayout(Layout, DummyConfigOffsetAndSize, MemberCacheEntry.SerializerConfigSizeAndAlignment.Size, MemberCacheEntry.SerializerConfigSizeAndAlignment.Alignment, 1)
1485 Записывает в OutOffsetAndSize.Offset значение (OffsetOfFirstSerializerWithCustomConfig == ~SIZE_T(0) ? Layout.CurrentOffset : OffsetOfFirstSerializerWithCustomConfig)
1486 Записывает в OutOffsetAndSize.Size значение Layout.CurrentOffset - OutOffsetAndSize.Offset
```

<a id="sym-1488624"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1489 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildMemberSerializerConfigs(uint8 * SerializerConfigBuffer,FReplicationStateDescriptor * Descriptor,const FMemberCache & MemberCache) const
```

AST · строки 1489–1541

```
1491 Объявляет — const FMemberCacheEntry* MemberCacheEntry = MemberCache.GetData();
1492 Объявляет — FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptor = const_cast<FReplicationStateMemberSerializerDescriptor*>(Descriptor->MemberSerializerDescriptors);
1494 Перебор — for (const FMemberProperty& Member : Members)
1497   Если (MemberCacheEntry->bUseSerializerDefaultConfig)
1499     Вызывает checkf(MemberCacheEntry->Serializer->DefaultConfig != nullptr, TEXT("Expected NetSerializer %s to have a default config for property %s::%s"), MemberCacheEntry->Serializer->Name, *Member.Property->GetOwner<UObject>()->GetFName().ToString(), *Member.Property->GetFName().ToString())
1500     Записывает в MemberSerializerDescriptor->SerializerConfig значение MemberCacheEntry->Serializer->DefaultConfig
1502   Иначе
1504     Записывает в SerializerConfigBuffer значение Align(SerializerConfigBuffer, MemberCacheEntry->SerializerConfigSizeAndAlignment.Alignment)
1507     Если (IsStructNetSerializer(MemberCacheEntry->Serializer))
1509       Объявляет — FStructNetSerializerConfig* SerializerConfig = new (SerializerConfigBuffer) FStructNetSerializerConfig();
1510       Записывает в SerializerConfig->StateDescriptor значение MemberCacheEntry->Descriptor
1511       Записывает в MemberSerializerDescriptor->SerializerConfig значение SerializerConfig
1513     Иначе
1513       Если (IsArrayPropertyNetSerializer(MemberCacheEntry->Serializer))
1515         Объявляет — FArrayPropertyNetSerializerConfig* SerializerConfig = new (SerializerConfigBuffer) FArrayPropertyNetSerializerConfig();
1516         Записывает в SerializerConfig->MaxElementCount значение 65535U
1517         Записывает в SerializerConfig->ElementCountBitCount значение static_cast<uint16>(GetBitsNeeded(SerializerConfig->MaxElementCount))
1518         Записывает в SerializerConfig->Property значение TFieldPath<FArrayProperty>(const_cast<FArrayProperty*>(CastField<FArrayProperty>(Member.Property)))
1519         Записывает в SerializerConfig->StateDescriptor значение MemberCacheEntry->Descriptor
1520         Записывает в MemberSerializerDescriptor->SerializerConfig значение SerializerConfig
1522       Иначе
1522         Если (IsOptionalPropertyNetSerializer(MemberCacheEntry->Serializer))
1524           Объявляет — FOptionalPropertyNetSerializerConfig* SerializerConfig = new (SerializerConfigBuffer) FOptionalPropertyNetSerializerConfig();
1525           Записывает в SerializerConfig->StateDescriptor значение MemberCacheEntry->Descriptor
1526           Записывает в SerializerConfig->Property значение TFieldPath<FOptionalProperty>(const_cast<FOptionalProperty*>(CastField<FOptionalProperty>(Member.Property)))
1527           Записывает в MemberSerializerDescriptor->SerializerConfig значение SerializerConfig
1529         Иначе
1531           Объявляет — const FNetSerializerConfig* SerializerConfig = Member.SerializerInfo->BuildNetSerializerConfig(SerializerConfigBuffer, Member.Property);
1532           Записывает в MemberSerializerDescriptor->SerializerConfig значение SerializerConfig
1535     Обновляет SerializerConfigBuffer операцией += с MemberCacheEntry->SerializerConfigSizeAndAlignment.Size
1538   Операция — ++MemberCacheEntry
1539   Операция — ++MemberSerializerDescriptor
```

<a id="sym-1488625"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupNetRoleNetSerializerConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1544 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupNetRoleNetSerializerConfigs(FReplicationStateDescriptor * Descriptor)
```

AST · строки 1544–1586

```
1546 Объявляет — FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = const_cast<FReplicationStateMemberSerializerDescriptor*>(Descriptor->MemberSerializerDescriptors);
1548 Объявляет — uint32 FirstNetRoleMemberIndex = ~0U;
1549 Объявляет — uint32 SecondNetRoleMemberIndex = ~0U;
1551 Перебор — for (const FReplicationStateMemberSerializerDescriptor& SerializerDescriptor : MakeArrayView(MemberSerializerDescriptors, Descriptor->MemberCount))
1553   Если (SerializerDescriptor.Serializer == &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
1555     Объявляет — const uint32 MemberIndex = static_cast<uint32>(&SerializerDescriptor - MemberSerializerDescriptors);
1556     Если (FirstNetRoleMemberIndex == ~0U)
1558       Записывает в FirstNetRoleMemberIndex значение MemberIndex
1560     Иначе
1562       Записывает в SecondNetRoleMemberIndex значение MemberIndex
1563       Выходит из ближайшего цикла или switch — break;
1568 Если (SecondNetRoleMemberIndex != ~0U)
1570   Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
1571   Объявляет — const int32 InternalOffsetFromFirstToSecondNetRole = MemberDescriptors[SecondNetRoleMemberIndex].InternalMemberOffset - MemberDescriptors[FirstNetRoleMemberIndex].InternalMemberOffset;
1572   Объявляет — const int32 ExternalOffsetFromFirstToSecondNetRole = MemberDescriptors[SecondNetRoleMemberIndex].ExternalMemberOffset - MemberDescriptors[FirstNetRoleMemberIndex].ExternalMemberOffset;
1574   Объявляет — FReplicationStateMemberSerializerDescriptor& FirstSerializerDescriptor = MemberSerializerDescriptors[FirstNetRoleMemberIndex];
1575   Объявляет — FReplicationStateMemberSerializerDescriptor& SecondSerializerDescriptor = MemberSerializerDescriptors[SecondNetRoleMemberIndex];
1577   Объявляет — FNetRoleNetSerializerConfig* FirstConfig = static_cast<FNetRoleNetSerializerConfig*>(const_cast<FNetSerializerConfig*>(FirstSerializerDescriptor.SerializerConfig));
1578   Объявляет — FNetRoleNetSerializerConfig* SecondConfig = static_cast<FNetRoleNetSerializerConfig*>(const_cast<FNetSerializerConfig*>(SecondSerializerDescriptor.SerializerConfig));
1580   Записывает в FirstConfig->RelativeInternalOffsetToOtherRole значение InternalOffsetFromFirstToSecondNetRole
1581   Записывает в FirstConfig->RelativeExternalOffsetToOtherRole значение ExternalOffsetFromFirstToSecondNetRole
1583   Записывает в SecondConfig->RelativeInternalOffsetToOtherRole значение -InternalOffsetFromFirstToSecondNetRole
1584   Записывает в SecondConfig->RelativeExternalOffsetToOtherRole значение -ExternalOffsetFromFirstToSecondNetRole
```

<a id="sym-1488626"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupDescriptorForNativeFastArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1588 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FixupDescriptorForNativeFastArray(FReplicationStateDescriptor * Descriptor) const
```

AST · строки 1588–1593

```
1591 Записывает в const_cast<FReplicationStateMemberDescriptor*>(&Descriptor->MemberDescriptors[0])->ExternalMemberOffset значение 0U
1592 Записывает в Descriptor->ChangeMasksExternalOffset значение static_cast<uint32>(GetFastArrayChangeMaskOffset(Descriptor->MemberProperties[0]))
```

<a id="sym-1488627"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1595 · function

```
EReplicationStateTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::BuildReplicationStateTraits(const FBuilderContext & Context) const
```

AST · строки 1595–1721

```
1597 Объявляет — const EMemberPropertyTraits PropertyTraits = Context.CombinedPropertyTraits;
1598 Объявляет — const EMemberPropertyTraits SharedPropertyTraits = Context.SharedPropertyTraits;
1599 Объявляет — const bool bIsInitState = Context.IsInitState();
1601 Объявляет — EReplicationStateTraits Traits = EReplicationStateTraits::None;
1604 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::HasLifetimeConditionals) && !bIsInitState)
1606   Обновляет Traits операцией |= с EReplicationStateTraits::HasLifetimeConditionals
1609 Если (bIsInitState)
1611   Обновляет Traits операцией |= с EReplicationStateTraits::InitOnly
1615 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::RepNotifyAlways | EMemberPropertyTraits::RepNotifyOnChanged))
1617   Обновляет Traits операцией |= с EReplicationStateTraits::HasRepNotifies
1620   Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::NeedPreviousState))
1622     Обновляет Traits операцией |= с EReplicationStateTraits::KeepPreviousState
1626 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::HasDynamicState))
1628   Обновляет Traits операцией |= с EReplicationStateTraits::HasDynamicState
1631 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::HasObjectReference))
1633   Обновляет Traits операцией |= с EReplicationStateTraits::HasObjectReference
1636 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::HasConnectionSpecificSerialization))
1638   Обновляет Traits операцией |= с EReplicationStateTraits::HasConnectionSpecificSerialization
1641 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::UseSerializerIsEqual))
1643   Обновляет Traits операцией |= с EReplicationStateTraits::UseSerializerIsEqual
1646 Если (EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::HasPushBasedDirtiness))
1648   Обновляет Traits операцией |= с EReplicationStateTraits::HasPushBasedDirtiness
1651   Если (EnumHasAnyFlags(SharedPropertyTraits, EMemberPropertyTraits::HasPushBasedDirtiness))
1653     Обновляет Traits операцией |= с EReplicationStateTraits::HasFullPushBasedDirtiness
1658 Если (Context.BuildParams.DescriptorType == EDescriptorType::Struct)
1660   Если (StructInfo.SerializerType == EStructNetSerializerType::DerivedFromCustom)
1662     Обновляет Traits операцией |= с EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer
1664   Иначе
1664     Если (StructInfo.SerializerType == EStructNetSerializerType::Custom)
1666       Обновляет Traits операцией |= с EReplicationStateTraits::IsStructWithCustomSerializer
1671 Если (Context.BuildParams.bAllMembersAreReplicated)
1673   Объявляет — const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(StructInfo.Struct);
1676   Если (EnumHasAnyFlags(SharedPropertyTraits, EMemberPropertyTraits::IsSourceTriviallyConstructible))
1678     Объявляет — const bool bPropagateSourceIsTrivallyConstructible = !ScriptStruct || ((ScriptStruct->StructFlags & (STRUCT_IsPlainOldData | STRUCT_ZeroConstructor)) != STRUCT_NoFlags);
1679     Если (bPropagateSourceIsTrivallyConstructible)
1681       Обновляет Traits операцией |= с EReplicationStateTraits::IsSourceTriviallyConstructible
1685   Если (EnumHasAnyFlags(SharedPropertyTraits, EMemberPropertyTraits::IsSourceTriviallyDestructible))
1687     Объявляет — const bool bPropagateSourceIsSourceTriviallyDestructible = !ScriptStruct || ((ScriptStruct->StructFlags & (STRUCT_IsPlainOldData | STRUCT_NoDestructor)) != STRUCT_NoFlags);
1688     Если (bPropagateSourceIsSourceTriviallyDestructible)
1690       Обновляет Traits операцией |= с EReplicationStateTraits::IsSourceTriviallyDestructible
1694   Обновляет Traits операцией |= с EReplicationStateTraits::AllMembersAreReplicated
1697 Если (EnumHasAnyFlags(SharedPropertyTraits, EMemberPropertyTraits::IsFastArray) && Members.Num() == 1)
1699   Обновляет Traits операцией |= с EReplicationStateTraits::IsFastArrayReplicationState
1700   Обновляет Traits операцией |= с EnumHasAnyFlags(PropertyTraits, EMemberPropertyTraits::IsNativeFastArray) ? EReplicationStateTraits::IsNativeFastArrayReplicationState : EReplicationStateTraits::None
1706 Если (!bIsInitState && Context.BuildParams.DescriptorType != EDescriptorType::Function && Members.Num() > 0)
1708   Обновляет Traits операцией |= с EReplicationStateTraits::SupportsDeltaCompression
1712 Если (Context.MemberFunctionCache.Num() && Members.Num() == 0)
1714   Обновляет Traits операцией |= с EReplicationStateTraits::HasPushBasedDirtiness
1715   Обновляет Traits операцией |= с EReplicationStateTraits::HasFullPushBasedDirtiness
1718 Обновляет Traits операцией |= с EReplicationStateTraits::NeedsRefCount
1720 Возвращает Traits
```

<a id="sym-1488628"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FinalizeDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1723 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FinalizeDescriptor(FReplicationStateDescriptor * Descriptor,FBuilderContext & Context) const
```

AST · строки 1723–1738

```
1725 Объявляет — const SIZE_T AlignedExternalSize = Align(Context.External.Size, Context.External.Alignment);
1726 Объявляет — const SIZE_T AlignedInternalSize = Align(Context.Internal.Size, Context.Internal.Alignment);
1728 Вызывает checkSlow(Context.External.Alignment < std::numeric_limits<uint16>::max())
1729 Вызывает checkSlow(Context.Internal.Alignment < std::numeric_limits<uint16>::max())
1730 Вызывает checkSlow(AlignedExternalSize < std::numeric_limits<uint32>::max())
1731 Вызывает checkSlow(AlignedInternalSize < std::numeric_limits<uint32>::max())
1733 Записывает в Descriptor->ExternalAlignment значение static_cast<uint16>(Context.External.Alignment)
1734 Записывает в Descriptor->ExternalSize значение static_cast<uint32>(AlignedExternalSize)
1736 Записывает в Descriptor->InternalAlignment значение static_cast<uint16>(Context.Internal.Alignment)
1737 Записывает в Descriptor->InternalSize значение static_cast<uint32>(AlignedInternalSize)
```

<a id="sym-1488629"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::Build

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 1741 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::Build(const FString & StateName,FReplicationStateDescriptorRegistry * DescriptorRegistry,const FBuildParameters & BuildParams)
```

AST с фрагментами · строки 1741–2031

```
1744 Объявляет — const SIZE_T MemberCount = Members.Num();
1745 Объявляет — const SIZE_T FunctionCount = Functions.Num();
1747 Вызывает checkSlow(MemberCount < std::numeric_limits<uint16>::max())
1748 Вызывает checkSlow(FunctionCount < std::numeric_limits<uint16>::max())
1750 Объявляет — FBuilderContext Context;
1751 Записывает в Context.BuildParams значение BuildParams
1752 Вызывает BuildMemberCache(Context, DescriptorRegistry)
1753 Вызывает BuildMemberReferenceCache(Context.ReferenceCache, Context.MemberCache)
1754 Вызывает BuildMemberTagCache(Context.MemberTagCache, Context.MemberCache)
1755 Вызывает BuildMemberFunctionCache(Context, DescriptorRegistry)
1758 Объявляет — const EReplicationStateTraits Traits = BuildReplicationStateTraits(Context);
1761 Операция — struct FReplicationDescriptorLayout { FOffsetAndSize ReplicationStateDescriptorSizeAndOffset; FOffsetAndSize MemberDescriptorSizeAndOffset; FOffsetAndSize MemberChangeMaskDescriptorSizeAndOffset; FOffsetAndSize MemberSerializerDescriptorSizeAndOffset; FOffsetAndSize MemberTraitsDescriptorSizeAndOffset; FOffsetAndSize MemberTagDescriptorSizeAndOffset; FOffsetAndSize MemberReferenceDescriptorSizeAndOffset; FOffsetAndSize MemberFunctionDescriptorSizeAndOffset; FOffsetAndSize MemberPropertiesSizeAndOffset; FOffsetAndSize MemberPropertyDescriptorsSizeAndOffset; FOffsetAndSize MemberLifetimeConditionDescriptorsSizeAndOffset; FOffsetAndSize MemberRepIndexToMemberIndexDescriptorsSizeAndOffset; FOffsetAndSize MemberDebugDescriptorsSizeAndOffset; FOffsetAndSize MemberSerializerConfigSizeAndOffset; }
1778 Объявляет — FReplicationDescriptorLayout LayoutData = {};
1781 Объявляет — FMemoryLayoutUtil::FLayout Layout;
1784 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateDescriptor>(Layout, LayoutData.ReplicationStateDescriptorSizeAndOffset, 1)
1787 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberDescriptor>(Layout, LayoutData.MemberDescriptorSizeAndOffset, MemberCount)
1790 Если (Context.BuildParams.DescriptorType == FPropertyReplicationStateDescriptorBuilder::EDescriptorType::Class)
1792   Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberChangeMaskDescriptor>(Layout, LayoutData.MemberChangeMaskDescriptorSizeAndOffset, MemberCount)
1796 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberSerializerDescriptor>(Layout, LayoutData.MemberSerializerDescriptorSizeAndOffset, MemberCount)
1799 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberTraitsDescriptor>(Layout, LayoutData.MemberTraitsDescriptorSizeAndOffset, MemberCount)
1802 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberTagDescriptor>(Layout, LayoutData.MemberTagDescriptorSizeAndOffset, Context.MemberTagCache.TagCount)
1805 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberReferenceDescriptor>(Layout, LayoutData.MemberReferenceDescriptorSizeAndOffset, Context.ReferenceCache.ReferenceCount)
1808 Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberFunctionDescriptor>(Layout, LayoutData.MemberFunctionDescriptorSizeAndOffset, FunctionCount)
1811 Если (Context.bGeneratePropertyDescriptors)
1813   Вызывает FMemoryLayoutUtil::AddToLayout<FProperty*>(Layout, LayoutData.MemberPropertiesSizeAndOffset, MemberCount)
1816   Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberPropertyDescriptor>(Layout, LayoutData.MemberPropertyDescriptorsSizeAndOffset, MemberCount)
1820 Если (EnumHasAnyFlags(Traits, EReplicationStateTraits::HasLifetimeConditionals))
1822   Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberLifetimeConditionDescriptor>(Layout, LayoutData.MemberLifetimeConditionDescriptorsSizeAndOffset, MemberCount)
1826 Если (Context.BuildParams.DescriptorType == EDescriptorType::Class || Context.BuildParams.DescriptorType == EDescriptorType::SingleProperty)
1828   Если (Members.Num() > 0)
1830     Объявляет — const uint32 RepIndexCount = GetRepIndexCount(MakeConstArrayView(Members));
1831     Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberRepIndexToMemberIndexDescriptor>(Layout, LayoutData.MemberRepIndexToMemberIndexDescriptorsSizeAndOffset, RepIndexCount)
1836 Если (1)
1838   Вызывает FMemoryLayoutUtil::AddToLayout<FReplicationStateMemberDebugDescriptor>(Layout, LayoutData.MemberDebugDescriptorsSizeAndOffset, MemberCount)
1842 Вызывает AddSerializerConfigMemoryBlockToLayout(Layout, LayoutData.MemberSerializerConfigSizeAndOffset, Context.MemberCache)
1845 Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(Layout.CurrentOffset, static_cast<uint32>(Layout.MaxAlignment));
1847 Если (Buffer)
1849   Вызывает FMemory::Memzero(Buffer, Layout.CurrentOffset)
1851   Объявляет — FReplicationStateDescriptor* Descriptor = new (Buffer + LayoutData.ReplicationStateDescriptorSizeAndOffset.Offset) FReplicationStateDescriptor;
1853   Вызывает check((void*)Descriptor == (void*)Buffer)
1856   Записывает в Descriptor->DebugName значение CreatePersistentNetDebugName(StateName.GetCharArray().GetData())
1859   Записывает в Descriptor->Traits значение Traits
1862   Если (Context.BuildParams.DescriptorType == FPropertyReplicationStateDescriptorBuilder::EDescriptorType::Class)
1865     Вызывает BuildReplicationStateInternal(Descriptor, Context)
1868     Вызывает BuildMemberChangeMaskDescriptors(reinterpret_cast<FReplicationStateMemberChangeMaskDescriptor*>(Buffer + LayoutData.MemberChangeMaskDescriptorSizeAndOffset.Offset), Descriptor, Context)
1874   Объявляет — FReplicationStateMemberDescriptor* MemberDescriptor = nullptr;
1875   Если (LayoutData.MemberDescriptorSizeAndOffset.Size > 0)
1877     Записывает в MemberDescriptor значение reinterpret_cast<FReplicationStateMemberDescriptor*>(Buffer + LayoutData.MemberDescriptorSizeAndOffset.Offset)
1880   Если ((Context.BuildParams.DescriptorType == EDescriptorType::Struct) || (Context.BuildParams.DescriptorType == EDescriptorType::Function))
1882     Вызывает BuildMemberDescriptorsForStruct(MemberDescriptor, Descriptor, Context)
1884   Иначе
1886     Вызывает BuildMemberDescriptors(MemberDescriptor, Descriptor, Context)
1891   Если (LayoutData.MemberSerializerDescriptorSizeAndOffset.Size > 0)
1893     Вызывает BuildMemberSerializerDescriptors(reinterpret_cast<FReplicationStateMemberSerializerDescriptor*>(Buffer + LayoutData.MemberSerializerDescriptorSizeAndOffset.Offset), Descriptor)
1897   Если (LayoutData.MemberTraitsDescriptorSizeAndOffset.Size > 0)
1899     Вызывает BuildMemberTraitsDescriptors(reinterpret_cast<FReplicationStateMemberTraitsDescriptor*>(Buffer + LayoutData.MemberTraitsDescriptorSizeAndOffset.Offset), Descriptor, Context)
1903   Если (LayoutData.MemberTagDescriptorSizeAndOffset.Size > 0)
1905     Вызывает BuildMemberTagDescriptors(reinterpret_cast<FReplicationStateMemberTagDescriptor*>(Buffer + LayoutData.MemberTagDescriptorSizeAndOffset.Offset), Descriptor, Context)
1909   Если (LayoutData.MemberReferenceDescriptorSizeAndOffset.Size > 0)
1911     Вызывает BuildMemberReferenceDescriptors(reinterpret_cast<FReplicationStateMemberReferenceDescriptor*>(Buffer + LayoutData.MemberReferenceDescriptorSizeAndOffset.Offset), Descriptor, Context)
1914   Если (LayoutData.MemberFunctionDescriptorSizeAndOffset.Size > 0)
1916     Вызывает BuildMemberFunctionDescriptors(reinterpret_cast<FReplicationStateMemberFunctionDescriptor*>(Buffer + LayoutData.MemberFunctionDescriptorSizeAndOffset.Offset), Descriptor, Context)
1920   Если (LayoutData.MemberPropertiesSizeAndOffset.Size > 0)
1922     Вызывает BuildMemberProperties(reinterpret_cast<const FProperty**>(Buffer + LayoutData.MemberPropertiesSizeAndOffset.Offset), Descriptor)
1926   Если (LayoutData.MemberPropertyDescriptorsSizeAndOffset.Size > 0)
1928     Вызывает BuildMemberPropertyDescriptors(reinterpret_cast<FReplicationStateMemberPropertyDescriptor*>(Buffer + LayoutData.MemberPropertyDescriptorsSizeAndOffset.Offset), Descriptor)
1932   Если (LayoutData.MemberLifetimeConditionDescriptorsSizeAndOffset.Size > 0)
1934     Вызывает BuildMemberLifetimeConditionDescriptors(reinterpret_cast<FReplicationStateMemberLifetimeConditionDescriptor*>(Buffer + LayoutData.MemberLifetimeConditionDescriptorsSizeAndOffset.Offset), Descriptor)
1938   Если (LayoutData.MemberRepIndexToMemberIndexDescriptorsSizeAndOffset.Size > 0)
1940     Вызывает BuildMemberRepIndexToMemberDescriptors(reinterpret_cast<FReplicationStateMemberRepIndexToMemberIndexDescriptor*>(Buffer + LayoutData.MemberRepIndexToMemberIndexDescriptorsSizeAndOffset.Offset), Descriptor)
1944   Если (BuildParams.DescriptorType == EDescriptorType::Struct)
1946     Если (StructInfo.SerializerType == EStructNetSerializerType::DerivedFromCustom)
1948       Объявляет — const UScriptStruct* BaseStruct = Cast<const UScriptStruct>(FPropertyReplicationStateDescriptorBuilder::FindSuperStructWithCustomSerializer(StructInfo.Struct));
1949       Вызывает ensure(BaseStruct != nullptr)
1950       Записывает в Descriptor->BaseStruct значение BaseStruct
1952     Иначе
1954       Записывает в Descriptor->BaseStruct значение Cast<const UScriptStruct>(StructInfo.Struct)
1955       Вызывает ensure(Descriptor->BaseStruct)
1959   Если (LayoutData.MemberDebugDescriptorsSizeAndOffset.Size > 0)
1961     Вызывает BuildMemberDebugDescriptors(reinterpret_cast<FReplicationStateMemberDebugDescriptor*>(Buffer + LayoutData.MemberDebugDescriptorsSizeAndOffset.Offset), Descriptor, Context)
1966   Вызывает BuildMemberSerializerConfigs(Buffer + LayoutData.MemberSerializerConfigSizeAndOffset.Offset, Descriptor, Context.MemberCache)
1968   Если (Context.BuildParams.DescriptorType == EDescriptorType::Class)
1970     Вызывает FixupNetRoleNetSerializerConfigs(Descriptor)
1974   Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsNativeFastArrayReplicationState))
1976     Вызывает FixupDescriptorForNativeFastArray(Descriptor)
1980   Вызывает FinalizeDescriptor(Descriptor, Context)
1983   Записывает в Descriptor->ConstructReplicationState значение ConstructPropertyReplicationState
1984   Записывает в Descriptor->DestructReplicationState значение DestructPropertyReplicationState
1986   Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsFastArrayReplicationState) || (Descriptor->MemberCount == 1 && Members[0].CreateAndRegisterReplicationFragmentFunction))
1988     Записывает в Descriptor->CreateAndRegisterReplicationFragmentFunction значение Members[0].CreateAndRegisterReplicationFragmentFunction
1992   Объявляет — uint64 Seed = 0;
1993   Объявляет — const uint32 PathLen(BuildParams.PathName ? BuildParams.PathName->Len() : 0);
1994   Если (PathLen)
1996     Записывает в Seed значение CityHash64((const char*)BuildParams.PathName->GetData(), PathLen * sizeof(FStringBuilderBase::ElementType))
1998   Объявляет — FString UpperCaseNameForHash(StateName);
2000   Вызывает UpperCaseNameForHash.Appendf(TEXT("%u%u%u"), Descriptor->MemberCount, Descriptor->FunctionCount, Descriptor->ChangeMaskBitCount)
2001   Вызывает UpperCaseNameForHash.ToUpperInline()
2002   Записывает в Descriptor->DescriptorIdentifier.Value значение CityHash64WithSeed((const char*)UpperCaseNameForHash.GetCharArray().GetData(), sizeof(TCHAR) * UpperCaseNameForHash.GetCharArray().Num(), Seed)
2004   Вызывает UE_LOG_DESCRIPTORBUILDER(Verbose, TEXT("Generated identifier(0x%" UINT64_x_FMT ") From %s:%s"), Descriptor->DescriptorIdentifier.Value, *WriteToString<128>(PathLen ? BuildParams.PathName->ToView() : TEXTVIEW("")), *StateName)
2006   Если (Descriptor->InternalSize && BuildParams.DefaultStateSourceData)
2009     Вызывает AllocateAndInitializeDefaultInternalStateBuffer(BuildParams.DefaultStateSourceData, Descriptor, BuildParams.ReplicationSystem, Descriptor->DefaultStateBuffer)
2011     Объявляет — uint64 DefaultStateHash = uint64(0);
2012     Если (CalculateDefaultStateChecksum(Descriptor, BuildParams.ReplicationSystem, Descriptor->DefaultStateBuffer, DefaultStateHash))
2015       Записывает в Descriptor->DescriptorIdentifier.DefaultStateHash значение DefaultStateHash
2016       Вызывает UE_LOG_DESCRIPTORBUILDER(Verbose, TEXT("DefaultStateHash for identifier (0x%" UINT64_x_FMT ") is 0x%" UINT64_x_FMT), Descriptor->DescriptorIdentifier.Value, Descriptor->DescriptorIdentifier.DefaultStateHash)
2020   Если (Context.BuildParams.bShouldValidateIsFullyPushModel)
2022     Вызывает ValidateIsFullyPushModelClassDescriptor(Context, Descriptor)
2025   Возвращает TRefCountPtr<const FReplicationStateDescriptor>(Descriptor)
2027 Иначе
2029   Возвращает TRefCountPtr<const FReplicationStateDescriptor>(nullptr)
```

<a id="sym-1488630"></a>

## UE::Net::Private::TConditionPairIsSorted

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2035 · function

```
bool UE::Net::Private::TConditionPairIsSorted(const ConditionPair (& Array)[Size])
```

AST · строки 2035–2051

```
2037 Если (Size == 0)
2039   Возвращает true
2042 Цикл — for (SIZE_T It = 0, EndIt = Size - 1; It < EndIt; ++It)
2044   Если (Array[It].Condition >= Array[It + 1].Condition)
2046     Возвращает false
2050 Возвращает true
```

<a id="sym-1488631"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetConnectionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2054 · function

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetConnectionFilterTrait(ELifetimeCondition Condition)
```

AST · строки 2054–2091

```
2056 Объявляет — EMemberPropertyTraits Traits = EMemberPropertyTraits::None;
2058 Операция — struct FConditionPair { ELifetimeCondition Condition; EMemberPropertyTraits PropertyTrait; }
2064 Объявляет — constexpr FConditionPair ConditionPairs[] = { {COND_OwnerOnly, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_SkipOwner, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_SimulatedOnly, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_AutonomousOnly, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_SimulatedOrPhysics, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_InitialOrOwner, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_Custom, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_ReplayOrOwner, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_ReplayOnly, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_SimulatedOnlyNoReplay, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_SimulatedOrPhysicsNoReplay, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_SkipReplay, EMemberPropertyTraits::HasLifetimeConditionals}, {COND_Dynamic, EMemberPropertyTraits::HasLifetimeConditionals}, };
2081 Операция — static_assert(TConditionPairIsSorted<>(ConditionPairs), "ConditionPairs order needs to be updated.");
2083 Объявляет — const SIZE_T ConditionPairIndex = Algo::BinarySearchBy(ConditionPairs, Condition, [](const FConditionPair& Pair) { return Pair.Condition; });
2085 Если (ConditionPairIndex < UE_ARRAY_COUNT(ConditionPairs))
2087   Обновляет Traits операцией |= с ConditionPairs[ConditionPairIndex].PropertyTrait
2090 Возвращает Traits
```

<a id="sym-1488632"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetConnectionFilterTrait::__anonc00a8e400202

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2083 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetConnectionFilterTrait::__anonc00a8e400202(const FConditionPair& Pair)
```

Лямбда AST · строки 2083–2083

```
2083 Захват лямбды — []
2083 Возвращает Pair.Condition
```

<a id="sym-1488633"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetInitOnlyTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2093 · function

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetInitOnlyTrait(ELifetimeCondition Condition)
```

AST · строки 2093–2098

```
2095 Объявляет — bool bResult = Condition == COND_InitialOnly;
2097 Возвращает bResult ? EMemberPropertyTraits::InitOnly : EMemberPropertyTraits::None
```

<a id="sym-1488634"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetHasObjectReferenceTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2100 · function

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetHasObjectReferenceTraits(const FNetSerializer * NetSerializer)
```

AST · строки 2100–2107

```
2102 Объявляет — EMemberPropertyTraits Traits = EMemberPropertyTraits::None;
2103 Обновляет Traits операцией |= с EnumHasAnyFlags(NetSerializer->Traits, ENetSerializerTraits::HasCustomNetReference) ? (EMemberPropertyTraits::HasObjectReference | EMemberPropertyTraits::HasCustomObjectReference) : EMemberPropertyTraits::None
2104 Обновляет Traits операцией |= с IsObjectReferenceNetSerializer(NetSerializer) ? EMemberPropertyTraits::HasObjectReference : EMemberPropertyTraits::None
2106 Возвращает Traits
```

<a id="sym-1488635"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetIrisPropertyTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2109 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetIrisPropertyTraits(FMemberProperty & OutMemberProperty,const FProperty * Property,const TArray<FLifetimeProperty> * LifeTimeProperties,UClass * ObjectClass)
```

AST с фрагментами · строки 2109–2150

```
2111 Объявляет — EMemberPropertyTraits Traits = EMemberPropertyTraits::None;
2113 Объявляет — const uint16 RepIndex = Property->RepIndex;
2116 Объявляет — const FLifetimeProperty* Data = LifeTimeProperties ? &(*LifeTimeProperties)[RepIndex] : nullptr;
2118 Объявляет — const UFunction* PropertyRepNotifyFunction = nullptr;
2119 Объявляет — CreateAndRegisterReplicationFragmentFunc CreateAndRegisterReplicationFragmentFunction = nullptr;
2121 Обновляет Traits операцией |= с ((Property->PropertyFlags & (CPF_NoDestructor | CPF_IsPlainOldData)) != 0 ? EMemberPropertyTraits::IsSourceTriviallyDestructible : EMemberPropertyTraits::None)
2122 Обновляет Traits операцией |= с ((Property->PropertyFlags & (CPF_ZeroConstructor | CPF_IsPlainOldData)) != 0 ? EMemberPropertyTraits::IsSourceTriviallyConstructible : EMemberPropertyTraits::None)
2123 Обновляет Traits операцией |= с (Property->IsA(FArrayProperty::StaticClass()) ? EMemberPropertyTraits::IsTArray : EMemberPropertyTraits::None)
2125 Если (Data)
2127   Обновляет Traits операцией |= с GetConnectionFilterTrait(Data->Condition)
2128   Обновляет Traits операцией |= с GetInitOnlyTrait(Data->Condition)
2129   Обновляет Traits операцией |= с (Data->bIsPushBased ? EMemberPropertyTraits::HasPushBasedDirtiness : EMemberPropertyTraits::None)
2131   Если (Property->RepNotifyFunc.IsNone() == false)
2133     Записывает в PropertyRepNotifyFunction значение ObjectClass->FindFunctionByName(Property->RepNotifyFunc)
2135     Обновляет Traits операцией |= с Data->RepNotifyCondition == ELifetimeRepNotifyCondition::REPNOTIFY_OnChanged ? EMemberPropertyTraits::RepNotifyOnChanged : EMemberPropertyTraits::None
2136     Обновляет Traits операцией |= с Data->RepNotifyCondition == ELifetimeRepNotifyCondition::REPNOTIFY_Always ? EMemberPropertyTraits::RepNotifyAlways : EMemberPropertyTraits::None
2137     Обновляет Traits операцией |= с PropertyRepNotifyFunction->NumParms > 0 ? EMemberPropertyTraits::NeedPreviousState : EMemberPropertyTraits::None
2140     Вызывает check(PropertyRepNotifyFunction->NumParms < 2)
2143   Записывает в CreateAndRegisterReplicationFragmentFunction значение Data->CreateAndRegisterReplicationFragmentFunction
2146 Записывает в OutMemberProperty.PropertyRepNotifyFunction значение PropertyRepNotifyFunction
2147 Записывает в OutMemberProperty.Traits значение Traits
2148 Записывает в OutMemberProperty.ReplicationCondition значение (Data ? Data->Condition : COND_None)
2149 Записывает в OutMemberProperty.CreateAndRegisterReplicationFragmentFunction значение CreateAndRegisterReplicationFragmentFunction
```

<a id="sym-1488636"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetSerializerTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2152 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetSerializerTraits(FMemberProperty & OutMemberProperty,const FProperty * Property,const FPropertyNetSerializerInfo * NetSerializerInfo,bool bAllowFastArrayWithExtraProperties)
```

AST · строки 2152–2167

```
2154 Объявляет — const FNetSerializer* NetSerializer = NetSerializerInfo->GetNetSerializer(Property);
2156 Обновляет OutMemberProperty.Traits операцией |= с GetHasObjectReferenceTraits(NetSerializer)
2157 Обновляет OutMemberProperty.Traits операцией |= с EnumHasAnyFlags(NetSerializer->Traits, ENetSerializerTraits::HasDynamicState) ? EMemberPropertyTraits::HasDynamicState : EMemberPropertyTraits::None
2158 Обновляет OutMemberProperty.Traits операцией |= с EnumHasAnyFlags(NetSerializer->Traits, ENetSerializerTraits::HasConnectionSpecificSerialization) ? EMemberPropertyTraits::HasConnectionSpecificSerialization : EMemberPropertyTraits::None
2159 Обновляет OutMemberProperty.Traits операцией |= с EnumHasAnyFlags(NetSerializer->Traits, ENetSerializerTraits::UseSerializerIsEqual) ? EMemberPropertyTraits::UseSerializerIsEqual : EMemberPropertyTraits::None
2160 Обновляет OutMemberProperty.Traits операцией |= с GetFastArrayPropertyTraits(NetSerializer, Property, bAllowFastArrayWithExtraProperties)
2163 Если (NetSerializer == &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
2165   Записывает в OutMemberProperty.ChangeMaskGroupName значение ReplicationStateDescriptorBuilder_NAME_RoleGroup
```

<a id="sym-1488637"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2169 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(FMemberProperty & OutMemberProperty,const FProperty * Property,const FIsSupportedPropertyParams & Parameters)
```

AST · строки 2169–2208

```
2172 Объявляет — const FPropertyNetSerializerInfo* NetSerializerInfo = FPropertyNetSerializerInfoRegistry::FindSerializerInfo(Property);
2173 Если (!NetSerializerInfo)
2175   Возвращает false
2179 Записывает в OutMemberProperty.Property значение Property
2180 Записывает в OutMemberProperty.SerializerInfo значение NetSerializerInfo
2181 Записывает в OutMemberProperty.ChangeMaskBits значение 1u
2182 Записывает в OutMemberProperty.ExternalSizeAndAlignment значение { 0, 0 }
2185 Вызывает GetIrisPropertyTraits(OutMemberProperty, Property, Parameters.LifeTimeProperties, Parameters.InObjectClass)
2186 Вызывает GetSerializerTraits(OutMemberProperty, Property, NetSerializerInfo, Parameters.bAllowFastArrayWithExtraReplicatedProperties)
2189 Если (EnumHasAnyFlags(OutMemberProperty.Traits, EMemberPropertyTraits::IsFastArray))
2191   Записывает в OutMemberProperty.ChangeMaskBits значение 1U + FIrisFastArraySerializer::IrisFastArrayChangeMaskBits
2193 Иначе
2193   Если (EnumHasAnyFlags(OutMemberProperty.Traits, EMemberPropertyTraits::IsTArray))
2195     Если (bIrisUseChangeMaskForTArray)
2197       Записывает в OutMemberProperty.ChangeMaskBits значение 1U + FPropertyReplicationState::TArrayElementChangeMaskBits
2202 Если (!OutMemberProperty.CreateAndRegisterReplicationFragmentFunction)
2204   Записывает в OutMemberProperty.CreateAndRegisterReplicationFragmentFunction значение NetSerializerInfo->GetCreateAndRegisterReplicationFragmentFunction()
2207 Возвращает true
```

<a id="sym-1488638"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FindSuperStructWithCustomSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2210 · function

```
const UStruct * UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::FindSuperStructWithCustomSerializer(const UStruct * Struct)
```

AST · строки 2210–2221

```
2212 Цикл — for (const UStruct* SuperStruct = Struct->GetSuperStruct(); SuperStruct != nullptr; SuperStruct = SuperStruct->GetSuperStruct())
2214   Если (const FPropertyNetSerializerInfo* NetSerializerInfo = FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo(SuperStruct->GetFName()))
2216     Возвращает SuperStruct
2220 Возвращает nullptr
```

<a id="sym-1488639"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedStructWithCustomSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2223 · function

```
EStructNetSerializerType UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsSupportedStructWithCustomSerializer(FMemberProperty & OutMemberProperty,const UStruct * InStruct)
```

AST · строки 2223–2264

```
2226 Объявляет — EStructNetSerializerType SerializerType = EStructNetSerializerType::Struct;
2227 Объявляет — const FPropertyNetSerializerInfo* NetSerializerInfo = FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo(InStruct->GetFName());
2228 Если (NetSerializerInfo)
2230   Записывает в SerializerType значение EStructNetSerializerType::Custom
2232 Иначе
2235   Цикл — for (const UStruct* SuperStruct = InStruct->GetSuperStruct(); SuperStruct != nullptr; SuperStruct = SuperStruct->GetSuperStruct())
2237     Записывает в NetSerializerInfo значение FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo(SuperStruct->GetFName())
2238     Если (NetSerializerInfo != nullptr)
2240       Записывает в SerializerType значение EStructNetSerializerType::DerivedFromCustom
2241       Выходит из ближайшего цикла или switch — break;
2246 Если (!NetSerializerInfo)
2248   Возвращает EStructNetSerializerType::Struct
2251 Записывает в OutMemberProperty.Property значение nullptr
2252 Записывает в OutMemberProperty.SerializerInfo значение NetSerializerInfo
2253 Записывает в OutMemberProperty.ChangeMaskBits значение 1U
2254 Записывает в OutMemberProperty.ExternalSizeAndAlignment значение { (SIZE_T)InStruct->GetStructureSize(), (SIZE_T)InStruct->GetMinAlignment() }
2255 Записывает в OutMemberProperty.ReplicationCondition значение ELifetimeCondition::COND_None
2256 Записывает в OutMemberProperty.PropertyRepNotifyFunction значение nullptr
2257 Записывает в OutMemberProperty.CreateAndRegisterReplicationFragmentFunction значение NetSerializerInfo->GetCreateAndRegisterReplicationFragmentFunction()
2260 Записывает в OutMemberProperty.Traits значение EMemberPropertyTraits::None
2261 Вызывает GetSerializerTraits(OutMemberProperty, nullptr, NetSerializerInfo)
2263 Возвращает SerializerType
```

<a id="sym-1488640"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsStructWithCustomSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2266 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::IsStructWithCustomSerializer(const UStruct * InStruct)
```

AST · строки 2266–2277

```
2269 Если (FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo(InStruct->GetFName()))
2271   Возвращает true
2275 Объявляет — const UStruct* Super = InStruct->GetSuperStruct();
2276 Возвращает Super ? IsStructWithCustomSerializer(Super) : false
```

<a id="sym-1488641"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2280 · function

```
bool UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer(FName StructName)
```

AST · строки 2280–2291

```
2282 Если (bUseSupportsStructNetSerializerList)
2284   Объявляет — const UReplicationStateDescriptorConfig* ReplicationStateDescriptorConfig = GetDefault<UReplicationStateDescriptorConfig>();
2285   Если (const FSupportsStructNetSerializerConfig* StructNetSerializerConfig = ReplicationStateDescriptorConfig->GetSupportsStructNetSerializerList().FindByPredicate([StructName](const FSupportsStructNetSerializerConfig& Item) { return Item.StructName == StructName; } ))
2287     Возвращает StructNetSerializerConfig->bCanUseStructNetSerializer
2290 Возвращает false
```

<a id="sym-1488642"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer::__anonc00a8e400302

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2285 · function

```
UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer::__anonc00a8e400302(const FSupportsStructNetSerializerConfig& Item)
```

Лямбда AST · строки 2285–2285

```
2285 Захват лямбды — [StructName]
2285 Возвращает Item.StructName == StructName
```

<a id="sym-1488643"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepTagFromProperty

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2294 · function

```
FRepTag UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepTagFromProperty(const FMemberCacheEntry & MemberCacheEntry,const FMemberProperty & MemberProperty)
```

AST с фрагментами · строки 2294–2338

```
2296 Объявляет — const FProperty* Property = MemberProperty.Property;
2297 Объявляет — const FName PropertyName = Property ? Property->GetFName() : FName();
2298 Если (PropertyName == NAME_Role || PropertyName == NAME_RemoteRole)
2300   Если (MemberCacheEntry.Serializer == &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
2302     Возвращает PropertyName == NAME_Role ? RepTag_NetRole : RepTag_NetRemoteRole
2305 Иначе
2305   Если (Property && PropertyName == ReplicationStateDescriptorBuilder_NAME_NetCullDistanceSquared)
2307     Объявляет — const FFieldClass* Class = Property->GetClass();
2308     Если (Class->GetFName() == NAME_FloatProperty)
2310       Возвращает RepTag_CullDistanceSqr
2312     Иначе
2314       Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("Found NetCullDistanceSquared property that is of type %s instead of a float. This prevents the property from being accessed by networking systems."), ToCStr(Class->GetFName().ToString()))
2319 Ветка препроцессора — #if UE_NET_TEST_FAKE_REP_TAGS
2320   Операция — else { static const FName ReplicationStateDescriptorBuilder_NAME_WorldLocation("WorldLocation")
2323   Если (PropertyName == ReplicationStateDescriptorBuilder_NAME_WorldLocation)
2325     Возвращает RepTag_WorldLocation
2328   Объявляет — ANSICHAR PropertyNameString[NAME_SIZE];
2329   Вызывает PropertyName.GetPlainANSIString(PropertyNameString)
2330   Если (0 == FCStringAnsi::Strncmp(PropertyNameString, "NetTest_", 8))
2332     Возвращает MakeRepTag(PropertyNameString)
2334   Фрагмент с неоднозначным синтаксисом — }
2337 Возвращает GetInvalidRepTag()
```

<a id="sym-1488644"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepIndexCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2340 · function

```
uint32 UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetRepIndexCount(const TConstArrayView<FMemberProperty> & Members)
```

AST · строки 2340–2357

```
2342 Объявляет — uint16 MaxRepIndex = 0;
2344 Объявляет — const FProperty* LastProperty = nullptr;
2345 Объявляет — uint16 ArrayIndex = 0;
2346 Перебор — for (const FMemberProperty& Member : Members)
2348   Записывает в ArrayIndex значение (LastProperty && Member.Property == LastProperty ? uint16(ArrayIndex + 1) : uint16(0))
2349   Записывает в LastProperty значение Member.Property
2350   Вызывает CA_ASSUME(Member.Property != nullptr)
2351   Записывает в MaxRepIndex значение FPlatformMath::Max(MaxRepIndex, static_cast<uint16>(Member.Property->RepIndex + ArrayIndex))
2355 Объявляет — const uint32 RepIndexCount = static_cast<uint32>(MaxRepIndex) + 1U;
2356 Возвращает RepIndexCount
```

<a id="sym-1488645"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetPropertyPathName

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2359 · function

```
void UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetPropertyPathName(const FProperty * Property,FString & PathName)
```

AST · строки 2359–2394

```
2361 Объявляет — constexpr uint32 MaxHierarchyDepth = 64;
2362 Объявляет — FFieldVariant PropertyChain[MaxHierarchyDepth];
2364 Объявляет — const UClass* Class = UClass::StaticClass();
2365 Объявляет — const UClass* Struct = UStruct::StaticClass();
2367 Объявляет — uint32 PropertyChainIndex = MaxHierarchyDepth;
2368 Цикл — for (FFieldVariant Object = Property; Object.IsValid(); Object = Object.GetOwnerVariant())
2370   Если (!ensureMsgf(PropertyChainIndex > 0, TEXT("Property hieararchy depth exceeds %u"), MaxHierarchyDepth))
2372     Выходит из ближайшего цикла или switch — break;
2374   Записывает в PropertyChain[--PropertyChainIndex] значение Object
2375   Если (Object.IsA(Class) || Object.IsA(Struct))
2377     Выходит из ближайшего цикла или switch — break;
2381 Вызывает PathName.Empty(512)
2382 Цикл — for (; PropertyChainIndex < MaxHierarchyDepth; ++PropertyChainIndex)
2384   Объявляет — const FFieldVariant& FieldVariant = PropertyChain[PropertyChainIndex];
2385   Если (const UObject* Object = FieldVariant.ToUObject())
2387     Вызывает PathName.Append(Object->GetName()).AppendChar(TEXT('.'))
2389   Иначе
2389     Если (const FField* Field = FieldVariant.ToField())
2391       Вызывает PathName.Append(Field->GetName()).Append((PropertyChainIndex == MaxHierarchyDepth - 1U) ? TEXT("") : TEXT("."))
```

<a id="sym-1488646"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayChangeMaskOffset

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2396 · function

```
SIZE_T UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayChangeMaskOffset(const FProperty * Property)
```

AST · строки 2396–2416

```
2398 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
2400   Объявляет — const UScriptStruct* Struct = StructProperty->Struct;
2402   Вызывает check(Struct->IsChildOf(FIrisFastArraySerializer::StaticStruct()))
2405   Объявляет — const FProperty* ChangeMaskProperty = Struct->FindPropertyByName(PropertyNetSerializerRegistry_NAME_ChangeMaskStorage);
2406   Если (ChangeMaskProperty)
2409     Вызывает check(EnumHasAnyFlags(ChangeMaskProperty->PropertyFlags, EPropertyFlags::CPF_RepSkip))
2411     Возвращает ChangeMaskProperty->GetOffset_ForGC()
2415 Возвращает 0U
```

<a id="sym-1488647"></a>

## UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayPropertyTraits

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2418 · function

```
EMemberPropertyTraits UE::Net::Private::FPropertyReplicationStateDescriptorBuilder::GetFastArrayPropertyTraits(const FNetSerializer * NetSerializer,const FProperty * InProperty,bool bAllowFastArrayWithExtraProperties)
```

AST · строки 2418–2522

```
2420 Если (IsStructNetSerializer(NetSerializer))
2422   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
2425     Объявляет — const UScriptStruct* Struct = StructProperty->Struct;
2426     Если (Struct->IsChildOf(FFastArraySerializer::StaticStruct()))
2428       Объявляет — FMemberProperty MemberProperty;
2429       Если (IsStructWithCustomSerializer(Struct))
2431         Возвращает EMemberPropertyTraits::IsInvalidFastArray
2436       Объявляет — uint32 ReplicatedPropertyCount = 0;
2437       Объявляет — bool bHasFastArrayItem = false;
2439       Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIteratorFlags::IncludeSuper); It; ++It)
2441         Объявляет — const FProperty* CurrentProperty = *It;
2442         Если (EnumHasAnyFlags(CurrentProperty->PropertyFlags, EPropertyFlags::CPF_RepSkip))
2444           Переходит к следующей итерации — continue;
2447         Операция — ++ReplicatedPropertyCount
2449         Если (!FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(MemberProperty, CurrentProperty))
2451           Возвращает EMemberPropertyTraits::IsInvalidFastArray
2454         Если (EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsFastArrayItem))
2456           Записывает в bHasFastArrayItem значение true
2460         Если (!bAllowFastArrayWithExtraProperties)
2462           Если ((ReplicatedPropertyCount > 1) || (CastField<FArrayProperty>(MemberProperty.Property) == nullptr))
2464             Возвращает EMemberPropertyTraits::IsInvalidFastArray
2469       Если (!bHasFastArrayItem)
2471         Возвращает EMemberPropertyTraits::IsInvalidFastArray
2475       Объявляет — EMemberPropertyTraits Traits = EMemberPropertyTraits::IsFastArray;
2478       Объявляет — const bool bUseNativeFastArray = bIrisUseNativeFastArray && ReplicatedPropertyCount == 1U;
2479       Если (bUseNativeFastArray && Struct->IsChildOf(FIrisFastArraySerializer::StaticStruct()))
2481         Обновляет Traits операцией |= с EMemberPropertyTraits::HasPushBasedDirtiness | EMemberPropertyTraits::IsNativeFastArray
2483       Иначе
2483         Если (ReplicatedPropertyCount > 1U)
2485           Обновляет Traits операцией |= с EMemberPropertyTraits::IsFastArrayWithExtraProperties
2488       Возвращает Traits
2490     Иначе
2490       Если (Struct->IsChildOf(FFastArraySerializerItem::StaticStruct()))
2493         Если (IsStructWithCustomSerializer(Struct))
2495           Вызывает UE_LOGF(LogIris, Error, "FPropertyReplicationStateDescriptorBuilder found unsupported custom NetSerializers for FastArrayItems %ls", *Struct->GetName())
2496           Вызывает ensureMsgf(false, TEXT("FPropertyReplicationStateDescriptorBuilder Iris does not support custom NetSerializers for FastArrayItems %s, if required use a property in the struct wrapping the custom NetSerializer"), *Struct->GetName())
2498           Возвращает EMemberPropertyTraits::None
2501         Возвращает EMemberPropertyTraits::IsFastArrayItem
2505 Иначе
2505   Если (IsArrayPropertyNetSerializer(NetSerializer))
2508     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
2510       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
2512         Объявляет — const UScriptStruct* Struct = StructProperty->Struct;
2513         Если (Struct->IsChildOf(FFastArraySerializerItem::StaticStruct()))
2515           Возвращает EMemberPropertyTraits::IsFastArrayItem
2521 Возвращает EMemberPropertyTraits::None
```

<a id="sym-1488648"></a>

## UE::Net::FReplicationStateDescriptorBuilder::FParameters::FParameters

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2529 · function

```
UE::Net::FReplicationStateDescriptorBuilder::FParameters::FParameters()
```

Границы Ctags · строки 2529–2532

```
2531 Пустое тело функции.
```

<a id="sym-1488649"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForStruct

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2539 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(const UStruct * InStruct,const FParameters & Parameters)
```

AST · строки 2539–2708

```
2541 Объявляет — using namespace UE::Net::Private;
2543 Вызывает IRIS_PROFILER_SCOPE(FReplicationStateDescriptorBuilder_CreateDescriptorForStruct)
2546 Если (Parameters.DescriptorRegistry)
2548   Если (const FReplicationStateDescriptorRegistry::FDescriptors* Result = Parameters.DescriptorRegistry->Find(InStruct))
2551     Вызывает ensure(Result->Num() == 1)
2553     Возвращает (*Result)[0]
2557 Объявляет — bool bIsFastArraySerializerItem = false;
2558 Объявляет — bool bIsFastArraySerializer = false;
2559 Объявляет — bool bIsStructWithCustomSerialization = false;
2560 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(InStruct))
2562   Записывает в bIsFastArraySerializerItem значение ScriptStruct->IsChildOf(FFastArraySerializerItem::StaticStruct())
2563   Записывает в bIsFastArraySerializer значение ScriptStruct->IsChildOf(FFastArraySerializer::StaticStruct())
2564   Если (bIsFastArraySerializer && !Parameters.EnableFastArrayHandling)
2566     Записывает в bIsFastArraySerializer значение false
2567     Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("FReplicationStateDescriptorBuilder::CreateDescriptorForStruct Generating descriptor for FastArraySerializer as generic struct due to incompatible members. Struct is %s."), ToCStr(InStruct->GetName()))
2570   Записывает в bIsStructWithCustomSerialization значение !bIsFastArraySerializer && EnumHasAnyFlags(ScriptStruct->StructFlags, EStructFlags(STRUCT_NetSerializeNative | STRUCT_NetDeltaSerializeNative))
2573 Объявляет — FPropertyReplicationStateDescriptorBuilder Builder;
2574 Объявляет — FPropertyReplicationStateDescriptorBuilder::FMemberProperty MemberProperty;
2577 Объявляет — bool bAllMembersAreReplicated = true;
2580 Объявляет — EStructNetSerializerType SerializerType = EStructNetSerializerType::Struct;
2581 Если (!Parameters.SkipCheckForCustomNetSerializerForStruct)
2583   Записывает в SerializerType значение FPropertyReplicationStateDescriptorBuilder::IsSupportedStructWithCustomSerializer(MemberProperty, InStruct)
2586 Если (SerializerType != EStructNetSerializerType::Struct)
2588   Вызывает Builder.AddMemberProperty(MemberProperty)
2589   Если (SerializerType == EStructNetSerializerType::DerivedFromCustom)
2592     Объявляет — const UStruct* StructWithCustomSerializer = FPropertyReplicationStateDescriptorBuilder::FindSuperStructWithCustomSerializer(InStruct);
2593     Объявляет — TArray<const UStruct*, TInlineAllocator<32>> Structs;
2594     Цикл — for (const UStruct* Struct = InStruct; Struct != StructWithCustomSerializer; Struct = Struct->GetSuperStruct())
2597       Объявляет — constexpr int32 InsertAtIndex = 0;
2598       Вызывает Structs.Insert(Struct, InsertAtIndex)
2601     Перебор — for (const UStruct* Struct : Structs)
2603       Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIteratorFlags::ExcludeSuper); It; ++It)
2605         Объявляет — const FProperty* Property = *It;
2606         Если (EnumHasAnyFlags(Property->PropertyFlags, EPropertyFlags::CPF_RepSkip))
2608           Записывает в bAllMembersAreReplicated значение false
2609           Переходит к следующей итерации — continue;
2612         Если (FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(MemberProperty, Property))
2614           Цикл — for (uint32 ArrayIt = 0, ArrayEndIt = Property->ArrayDim; ArrayIt < ArrayEndIt; ++ArrayIt)
2616             Вызывает Builder.AddMemberProperty(MemberProperty)
2623 Иначе
2625   Объявляет — const bool bIsAllowedToWarn = (ShouldUseIrisReplication() || FApp::IsGame() || IsRunningDedicatedServer() || IsRunningClientOnly()) && !IsRunningCommandlet();
2627   Если (bIsStructWithCustomSerialization)
2630     Если (!Parameters.SkipCheckForCustomNetSerializerForStruct && bIsAllowedToWarn && bWarnAboutStructsWithCustomSerialization && !FPropertyReplicationStateDescriptorBuilder::CanStructUseStructNetSerializer(InStruct->GetFName()))
2632       Вызывает UE_LOGF(LogIris, Warning, "Generating descriptor for struct %ls that has custom serialization.", ToCStr(InStruct->GetName()))
2636   Объявляет — uint32 PropertyCount = 0U;
2637   Цикл — for (TFieldIterator<FProperty> It(InStruct, EFieldIteratorFlags::IncludeSuper); It; ++It)
2639     Объявляет — const FProperty* Property = *It;
2640     Операция — ++PropertyCount
2641     Если (EnumHasAnyFlags(Property->PropertyFlags, EPropertyFlags::CPF_RepSkip))
2644       Если (!(bIsFastArraySerializerItem && (Property->GetFName() == PropertyNetSerializerRegistry_NAME_ReplicationID)))
2646         Записывает в bAllMembersAreReplicated значение false
2647         Переходит к следующей итерации — continue;
2651     Если (FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(MemberProperty, Property))
2654       Если (EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsFastArray))
2656         Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("FReplicationStateDescriptorBuilder ::CreateDescriptorForStruct Skipping FastArraySerializer %s.%s of type %s in struct which is not supported."), ToCStr(InStruct->GetName()), ToCStr(Property->GetName()), ToCStr(Property->GetCPPType()))
2657         Переходит к следующей итерации — continue;
2660       Если (bIsFastArraySerializer && !EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsFastArrayItem))
2663         Если (!Parameters.AllowFastArrayWithExtraReplicatedProperties)
2665           Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("FReplicationStateDescriptorBuilder ::CreateDescriptorForStruct FastArraySerializerStructs can only hold a single replicated property derived from FastArraySerializerItem. Skipping property: %s.%s of type %s."), ToCStr(InStruct->GetName()), ToCStr(Property->GetName()), ToCStr(Property->GetCPPType()))
2666           Переходит к следующей итерации — continue;
2670       Цикл — for (uint32 ArrayIt = 0, ArrayEndIt = Property->ArrayDim; ArrayIt < ArrayEndIt; ++ArrayIt)
2672         Вызывает Builder.AddMemberProperty(MemberProperty)
2675     Иначе
2677       Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("FReplicationStateDescriptorBuilder : Skipping unsupported struct member %s.%s of type %s."), ToCStr(InStruct->GetName()), ToCStr(Property->GetName()), ToCStr(Property->GetCPPType()))
2681   Если (bAllMembersAreReplicated && PropertyCount == 0U)
2684     Вызывает UE_CLOGF(bWarnAboutStructPropertiesWithSuspectedNotReplicatedProperties, LogIris, Warning, "FReplicationStateDescriptorBuilder ::CreateDescriptorForStruct a replicated struct WITH no replicated properties must have a CustomNetSerializer. Struct: %ls.", ToCStr(InStruct->GetName()))
2685     Записывает в bAllMembersAreReplicated значение false
2689 Вызывает Builder.SetStructSizeAndAlignment(InStruct->GetStructureSize(), InStruct->GetMinAlignment())
2690 Вызывает Builder.SetStruct(InStruct)
2691 Вызывает Builder.SetStructSerializerType(SerializerType)
2693 Объявляет — FLazyGetPathNameHelper LazyPathHelper;
2694 Объявляет — FPropertyReplicationStateDescriptorBuilder::FBuildParameters BuildParameters = {};
2695 Записывает в BuildParameters.PathName значение LazyPathHelper.GetPathName(InStruct)
2696 Записывает в BuildParameters.DescriptorType значение FPropertyReplicationStateDescriptorBuilder::EDescriptorType::Struct
2697 Записывает в BuildParameters.bIsInitState значение false
2698 Записывает в BuildParameters.bAllMembersAreReplicated значение bAllMembersAreReplicated
2700 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor = Builder.Build(InStruct->GetName(), Parameters.DescriptorRegistry, BuildParameters);
2702 Если (Parameters.DescriptorRegistry && Descriptor.IsValid())
2704   Вызывает Parameters.DescriptorRegistry->Register(InStruct, Descriptor)
2707 Возвращает Descriptor
```

<a id="sym-1488650"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2710 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForFunction(const UFunction * Function,const FParameters & Parameters)
```

AST · строки 2710–2766

```
2712 Объявляет — using namespace UE::Net::Private;
2714 Вызывает IRIS_PROFILER_SCOPE(FReplicationStateDescriptorBuilder_CreateDescriptorForFunction)
2717 Если (Parameters.DescriptorRegistry)
2719   Если (const FReplicationStateDescriptorRegistry::FDescriptors* Result = Parameters.DescriptorRegistry->Find(Function))
2722     Вызывает ensure(Result->Num() == 1)
2724     Возвращает (*Result)[0]
2728 Объявляет — FPropertyReplicationStateDescriptorBuilder Builder;
2729 Объявляет — FPropertyReplicationStateDescriptorBuilder::FMemberProperty MemberProperty;
2731 Цикл — for (TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags & (CPF_Parm | CPF_ReturnParm)) == CPF_Parm; ++It)
2733   Объявляет — const FProperty* Property = *It;
2734   Если (Property->PropertyFlags & CPF_RepSkip)
2736     Переходит к следующей итерации — continue;
2739   Вызывает checkfSlow(Property->ArrayDim == 1, TEXT("Unexpected parameter with array size. Function %s parameter %s."), ToCStr(Function->GetName()), ToCStr(Property->GetName()))
2741   Если (FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(MemberProperty, Property))
2743     Вызывает Builder.AddMemberProperty(MemberProperty)
2745   Иначе
2747     Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("FPropertyReplicationStateDescriptorBuilder: Skipping unsupported function parameter %s.%s of type %s."), ToCStr(Function->GetName()), ToCStr(Property->GetName()), ToCStr(Property->GetCPPType()))
2751 Вызывает Builder.SetStructSizeAndAlignment(Function->ParmsSize, Function->GetMinAlignment())
2753 Объявляет — FPropertyReplicationStateDescriptorBuilder::FBuildParameters BuildParameters = {};
2754 Записывает в BuildParameters.DescriptorType значение FPropertyReplicationStateDescriptorBuilder::EDescriptorType::Function
2755 Записывает в BuildParameters.bIsInitState значение false
2757 Записывает в BuildParameters.bAllMembersAreReplicated значение true
2758 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor = Builder.Build(Function->GetName(), Parameters.DescriptorRegistry, BuildParameters);
2760 Если (Parameters.DescriptorRegistry && Descriptor.IsValid())
2762   Вызывает Parameters.DescriptorRegistry->Register(Function, Descriptor)
2765 Возвращает Descriptor
```

<a id="sym-1488651"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2786 · function

```
SIZE_T UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass(FResult & CreatedDescriptors,UClass * InObjectClass,const FParameters & Parameters)
```

AST с фрагментами · строки 2786–3102

```
2788 Объявляет — using namespace UE::Net::Private;
2790 Вызывает IRIS_PROFILER_SCOPE(FReplicationStateDescriptorBuilder_CreateDescriptorForClass)
2792 Если (!IsValid(InObjectClass))
2794   Вызывает UE_LOGF(LogIris, Error, "Trying to create descriptor for invalid class %ls", *GetNameSafe(InObjectClass))
2795   Возвращает 0U
2802 Объявляет — const UObject* DefaultStateSource = Parameters.DefaultStateSource ? Parameters.DefaultStateSource : InObjectClass->GetDefaultObject();
2805 Если (Parameters.DescriptorRegistry)
2807   Если (const FReplicationStateDescriptorRegistry::FDescriptors* Result = Parameters.DescriptorRegistry->Find(DefaultStateSource, InObjectClass))
2809     Вызывает UE_LOG_DESCRIPTORBUILDER(VeryVerbose, TEXT("Found existing descriptors for Class %s : DescriptorKey: %s ptr: 0x%p"), *InObjectClass->GetName(), *DefaultStateSource->GetPathName(), DefaultStateSource)
2810     Вызывает CreatedDescriptors.Insert(*Result, 0)
2811     Возвращает CreatedDescriptors.Num()
2815 Объявляет — const bool bIncludeSuper = !!Parameters.IncludeSuper;
2816 Объявляет — const bool bGetLifeTimeProperties = !!Parameters.GetLifeTimeProperties;
2817 Объявляет — const bool bSingleProperty = Parameters.SinglePropertyIndex != -1;
2818 Объявляет — const bool bRegisterCreatedDescriptors = Parameters.DescriptorRegistry && !bSingleProperty;
2821 Вызывает IRIS_PROFILER_SCOPE(FReplicationStateDescriptorBuilder_SetUpRuntimeReplicationData)
2823 Вызывает InObjectClass->SetUpRuntimeReplicationData()
2827 Объявляет — TArray<FLifetimeProperty> LifeTimePropertiesOriginalOrder;
2828 Объявляет — TArray<FLifetimeProperty> LifeTimeProperties;
2829 Если (bGetLifeTimeProperties)
2831   Вызывает IRIS_PROFILER_SCOPE(FReplicationStateDescriptorBuilder_GetLifeTimeProperties)
2834   Объявляет — FNetBitArray RegisteredProperty(InObjectClass->ClassReps.Num());
2836   Вызывает LifeTimePropertiesOriginalOrder.Reserve(InObjectClass->ClassReps.Num())
2837   Объявляет — UObject* Object = InObjectClass->GetDefaultObject();
2838   Вызывает Object->GetLifetimeReplicatedProps(LifeTimePropertiesOriginalOrder)
2842   Вызывает LifeTimeProperties.SetNum(InObjectClass->ClassReps.Num())
2843   Перебор — for (const FLifetimeProperty& LifetimeProperty : LifeTimePropertiesOriginalOrder)
2845     Записывает в LifeTimeProperties[LifetimeProperty.RepIndex] значение LifetimeProperty
2846     Вызывает RegisteredProperty.SetBit(LifetimeProperty.RepIndex)
2849   Вызывает RegisteredProperty.ForAllUnsetBits([&LifeTimeProperties, InObjectClass](uint32 Index) { LifeTimeProperties[Index].RepIndex = static_cast<uint16>(Index); if (UE::Net::bAutoRegisterReplicatedProperties == false) { // Never replicate this property when auto-registration is disabled LifeTimeProperties[Index].Condition = COND_Never; if (UE::Net::bEnsureForMissingProperties) { ensureMsgf(false, TEXT("Property %s::%s (SourceClass: %s) was not registered in GetLifetimeReplicatedProps. This property will not be replicated. Use DISABLE_REPLICATED_PROPERTY if not replicating was intentional."), *GetNameSafe(InObjectClass), *GetNameSafe(InObjectClass->ClassReps[Index].Property), *GetNameSafe(InObjectClass->ClassReps[Index].Property->GetOwnerClass())); } } })
2868 Объявляет — constexpr uint32 BuilderTypeCount = UE_ARRAY_COUNT(InternalPropertyReplicationStateTypes);
2869 Объявляет — FPropertyReplicationStateDescriptorBuilder Builders[BuilderTypeCount];
2872 Объявляет — TArray<FPropertyReplicationStateDescriptorBuilder::FMemberProperty, TInlineAllocator<8>> CustomProperties;
2874 Объявляет — FPropertyReplicationStateDescriptorBuilder::FIsSupportedPropertyParams IsSupportedPropertyParams;
2875 Записывает в IsSupportedPropertyParams.LifeTimeProperties значение &LifeTimeProperties
2876 Записывает в IsSupportedPropertyParams.InObjectClass значение InObjectClass
2877 Записывает в IsSupportedPropertyParams.bAllowFastArrayWithExtraReplicatedProperties значение Parameters.AllowFastArrayWithExtraReplicatedProperties
2880 Перебор — for (const FRepRecord& RepRecord : InObjectClass->ClassReps)
2882   Объявляет — FPropertyReplicationStateDescriptorBuilder::FMemberProperty MemberProperty;
2883   Объявляет — const FProperty* Property = RepRecord.Property;
2885   Объявляет — const int32 RepIndex = static_cast<int32>(Property->RepIndex);
2888   Если (bSingleProperty && (RepIndex != Parameters.SinglePropertyIndex))
2890     Переходит к следующей итерации — continue;
2894   Если ((bIncludeSuper || Property->GetOwnerVariant() == InObjectClass))
2896     Если (FPropertyReplicationStateDescriptorBuilder::IsSupportedProperty(MemberProperty, Property, IsSupportedPropertyParams))
2899       Если (MemberProperty.ReplicationCondition == COND_Never)
2901         Переходит к следующей итерации — continue;
2904       Если (EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsInvalidFastArray))
2907         Записывает в MemberProperty.CreateAndRegisterReplicationFragmentFunction значение nullptr
2909       Иначе
2909         Если (MemberProperty.CreateAndRegisterReplicationFragmentFunction)
2912           Вызывает CustomProperties.Add(MemberProperty)
2913           Переходит к следующей итерации — continue;
2915         Иначе
2915           Если (EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::IsFastArray))
2918             Вызывает UE_LOGF(LogIris, Error, "FReplicationStateDescriptorBuilder::CreateDescriptorsForClass FFastArray property %ls not registered and won't be replicated.", *Property->GetFullName())
2919             Вызывает ensureMsgf(false, TEXT("FReplicationStateDescriptorBuilder::CreateDescriptorsForClass FFastArray property %s not registered! Usually this means a call to SetupIrisSupport is needed in the module's Build.cs file."), *Property->GetFullName())
2920             Переходит к следующей итерации — continue;
2925       Если (EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::InitOnly))
2927         Вызывает Builders[InitPropertyReplicationStateBuilderIndex].AddMemberProperty(MemberProperty)
2930       Объявляет — constexpr EMemberPropertyTraits ConditionTraits = EMemberPropertyTraits::HasLifetimeConditionals;
2931       Если (EnumHasAnyFlags(MemberProperty.Traits, ConditionTraits))
2933         Если (EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::HasLifetimeConditionals))
2935           Вызывает Builders[LifetimeConditionalsReplicationStateBuilderIndex].AddMemberProperty(MemberProperty)
2939       Если (!EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::InitOnly | ConditionTraits))
2941         Вызывает Builders[RegularPropertyReplicationStateBuilderIndex].AddMemberProperty(MemberProperty)
2944     Иначе
2946       Вызывает UE_LOG_DESCRIPTORBUILDER_WARNING(TEXT("FPropertyReplicationStateDescriptorBuilder: Skipping unsupported property %s.%s of type %s."), ToCStr(InObjectClass->GetName()), ToCStr(Property->GetName()), ToCStr(Property->GetCPPType()))
2954 Объявляет — UClass* ActorClass = CastChecked<UClass>(StaticFindObject(UClass::StaticClass(), nullptr, TEXT("/Script/Engine.Actor"), EFindObjectFlags::ExactClass));
2955 Если (InObjectClass->IsChildOf(ActorClass))
2957   Если (const FProperty* NetCullDistanceSquaredProperty = InObjectClass->FindPropertyByName(ReplicationStateDescriptorBuilder_NAME_NetCullDistanceSquared))
2959     Объявляет — FPropertyReplicationStateDescriptorBuilder::FMemberProperty NetCullDistanceSqrMemberProperty;
2960     Записывает в NetCullDistanceSqrMemberProperty.ChangeMaskBits значение 1U
2961     Записывает в NetCullDistanceSqrMemberProperty.Property значение NetCullDistanceSquaredProperty
2962     Записывает в NetCullDistanceSqrMemberProperty.ExternalSizeAndAlignment значение {}
2963     Записывает в NetCullDistanceSqrMemberProperty.PropertyRepNotifyFunction значение nullptr
2964     Записывает в NetCullDistanceSqrMemberProperty.ReplicationCondition значение COND_None
2965     Записывает в NetCullDistanceSqrMemberProperty.SerializerInfo значение FPropertyNetSerializerInfoRegistry::GetNopNetSerializerInfo()
2966     Записывает в NetCullDistanceSqrMemberProperty.Traits значение EMemberPropertyTraits::None
2968     Вызывает FPropertyReplicationStateDescriptorBuilder::GetIrisPropertyTraits(NetCullDistanceSqrMemberProperty, NetCullDistanceSquaredProperty, nullptr /* lifetime conditions */, InObjectClass)
2969     Вызывает FPropertyReplicationStateDescriptorBuilder::GetSerializerTraits(NetCullDistanceSqrMemberProperty, NetCullDistanceSquaredProperty, NetCullDistanceSqrMemberProperty.SerializerInfo)
2972     Обновляет NetCullDistanceSqrMemberProperty.Traits операцией |= с EMemberPropertyTraits::HasLifetimeConditionals | EMemberPropertyTraits::HasPushBasedDirtiness
2973     Записывает в NetCullDistanceSqrMemberProperty.ReplicationCondition значение COND_Never
2975     Вызывает Builders[LifetimeConditionalsReplicationStateBuilderIndex].AddMemberProperty(NetCullDistanceSqrMemberProperty)
2977   Иначе
2979     Вызывает UE_LOGF(LogIris, Error, "FPropertyReplicationStateDescriptorBuilder: Failed to find expected property %ls.%ls", ToCStr(InObjectClass->GetName()), *FName(ReplicationStateDescriptorBuilder_NAME_NetCullDistanceSquared).ToString())
2980     Вызывает ensure(false)
2986 Если (!bSingleProperty)
2988   Объявляет — FPropertyReplicationStateDescriptorBuilder& Builder = Builders[FunctionsPropertyReplicationStateBuilderIndex];
2989   Объявляет — FPropertyReplicationStateDescriptorBuilder::FMemberFunction MemberFunction;
2990   Объявляет — const SIZE_T MaxClassHierarchyDepth = 64;
2991   Объявляет — const UClass* Classes[MaxClassHierarchyDepth];
2992   Объявляет — SIZE_T ClassIndex = MaxClassHierarchyDepth;
2995   Цикл — for (const UClass* CurrentClass = InObjectClass; CurrentClass != nullptr; CurrentClass = CurrentClass->GetSuperClass())
2997     Если (!ensureMsgf(ClassIndex > 0, TEXT("Class hieararchy depth exceeds %" SIZE_T_FMT), MaxClassHierarchyDepth))
2999       Выходит из ближайшего цикла или switch — break;
3001     Записывает в Classes[--ClassIndex] значение CurrentClass
3004   Перебор — for (const UClass* CurrentClass : MakeArrayView(Classes + ClassIndex, static_cast<int32>(MaxClassHierarchyDepth - ClassIndex)))
3006     Перебор — for (const UField* NetField : MakeArrayView(CurrentClass->NetFields))
3008       Если (const UFunction* Function = Cast<UFunction>(NetField))
3010         Записывает в MemberFunction.Function значение Function
3011         Вызывает Builder.AddMemberFunction(MemberFunction)
3018 Вызывает CA_ASSUME(InObjectClass != nullptr)
3020 Объявляет — const bool bShouldValidateIsFullyPushModel = FPropertyReplicationStateDescriptorBuilder::ShouldValidateIsFullyPushModel(InObjectClass);
3023 Объявляет — FLazyGetPathNameHelper LazyPathName;
3025 Объявляет — const uint8* DefaultStateSourceData = reinterpret_cast<const uint8*>(DefaultStateSource);
3026 Цикл — for (uint32 BuilderTypeIndex = 0; BuilderTypeIndex < BuilderTypeCount; ++BuilderTypeIndex)
3028   Если (Builders[BuilderTypeIndex].HasDataToBuild())
3030     Объявляет — FPropertyReplicationStateDescriptorBuilder::FBuildParameters BuildParameters = {};
3031     Записывает в BuildParameters.PathName значение LazyPathName.GetPathName(InObjectClass)
3032     Записывает в BuildParameters.DefaultStateSourceData значение DefaultStateSourceData
3033     Записывает в BuildParameters.ReplicationSystem значение Parameters.ReplicationSystem
3034     Записывает в BuildParameters.DescriptorType значение FPropertyReplicationStateDescriptorBuilder::EDescriptorType::Class
3035     Записывает в BuildParameters.bIsInitState значение (BuilderTypeIndex == InitPropertyReplicationStateBuilderIndex)
3037     Записывает в BuildParameters.bAllMembersAreReplicated значение false
3038     Записывает в BuildParameters.bShouldValidateIsFullyPushModel значение bShouldValidateIsFullyPushModel
3040     Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor = Builders[BuilderTypeIndex].Build(InObjectClass->GetName() + InternalPropertyReplicationStateTypes[BuilderTypeIndex].NamePostFix, Parameters.DescriptorRegistry, BuildParameters);
3041     Вызывает CreatedDescriptors.Add(Descriptor)
3047 Если (CustomProperties.Num() > 1)
3050   Если (!UE::Net::bReplicateCustomDeltaPropertiesInRepIndexOrder)
3052     Объявляет — TArray<FPropertyReplicationStateDescriptorBuilder::FMemberProperty, TInlineAllocator<8>> NewCustomProperties;
3053     Вызывает NewCustomProperties.Reserve(CustomProperties.Num())
3054     Перебор — for (const FLifetimeProperty& LifetimeProperty : LifeTimePropertiesOriginalOrder)
3056       Если (const FPropertyReplicationStateDescriptorBuilder::FMemberProperty* MemberProperty = CustomProperties.FindByPredicate([RepIndex = LifetimeProperty.RepIndex](const FPropertyReplicationStateDescriptorBuilder::FMemberProperty& MemberProperty) { return RepIndex == MemberProperty.Property->RepIndex; }))
3058         Вызывает NewCustomProperties.Add(*MemberProperty)
3062     Записывает в CustomProperties значение NewCustomProperties
3066 Цикл — for (uint32 CustomPropertyIt = 0, CustomArrayPropertyEndIt = CustomProperties.Num(); CustomPropertyIt != CustomArrayPropertyEndIt; ++CustomPropertyIt)
3068   Объявляет — const FPropertyReplicationStateDescriptorBuilder::FMemberProperty& MemberProperty = CustomProperties[CustomPropertyIt];
3071   Вызывает check(!EnumHasAllFlags(MemberProperty.Traits, EMemberPropertyTraits::InitOnly | EMemberPropertyTraits::HasLifetimeConditionals))
3073   Объявляет — FPropertyReplicationStateDescriptorBuilder Builder;
3074   Объявляет — FPropertyReplicationStateDescriptorBuilder::FBuildParameters BuildParameters = {};
3075   Записывает в BuildParameters.PathName значение LazyPathName.GetPathName(InObjectClass)
3076   Записывает в BuildParameters.DefaultStateSourceData значение DefaultStateSourceData
3077   Записывает в BuildParameters.ReplicationSystem значение Parameters.ReplicationSystem
3078   Записывает в BuildParameters.DescriptorType значение FPropertyReplicationStateDescriptorBuilder::EDescriptorType::Class
3079   Записывает в BuildParameters.bIsInitState значение EnumHasAnyFlags(MemberProperty.Traits, EMemberPropertyTraits::InitOnly)
3082   Записывает в BuildParameters.bAllMembersAreReplicated значение false
3085   Вызывает Builder.AddMemberProperty(MemberProperty)
3087   Объявляет — FString PropertyName;
3088   Вызывает MemberProperty.Property->GetName(PropertyName)
3090   Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor = Builder.Build(InObjectClass->GetName() + ToCStr(PropertyName), Parameters.DescriptorRegistry, BuildParameters);
3091   Вызывает CreatedDescriptors.Add(Descriptor)
3095 Если (bRegisterCreatedDescriptors && CreatedDescriptors.Num())
3097   Вызывает UE_LOG_DESCRIPTORBUILDER(VeryVerbose, TEXT("Registering descriptors for Class %s : DescriptorKey: %s ptr: 0x%p"), *InObjectClass->GetName(), *DefaultStateSource->GetPathName(), DefaultStateSource)
3098   Вызывает Parameters.DescriptorRegistry->Register(DefaultStateSource, InObjectClass, CreatedDescriptors)
3101 Возвращает CreatedDescriptors.Num()
```

<a id="sym-1488652"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass::__anonc00a8e400402

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 2850 · function

```
UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass::__anonc00a8e400402(uint32 Index)
```

Лямбда AST · строки 2850–2864

```
2849 Захват лямбды — [&LifeTimeProperties, InObjectClass]
2851 Записывает в LifeTimeProperties[Index].RepIndex значение static_cast<uint16>(Index)
2853 Если (UE::Net::bAutoRegisterReplicatedProperties == false)
2856   Записывает в LifeTimeProperties[Index].Condition значение COND_Never
2858   Если (UE::Net::bEnsureForMissingProperties)
2860     Вызывает ensureMsgf(false, TEXT("Property %s::%s (SourceClass: %s) was not registered in GetLifetimeReplicatedProps. This property will not be replicated. Use DISABLE_REPLICATED_PROPERTY if not replicating was intentional."), *GetNameSafe(InObjectClass), *GetNameSafe(InObjectClass->ClassReps[Index].Property), *GetNameSafe(InObjectClass->ClassReps[Index].Property->GetOwnerClass()))
```

<a id="sym-1488653"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass::__anonc00a8e400502

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorBuilder.cpp, строка 3056 · function

```
UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass::__anonc00a8e400502(const FPropertyReplicationStateDescriptorBuilder::FMemberProperty& MemberProperty)
```

Лямбда AST · строки 3056–3056

```
3056 Захват лямбды — [RepIndex = LifetimeProperty.RepIndex]
3056 Возвращает RepIndex == MemberProperty.Property->RepIndex
```

<a id="sym-1488654"></a>

## UReplicationStateDescriptorConfig::UReplicationStateDescriptorConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorConfig.cpp, строка 8 · function

```
UReplicationStateDescriptorConfig::UReplicationStateDescriptorConfig()
```

AST · строки 8–11

```
9 Инициализирует — : Super()
10 Пустое тело функции.
```

<a id="sym-1488655"></a>

## UReplicationStateDescriptorConfig::GetSupportsStructNetSerializerList

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorConfig.cpp, строка 13 · function

```
TConstArrayView<FSupportsStructNetSerializerConfig> UReplicationStateDescriptorConfig::GetSupportsStructNetSerializerList() const
```

Возвращает результат MakeArrayView с аргументами SupportsStructNetSerializerList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeArrayView(SupportsStructNetSerializerList)
```

<a id="sym-1488656"></a>

## UReplicationStateDescriptorConfig::GetEnsureFullyPushModelClassNames

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorConfig.cpp, строка 18 · function

```
TConstArrayView<FReplicationStateDescriptorClassPushModelConfig> UReplicationStateDescriptorConfig::GetEnsureFullyPushModelClassNames() const
```

Возвращает результат MakeArrayView с аргументами EnsureFullyPushModelClassNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeArrayView(EnsureFullyPushModelClassNames)
```

<a id="sym-1488657"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::FReplicationStateDescriptorRegistry

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 17 · function

```
UE::Net::Private::FReplicationStateDescriptorRegistry::FReplicationStateDescriptorRegistry()
```

AST · строки 17–20

```
18 Инициализирует — : ProtocolManager(nullptr)
19 Пустое тело функции.
```

<a id="sym-1488658"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 22 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Init(const FReplicationStateDescriptorRegistryInitParams & Params)
```

Выполняет присваивание ProtocolManager из Params.ProtocolManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в ProtocolManager значение Params.ProtocolManager
```

<a id="sym-1488659"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 27 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Register(const FFieldVariant & DescriptorKey,const UObject * ObjectForPruning,const FDescriptors & Descriptors)
```

AST · строки 27–57

```
29 Вызывает check(ObjectForPruning != nullptr)
32 Если (const FRegisteredDescriptors* Entry = RegisteredDescriptorsMap.Find(DescriptorKey))
35   Если (Entry->WeakPtrForPruning.Get() == ObjectForPruning)
37     Если (Entry->OwnerKey == FObjectKey(GetObjectForPruning(DescriptorKey)))
39       Вызывает checkf(false, TEXT("FReplicationStateDescriptorRegistry::Trying to register descriptors for the same UObject %s"), ToCStr(ObjectForPruning->GetName()))
40       Завершает вызов без значения
45   Вызывает UE_LOGF(LogIris, VeryVerbose, "FReplicationStateDescriptorRegistry::Register invalidate descriptors for ptr: 0x%p", DescriptorKey.GetRawPointer())
48   Вызывает InvalidateDescriptors(Entry->Descriptors)
49   Вызывает RegisteredDescriptorsMap.Remove(DescriptorKey)
52 Объявляет — FRegisteredDescriptors NewEntry;
53 Записывает в NewEntry.OwnerKey значение FObjectKey(GetObjectForPruning(DescriptorKey))
54 Записывает в NewEntry.WeakPtrForPruning значение TWeakObjectPtr<const UObject>(ObjectForPruning)
55 Записывает в NewEntry.Descriptors значение Descriptors
56 Вызывает RegisteredDescriptorsMap.Add(DescriptorKey, NewEntry)
```

<a id="sym-1488660"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 59 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Register(const FFieldVariant & DescriptorKey,const UObject * ObjectForPruning,const TRefCountPtr<const FReplicationStateDescriptor> & Descriptor)
```

AST · строки 59–87

```
61 Вызывает check(ObjectForPruning != nullptr)
64 Если (const FRegisteredDescriptors* Entry = RegisteredDescriptorsMap.Find(DescriptorKey))
67   Если (Entry->WeakPtrForPruning.Get() == ObjectForPruning)
69     Если (Entry->OwnerKey == FObjectKey(GetObjectForPruning(DescriptorKey)))
71       Вызывает checkf(false, TEXT("FReplicationStateDescriptorRegistry::Trying to register descriptor for the same UObject %s"), ToCStr(ObjectForPruning->GetName()))
72       Завершает вызов без значения
77   Вызывает UE_LOGF(LogIris, VeryVerbose, "FReplicationStateDescriptorRegistry::Register invalidate descriptor for ptr: 0x%p", DescriptorKey.GetRawPointer())
79   Вызывает InvalidateDescriptors(Entry->Descriptors)
80   Вызывает RegisteredDescriptorsMap.Remove(DescriptorKey)
83 Объявляет — FRegisteredDescriptors& NewEntry = RegisteredDescriptorsMap.Emplace(DescriptorKey);
84 Записывает в NewEntry.OwnerKey значение FObjectKey(GetObjectForPruning(DescriptorKey))
85 Записывает в NewEntry.WeakPtrForPruning значение TWeakObjectPtr<const UObject>(ObjectForPruning)
86 Вызывает NewEntry.Descriptors.Add(Descriptor)
```

<a id="sym-1488661"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Find

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 89 · function

```
const FReplicationStateDescriptorRegistry::FDescriptors * UE::Net::Private::FReplicationStateDescriptorRegistry::Find(const FFieldVariant & Object,const UObject * ObjectForPruning) const
```

AST · строки 89–110

```
91 Объявляет — const FRegisteredDescriptors* Entry = RegisteredDescriptorsMap.Find(Object);
93 Вызывает check(ObjectForPruning != nullptr)
95 Если (Entry && (Entry->WeakPtrForPruning.Get() == ObjectForPruning))
98   Если (Object.IsUObject() && !Entry->OwnerKey.ResolveObjectPtr())
100     Вызывает UE_LOGF(LogIris, VeryVerbose, "FReplicationStateDescriptorRegistry Found invalidated entry ptr: 0x%p", Object.GetRawPointer())
101     Возвращает nullptr
104   Возвращает &Entry->Descriptors
106 Иначе
108   Возвращает nullptr
```

<a id="sym-1488662"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::PruneStaleDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 112 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::PruneStaleDescriptors()
```

AST · строки 112–130

```
114 Вызывает IRIS_PROFILER_SCOPE(FReplicationStateDescriptorRegistry_PruneStaleDescriptors)
117 Цикл — for (auto It = RegisteredDescriptorsMap.CreateIterator(); It; ++It)
119   Объявляет — const FRegisteredDescriptors& RegisteredDescriptors = It.Value();
120   Объявляет — const bool bPruneDueToWeakPtrForPruningBeingStale = !RegisteredDescriptors.WeakPtrForPruning.IsValid();
121   Если (bPruneDueToWeakPtrForPruningBeingStale || (bPruneReplicationStateDescriptorsWithArchetype && (RegisteredDescriptors.OwnerKey.ResolveObjectPtr() == nullptr)))
123     Вызывает UE_LOGF(LogIris, VeryVerbose, "FReplicationStateDescriptorRegistry Pruning descriptors for ptr: 0x%p due to %ls", It.Key().GetRawPointer(), (bPruneDueToWeakPtrForPruningBeingStale ? TEXT("invalidated CDO") : TEXT("invalidated Key/Archetype")))
126     Вызывает InvalidateDescriptors(RegisteredDescriptors.Descriptors)
127     Вызывает It.RemoveCurrent()
```

<a id="sym-1488663"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::GetObjectForPruning

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 132 · function

```
const UObject * UE::Net::Private::FReplicationStateDescriptorRegistry::GetObjectForPruning(const FFieldVariant & FieldVariant)
```

AST · строки 132–144

```
134 Если (FieldVariant.IsUObject())
136   Возвращает FieldVariant.ToUObject()
138 Иначе
140   Объявляет — const FField* Field = FieldVariant.ToField();
141   Объявляет — const UObject* Object = Field->GetOwnerUObject();
142   Возвращает Object
```

<a id="sym-1488664"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::InvalidateDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.cpp, строка 146 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::InvalidateDescriptors(const FDescriptors & Descriptors) const
```

AST · строки 146–155

```
148 Если (ProtocolManager)
150   Перебор — for (const TRefCountPtr<const FReplicationStateDescriptor>& Descriptor : MakeArrayView(Descriptors.GetData(), Descriptors.Num()))
152     Вызывает ProtocolManager->InvalidateDescriptor(Descriptor.GetReference())
```

<a id="sym-1488665"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::FReplicationStateDescriptorRegistry

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 33 · prototype

```
UE::Net::Private::FReplicationStateDescriptorRegistry::FReplicationStateDescriptorRegistry()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488657)

<a id="sym-1488666"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 35 · prototype

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Init(const FReplicationStateDescriptorRegistryInitParams & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488658)

<a id="sym-1488667"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Find

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 41 · prototype

```
const FDescriptors * UE::Net::Private::FReplicationStateDescriptorRegistry::Find(const FFieldVariant & Object,const UObject * ObjectForPruning) const
```

Комментарий исходника

```
Find registered Descriptors for Object
```

<a id="sym-1488668"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Find

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 44 · function

```
const FDescriptors * UE::Net::Private::FReplicationStateDescriptorRegistry::Find(const FFieldVariant & Object) const
```

AST · строки 44–44

```
44 Возвращает Find(Object, GetObjectForPruning(Object))
```

<a id="sym-1488669"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 47 · prototype

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Register(const FFieldVariant & DescriptorKey,const UObject * ObjectForPruning,const FDescriptors & Descriptors)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488659)

Комментарий исходника

```
Register created Descriptors for ClassObject
```

<a id="sym-1488670"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 50 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Register(const FFieldVariant & DescriptorKey,const FDescriptors & Descriptors)
```

AST · строки 50–50

```
50 Вызывает Register(DescriptorKey, GetObjectForPruning(DescriptorKey), Descriptors)
```

<a id="sym-1488671"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 53 · prototype

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Register(const FFieldVariant & DescriptorKey,const UObject * ObjectForPruning,const TRefCountPtr<const FReplicationStateDescriptor> & Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488660)

Комментарий исходника

```
Register a single Descriptor for ClassObject
```

<a id="sym-1488672"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 56 · function

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::Register(const FFieldVariant & DescriptorKey,const TRefCountPtr<const FReplicationStateDescriptor> & Descriptor)
```

AST · строки 56–56

```
56 Вызывает Register(DescriptorKey, GetObjectForPruning(DescriptorKey), Descriptor)
```

<a id="sym-1488673"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::PruneStaleDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 59 · prototype

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::PruneStaleDescriptors()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488662)

Комментарий исходника

```
Invoked on PostGarbageCollect to prune descriptors for stale weak ptrs
```

<a id="sym-1488674"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::GetObjectForPruning

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 62 · prototype

```
const UObject * UE::Net::Private::FReplicationStateDescriptorRegistry::GetObjectForPruning(const FFieldVariant & Object)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488663)

<a id="sym-1488675"></a>

## UE::Net::Private::FReplicationStateDescriptorRegistry::InvalidateDescriptors

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateDescriptorRegistry.h, строка 64 · prototype

```
void UE::Net::Private::FReplicationStateDescriptorRegistry::InvalidateDescriptors(const FDescriptors & Descriptors) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488664)

<a id="sym-1488676"></a>

## UE::Net::FReplicationStateStorage::FReplicationStateStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 16 · function

```
UE::Net::FReplicationStateStorage::FReplicationStateStorage()
```

AST · строки 16–19

```
18 Операция — static_assert(InvalidObjectInfoIndex == 0, "This class assumes InvalidObjectInfoIndex == 0");
```

<a id="sym-1488677"></a>

## UE::Net::FReplicationStateStorage::~FReplicationStateStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 21 · function

```
UE::Net::FReplicationStateStorage::~FReplicationStateStorage()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1488678"></a>

## UE::Net::FReplicationStateStorage::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 25 · function

```
void UE::Net::FReplicationStateStorage::Init(FReplicationStateStorageInitParams & InitParams)
```

AST · строки 25–41

```
27 Объявляет — const uint32 MaxDeltaCompressedObjectInfoCount = 1U + FPlatformMath::Min(uint32(std::numeric_limits<ObjectInfoIndexType>::max()), FPlatformMath::Min(InitParams.MaxObjectCount, InitParams.MaxDeltaCompressedObjectCount));
30 Операция — static_assert(std::numeric_limits<decltype(MaxDeltaCompressedObjectInfoCount)>::max() > std::numeric_limits<ObjectInfoIndexType>::max(), "");
32 Записывает в NetRefHandleManager значение InitParams.NetRefHandleManager
34 Вызывает UsedPerObjectInfos.Init(MaxDeltaCompressedObjectInfoCount)
35 Вызывает UsedPerObjectInfos.SetBit(InvalidObjectInfoIndex)
37 Вызывает ObjectIndexToObjectInfoIndex.SetNumZeroed(InitParams.MaxInternalNetRefIndex)
39 Записывает в InternalSerializationContext значение Private::FInternalNetSerializationContext(InitParams.ReplicationSystem)
40 Вызывает SerializationContext.SetInternalContext(&InternalSerializationContext)
```

<a id="sym-1488679"></a>

## UE::Net::FReplicationStateStorage::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 43 · function

```
void UE::Net::FReplicationStateStorage::Deinit()
```

AST · строки 43–48

```
45 Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
46   Вызывает check(BaselineStorageValidation.Num() == 0)
```

<a id="sym-1488680"></a>

## UE::Net::FReplicationStateStorage::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 50 · function

```
void UE::Net::FReplicationStateStorage::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

Передаёт управление ObjectIndexToObjectInfoIndex.SetNumZeroed с аргументами NewMaxInternalIndex. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает ObjectIndexToObjectInfoIndex.SetNumZeroed(NewMaxInternalIndex)
```

<a id="sym-1488681"></a>

## UE::Net::FReplicationStateStorage::GetState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 55 · function

```
const uint8 * UE::Net::FReplicationStateStorage::GetState(uint32 ObjectIndex,EReplicationStateType StateType) const
```

AST · строки 55–100

```
57 Если (StateType != EReplicationStateType::CurrentSendState && StateType != EReplicationStateType::CurrentRecvState)
59   Возвращает nullptr
62 Если (const FPerObjectInfo* ObjectInfo = GetPerObjectInfoForObject(ObjectIndex))
64   Выбор ветви — switch (StateType)
66     Ветка EReplicationStateType::CurrentSendState
68       Возвращает ObjectInfo->StateBuffers[(unsigned)EStateBufferType::SendState]
70     Ветка EReplicationStateType::CurrentRecvState
72       Возвращает ObjectInfo->StateBuffers[(unsigned)EStateBufferType::RecvState]
74     Ветка default
76       Вызывает checkf(false, TEXT("Unknown EReplicationStateType"))
77       Возвращает nullptr
83 Выбор ветви — switch (StateType)
85   Ветка EReplicationStateType::CurrentSendState
87     Возвращает NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex)
89   Ветка EReplicationStateType::CurrentRecvState
91     Объявляет — const Private::FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectData(ObjectIndex);
92     Возвращает ReplicatedObjectData.ReceiveStateBuffer
94   Ветка default
96     Вызывает checkf(false, TEXT("Unknown EReplicationStateType"))
97     Возвращает nullptr
```

<a id="sym-1488682"></a>

## UE::Net::FReplicationStateStorage::AllocBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 102 · function

```
uint8 * UE::Net::FReplicationStateStorage::AllocBaseline(uint32 ObjectIndex,EReplicationStateType Base)
```

AST · строки 102–167

```
104 Вызывает LLM_SCOPE_BYTAG(IrisState)
106 Объявляет — FPerObjectInfo* ObjectInfo = GetOrCreatePerObjectInfoForObject(ObjectIndex);
107 Если (!ensureMsgf(ObjectInfo != nullptr, TEXT("Out of object infos. Max number of object infos is %u."), UsedPerObjectInfos.GetNumBits()))
109   Возвращает nullptr
112 Объявляет — const FReplicationProtocol* Protocol = ObjectInfo->Protocol;
114 Объявляет — uint8* Storage = nullptr;
115 Выбор ветви — switch (Base)
117   Ветка EReplicationStateType::UninitializedState
119     Записывает в Storage значение static_cast<uint8*>(FMemory::Malloc(Protocol->InternalTotalSize, Protocol->InternalTotalAlignment))
120     Выходит из ближайшего цикла или switch — break;
121     Операция — ;
123   Ветка EReplicationStateType::ZeroedState
125     Записывает в Storage значение static_cast<uint8*>(FMemory::MallocZeroed(Protocol->InternalTotalSize, Protocol->InternalTotalAlignment))
126     Выходит из ближайшего цикла или switch — break;
127     Операция — ;
129   Ветка EReplicationStateType::DefaultState
131     Записывает в Storage значение static_cast<uint8*>(FMemory::Malloc(Protocol->InternalTotalSize, Protocol->InternalTotalAlignment))
132     Вызывает CloneDefaultState(ObjectInfo->Protocol, Storage)
133     Выходит из ближайшего цикла или switch — break;
134     Операция — ;
136   Ветка EReplicationStateType::CurrentSendState
138     Записывает в Storage значение static_cast<uint8*>(FMemory::Malloc(Protocol->InternalTotalSize, Protocol->InternalTotalAlignment))
139     Вызывает CloneState(Protocol, Storage, ObjectInfo->StateBuffers[(unsigned)EStateBufferType::SendState])
140     Выходит из ближайшего цикла или switch — break;
141     Операция — ;
143   Ветка EReplicationStateType::CurrentRecvState
145     Записывает в Storage значение static_cast<uint8*>(FMemory::Malloc(Protocol->InternalTotalSize, Protocol->InternalTotalAlignment))
146     Вызывает CloneState(Protocol, Storage, ObjectInfo->StateBuffers[(unsigned)EStateBufferType::RecvState])
147     Выходит из ближайшего цикла или switch — break;
150   Ветка default
152     Вызывает check(false)
153     Возвращает nullptr
155 Операция — ;
157 Операция — ++ObjectInfo->AllocationCount
159 Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
161   Вызывает check(Storage != nullptr)
162   Вызывает BaselineStorageValidation.Add(ObjectIndex, Storage)
166 Возвращает static_cast<uint8*>(Storage)
```

<a id="sym-1488683"></a>

## UE::Net::FReplicationStateStorage::FreeBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 169 · function

```
void UE::Net::FReplicationStateStorage::FreeBaseline(uint32 ObjectIndex,uint8 * Storage)
```

AST · строки 169–191

```
171 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfoForObject(ObjectIndex);
172 Если (!ensureMsgf(ObjectInfo != nullptr, TEXT("Trying to free baseline storage pointer %p for object ( InternalIndex: %u ) with no PerObjectInfo."), Storage, ObjectIndex))
174   Завершает вызов без значения
177 Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
179   Объявляет — const int32 RemovedCount = BaselineStorageValidation.RemoveSingle(ObjectIndex, Storage);
180   Вызывает check(RemovedCount == 1)
184 Вызывает FreeState(ObjectInfo->Protocol, Storage)
185 Вызывает FMemory::Free(static_cast<void*>(Storage))
187 Если (0 == --ObjectInfo->AllocationCount)
189   Вызывает FreePerObjectInfoForObject(ObjectIndex)
```

<a id="sym-1488684"></a>

## UE::Net::FReplicationStateStorage::ReserveBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 193 · function

```
FReplicationStateStorage::FBaselineReservation UE::Net::FReplicationStateStorage::ReserveBaseline(uint32 ObjectIndex,EReplicationStateType Base)
```

AST · строки 193–246

```
195 Вызывает LLM_SCOPE_BYTAG(IrisState)
197 Объявляет — FBaselineReservation Reservation;
199 Объявляет — FPerObjectInfo* ObjectInfo = GetOrCreatePerObjectInfoForObject(ObjectIndex);
200 Если (!ensureMsgf(ObjectInfo != nullptr, TEXT("Out of object infos. Max number of object infos is %u."), UsedPerObjectInfos.GetNumBits()))
202   Возвращает Reservation
205 Если (Base == EReplicationStateType::CurrentSendState)
207   Записывает в Reservation.BaselineBaseStorage значение ObjectInfo->StateBuffers[unsigned(EStateBufferType::SendState)]
208   Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
209     Если (!ensureAlways(Reservation.BaselineBaseStorage != nullptr))
211       Возвращает Reservation
215 Иначе
215   Если (Base == EReplicationStateType::CurrentRecvState)
217     Записывает в Reservation.BaselineBaseStorage значение ObjectInfo->StateBuffers[unsigned(EStateBufferType::RecvState)]
218     Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
219       Если (!ensureAlways(Reservation.BaselineBaseStorage != nullptr))
221         Возвращает Reservation
226 Объявляет — const FReplicationProtocol* Protocol = ObjectInfo->Protocol;
227 Записывает в Reservation.ReservedStorage значение static_cast<uint8*>(FMemory::Malloc(Protocol->InternalTotalSize, Protocol->InternalTotalAlignment))
228 Если (Reservation.ReservedStorage == nullptr)
230   Если (ObjectInfo->AllocationCount == 0)
232     Вызывает FreePerObjectInfoForObject(ObjectIndex)
234   Возвращает FBaselineReservation()
237 Операция — ++ObjectInfo->AllocationCount
239 Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
241   Вызывает BaselineStorageValidation.Add(ObjectIndex, Reservation.ReservedStorage)
245 Возвращает Reservation
```

<a id="sym-1488685"></a>

## UE::Net::FReplicationStateStorage::CancelBaselineReservation

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 248 · function

```
void UE::Net::FReplicationStateStorage::CancelBaselineReservation(uint32 ObjectIndex,uint8 * Storage)
```

AST · строки 248–269

```
250 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfoForObject(ObjectIndex);
251 Если (!ensureMsgf(ObjectInfo != nullptr, TEXT("Trying to cancel a baseline reservation with pointer %p for object ( InternalIndex: %u ) with no PerObjectInfo."), Storage, ObjectIndex))
253   Завершает вызов без значения
256 Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
258   Объявляет — const int32 RemovedCount = BaselineStorageValidation.RemoveSingle(ObjectIndex, Storage);
259   Вызывает check(RemovedCount == 1)
263 Вызывает FMemory::Free(static_cast<void*>(Storage))
265 Если (0 == --ObjectInfo->AllocationCount)
267   Вызывает FreePerObjectInfoForObject(ObjectIndex)
```

<a id="sym-1488686"></a>

## UE::Net::FReplicationStateStorage::CommitBaselineReservation

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 271 · function

```
void UE::Net::FReplicationStateStorage::CommitBaselineReservation(uint32 ObjectIndex,uint8 * Storage,EReplicationStateType Base)
```

AST · строки 271–323

```
273 Ветка препроцессора — #if UE_NET_VALIDATE_DC_BASELINES
275   Вызывает check(BaselineStorageValidation.FindPair(ObjectIndex, Storage) != nullptr)
279 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfoForObject(ObjectIndex);
280 Если (!ensureMsgf(ObjectInfo != nullptr, TEXT("Trying to commit baseline storage pointer %p for object ( InternalIndex: %u ) with no PerObjectInfo."), Storage, ObjectIndex))
282   Завершает вызов без значения
285 Объявляет — const FReplicationProtocol* Protocol = ObjectInfo->Protocol;
287 Выбор ветви — switch (Base)
289   Ветка EReplicationStateType::UninitializedState
291     Выходит из ближайшего цикла или switch — break;
292     Операция — ;
294   Ветка EReplicationStateType::ZeroedState
296     Вызывает FMemory::Memzero(Storage, Protocol->InternalTotalSize)
297     Выходит из ближайшего цикла или switch — break;
298     Операция — ;
300   Ветка EReplicationStateType::DefaultState
302     Вызывает CloneDefaultState(ObjectInfo->Protocol, Storage)
303     Выходит из ближайшего цикла или switch — break;
304     Операция — ;
306   Ветка EReplicationStateType::CurrentSendState
308     Вызывает CloneState(Protocol, Storage, ObjectInfo->StateBuffers[(unsigned)EStateBufferType::SendState])
309     Выходит из ближайшего цикла или switch — break;
310     Операция — ;
312   Ветка EReplicationStateType::CurrentRecvState
314     Вызывает CloneState(Protocol, Storage, ObjectInfo->StateBuffers[(unsigned)EStateBufferType::RecvState])
315     Выходит из ближайшего цикла или switch — break;
318   Ветка default
320     Выходит из ближайшего цикла или switch — break;
322 Операция — ;
```

<a id="sym-1488687"></a>

## UE::Net::FReplicationStateStorage::GetOrCreatePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 325 · function

```
FReplicationStateStorage::FPerObjectInfo * UE::Net::FReplicationStateStorage::GetOrCreatePerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 325–349

```
327 Объявляет — ObjectInfoIndexType& InfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
328 Если (InfoIndex == InvalidObjectInfoIndex)
330   Объявляет — const ObjectInfoIndexType NewInfoIndex = AllocPerObjectInfo();
331   Если (NewInfoIndex == InvalidObjectInfoIndex)
333     Возвращает nullptr
335   Записывает в InfoIndex значение NewInfoIndex
337   Объявляет — FPerObjectInfo& ObjectInfo = ObjectInfos[NewInfoIndex];
340   Объявляет — const Private::FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectData(ObjectIndex);
341   Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
342   Записывает в ObjectInfo.Protocol значение Protocol
343   Записывает в ObjectInfo.StateBuffers[(unsigned)EStateBufferType::SendState] значение NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex)
344   Записывает в ObjectInfo.StateBuffers[(unsigned)EStateBufferType::RecvState] значение ReplicatedObjectData.ReceiveStateBuffer
345   Возвращает &ObjectInfo
348 Возвращает &ObjectInfos[InfoIndex]
```

<a id="sym-1488688"></a>

## UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 351 · function

```
FReplicationStateStorage::FPerObjectInfo * UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 351–360

```
353 Объявляет — const ObjectInfoIndexType InfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
354 Если (InfoIndex == InvalidObjectInfoIndex)
356   Возвращает nullptr
359 Возвращает &ObjectInfos[InfoIndex]
```

<a id="sym-1488689"></a>

## UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 362 · function

```
const FReplicationStateStorage::FPerObjectInfo * UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject(uint32 ObjectIndex) const
```

AST · строки 362–371

```
364 Объявляет — const ObjectInfoIndexType InfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
365 Если (InfoIndex == InvalidObjectInfoIndex)
367   Возвращает nullptr
370 Возвращает &ObjectInfos[InfoIndex]
```

<a id="sym-1488690"></a>

## UE::Net::FReplicationStateStorage::FreePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 373 · function

```
void UE::Net::FReplicationStateStorage::FreePerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 373–381

```
375 Объявляет — ObjectInfoIndexType& InfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
376 Если (InfoIndex != InvalidObjectInfoIndex)
378   Вызывает FreePerObjectInfo(InfoIndex)
379   Записывает в InfoIndex значение InvalidObjectInfoIndex
```

<a id="sym-1488691"></a>

## UE::Net::FReplicationStateStorage::AllocPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 383 · function

```
FReplicationStateStorage::ObjectInfoIndexType UE::Net::FReplicationStateStorage::AllocPerObjectInfo()
```

AST · строки 383–402

```
385 Объявляет — const uint32 InfoIndex = UsedPerObjectInfos.FindFirstZero();
386 Если (InfoIndex != FNetBitArray::InvalidIndex)
388   Вызывает UsedPerObjectInfos.SetBit(InfoIndex)
390   Если (InfoIndex >= uint32(ObjectInfos.Num()))
392     Вызывает ObjectInfos.Add(ObjectInfoGrowCount)
395   Объявляет — FPerObjectInfo& ObjectInfo = ObjectInfos[InfoIndex];
396   Записывает в ObjectInfo значение FPerObjectInfo()
398   Возвращает static_cast<ObjectInfoIndexType>(InfoIndex)
401 Возвращает InvalidObjectInfoIndex
```

<a id="sym-1488692"></a>

## UE::Net::FReplicationStateStorage::FreePerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 404 · function

```
void UE::Net::FReplicationStateStorage::FreePerObjectInfo(ObjectInfoIndexType Index)
```

Передаёт управление UsedPerObjectInfos.ClearBit с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает UsedPerObjectInfos.ClearBit(Index)
```

<a id="sym-1488693"></a>

## UE::Net::FReplicationStateStorage::CloneState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 409 · function

```
void UE::Net::FReplicationStateStorage::CloneState(const FReplicationProtocol * Protocol,uint8 * TargetState,const uint8 * SourceState)
```

Передаёт управление Private::FReplicationProtocolOperationsInternal::CloneQuantizedState с аргументами SerializationContext, TargetState, SourceState, Protocol. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает Private::FReplicationProtocolOperationsInternal::CloneQuantizedState(SerializationContext, TargetState, SourceState, Protocol)
```

<a id="sym-1488694"></a>

## UE::Net::FReplicationStateStorage::CloneDefaultState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 414 · function

```
void UE::Net::FReplicationStateStorage::CloneDefaultState(const FReplicationProtocol * Protocol,uint8 * TargetState)
```

AST · строки 414–419

```
417 Вызывает FReplicationProtocolOperations::InitializeFromDefaultState(SerializationContext, TargetState, Protocol)
418 Вызывает check(!SerializationContext.HasError())
```

<a id="sym-1488695"></a>

## UE::Net::FReplicationStateStorage::FreeState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.cpp, строка 421 · function

```
void UE::Net::FReplicationStateStorage::FreeState(const FReplicationProtocol * Protocol,uint8 * State)
```

AST · строки 421–428

```
423 Если (EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::HasDynamicState))
425   Вызывает Private::FReplicationProtocolOperationsInternal::FreeDynamicState(SerializationContext, State, Protocol)
426   Вызывает check(!SerializationContext.HasError())
```

<a id="sym-1488696"></a>

## UE::Net::FReplicationStateStorage::FBaselineReservation::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 55 · function

```
bool UE::Net::FReplicationStateStorage::FBaselineReservation::IsValid() const
```

Результат определяет оператор != для левого операнда ReservedStorage и правого операнда nullptr.

AST · строки 55–55

```
55 Возвращает ReservedStorage != nullptr
```

<a id="sym-1488697"></a>

## UE::Net::FReplicationStateStorage::FReplicationStateStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 67 · prototype

```
UE::Net::FReplicationStateStorage::FReplicationStateStorage()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488676)

<a id="sym-1488698"></a>

## UE::Net::FReplicationStateStorage::~FReplicationStateStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 68 · prototype

```
UE::Net::FReplicationStateStorage::~FReplicationStateStorage()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488677)

<a id="sym-1488699"></a>

## UE::Net::FReplicationStateStorage::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 70 · prototype

```
void UE::Net::FReplicationStateStorage::Init(FReplicationStateStorageInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488678)

<a id="sym-1488700"></a>

## UE::Net::FReplicationStateStorage::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 71 · prototype

```
void UE::Net::FReplicationStateStorage::Deinit()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488679)

<a id="sym-1488701"></a>

## UE::Net::FReplicationStateStorage::GetState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 77 · prototype

```
const uint8 * UE::Net::FReplicationStateStorage::GetState(uint32 ObjectIndex,EReplicationStateType Base) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488681)

Комментарий исходника

```
Returns a buffer to a state of the requested type. Only supports CurrentSendState and CurrentRecvState. May return null
for example if requesting CurrentSendState on the receiving end. Returned pointer may not be written to.
```

<a id="sym-1488702"></a>

## UE::Net::FReplicationStateStorage::AllocBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 86 · prototype

```
uint8 * UE::Net::FReplicationStateStorage::AllocBaseline(uint32 ObjectIndex,EReplicationStateType Base)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488682)

Комментарий исходника

```
Allocates an internal state buffer large enough to accommodate the entire internal state, including init state,
for an object and initializes it to the desired state, using cloning if needed.
Returns a non-null pointer if there's memory to fulfill the request.
If the requested state type is "Uninitialized" the memory must be properly initialized, zeroed or copied from other state,
before calling FreeBaseline!
```

<a id="sym-1488703"></a>

## UE::Net::FReplicationStateStorage::FreeBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 88 · prototype

```
void UE::Net::FReplicationStateStorage::FreeBaseline(uint32 ObjectIndex,uint8 * Storage)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488683)

Комментарий исходника

```
Frees a baseline allocated with AllocBaseline(). The Storage must have been properly initialized as any dynamic state will be freed as well.
```

<a id="sym-1488704"></a>

## UE::Net::FReplicationStateStorage::ReserveBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 95 · prototype

```
FBaselineReservation UE::Net::FReplicationStateStorage::ReserveBaseline(uint32 ObjectIndex,EReplicationStateType Base)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488684)

Комментарий исходника

```
Allocates memory for a baseline but does not initialize it.
The memory should either be committed or canceled. A committed baseline
must later be freed.
```

<a id="sym-1488705"></a>

## UE::Net::FReplicationStateStorage::CancelBaselineReservation

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 97 · prototype

```
void UE::Net::FReplicationStateStorage::CancelBaselineReservation(uint32 ObjectIndex,uint8 * Storage)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488685)

Комментарий исходника

```
Cancels a baseline reservation. The pointer is invalid to use after this call.
```

<a id="sym-1488706"></a>

## UE::Net::FReplicationStateStorage::CommitBaselineReservation

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 102 · prototype

```
void UE::Net::FReplicationStateStorage::CommitBaselineReservation(uint32 ObjectIndex,uint8 * Storage,EReplicationStateType Base)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488686)

Комментарий исходника

```
Initializes a buffer previously returned by ReserveBaseline. The Base must identical to that in the ReserveBaseline call.
The baseline should later be freed by FreeBaseline.
```

<a id="sym-1488707"></a>

## UE::Net::FReplicationStateStorage::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 105 · prototype

```
void UE::Net::FReplicationStateStorage::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488680)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1488708"></a>

## UE::Net::FReplicationStateStorage::GetOrCreatePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 132 · prototype

```
FPerObjectInfo * UE::Net::FReplicationStateStorage::GetOrCreatePerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488687)

<a id="sym-1488709"></a>

## UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 133 · prototype

```
FPerObjectInfo * UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488688)

<a id="sym-1488710"></a>

## UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 134 · prototype

```
const FPerObjectInfo * UE::Net::FReplicationStateStorage::GetPerObjectInfoForObject(uint32 ObjectIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1488711"></a>

## UE::Net::FReplicationStateStorage::FreePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 135 · prototype

```
void UE::Net::FReplicationStateStorage::FreePerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488690)

<a id="sym-1488712"></a>

## UE::Net::FReplicationStateStorage::AllocPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 137 · prototype

```
ObjectInfoIndexType UE::Net::FReplicationStateStorage::AllocPerObjectInfo()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488691)

<a id="sym-1488713"></a>

## UE::Net::FReplicationStateStorage::FreePerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 138 · prototype

```
void UE::Net::FReplicationStateStorage::FreePerObjectInfo(ObjectInfoIndexType Index)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488692)

<a id="sym-1488714"></a>

## UE::Net::FReplicationStateStorage::CloneState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 140 · prototype

```
void UE::Net::FReplicationStateStorage::CloneState(const FReplicationProtocol * Protocol,uint8 * TargetState,const uint8 * SourceState)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488693)

<a id="sym-1488715"></a>

## UE::Net::FReplicationStateStorage::CloneDefaultState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 141 · prototype

```
void UE::Net::FReplicationStateStorage::CloneDefaultState(const FReplicationProtocol * Protocol,uint8 * TargetState)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488694)

<a id="sym-1488716"></a>

## UE::Net::FReplicationStateStorage::FreeState

Source/Runtime/Net/Iris/Private/Iris/ReplicationState/ReplicationStateStorage.h, строка 142 · prototype

```
void UE::Net::FReplicationStateStorage::FreeState(const FReplicationProtocol * Protocol,uint8 * State)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488695)

<a id="sym-1488717"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::FReliableSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 44 · function

```
UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::FReliableSendQueue()
```

AST · строки 44–47

```
45 Инициализирует — : MaxPreQueueCount(AttachmentReplicationCVars::ReliableRPCQueueSize)
46 Пустое тело функции.
```

<a id="sym-1488718"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::HasUnsentBlobs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 49 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::HasUnsentBlobs() const
```

AST · строки 49–52

```
51 Возвращает PreQueue.Num() > 0 || ReliableQueue.HasUnsentBlobs()
```

<a id="sym-1488719"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::CanSendBlobs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 54 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::CanSendBlobs() const
```

Возвращает результат ReliableQueue.HasUnsentBlobs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает ReliableQueue.HasUnsentBlobs()
```

<a id="sym-1488720"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 59 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::IsSafeToDestroy() const
```

Возвращает результат ReliableQueue.IsSafeToDestroy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает ReliableQueue.IsSafeToDestroy()
```

<a id="sym-1488721"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::IsAllSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 64 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::IsAllSentAndAcked() const
```

AST · строки 64–67

```
66 Возвращает PreQueue.Num() == 0 && ReliableQueue.IsAllSentAndAcked()
```

<a id="sym-1488722"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::IsSendWindowFull

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 69 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::IsSendWindowFull() const
```

Возвращает результат ReliableQueue.IsSendWindowFull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает ReliableQueue.IsSendWindowFull()
```

<a id="sym-1488723"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::GetUnsentBlobCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 74 · function

```
uint32 UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::GetUnsentBlobCount() const
```

AST · строки 74–77

```
76 Возвращает ReliableQueue.GetUnsentBlobCount() + static_cast<uint32>(PreQueue.Num())
```

<a id="sym-1488724"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 79 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::Enqueue(TArrayView<const TRefCountPtr<FNetBlob>> Attachments)
```

AST · строки 79–113

```
82 Объявляет — const uint32 PreQueueCount = static_cast<uint32>(PreQueue.Num());
83 Объявляет — const uint32 AttachmentCount = static_cast<uint32>(Attachments.Num());
86 Если (AttachmentCount + PreQueueCount > MaxPreQueueCount)
88   Вызывает ensureMsgf(false, TEXT("%u reliable RPCs not enqueued as adding them would exceed the current MaxPreQueueCount (%u)"), AttachmentCount, MaxPreQueueCount)
89   Возвращает false
92 Объявляет — uint32 QueuedCount = 0;
93 Если (PreQueueCount == 0)
95   Перебор — for (const TRefCountPtr<FNetBlob>& Attachment : Attachments)
97     Если (!ReliableQueue.Enqueue(Attachment))
99       Выходит из ближайшего цикла или switch — break;
102     Операция — ++QueuedCount
106 Объявляет — const uint32 AddToPreQueueCount = AttachmentCount - QueuedCount;
107 Если (AddToPreQueueCount > 0)
109   Вызывает PreQueue.Append(Attachments.GetData() + QueuedCount, AddToPreQueueCount)
112 Возвращает true
```

<a id="sym-1488725"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 115 · function

```
uint32 UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::Serialize(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReliableNetBlobQueue::FReplicationRecord & OutRecord)
```

AST · строки 115–125

```
117 Если (RefHandle.IsValid())
119   Возвращает ReliableQueue.SerializeWithObject(Context, RefHandle, OutRecord)
121 Иначе
123   Возвращает ReliableQueue.Serialize(Context, OutRecord)
```

<a id="sym-1488726"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 127 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,const FReliableNetBlobQueue::FReplicationRecord & Record,bool & bOutMarkHasAttachmentsToSendDirty)
```

AST · строки 127–136

```
129 Вызывает ReliableQueue.ProcessPacketDeliveryStatus(Status, Record)
130 Если (Status == EPacketDeliveryStatus::Delivered && Record.IsValid())
132   Объявляет — const uint32 PreUnsentBlobCount = ReliableQueue.GetUnsentBlobCount();
133   Вызывает PopulateQueueFromPreQueue()
134   Записывает в bOutMarkHasAttachmentsToSendDirty значение ReliableQueue.GetUnsentBlobCount() > PreUnsentBlobCount
```

<a id="sym-1488727"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::CommitReplicationRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 138 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::CommitReplicationRecord(const FReliableNetBlobQueue::FReplicationRecord & Record)
```

Передаёт управление ReliableQueue.CommitReplicationRecord с аргументами Record. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает ReliableQueue.CommitReplicationRecord(Record)
```

<a id="sym-1488728"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::GetUnreliableCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 143 · function

```
SIZE_T UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::GetUnreliableCount() const
```

AST · строки 143–157

```
145 Объявляет — SIZE_T UnreliableCount = 0;
148 Перебор — for (const TRefCountPtr<FNetBlob>& BlobRef : PreQueue)
150   Объявляет — const FNetBlob* Blob = BlobRef.GetReference();
151   Обновляет UnreliableCount операцией += с Blob && !Blob->IsReliable() ? 1 : 0
154 Обновляет UnreliableCount операцией += с ReliableQueue.GetUnreliableCount()
156 Возвращает UnreliableCount
```

<a id="sym-1488729"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::DropUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 159 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::DropUnreliable()
```

AST · строки 159–169

```
162 Вызывает PreQueue.RemoveAll([](const TRefCountPtr<FNetBlob>& BlobRef) { const FNetBlob* Blob = BlobRef.GetReference(); return Blob == nullptr || !Blob->IsReliable(); })
168 Вызывает ReliableQueue.DropUnreliable()
```

<a id="sym-1488730"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::DropUnreliable::__anonccdd62c60102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 163 · function

```
UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::DropUnreliable::__anonccdd62c60102(const TRefCountPtr<FNetBlob>& BlobRef)
```

Лямбда AST · строки 163–166

```
162 Захват лямбды — []
164 Объявляет — const FNetBlob* Blob = BlobRef.GetReference();
165 Возвращает Blob == nullptr || !Blob->IsReliable()
```

<a id="sym-1488731"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::PopulateQueueFromPreQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 172 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::FReliableSendQueue::PopulateQueueFromPreQueue()
```

AST · строки 172–200

```
174 Объявляет — const uint32 AttachmentCount = static_cast<uint32>(PreQueue.Num());
175 Если (AttachmentCount == 0)
177   Завершает вызов без значения
181 Объявляет — TArray<TRefCountPtr<FNetBlob>> PrevPreQueue = MoveTemp(PreQueue);
182 Объявляет — TArrayView<const TRefCountPtr<FNetBlob>> Attachments = MakeArrayView(PrevPreQueue);
184 Объявляет — uint32 QueuedCount = 0;
185 Перебор — for (const TRefCountPtr<FNetBlob>& Attachment : Attachments)
187   Если (!ReliableQueue.Enqueue(Attachment))
189     Выходит из ближайшего цикла или switch — break;
192   Операция — ++QueuedCount
195 Объявляет — const uint32 AddToPreQueueCount = AttachmentCount - QueuedCount;
196 Если (AddToPreQueueCount > 0)
198   Вызывает PreQueue.Append(Attachments.GetData() + QueuedCount, AddToPreQueueCount)
```

<a id="sym-1488732"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 207 · function

```
UE::Net::Private::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue()
```

AST · строки 207–211

```
208 Инициализирует — : ReliableQueue(nullptr) , MaxUnreliableCount(AttachmentReplicationCVars::UnreliableRPCQueueSize)
210 Пустое тело функции.
```

<a id="sym-1488733"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::~FNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 213 · function

```
UE::Net::Private::FNetObjectAttachmentSendQueue::~FNetObjectAttachmentSendQueue()
```

AST · строки 213–216

```
215 Операция — delete ReliableQueue
```

<a id="sym-1488734"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 218 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::Enqueue(TArrayView<const TRefCountPtr<FNetBlob>> Attachments)
```

AST с фрагментами · строки 218–247

```
220 Объявляет — const FNetBlobCreationInfo& CreationInfo = Attachments[0]->GetCreationInfo();
221 Если (EnumHasAnyFlags(CreationInfo.Flags, ENetBlobFlags::Reliable | ENetBlobFlags::Ordered))
223   Если (ReliableQueue == nullptr)
225     Записывает в ReliableQueue значение new FReliableSendQueue()
228   Возвращает ReliableQueue->Enqueue(Attachments)
230 Иначе
232   Объявляет — const SIZE_T TotalCountNeeded = UnreliableQueue.Count() + Attachments.Num();
233   Если (TotalCountNeeded > MaxUnreliableCount)
235     Вызывает UE_LOG(LogIris, Verbose, TEXT("Dropping old RPCs due to too many unreliable attachments: %" SIZE_T_FMT " max: %u"), UnreliableQueue.Count(), MaxUnreliableCount)
236     Объявляет — const SIZE_T PopCount = FPlatformMath::Min(TotalCountNeeded - MaxUnreliableCount, UnreliableQueue.Count());
237     Вызывает UnreliableQueue.Pop(PopCount)
240   Перебор — for (const TRefCountPtr<FNetBlob>& Attachment : Attachments)
242     Вызывает UnreliableQueue.Enqueue(Attachment)
246 Возвращает true
```

<a id="sym-1488735"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::GetUnreliableCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 249 · function

```
SIZE_T UE::Net::Private::FNetObjectAttachmentSendQueue::GetUnreliableCount() const
```

AST · строки 249–260

```
251 Объявляет — SIZE_T UnreliableCount = 0;
253 Обновляет UnreliableCount операцией += с UnreliableQueue.Count()
254 Если (ReliableQueue)
256   Обновляет UnreliableCount операцией += с ReliableQueue->GetUnreliableCount()
259 Возвращает UnreliableCount
```

<a id="sym-1488736"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::DropUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 262 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::DropUnreliable(bool & bOutHasUnsent)
```

AST · строки 262–274

```
264 Вызывает UnreliableQueue.Empty()
265 Если (ReliableQueue)
267   Вызывает ReliableQueue->DropUnreliable()
268   Записывает в bOutHasUnsent значение ReliableQueue->HasUnsentBlobs()
270 Иначе
272   Записывает в bOutHasUnsent значение false
```

<a id="sym-1488737"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::GetReliableCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 276 · function

```
SIZE_T UE::Net::Private::FNetObjectAttachmentSendQueue::GetReliableCount() const
```

AST · строки 276–284

```
278 Если (ReliableQueue == nullptr)
280   Возвращает 0
283 Возвращает ReliableQueue->GetUnsentBlobCount()
```

<a id="sym-1488738"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 286 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsent() const
```

AST · строки 286–289

```
288 Возвращает !UnreliableQueue.IsEmpty() || (ReliableQueue != nullptr && ReliableQueue->HasUnsentBlobs())
```

<a id="sym-1488739"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsentUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 291 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsentUnreliable() const
```

AST · строки 291–294

```
293 Возвращает !UnreliableQueue.IsEmpty()
```

<a id="sym-1488740"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 296 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllSentAndAcked() const
```

AST · строки 296–299

```
298 Возвращает UnreliableQueue.IsEmpty() && (ReliableQueue == nullptr || ReliableQueue->IsAllSentAndAcked())
```

<a id="sym-1488741"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllReliableSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 301 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllReliableSentAndAcked() const
```

AST · строки 301–304

```
303 Возвращает ReliableQueue == nullptr || ReliableQueue->IsAllSentAndAcked()
```

<a id="sym-1488742"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::CanSendMoreReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 306 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::CanSendMoreReliableAttachments() const
```

AST · строки 306–309

```
308 Возвращает ReliableQueue == nullptr || !ReliableQueue->IsSendWindowFull()
```

<a id="sym-1488743"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 311 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::IsSafeToDestroy() const
```

AST · строки 311–314

```
313 Возвращает UnreliableQueue.IsEmpty() && (ReliableQueue == nullptr || ReliableQueue->IsSafeToDestroy())
```

<a id="sym-1488744"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::SetUnreliableQueueCapacity

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 316 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::SetUnreliableQueueCapacity(uint32 QueueCapacity)
```

AST с фрагментами · строки 316–330

```
319 Записывает в MaxUnreliableCount значение QueueCapacity
321 Объявляет — const SIZE_T UnreliableCount = UnreliableQueue.Count();
322 Если (QueueCapacity >= UnreliableCount)
324   Завершает вызов без значения
327 Объявляет — const SIZE_T DropCount = UnreliableCount - QueueCapacity;
328 Вызывает UE_LOG(LogIris, Warning, TEXT("Dropping %" SIZE_T_FMT " attachments due to change in unreliable queue capacity to %u"), DropCount, QueueCapacity)
329 Вызывает UnreliableQueue.Pop(DropCount)
```

<a id="sym-1488745"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 332 · function

```
EAttachmentWriteStatus UE::Net::Private::FNetObjectAttachmentSendQueue::Serialize(FNetSerializationContext & Context,FNetRefHandle RefHandle,FNetObjectAttachmentSendQueue::FCommitRecord & OutRecord,bool & bOutHasUnsentAttachments)
```

AST · строки 332–425

```
334 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
336 Объявляет — FCommitRecord ReplicationRecord;
338 Объявляет — const uint32 UnsentReliableCount = (ReliableQueue != nullptr ? ReliableQueue->GetUnsentBlobCount() : 0U);
339 Объявляет — const bool bCanSendReliableAttachments = UnsentReliableCount > 0 && ReliableQueue->CanSendBlobs();
340 Объявляет — const bool bHasUnreliableAttachments = !UnreliableQueue.IsEmpty();
341 Если (!(bCanSendReliableAttachments || bHasUnreliableAttachments))
344   Вызывает Writer.DoOverflow()
345   Записывает в OutRecord значение ReplicationRecord
346   Записывает в bOutHasUnsentAttachments значение false
348   Если (UnsentReliableCount > 0)
351     Возвращает EAttachmentWriteStatus::ReliableWindowFull
353   Иначе
355     Возвращает EAttachmentWriteStatus::NoAttachments
359 Вызывает UE_NET_TRACE_SCOPE(RPCs, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
361 Вызывает Writer.WriteBool(bCanSendReliableAttachments)
362 Объявляет — const uint32 HasUnreliableAttachmentsWritePos = Writer.GetPosBits();
363 Вызывает Writer.WriteBool(bHasUnreliableAttachments)
365 Если (Writer.IsOverflown())
367   Записывает в OutRecord значение ReplicationRecord
368   Записывает в bOutHasUnsentAttachments значение true
369   Возвращает EAttachmentWriteStatus::BitstreamOverflow
372 Объявляет — uint32 SerializedReliableCount = 0;
373 Если (bCanSendReliableAttachments)
375   Вызывает UE_NET_TRACE_SCOPE(Ordered, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
376   Записывает в SerializedReliableCount значение SerializeReliable(Context, RefHandle, ReplicationRecord.ReliableReplicationRecord)
378   Если (SerializedReliableCount == 0)
380     Вызывает Writer.DoOverflow()
381     Записывает в OutRecord значение ReplicationRecord
382     Записывает в bOutHasUnsentAttachments значение true
383     Возвращает EAttachmentWriteStatus::BitstreamOverflow
388 Объявляет — EAttachmentWriteStatus WriteStatus = EAttachmentWriteStatus::Success;
390 Объявляет — uint32 SerializedUnreliableCount = 0;
391 Если (bHasUnreliableAttachments)
393   Вызывает UE_NET_TRACE_SCOPE(Unreliable, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
394   Записывает в SerializedUnreliableCount значение SerializeUnreliable(Context, RefHandle, ReplicationRecord.UnreliableCommitRecord)
395   Если (SerializedUnreliableCount == 0)
398     Если (SerializedReliableCount == 0)
400       Вызывает Writer.DoOverflow()
402       Записывает в WriteStatus значение EAttachmentWriteStatus::BitstreamOverflow
405     Иначе
407       Объявляет — FNetBitStreamWriteScope WriteScope(Writer, HasUnreliableAttachmentsWritePos);
408       Вызывает Writer.WriteBool(false)
413 Если (WriteStatus == EAttachmentWriteStatus::Success)
416   Если (UnsentReliableCount > 0 && !bCanSendReliableAttachments)
418     Записывает в WriteStatus значение EAttachmentWriteStatus::ReliableWindowFull
422 Записывает в OutRecord значение ReplicationRecord
423 Записывает в bOutHasUnsentAttachments значение (SerializedReliableCount < UnsentReliableCount) || (SerializedUnreliableCount < UnreliableQueue.Count())
424 Возвращает WriteStatus
```

<a id="sym-1488746"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 427 · function

```
uint32 UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeReliable(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReliableNetBlobQueue::FReplicationRecord & OutRecord)
```

Возвращает результат ReliableQueue->Serialize с аргументами Context, RefHandle, OutRecord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает ReliableQueue->Serialize(Context, RefHandle, OutRecord)
```

<a id="sym-1488747"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 432 · function

```
uint32 UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeUnreliable(FNetSerializationContext & Context,FNetRefHandle RefHandle,FUnreliableReplicationRecord & OutRecord)
```

AST · строки 432–494

```
434 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
435 Объявляет — const FObjectReferenceCache* ObjectReferenceCache = Context.GetInternalContext()->ObjectReferenceCache;
437 Объявляет — uint32 SerializedUnreliableCount = 0;
438 Объявляет — uint32 PrevHasMoreAttachmentsWritePos = 0;
439 Объявляет — const bool bSerializeWithObject = RefHandle.IsValid();
440 Цикл — for (SIZE_T AttachmentIt = 0, AttachmentEndIt = UnreliableQueue.Count(); AttachmentIt != AttachmentEndIt; ++AttachmentIt)
442   Объявляет — FNetBitStreamRollbackScope RollbackScope(*Writer);
443   Объявляет — FNetExportRollbackScope ExportScope(Context);
445   Объявляет — const TRefCountPtr<FNetBlob>& Attachment = UnreliableQueue.PeekAtOffsetNoCheck(AttachmentIt);
448   Объявляет — FNetExportContext* ExportContext = Attachment->HasExports() ? Context.GetExportContext() : nullptr;
449   Если (ExportContext)
451     Вызывает ObjectReferenceCache->AddPendingExports(Context, Attachment->CallGetNetObjectReferenceExports())
452     Вызывает ExportContext->AddPendingExports(Attachment->CallGetNetTokenExports())
455   Вызывает Attachment->SerializeCreationInfo(Context, Attachment->GetCreationInfo())
456   Если (bSerializeWithObject)
458     Вызывает Attachment->SerializeWithObject(Context, RefHandle)
460   Иначе
462     Вызывает Attachment->Serialize(Context)
465   Объявляет — const uint32 HasMoreAttachmentsWritePos = Writer->GetPosBits();
466   Объявляет — const bool bHasMoreAttachments = AttachmentIt + 1 != AttachmentEndIt;
467   Вызывает Writer->WriteBool(bHasMoreAttachments)
469   Если (Writer->IsOverflown())
472     Вызывает ExportScope.Rollback()
475     Вызывает RollbackScope.Rollback()
476     Если (SerializedUnreliableCount > 0)
478       Объявляет — FNetBitStreamWriteScope WriteScope(*Writer, PrevHasMoreAttachmentsWritePos);
479       Вызывает Writer->WriteBool(false)
482     Выходит из ближайшего цикла или switch — break;
484   Иначе
486     Операция — ++SerializedUnreliableCount
487     Записывает в PrevHasMoreAttachmentsWritePos значение HasMoreAttachmentsWritePos
490 Объявляет — FUnreliableReplicationRecord ReplicationRecord;
491 Записывает в ReplicationRecord.Record значение SerializedUnreliableCount
492 Записывает в OutRecord значение ReplicationRecord
493 Возвращает SerializedUnreliableCount
```

<a id="sym-1488748"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::CommitReplicationRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 496 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::CommitReplicationRecord(const FNetObjectAttachmentSendQueue::FCommitRecord & Record)
```

AST · строки 496–506

```
498 Если (Record.UnreliableCommitRecord.IsValid())
500   Вызывает UnreliableQueue.PopNoCheck(Record.UnreliableCommitRecord.Record)
502 Если (Record.ReliableReplicationRecord.IsValid())
504   Вызывает ReliableQueue->CommitReplicationRecord(Record.ReliableReplicationRecord)
```

<a id="sym-1488749"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 508 · function

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,const FNetObjectAttachmentSendQueue::FReliableReplicationRecord & Record,bool & bOutMarkHasAttachmentsToSendDirty)
```

AST · строки 508–517

```
510 Записывает в bOutMarkHasAttachmentsToSendDirty значение false
511 Если (ReliableQueue == nullptr)
513   Завершает вызов без значения
516 Вызывает ReliableQueue->ProcessPacketDeliveryStatus(Status, Record, bOutMarkHasAttachmentsToSendDirty)
```

<a id="sym-1488750"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 519 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::Enqueue(ENetObjectAttachmentType Type,uint32 ObjectIndex,TArrayView<const TRefCountPtr<FNetBlob>> Attachments)
```

AST · строки 519–528

```
521 Объявляет — FNetObjectAttachmentSendQueue* Queue = GetOrCreateQueue(Type, ObjectIndex);
522 Если (!ensureMsgf(Queue != nullptr, TEXT("Too many objects being targeted by Attachments simultaneously: %d"), ObjectToQueue.Num()))
524   Возвращает false
527 Возвращает Queue->Enqueue(Attachments)
```

<a id="sym-1488751"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 530 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 530–539

```
532 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
533 Если (Queue == nullptr)
535   Возвращает false
538 Возвращает Queue->HasUnsent()
```

<a id="sym-1488752"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentUnreliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 541 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentUnreliableAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 541–550

```
543 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
544 Если (Queue == nullptr)
546   Возвращает false
549 Возвращает Queue->HasUnsentUnreliable()
```

<a id="sym-1488753"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::IsAllSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 552 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::IsAllSentAndAcked(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 552–561

```
554 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
555 Если (Queue == nullptr)
557   Возвращает true
560 Возвращает Queue->IsAllSentAndAcked()
```

<a id="sym-1488754"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::IsAllReliableSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 563 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::IsAllReliableSentAndAcked(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 563–572

```
565 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
566 Если (Queue == nullptr)
568   Возвращает true
571 Возвращает Queue->IsAllSentAndAcked()
```

<a id="sym-1488755"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::AreAllObjectsReliableSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 574 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::AreAllObjectsReliableSentAndAcked() const
```

AST · строки 574–593

```
576 Перебор — for (const auto& ObjectQueuePair : ObjectToQueue)
578   Если (!ObjectQueuePair.Value.IsAllReliableSentAndAcked())
580     Возвращает false
584 Перебор — for (const TUniquePtr<FNetObjectAttachmentSendQueue>& SpecialQueue : SpecialQueues)
586   Если (SpecialQueue.IsValid() && !SpecialQueue->IsAllReliableSentAndAcked())
588     Возвращает false
592 Возвращает true
```

<a id="sym-1488756"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::CanSendMoreReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 595 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::CanSendMoreReliableAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 595–604

```
597 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
598 Если (Queue == nullptr)
600   Возвращает true
603 Возвращает Queue->CanSendMoreReliableAttachments()
```

<a id="sym-1488757"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 606 · function

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::IsSafeToDestroy(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 606–615

```
608 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
609 Если (Queue == nullptr)
611   Возвращает true
614 Возвращает Queue->IsSafeToDestroy()
```

<a id="sym-1488758"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::DropAllAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 617 · function

```
void UE::Net::Private::FNetObjectAttachmentsWriter::DropAllAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

Передаёт управление ObjectToQueue.Remove с аргументами ObjectIndex. Сам вызов записан как отдельная инструкция.

AST · строки 617–620

```
619 Вызывает ObjectToQueue.Remove(ObjectIndex)
```

<a id="sym-1488759"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetReliableAttachmentCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 622 · function

```
SIZE_T UE::Net::Private::FNetObjectAttachmentsWriter::GetReliableAttachmentCount(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 622–631

```
624 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
625 Если (Queue == nullptr)
627   Возвращает 0
630 Возвращает Queue->GetReliableCount()
```

<a id="sym-1488760"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetUnreliableAttachmentCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 633 · function

```
SIZE_T UE::Net::Private::FNetObjectAttachmentsWriter::GetUnreliableAttachmentCount(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 633–642

```
635 Объявляет — const FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
636 Если (Queue == nullptr)
638   Возвращает 0
641 Возвращает Queue->GetUnreliableCount()
```

<a id="sym-1488761"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::DropUnreliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 644 · function

```
void UE::Net::Private::FNetObjectAttachmentsWriter::DropUnreliableAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex,bool & bOutHasUnsentAttachments)
```

AST · строки 644–658

```
646 Объявляет — FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
647 Если (Queue == nullptr)
649   Записывает в bOutHasUnsentAttachments значение false
650   Завершает вызов без значения
653 Вызывает Queue->DropUnreliable(bOutHasUnsentAttachments)
654 Если (!bOutHasUnsentAttachments && Queue->IsSafeToDestroy())
656   Вызывает ObjectToQueue.Remove(ObjectIndex)
```

<a id="sym-1488762"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 660 · function

```
EAttachmentWriteStatus UE::Net::Private::FNetObjectAttachmentsWriter::Serialize(FNetSerializationContext & Context,ENetObjectAttachmentType Type,uint32 ObjectIndex,const FNetRefHandle RefHandle,FNetObjectAttachmentsWriter::FCommitRecord & OutRecord,bool & bOutHasUnsentAttachments)
```

AST · строки 660–674

```
662 Объявляет — FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
664 Если (ensure(Queue != nullptr))
666   Возвращает Queue->Serialize(Context, RefHandle, OutRecord, bOutHasUnsentAttachments)
668 Иначе
670   Записывает в OutRecord значение FCommitRecord()
671   Записывает в bOutHasUnsentAttachments значение false
672   Возвращает EAttachmentWriteStatus::NoAttachments
```

<a id="sym-1488763"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::CommitReplicationRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 676 · function

```
void UE::Net::Private::FNetObjectAttachmentsWriter::CommitReplicationRecord(ENetObjectAttachmentType Type,uint32 ObjectIndex,const FNetObjectAttachmentsWriter::FCommitRecord & Record)
```

AST · строки 676–680

```
678 Объявляет — FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
679 Вызывает Queue->CommitReplicationRecord(Record)
```

<a id="sym-1488764"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 682 · function

```
void UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,ENetObjectAttachmentType Type,uint32 ObjectIndex,const FReliableReplicationRecord & Record,bool & bOutMarkHasAttachmentsToSendDirty)
```

AST · строки 682–692

```
684 Записывает в bOutMarkHasAttachmentsToSendDirty значение false
685 Объявляет — FNetObjectAttachmentSendQueue* Queue = GetQueue(Type, ObjectIndex);
686 Если (Queue == nullptr)
688   Завершает вызов без значения
691 Вызывает Queue->ProcessPacketDeliveryStatus(Status, Record, bOutMarkHasAttachmentsToSendDirty)
```

<a id="sym-1488765"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 694 · function

```
void UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,ENetObjectAttachmentType Type,uint32 ObjectIndex,const FReliableReplicationRecord & Record)
```

AST · строки 694–698

```
696 Объявляет — bool bDummyMarkHasAttachmentsToSendDirty = false;
697 Вызывает ProcessPacketDeliveryStatus(Status, Type, ObjectIndex, Record, bDummyMarkHasAttachmentsToSendDirty)
```

<a id="sym-1488766"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 700 · function

```
FNetObjectAttachmentSendQueue * UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

AST · строки 700–703

```
702 Возвращает Type == ENetObjectAttachmentType::Normal ? ObjectToQueue.Find(ObjectIndex) : SpecialQueues[uint32(Type)].Get()
```

<a id="sym-1488767"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 705 · function

```
const FNetObjectAttachmentSendQueue * UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 705–708

```
707 Возвращает Type == ENetObjectAttachmentType::Normal ? ObjectToQueue.Find(ObjectIndex) : SpecialQueues[uint32(Type)].Get()
```

<a id="sym-1488768"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetOrCreateQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 710 · function

```
FNetObjectAttachmentSendQueue * UE::Net::Private::FNetObjectAttachmentsWriter::GetOrCreateQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

AST · строки 710–747

```
712 Если (Type != ENetObjectAttachmentType::Normal)
714   Вызывает checkSlow(ObjectIndex == 0U)
715   Объявляет — TUniquePtr<FNetObjectAttachmentSendQueue>& QueuePtr = SpecialQueues[uint32(Type)];
716   Если (FNetObjectAttachmentSendQueue* Queue = QueuePtr.Get())
718     Возвращает Queue
721   Записывает в QueuePtr значение MakeUnique<FNetObjectAttachmentSendQueue>()
723   Если (Type == ENetObjectAttachmentType::OutOfBand)
725     Вызывает QueuePtr->SetUnreliableQueueCapacity(AttachmentReplicationCVars::ClientToServerUnreliableRPCQueueSize)
728   Возвращает QueuePtr.Get()
730 Иначе
732   Объявляет — FNetObjectAttachmentSendQueue* Queue = ObjectToQueue.Find(ObjectIndex);
733   Если (Queue != nullptr)
735     Возвращает Queue
738   Если (ObjectToQueue.Num() >= AttachmentReplicationCVars::MaxSimultaneousObjectsWithRPCs)
740     Возвращает nullptr
743   Записывает в Queue значение &ObjectToQueue.Add(ObjectIndex)
745   Возвращает Queue
```

<a id="sym-1488769"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 759 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Init(const FInitParams & InitParams)
```

AST · строки 759–763

```
761 Записывает в PartialNetObjectAttachmentHandler значение InitParams.PartialNetObjectAttachmentHandler
762 Записывает в bOnlyProcessUnreliable значение InitParams.bOnlyProcessUnreliable
```

<a id="sym-1488770"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::IsEmpty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 765 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::IsEmpty() const
```

Возвращает результат Queue.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–765

```
765 Возвращает Queue.IsEmpty()
```

<a id="sym-1488771"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::HasUnprocessed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 766 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::HasUnprocessed() const
```

AST · строки 766–766

```
766 Возвращает !Queue.IsEmpty()
```

<a id="sym-1488772"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 767 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::IsSafeToDestroy() const
```

AST · строки 767–770

```
769 Возвращает Queue.IsEmpty() && !ReliableNetBlobAssembler.IsValid() && !UnreliableNetBlobAssembler.IsValid()
```

<a id="sym-1488773"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 772 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Enqueue(FNetSerializationContext & Context,FNetRefHandle RefHandle,const TRefCountPtr<FNetBlob> & NetBlob,bool bIsPartialNetBlob)
```

AST · строки 772–817

```
774 Объявляет — const bool bIsBlobReliable = NetBlob->IsReliable();
775 Если (bIsBlobReliable && bOnlyProcessUnreliable)
777   Вызывает UE_LOGF(LogIris, Error, "Received reliable blob when only unreliable is supported.")
778   Вызывает Context.SetError(GNetError_UnsupportedNetBlob)
779   Завершает вызов без значения
782 Если (bIsPartialNetBlob)
784   Объявляет — TUniquePtr<FNetBlobAssembler>& NetBlobAssembler = bIsBlobReliable ? ReliableNetBlobAssembler : UnreliableNetBlobAssembler;
785   Если (!NetBlobAssembler.IsValid())
787     Объявляет — FNetBlobAssemblerInitParams InitParams;
788     Записывает в InitParams.PartialNetBlobHandlerConfig значение PartialNetObjectAttachmentHandler ? PartialNetObjectAttachmentHandler->GetConfig() : nullptr
789     Записывает в NetBlobAssembler значение MakeUnique<FNetBlobAssembler>()
790     Вызывает NetBlobAssembler->Init(InitParams)
793   Вызывает NetBlobAssembler->AddPartialNetBlob(Context, RefHandle, reinterpret_cast<const TRefCountPtr<FPartialNetBlob>&>(NetBlob))
794   Если (NetBlobAssembler->IsReadyToAssemble() || NetBlobAssembler->IsSequenceBroken())
796     Если (NetBlobAssembler->IsReadyToAssemble())
798       Объявляет — const TRefCountPtr<FNetBlob>& AssembledBlob = NetBlobAssembler->Assemble(Context);
799       Если (AssembledBlob.IsValid())
801         Вызывает Queue.Enqueue(AssembledBlob)
804     Вызывает NetBlobAssembler.Reset()
807 Иначе
810   Если (bOnlyProcessUnreliable)
812     Вызывает UnreliableNetBlobAssembler.Reset()
815   Вызывает Queue.Enqueue(NetBlob)
```

<a id="sym-1488774"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Peek

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 819 · function

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Peek()
```

AST · строки 819–836

```
821 Цикл — for (SIZE_T It = 0, EndIt = Queue.Count(); It < EndIt; ++It)
824   Объявляет — TRefCountPtr<FNetBlob>& Blob = Queue.Poke();
825   Если (Blob.GetRefCount() > 0)
827     Возвращает &Blob
829   Иначе
831     Вызывает Queue.Pop()
835 Возвращает nullptr
```

<a id="sym-1488775"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Pop

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 838 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::Pop()
```

Возвращает результат Queue.Pop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–841

```
840 Возвращает Queue.Pop()
```

<a id="sym-1488776"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::GetQueueCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 843 · function

```
SIZE_T UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::GetQueueCount() const
```

Возвращает результат Queue.Count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает Queue.Count()
```

<a id="sym-1488777"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::SetQueueCapacity

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 848 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::FDeferredProcessingQueue::SetQueueCapacity(uint32 QueueCapacity)
```

AST с фрагментами · строки 848–854

```
850 Объявляет — const SIZE_T QueueCount = Queue.Count();
851 Объявляет — const SIZE_T DropCount = QueueCount - QueueCapacity;
852 Вызывает UE_LOG(LogIris, Warning, TEXT("Dropping %" SIZE_T_FMT " attachments to due to change in unreliable queue capacity to %u"), DropCount, QueueCapacity)
853 Вызывает Queue.Pop(DropCount)
```

<a id="sym-1488778"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FNetObjectAttachmentReceiveQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 865 · function

```
UE::Net::Private::FNetObjectAttachmentReceiveQueue::FNetObjectAttachmentReceiveQueue()
```

AST · строки 865–868

```
866 Инициализирует — : MaxUnreliableCount(AttachmentReplicationCVars::UnreliableRPCQueueSize)
867 Пустое тело функции.
```

<a id="sym-1488779"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::~FNetObjectAttachmentReceiveQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 870 · function

```
UE::Net::Private::FNetObjectAttachmentReceiveQueue::~FNetObjectAttachmentReceiveQueue()
```

AST · строки 870–877

```
872 Операция — delete ReliableQueue
873 Перебор — for (FDeferredProcessingQueue* Queue : MakeArrayView(DeferredProcessingQueues))
875   Операция — delete Queue
```

<a id="sym-1488780"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 879 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::Init(const FNetObjectAttachmentReceiveQueueInitParams & InitParams)
```

AST · строки 879–883

```
881 Записывает в PartialNetObjectAttachmentHandler значение InitParams.PartialNetObjectAttachmentHandler
882 Записывает в PartialNetBlobType значение (InitParams.PartialNetObjectAttachmentHandler ? InitParams.PartialNetObjectAttachmentHandler->GetNetBlobType() : InvalidNetBlobType)
```

<a id="sym-1488781"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 885 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsSafeToDestroy() const
```

AST · строки 885–888

```
887 Возвращает IsDeferredProcessingQueueSafeToDestroy(EDeferredProcessingQueue::Unreliable) && IsDeferredProcessingQueueSafeToDestroy(EDeferredProcessingQueue::Reliable) && (ReliableQueue == nullptr || ReliableQueue->IsSafeToDestroy())
```

<a id="sym-1488782"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasUnprocessed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 890 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasUnprocessed() const
```

AST · строки 890–893

```
892 Возвращает HasDeferredProcessingQueueUnprocessed(EDeferredProcessingQueue::Unreliable) || HasDeferredProcessingQueueUnprocessed(EDeferredProcessingQueue::Reliable)
```

<a id="sym-1488783"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 895 · function

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekReliable()
```

AST · строки 895–905

```
897 Если (IsDeferredProcessingQueueEmpty(EDeferredProcessingQueue::Reliable))
899   Возвращает nullptr
901 Иначе
903   Возвращает DeferredProcessingQueues[EDeferredProcessingQueue::Reliable]->Peek()
```

<a id="sym-1488784"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 907 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopReliable()
```

AST · строки 907–910

```
909 Вызывает DeferredProcessingQueues[EDeferredProcessingQueue::Reliable]->Pop()
```

<a id="sym-1488785"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 912 · function

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekUnreliable() const
```

AST · строки 912–922

```
914 Если (IsDeferredProcessingQueueEmpty(EDeferredProcessingQueue::Unreliable))
916   Возвращает nullptr
918 Иначе
920   Возвращает DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable]->Peek()
```

<a id="sym-1488786"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 924 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopUnreliable()
```

AST · строки 924–927

```
926 Возвращает DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable]->Pop()
```

<a id="sym-1488787"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::SetUnreliableQueueCapacity

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 929 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::SetUnreliableQueueCapacity(uint32 QueueCapacity)
```

AST · строки 929–937

```
931 Записывает в MaxUnreliableCount значение QueueCapacity
933 Если (FDeferredProcessingQueue* UnreliableProcessingQueue = DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable])
935   Вызывает UnreliableProcessingQueue->SetQueueCapacity(QueueCapacity)
```

<a id="sym-1488788"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueEmpty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 939 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueEmpty(EDeferredProcessingQueue Queue) const
```

AST · строки 939–942

```
941 Возвращает DeferredProcessingQueues[Queue] == nullptr || DeferredProcessingQueues[Queue]->IsEmpty()
```

<a id="sym-1488789"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 944 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueSafeToDestroy(EDeferredProcessingQueue Queue) const
```

AST · строки 944–947

```
946 Возвращает DeferredProcessingQueues[Queue] == nullptr || DeferredProcessingQueues[Queue]->IsSafeToDestroy()
```

<a id="sym-1488790"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasDeferredProcessingQueueUnprocessed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 949 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasDeferredProcessingQueueUnprocessed(EDeferredProcessingQueue Queue) const
```

AST · строки 949–952

```
951 Возвращает DeferredProcessingQueues[Queue] != nullptr && DeferredProcessingQueues[Queue]->HasUnprocessed()
```

<a id="sym-1488791"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsPartialNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 954 · function

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsPartialNetBlob(const TRefCountPtr<FNetBlob> & Blob) const
```

AST · строки 954–957

```
956 Возвращает Blob.IsValid() && Blob->GetCreationInfo().Type == PartialNetBlobType
```

<a id="sym-1488792"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 959 · function

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::Deserialize(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 959–992

```
961 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
963 Вызывает UE_NET_TRACE_SCOPE(RPCs, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
965 Объявляет — const bool bHasReliableAttachments = Reader.ReadBool();
966 Объявляет — const bool bHasUnreliableAttachments = Reader.ReadBool();
968 Если (Reader.IsOverflown())
970   Завершает вызов без значения
973 Если (bHasReliableAttachments)
975   Вызывает UE_NET_TRACE_SCOPE(Ordered, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
976   Вызывает DeserializeReliable(Context, RefHandle)
977   Если (Context.HasErrorOrOverflow())
979     Завершает вызов без значения
983 Если (bHasUnreliableAttachments)
985   Вызывает UE_NET_TRACE_SCOPE(Unreliable, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
986   Вызывает DeserializeUnreliable(Context, RefHandle)
987   Если (Context.HasErrorOrOverflow())
989     Завершает вызов без значения
```

<a id="sym-1488793"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 994 · function

```
uint32 UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeReliable(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 994–1049

```
996 Если (ReliableQueue == nullptr)
998   Записывает в ReliableQueue значение new FReliableNetBlobQueue()
1000   Вызывает checkSlow(DeferredProcessingQueues[EDeferredProcessingQueue::Reliable] == nullptr)
1001   Записывает в DeferredProcessingQueues[EDeferredProcessingQueue::Reliable] значение new FDeferredProcessingQueue()
1002   Объявляет — FDeferredProcessingQueue::FInitParams InitParams = { .PartialNetObjectAttachmentHandler = PartialNetObjectAttachmentHandler, .bOnlyProcessUnreliable = false };
1003   Вызывает DeferredProcessingQueues[EDeferredProcessingQueue::Reliable]->Init(InitParams)
1006 Объявляет — uint32 DeserializedReliableCount = 0;
1007 Если (RefHandle.IsValid())
1009   Записывает в DeserializedReliableCount значение ReliableQueue->DeserializeWithObject(Context, RefHandle)
1011 Иначе
1013   Записывает в DeserializedReliableCount значение ReliableQueue->Deserialize(Context)
1016 Если (Context.HasErrorOrOverflow())
1018   Возвращает DeserializedReliableCount
1021 Объявляет — FDeferredProcessingQueue* DeferredProcessingQueue = DeferredProcessingQueues[EDeferredProcessingQueue::Reliable];
1022 Цикл с условием — while (const TRefCountPtr<FNetBlob>* Attachment = ReliableQueue->Peek())
1024   Вызывает DeferredProcessingQueue->Enqueue(Context, RefHandle, *Attachment, IsPartialNetBlob(*Attachment))
1025   Вызывает ReliableQueue->Pop()
1027   Если (Context.HasErrorOrOverflow())
1029     Возвращает DeserializedReliableCount
1035 Объявляет — TArray<TRefCountPtr<FNetBlob>> UnreliableAttachments;
1036 Вызывает UnreliableAttachments.Reserve(16)
1037 Вызывает ReliableQueue->DequeueUnreliable(UnreliableAttachments)
1038 Перебор — for (TRefCountPtr<FNetBlob>& UnreliableAttachment : UnreliableAttachments)
1040   Вызывает DeferredProcessingQueue->Enqueue(Context, RefHandle, UnreliableAttachment, IsPartialNetBlob(UnreliableAttachment))
1041   Если (Context.HasErrorOrOverflow())
1043     Возвращает DeserializedReliableCount
1048 Возвращает DeserializedReliableCount
```

<a id="sym-1488794"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1051 · function

```
uint32 UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeUnreliable(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 1051–1118

```
1053 Если (DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable] == nullptr)
1055   Записывает в DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable] значение new FDeferredProcessingQueue()
1056   Объявляет — FDeferredProcessingQueue::FInitParams InitParams = { .PartialNetObjectAttachmentHandler = PartialNetObjectAttachmentHandler, .bOnlyProcessUnreliable = true };
1057   Вызывает DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable]->Init(InitParams)
1060 Объявляет — FDeferredProcessingQueue* DeferredProcessingQueue = DeferredProcessingQueues[EDeferredProcessingQueue::Unreliable];
1062 Объявляет — INetBlobReceiver* BlobReceiver = Context.GetNetBlobReceiver();
1063 Вызывает checkSlow(BlobReceiver != nullptr)
1065 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
1067 Объявляет — uint32 DeserializedUnreliableCount = 0;
1068 Объявляет — const bool bDeserializeWithObject = RefHandle.IsValid();
1069 Объявляет — bool bHasMoreAttachments = false;
1070 Тело цикла — do
1073   Если (DeferredProcessingQueue->GetQueueCount() == MaxUnreliableCount)
1075     Вызывает UE_LOGF(LogIris, Error, "Unreliable queue is full for %ls", *RefHandle.ToString())
1076     Вызывает Context.SetError(NetError_UnreliableQueueFull)
1077     Выходит из ближайшего цикла или switch — break;
1080   Объявляет — FNetBlobCreationInfo CreationInfo;
1081   Вызывает FNetBlob::DeserializeCreationInfo(Context, CreationInfo)
1082   Объявляет — const TRefCountPtr<FNetBlob>& Attachment = BlobReceiver->CreateNetBlob(CreationInfo);
1083   Если (!Attachment.IsValid())
1085     Вызывает Context.SetError(GNetError_UnsupportedNetBlob)
1086     Выходит из ближайшего цикла или switch — break;
1089   Если (bDeserializeWithObject)
1091     Вызывает Attachment->DeserializeWithObject(Context, RefHandle)
1093   Иначе
1095     Вызывает Attachment->Deserialize(Context)
1098   Записывает в bHasMoreAttachments значение Reader.ReadBool()
1101   Если (Context.HasErrorOrOverflow())
1103     Вызывает UE_LOGF(LogIris, Error, "Failed to deserialize unreliable attachments for %ls", *RefHandle.ToString())
1104     Выходит из ближайшего цикла или switch — break;
1107   Вызывает DeferredProcessingQueue->Enqueue(Context, RefHandle, Attachment, IsPartialNetBlob(Attachment))
1108   Если (Context.HasErrorOrOverflow())
1110     Вызывает UE_LOGF(LogIris, Error, "Failed to deserialize unreliable attachments for %ls", *RefHandle.ToString())
1111     Выходит из ближайшего цикла или switch — break;
1114   Операция — ++DeserializedUnreliableCount
1070 Условие продолжения — (bHasMoreAttachments)
1117 Возвращает DeserializedUnreliableCount
```

<a id="sym-1488795"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::FNetObjectAttachmentsReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1120 · function

```
UE::Net::Private::FNetObjectAttachmentsReader::FNetObjectAttachmentsReader()
```

AST · строки 1120–1122

```
1121 Пустое тело функции.
```

<a id="sym-1488796"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::~FNetObjectAttachmentsReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1124 · function

```
UE::Net::Private::FNetObjectAttachmentsReader::~FNetObjectAttachmentsReader()
```

AST · строки 1124–1126

```
1125 Пустое тело функции.
```

<a id="sym-1488797"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1128 · function

```
void UE::Net::Private::FNetObjectAttachmentsReader::Init(const FNetObjectAttachmentsReaderInitParams & InitParams)
```

Выполняет присваивание PartialNetObjectAttachmentHandler из InitParams.PartialNetObjectAttachmentHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1128–1131

```
1130 Записывает в PartialNetObjectAttachmentHandler значение InitParams.PartialNetObjectAttachmentHandler
```

<a id="sym-1488798"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::HasUnprocessedAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1133 · function

```
bool UE::Net::Private::FNetObjectAttachmentsReader::HasUnprocessedAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 1133–1142

```
1135 Объявляет — const FNetObjectAttachmentReceiveQueue* Queue = GetQueue(Type, ObjectIndex);
1136 Если (Queue == nullptr)
1138   Возвращает false
1141 Возвращает Queue->HasUnprocessed()
```

<a id="sym-1488799"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::DropAllAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1144 · function

```
void UE::Net::Private::FNetObjectAttachmentsReader::DropAllAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

Передаёт управление ObjectToQueue.Remove с аргументами ObjectIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1144–1147

```
1146 Вызывает ObjectToQueue.Remove(ObjectIndex)
```

<a id="sym-1488800"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1149 · function

```
void UE::Net::Private::FNetObjectAttachmentsReader::Deserialize(FNetSerializationContext & Context,ENetObjectAttachmentType Type,uint32 ObjectIndex,FNetRefHandle RefHandle)
```

AST · строки 1149–1159

```
1151 Объявляет — FNetObjectAttachmentReceiveQueue* Queue = GetOrCreateQueue(Type, ObjectIndex);
1152 Если (!ensure(Queue != nullptr))
1154   Вызывает Context.SetError(NetError_TooManyObjectsWithFunctionCalls)
1155   Завершает вызов без значения
1158 Вызывает Queue->Deserialize(Context, RefHandle)
```

<a id="sym-1488801"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1161 · function

```
FNetObjectAttachmentReceiveQueue * UE::Net::Private::FNetObjectAttachmentsReader::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

AST · строки 1161–1164

```
1163 Возвращает Type == ENetObjectAttachmentType::Normal ? ObjectToQueue.Find(ObjectIndex) : SpecialQueues[uint32(Type)].Get()
```

<a id="sym-1488802"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1166 · function

```
const FNetObjectAttachmentReceiveQueue * UE::Net::Private::FNetObjectAttachmentsReader::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

AST · строки 1166–1169

```
1168 Возвращает Type == ENetObjectAttachmentType::Normal ? ObjectToQueue.Find(ObjectIndex) : SpecialQueues[uint32(Type)].Get()
```

<a id="sym-1488803"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::GetOrCreateQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.cpp, строка 1171 · function

```
FNetObjectAttachmentReceiveQueue * UE::Net::Private::FNetObjectAttachmentsReader::GetOrCreateQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

AST · строки 1171–1220

```
1173 Если (Type != ENetObjectAttachmentType::Normal)
1175   Вызывает checkSlow(ObjectIndex == 0U)
1176   Объявляет — TUniquePtr<FNetObjectAttachmentReceiveQueue>& QueuePtr = SpecialQueues[uint32(Type)];
1177   Объявляет — FNetObjectAttachmentReceiveQueue* Queue = QueuePtr.Get();
1178   Если (Queue != nullptr)
1180     Возвращает Queue
1183   Записывает в QueuePtr значение MakeUnique<FNetObjectAttachmentReceiveQueue>()
1184   Записывает в Queue значение QueuePtr.Get()
1186   Объявляет — FNetObjectAttachmentReceiveQueueInitParams InitParams;
1187   Записывает в InitParams.PartialNetObjectAttachmentHandler значение PartialNetObjectAttachmentHandler
1188   Вызывает Queue->Init(InitParams)
1191   Если (Type == ENetObjectAttachmentType::OutOfBand)
1193     Вызывает Queue->SetUnreliableQueueCapacity(AttachmentReplicationCVars::ClientToServerUnreliableRPCQueueSize)
1196   Возвращает Queue
1198 Иначе
1200   Объявляет — FNetObjectAttachmentReceiveQueue* Queue = ObjectToQueue.Find(ObjectIndex);
1201   Если (Queue != nullptr)
1203     Возвращает Queue
1206   Если (ObjectToQueue.Num() >= AttachmentReplicationCVars::MaxSimultaneousObjectsWithRPCs)
1208     Возвращает nullptr
1211   Записывает в Queue значение &ObjectToQueue.Add(ObjectIndex)
1213   Объявляет — FNetObjectAttachmentReceiveQueueInitParams InitParams;
1214   Записывает в InitParams.PartialNetObjectAttachmentHandler значение PartialNetObjectAttachmentHandler
1215   Вызывает Queue->Init(InitParams)
1218   Возвращает Queue
```

<a id="sym-1488804"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FUnreliableReplicationRecord::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 58 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FUnreliableReplicationRecord::IsValid() const
```

Результат определяет оператор != для левого операнда Record и правого операнда InvalidReplicationRecord.

AST · строки 58–58

```
58 Возвращает Record != InvalidReplicationRecord
```

<a id="sym-1488805"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FCommitRecord::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 67 · function

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::FCommitRecord::IsValid() const
```

AST · строки 67–67

```
67 Возвращает UnreliableCommitRecord.IsValid() || ReliableReplicationRecord.IsValid()
```

<a id="sym-1488806"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 74 · prototype

```
UE::Net::Private::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488732)

<a id="sym-1488807"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::~FNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 75 · prototype

```
UE::Net::Private::FNetObjectAttachmentSendQueue::~FNetObjectAttachmentSendQueue()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488733)

<a id="sym-1488808"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 77 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::Enqueue(TArrayView<const TRefCountPtr<FNetBlob>> Attachments)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488734)

<a id="sym-1488809"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::GetUnreliableCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 79 · prototype

```
SIZE_T UE::Net::Private::FNetObjectAttachmentSendQueue::GetUnreliableCount() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488735)

<a id="sym-1488810"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::GetReliableCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 81 · prototype

```
SIZE_T UE::Net::Private::FNetObjectAttachmentSendQueue::GetReliableCount() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488737)

<a id="sym-1488811"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::DropUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 83 · prototype

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::DropUnreliable(bool & bOutHasUnsentAttachments)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488736)

<a id="sym-1488812"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 85 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsent() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488738)

<a id="sym-1488813"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsentUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 87 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::HasUnsentUnreliable() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488739)

<a id="sym-1488814"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 89 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::IsSafeToDestroy() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488743)

<a id="sym-1488815"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 91 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllSentAndAcked() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488740)

<a id="sym-1488816"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllReliableSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 93 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::IsAllReliableSentAndAcked() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488741)

<a id="sym-1488817"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::CanSendMoreReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 95 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentSendQueue::CanSendMoreReliableAttachments() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488742)

<a id="sym-1488818"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::SetUnreliableQueueCapacity

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 97 · prototype

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::SetUnreliableQueueCapacity(uint32 QueueCapacity)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488744)

<a id="sym-1488819"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 103 · prototype

```
EAttachmentWriteStatus UE::Net::Private::FNetObjectAttachmentSendQueue::Serialize(FNetSerializationContext & Context,FNetRefHandle RefHandle,FCommitRecord & OutRecord,bool & bOutHasUnprocessedAttachments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488820"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 104 · prototype

```
uint32 UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeReliable(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReliableReplicationRecord & OutRecord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488821"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 105 · prototype

```
uint32 UE::Net::Private::FNetObjectAttachmentSendQueue::SerializeUnreliable(FNetSerializationContext & Context,FNetRefHandle RefHandle,FUnreliableReplicationRecord & OutRecord)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488747)

<a id="sym-1488822"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::CommitReplicationRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 107 · prototype

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::CommitReplicationRecord(const FCommitRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488823"></a>

## UE::Net::Private::FNetObjectAttachmentSendQueue::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 109 · prototype

```
void UE::Net::Private::FNetObjectAttachmentSendQueue::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,const FReliableReplicationRecord & Record,bool & bOutMarkHasAttachmentsToSendDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488824"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 123 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::Enqueue(ENetObjectAttachmentType Type,uint32 ObjectIndex,TArrayView<const TRefCountPtr<FNetBlob>> Attachments)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488750)

<a id="sym-1488825"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 125 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488751)

<a id="sym-1488826"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentUnreliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 127 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::HasUnsentUnreliableAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488752)

<a id="sym-1488827"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::IsAllSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 130 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::IsAllSentAndAcked(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488753)

Комментарий исходника

```
Whether all queued attachments have been sent and that all reliable ones have been acked.
```

<a id="sym-1488828"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::IsAllReliableSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 133 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::IsAllReliableSentAndAcked(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488754)

Комментарий исходника

```
Whether all queued reliable attachments have been sent and acked
```

<a id="sym-1488829"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::AreAllObjectsReliableSentAndAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 136 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::AreAllObjectsReliableSentAndAcked() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488755)

Комментарий исходника

```
Whether all queued reliable attachments have been sent and acked for all types and objects
```

<a id="sym-1488830"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::CanSendMoreReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 139 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::CanSendMoreReliableAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488756)

Комментарий исходника

```
Whether more reliable attachments can be sent now. It's possible to queue up as many attachments as you see fit, but if the queue is full it can take a while before more attachments will be replicated.
```

<a id="sym-1488831"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 142 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::IsSafeToDestroy(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488757)

Комментарий исходника

```
Whether the queue can be destroyed without causing issues if more attachments are queued to this instance.
```

<a id="sym-1488832"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::DropAllAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 144 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsWriter::DropAllAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488758)

<a id="sym-1488833"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetReliableAttachmentCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 147 · prototype

```
SIZE_T UE::Net::Private::FNetObjectAttachmentsWriter::GetReliableAttachmentCount(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488759)

Комментарий исходника

```
Counts all Reliable attachments for the given type
```

<a id="sym-1488834"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetUnreliableAttachmentCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 150 · prototype

```
SIZE_T UE::Net::Private::FNetObjectAttachmentsWriter::GetUnreliableAttachmentCount(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488760)

Комментарий исходника

```
Counts all unreliable attachments for the given type
```

<a id="sym-1488835"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::DropUnreliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 152 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsWriter::DropUnreliableAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex,bool & bOutHasUnsentAttachments)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488761)

<a id="sym-1488836"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 154 · prototype

```
EAttachmentWriteStatus UE::Net::Private::FNetObjectAttachmentsWriter::Serialize(FNetSerializationContext & Context,ENetObjectAttachmentType Type,uint32 ObjectIndex,FNetRefHandle RefHandle,FCommitRecord & OutRecord,bool & bOutHasUnsentAttachments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488837"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::CommitReplicationRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 156 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsWriter::CommitReplicationRecord(ENetObjectAttachmentType Type,uint32 ObjectIndex,const FCommitRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1488838"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 158 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,ENetObjectAttachmentType Type,uint32 ObjectIndex,const FReliableReplicationRecord & Record)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488765)

<a id="sym-1488839"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 159 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsWriter::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,ENetObjectAttachmentType Type,uint32 ObjectIndex,const FReliableReplicationRecord & Record,bool & bOutMarkHasAttachmentsToSendDirty)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488764)

<a id="sym-1488840"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::NetBlobMightNeedSplitting

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 162 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsWriter::NetBlobMightNeedSplitting(const TRefCountPtr<FNetObjectAttachment> & Attachment) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1488841"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 164 · prototype

```
FNetObjectAttachmentSendQueue * UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488766)

<a id="sym-1488842"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 165 · prototype

```
const FNetObjectAttachmentSendQueue * UE::Net::Private::FNetObjectAttachmentsWriter::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488767)

<a id="sym-1488843"></a>

## UE::Net::Private::FNetObjectAttachmentsWriter::GetOrCreateQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 167 · prototype

```
FNetObjectAttachmentSendQueue * UE::Net::Private::FNetObjectAttachmentsWriter::GetOrCreateQueue(ENetObjectAttachmentType Reason,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488768)

<a id="sym-1488844"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::FNetObjectAttachmentReceiveQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 181 · prototype

```
UE::Net::Private::FNetObjectAttachmentReceiveQueue::FNetObjectAttachmentReceiveQueue()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488778)

<a id="sym-1488845"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::~FNetObjectAttachmentReceiveQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 182 · prototype

```
UE::Net::Private::FNetObjectAttachmentReceiveQueue::~FNetObjectAttachmentReceiveQueue()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488779)

<a id="sym-1488846"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 184 · prototype

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::Init(const FNetObjectAttachmentReceiveQueueInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488780)

<a id="sym-1488847"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 186 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsSafeToDestroy() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488781)

<a id="sym-1488848"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasUnprocessed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 187 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasUnprocessed() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488782)

<a id="sym-1488849"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 189 · prototype

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekReliable()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488783)

<a id="sym-1488850"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 190 · prototype

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopReliable()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488784)

<a id="sym-1488851"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 192 · prototype

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FNetObjectAttachmentReceiveQueue::PeekUnreliable() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488785)

<a id="sym-1488852"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 193 · prototype

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::PopUnreliable()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488786)

<a id="sym-1488853"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::SetUnreliableQueueCapacity

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 195 · prototype

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::SetUnreliableQueueCapacity(uint32 QueueCapacity)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488787)

<a id="sym-1488854"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueEmpty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 207 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueEmpty(EDeferredProcessingQueue Queue) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488788)

<a id="sym-1488855"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 208 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsDeferredProcessingQueueSafeToDestroy(EDeferredProcessingQueue Queue) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488789)

<a id="sym-1488856"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasDeferredProcessingQueueUnprocessed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 209 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::HasDeferredProcessingQueueUnprocessed(EDeferredProcessingQueue Queue) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488790)

<a id="sym-1488857"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsPartialNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 211 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentReceiveQueue::IsPartialNetBlob(const TRefCountPtr<FNetBlob> & Blob) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488791)

<a id="sym-1488858"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 213 · prototype

```
void UE::Net::Private::FNetObjectAttachmentReceiveQueue::Deserialize(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488792)

<a id="sym-1488859"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeReliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 214 · prototype

```
uint32 UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeReliable(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488793)

<a id="sym-1488860"></a>

## UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 215 · prototype

```
uint32 UE::Net::Private::FNetObjectAttachmentReceiveQueue::DeserializeUnreliable(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488794)

<a id="sym-1488861"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::FNetObjectAttachmentsReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 232 · prototype

```
UE::Net::Private::FNetObjectAttachmentsReader::FNetObjectAttachmentsReader()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488795)

<a id="sym-1488862"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::~FNetObjectAttachmentsReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 233 · prototype

```
UE::Net::Private::FNetObjectAttachmentsReader::~FNetObjectAttachmentsReader()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488796)

<a id="sym-1488863"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 235 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsReader::Init(const FNetObjectAttachmentsReaderInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488797)

<a id="sym-1488864"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::HasUnprocessedAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 237 · prototype

```
bool UE::Net::Private::FNetObjectAttachmentsReader::HasUnprocessedAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488798)

<a id="sym-1488865"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::DropAllAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 239 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsReader::DropAllAttachments(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488799)

<a id="sym-1488866"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 241 · prototype

```
void UE::Net::Private::FNetObjectAttachmentsReader::Deserialize(FNetSerializationContext & Context,ENetObjectAttachmentType Type,uint32 ObjectIndex,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488800)

<a id="sym-1488867"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 243 · prototype

```
FNetObjectAttachmentReceiveQueue * UE::Net::Private::FNetObjectAttachmentsReader::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488801)

<a id="sym-1488868"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::GetQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 246 · prototype

```
const FNetObjectAttachmentReceiveQueue * UE::Net::Private::FNetObjectAttachmentsReader::GetQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488802)

<a id="sym-1488869"></a>

## UE::Net::Private::FNetObjectAttachmentsReader::GetOrCreateQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/AttachmentReplication.h, строка 248 · prototype

```
FNetObjectAttachmentReceiveQueue * UE::Net::Private::FNetObjectAttachmentsReader::GetOrCreateQueue(ENetObjectAttachmentType Type,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488803)

<a id="sym-1488870"></a>

## UE::Net::Private::FChangeMaskCache::PrepareCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 30 · prototype

```
void UE::Net::Private::FChangeMaskCache::PrepareCache(uint32 IndexCount,uint32 StorageSize)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488878)

Комментарий исходника

```
Prepare cache for use by reserving space for expected data
```

<a id="sym-1488871"></a>

## UE::Net::Private::FChangeMaskCache::ResetCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 33 · prototype

```
void UE::Net::Private::FChangeMaskCache::ResetCache()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488879)

Комментарий исходника

```
Empty cache without freeing memory
```

<a id="sym-1488872"></a>

## UE::Net::Private::FChangeMaskCache::EmptyCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 36 · prototype

```
void UE::Net::Private::FChangeMaskCache::EmptyCache()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488880)

Комментарий исходника

```
Empty cached data and free memory
```

<a id="sym-1488873"></a>

## UE::Net::Private::FChangeMaskCache::AddChangeMaskForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 39 · prototype

```
FCachedInfo & UE::Net::Private::FChangeMaskCache::AddChangeMaskForObject(uint32 InternalIndex,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488881)

Комментарий исходника

```
The ref is only valid until the next Add call.
```

<a id="sym-1488874"></a>

## UE::Net::Private::FChangeMaskCache::AddSubObjectOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 42 · prototype

```
FCachedInfo & UE::Net::Private::FChangeMaskCache::AddSubObjectOwnerDirty(uint32 InternalIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488885)

Комментарий исходника

```
The ref is only valid until the next Add call.
```

<a id="sym-1488875"></a>

## UE::Net::Private::FChangeMaskCache::AddEmptyChangeMaskForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 45 · prototype

```
FCachedInfo & UE::Net::Private::FChangeMaskCache::AddEmptyChangeMaskForObject(uint32 InternalIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488882)

Комментарий исходника

```
The ref is only valid until the next Add call.
```

<a id="sym-1488876"></a>

## UE::Net::Private::FChangeMaskCache::GetChangeMaskStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 48 · prototype

```
uint32 * UE::Net::Private::FChangeMaskCache::GetChangeMaskStorage(const FCachedInfo & Info)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488883)

Комментарий исходника

```
The pointer is only valid until the next Add call.
```

<a id="sym-1488877"></a>

## UE::Net::Private::FChangeMaskCache::PopLastEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 51 · prototype

```
void UE::Net::Private::FChangeMaskCache::PopLastEntry()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488884)

Комментарий исходника

```
Reverts the effects of the last Add call.
```

<a id="sym-1488878"></a>

## UE::Net::Private::FChangeMaskCache::PrepareCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 54 · function

```
void UE::Net::Private::FChangeMaskCache::PrepareCache(uint32 IndexCount,uint32 StorageSize)
```

AST · строки 54–58

```
56 Вызывает Indices.Reset(IndexCount)
57 Вызывает Storage.Reset(StorageSize)
```

<a id="sym-1488879"></a>

## UE::Net::Private::FChangeMaskCache::ResetCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 60 · function

```
void UE::Net::Private::FChangeMaskCache::ResetCache()
```

AST · строки 60–64

```
62 Вызывает Indices.Reset()
63 Вызывает Storage.Reset()
```

<a id="sym-1488880"></a>

## UE::Net::Private::FChangeMaskCache::EmptyCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 66 · function

```
void UE::Net::Private::FChangeMaskCache::EmptyCache()
```

AST · строки 66–70

```
68 Вызывает Indices.Empty()
69 Вызывает Storage.Empty()
```

<a id="sym-1488881"></a>

## UE::Net::Private::FChangeMaskCache::AddChangeMaskForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 72 · function

```
FChangeMaskCache::FCachedInfo & UE::Net::Private::FChangeMaskCache::AddChangeMaskForObject(uint32 InternalIndex,uint32 BitCount)
```

Границы Ctags · строки 72–86

```
74 Объявляет — const uint32 StorageIndex = Storage.Num();
75 Объявляет — const uint32 WordCount = FNetBitArrayView::CalculateRequiredWordCount(BitCount);
77 Объявляет — FCachedInfo Info;
78 Записывает в Info.InternalIndex значение InternalIndex
79 Записывает в Info.StorageOffset значение StorageIndex
80 Записывает в Info.bMarkSubObjectOwnerDirty значение 0U
81 Записывает в Info.bHasDirtyChangeMask значение 0U
83 Вызывает Storage.AddZeroed(WordCount)
85 Возвращает Indices.Add_GetRef(Info)
```

<a id="sym-1488882"></a>

## UE::Net::Private::FChangeMaskCache::AddEmptyChangeMaskForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 88 · function

```
FChangeMaskCache::FCachedInfo & UE::Net::Private::FChangeMaskCache::AddEmptyChangeMaskForObject(uint32 InternalIndex)
```

Границы Ctags · строки 88–97

```
90 Объявляет — FCachedInfo Info;
91 Записывает в Info.InternalIndex значение InternalIndex
92 Записывает в Info.StorageOffset значение 0U
93 Записывает в Info.bMarkSubObjectOwnerDirty значение 0U
94 Записывает в Info.bHasDirtyChangeMask значение 0U
96 Возвращает Indices.Add_GetRef(Info)
```

<a id="sym-1488883"></a>

## UE::Net::Private::FChangeMaskCache::GetChangeMaskStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 99 · function

```
uint32 * UE::Net::Private::FChangeMaskCache::GetChangeMaskStorage(const FCachedInfo & Info)
```

AST · строки 99–102

```
101 Возвращает &Storage.GetData()[Info.StorageOffset]
```

<a id="sym-1488884"></a>

## UE::Net::Private::FChangeMaskCache::PopLastEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 104 · function

```
void UE::Net::Private::FChangeMaskCache::PopLastEntry()
```

AST · строки 104–110

```
106 Объявляет — const FCachedInfo& Info = Indices.Last();
108 Вызывает Storage.SetNum(Info.StorageOffset, EAllowShrinking::No)
109 Вызывает Indices.Pop(EAllowShrinking::No)
```

<a id="sym-1488885"></a>

## UE::Net::Private::FChangeMaskCache::AddSubObjectOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskCache.h, строка 112 · function

```
FChangeMaskCache::FCachedInfo & UE::Net::Private::FChangeMaskCache::AddSubObjectOwnerDirty(uint32 InternalIndex)
```

Границы Ctags · строки 112–121

```
114 Объявляет — FCachedInfo Info;
115 Записывает в Info.InternalIndex значение InternalIndex
116 Записывает в Info.StorageOffset значение 0U
117 Записывает в Info.bMarkSubObjectOwnerDirty значение 1U
118 Записывает в Info.bHasDirtyChangeMask значение 0U
120 Возвращает Indices.Add_GetRef(Info)
```

<a id="sym-1488886"></a>

## UE::Net::Private::FGlobalChangeMaskAllocator::Alloc

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.cpp, строка 10 · function

```
void * UE::Net::Private::FGlobalChangeMaskAllocator::Alloc(uint32 Size,uint32 Alignment)
```

Возвращает результат FMemory::Malloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FMemory::Malloc(Size, Alignment)
```

<a id="sym-1488887"></a>

## UE::Net::Private::FGlobalChangeMaskAllocator::Free

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.cpp, строка 15 · function

```
void UE::Net::Private::FGlobalChangeMaskAllocator::Free(void * Pointer)
```

Возвращает результат FMemory::Free с аргументами Pointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FMemory::Free(Pointer)
```

<a id="sym-1488888"></a>

## UE::Net::Private::FMemStackChangeMaskAllocator::FMemStackChangeMaskAllocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.cpp, строка 20 · function

```
UE::Net::Private::FMemStackChangeMaskAllocator::FMemStackChangeMaskAllocator(FMemStackBase * InMemStack)
```

AST · строки 20–23

```
21 Инициализирует — : MemStack(InMemStack)
22 Пустое тело функции.
```

<a id="sym-1488889"></a>

## UE::Net::Private::FMemStackChangeMaskAllocator::Alloc

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.cpp, строка 25 · function

```
void * UE::Net::Private::FMemStackChangeMaskAllocator::Alloc(uint32 Size,uint32 Alignment)
```

Возвращает результат MemStack->Alloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MemStack->Alloc(Size, Alignment)
```

<a id="sym-1488890"></a>

## UE::Net::Private::FMemStackChangeMaskAllocator::Free

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.cpp, строка 30 · function

```
void UE::Net::Private::FMemStackChangeMaskAllocator::Free(void * Pointer)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1488891"></a>

## UE::Net::Private::FGlobalChangeMaskAllocator::Alloc

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 15 · prototype

```
void * UE::Net::Private::FGlobalChangeMaskAllocator::Alloc(uint32 Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488886)

<a id="sym-1488892"></a>

## UE::Net::Private::FGlobalChangeMaskAllocator::Free

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 16 · prototype

```
void UE::Net::Private::FGlobalChangeMaskAllocator::Free(void * Pointer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488887)

<a id="sym-1488893"></a>

## UE::Net::Private::FMemStackChangeMaskAllocator::FMemStackChangeMaskAllocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 23 · prototype

```
UE::Net::Private::FMemStackChangeMaskAllocator::FMemStackChangeMaskAllocator(FMemStackBase * InMemStack)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488888)

<a id="sym-1488894"></a>

## UE::Net::Private::FMemStackChangeMaskAllocator::Alloc

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 24 · prototype

```
void * UE::Net::Private::FMemStackChangeMaskAllocator::Alloc(uint32 Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488889)

<a id="sym-1488895"></a>

## UE::Net::Private::FMemStackChangeMaskAllocator::Free

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 25 · prototype

```
void UE::Net::Private::FMemStackChangeMaskAllocator::Free(void * Pointer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488890)

<a id="sym-1488896"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::UseInlinedStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 33 · function

```
bool UE::Net::Private::FChangeMaskStorageOrPointer::UseInlinedStorage(uint32 BitCount)
```

Результат определяет оператор <= для левого операнда BitCount и правого операнда 64.

AST · строки 33–33

```
33 Возвращает BitCount <= 64
```

<a id="sym-1488897"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::GetStorageSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 34 · function

```
uint32 UE::Net::Private::FChangeMaskStorageOrPointer::GetStorageSize(uint32 BitCount)
```

AST · строки 34–34

```
34 Возвращает FNetBitArrayView::CalculateRequiredWordCount(BitCount) * sizeof(StorageWordType)
```

<a id="sym-1488898"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 36 · prototype

```
StorageWordType * UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488908)

<a id="sym-1488899"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 37 · prototype

```
const StorageWordType * UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer(uint32 BitCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1488900"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::FChangeMaskStorageOrPointer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 40 · function

```
UE::Net::Private::FChangeMaskStorageOrPointer::FChangeMaskStorageOrPointer()
```

AST · строки 40–40

```
40 Инициализирует — : ChangeMaskOrPointer(0)
40 Пустое тело функции.
```

<a id="sym-1488901"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::Alloc

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 45 · prototype

```
void UE::Net::Private::FChangeMaskStorageOrPointer::Alloc(FChangeMaskStorageOrPointer & Storage,uint32 BitCount,AllocatorType & Allocator)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488910)

Комментарий исходника

```
Allocate storage for ChangeMask
If the changemask fits in the storage pointer no memory is allocated, if it does not fit memory is allocated from the provided Allocator
```

<a id="sym-1488902"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::AllocAndInitBitArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 48 · prototype

```
FNetBitArrayView UE::Net::Private::FChangeMaskStorageOrPointer::AllocAndInitBitArray(FChangeMaskStorageOrPointer & Storage,uint32 BitCount,AllocatorType & Allocator)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488911)

<a id="sym-1488903"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::Free

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 52 · prototype

```
void UE::Net::Private::FChangeMaskStorageOrPointer::Free(const FChangeMaskStorageOrPointer & Storage,uint32 BitCount,AllocatorType & Allocator)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488912)

Комментарий исходника

```
Free memory (if) allocated for ChangeMask
```

<a id="sym-1488904"></a>

## UE::Net::Private::FChangeMaskUtil::MakeChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 62 · prototype

```
FNetBitArrayView UE::Net::Private::FChangeMaskUtil::MakeChangeMask(const FChangeMaskStorageOrPointer & Storage,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488913)

Комментарий исходника

```
Construct a changemask from storage and bitcount
Storage must be allocated
```

<a id="sym-1488905"></a>

## UE::Net::Private::FChangeMaskUtil::CopyChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 63 · prototype

```
void UE::Net::Private::FChangeMaskUtil::CopyChangeMask(FChangeMaskStorageOrPointer & DestStorage,const FNetBitArrayView & ChangeMask)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488916)

<a id="sym-1488906"></a>

## UE::Net::Private::FChangeMaskUtil::CopyChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 64 · prototype

```
void UE::Net::Private::FChangeMaskUtil::CopyChangeMask(FChangeMaskStorageOrPointer & DestStorage,FChangeMaskStorageOrPointer & SrcStorage,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488915)

<a id="sym-1488907"></a>

## UE::Net::Private::FChangeMaskUtil::CopyChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 65 · prototype

```
void UE::Net::Private::FChangeMaskUtil::CopyChangeMask(ChangeMaskStorageType * DstData,const ChangeMaskStorageType * SrcData,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488914)

<a id="sym-1488908"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 72 · function

```
FChangeMaskStorageOrPointer::StorageWordType * UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer(uint32 BitCount)
```

AST · строки 72–76

```
74 Объявляет — uint64* Ptr = UseInlinedStorage(BitCount) ? reinterpret_cast<uint64*>(&ChangeMaskOrPointer) : reinterpret_cast<uint64*>(ChangeMaskOrPointer);
75 Возвращает reinterpret_cast<StorageWordType*>(Ptr)
```

<a id="sym-1488909"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 78 · function

```
const FChangeMaskStorageOrPointer::StorageWordType * UE::Net::Private::FChangeMaskStorageOrPointer::GetPointer(uint32 BitCount) const
```

AST · строки 78–82

```
80 Объявляет — const uint64* Ptr = UseInlinedStorage(BitCount) ? reinterpret_cast<const uint64*>(&ChangeMaskOrPointer) : reinterpret_cast<const uint64*>(ChangeMaskOrPointer);
81 Возвращает reinterpret_cast<const StorageWordType*>(Ptr)
```

<a id="sym-1488910"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::Alloc

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 85 · function

```
void UE::Net::Private::FChangeMaskStorageOrPointer::Alloc(FChangeMaskStorageOrPointer & Storage,uint32 BitCount,AllocatorType & Allocator)
```

AST · строки 85–91

```
87 Если (!UseInlinedStorage(BitCount))
89   Записывает в Storage.ChangeMaskOrPointer значение (uint64)(Allocator.Alloc(GetStorageSize(BitCount), alignof(StorageWordType)))
```

<a id="sym-1488911"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::AllocAndInitBitArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 94 · function

```
FNetBitArrayView UE::Net::Private::FChangeMaskStorageOrPointer::AllocAndInitBitArray(FChangeMaskStorageOrPointer & Storage,uint32 BitCount,AllocatorType & Allocator)
```

AST · строки 94–102

```
96 Если (!UseInlinedStorage(BitCount))
98   Записывает в Storage.ChangeMaskOrPointer значение (uint64)(Allocator.Alloc(GetStorageSize(BitCount), alignof(StorageWordType)))
101 Возвращает FNetBitArrayView(Storage.GetPointer(BitCount), BitCount, FNetBitArrayView::ResetOnInit)
```

<a id="sym-1488912"></a>

## UE::Net::Private::FChangeMaskStorageOrPointer::Free

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 105 · function

```
void UE::Net::Private::FChangeMaskStorageOrPointer::Free(const FChangeMaskStorageOrPointer & Storage,uint32 BitCount,AllocatorType & Allocator)
```

AST · строки 105–111

```
107 Если (!UseInlinedStorage(BitCount))
109   Вызывает Allocator.Free((void*)Storage.ChangeMaskOrPointer)
```

<a id="sym-1488913"></a>

## UE::Net::Private::FChangeMaskUtil::MakeChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 117 · function

```
FNetBitArrayView UE::Net::Private::FChangeMaskUtil::MakeChangeMask(const FChangeMaskStorageOrPointer & Storage,uint32 BitCount)
```

AST · строки 117–120

```
119 Возвращает MakeNetBitArrayView(Storage.GetPointer(BitCount), BitCount)
```

<a id="sym-1488914"></a>

## UE::Net::Private::FChangeMaskUtil::CopyChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 122 · function

```
void UE::Net::Private::FChangeMaskUtil::CopyChangeMask(ChangeMaskStorageType * DstData,const ChangeMaskStorageType * SrcData,uint32 BitCount)
```

AST · строки 122–125

```
124 Вызывает FPlatformMemory::Memcpy(&DstData[0], &SrcData[0], FChangeMaskStorageOrPointer::GetStorageSize(BitCount))
```

<a id="sym-1488915"></a>

## UE::Net::Private::FChangeMaskUtil::CopyChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 127 · function

```
void UE::Net::Private::FChangeMaskUtil::CopyChangeMask(FChangeMaskStorageOrPointer & DestStorage,FChangeMaskStorageOrPointer & SrcStorage,uint32 BitCount)
```

AST · строки 127–130

```
129 Вызывает CopyChangeMask(DestStorage.GetPointer(BitCount), SrcStorage.GetPointer(BitCount), BitCount)
```

<a id="sym-1488916"></a>

## UE::Net::Private::FChangeMaskUtil::CopyChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChangeMaskUtil.h, строка 132 · function

```
void UE::Net::Private::FChangeMaskUtil::CopyChangeMask(FChangeMaskStorageOrPointer & DestStorage,const FNetBitArrayView & ChangeMask)
```

AST · строки 132–137

```
134 Объявляет — const uint32 BitCount = ChangeMask.GetNumBits();
135 Объявляет — FNetBitArrayView DstChangeMask(DestStorage.GetPointer(BitCount), BitCount, FNetBitArrayView::NoResetNoValidate);
136 Вызывает DstChangeMask.Copy(ChangeMask)
```

<a id="sym-1488917"></a>

## UE::Net::Private::FChunkedDataReader::FDataChunk::FDataChunk

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 17 · function

```
UE::Net::Private::FChunkedDataReader::FDataChunk::FDataChunk()
```

Границы Ctags · строки 17–24

```
23 Пустое тело функции.
```

<a id="sym-1488918"></a>

## UE::Net::Private::FChunkedDataReader::FDataChunk::GetPartPayloadByteCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 26 · function

```
const uint32 UE::Net::Private::FChunkedDataReader::FDataChunk::GetPartPayloadByteCount() const
```

Границы Ctags · строки 26–31

```
30 Возвращает (bIsFirstChunk && (PartCount > 1U)) ? FChunkedDataStreamParameters::ChunkSize : PartByteCount
```

<a id="sym-1488919"></a>

## UE::Net::Private::FChunkedDataReader::FDataChunk::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 33 · function

```
void UE::Net::Private::FChunkedDataReader::FDataChunk::Deserialize(UE::Net::FNetSerializationContext & Context)
```

Границы Ctags · строки 33–68

```
35 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
37 Записывает в bIsFirstChunk значение Reader->ReadBool() ? 1U : 0U
38 Если (bIsFirstChunk)
40   Записывает в bIsExportChunk значение Reader->ReadBool()
41   Записывает в PartCount значение ReadPackedUint32(Reader)
43 Иначе
45   Записывает в bIsExportChunk значение 0U
46   Записывает в PartCount значение 0U
49 Объявляет — const bool bIsFullChunk = Reader->ReadBool();
50 Объявляет — const uint32 ReadPartByteCount = bIsFullChunk ? FChunkedDataStreamParameters::ChunkSize : ReadPackedUint16(Reader);
52 Если (Context.HasErrorOrOverflow())
54   Завершает вызов без значения
57 Записывает в PartByteCount значение (uint16)FMath::Min(FChunkedDataStreamParameters::ChunkSize, ReadPartByteCount)
60 Вызывает UE_NET_TRACE_SCOPE(Payload, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
65 Объявляет — const uint32 PartPayloadByteCount = (bIsFirstChunk && (PartCount > 1U)) ? FChunkedDataStreamParameters::ChunkSize : PartByteCount;
66 Вызывает PartPayload.SetNum(PartPayloadByteCount)
67 Вызывает ReadBytes(Reader, PartPayload.GetData(), PartPayloadByteCount)
```

<a id="sym-1488920"></a>

## UE::Net::Private::FChunkedDataReader::FChunkedDataReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 70 · function

```
UE::Net::Private::FChunkedDataReader::FChunkedDataReader(const UDataStream::FInitParameters & InParams)
```

AST · строки 70–84

```
71 Инициализирует — : InitParams(InParams) , ReplicationSystem(UE::Net::GetReplicationSystem(InParams.ReplicationSystemId)) , ObjectReferenceCache(&ReplicationSystem->GetReplicationSystemInternal()->GetObjectReferenceCache())
75 Объявляет — FNetTokenStore* NetTokenStore = ReplicationSystem->GetNetTokenStore();
78 Записывает в ResolveContext.ConnectionId значение InitParams.ConnectionId
79 Записывает в ResolveContext.RemoteNetTokenStoreState значение NetTokenStore->GetRemoteNetTokenStoreState(InitParams.ConnectionId)
80 Записывает в ResolveContext.ReplicationSystem значение ReplicationSystem
82 Записывает в NetTokenResolveContext.NetTokenStore значение NetTokenStore
83 Записывает в NetTokenResolveContext.RemoteNetTokenStoreState значение ResolveContext.RemoteNetTokenStoreState
```

<a id="sym-1488921"></a>

## UE::Net::Private::FChunkedDataReader::ResetResolvedReferences

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 86 · function

```
void UE::Net::Private::FChunkedDataReader::ResetResolvedReferences()
```

AST · строки 86–96

```
89 Если (ObjectReferenceCache)
91   Перебор — for (const FNetRefHandle& RefHandle : ResolvedReferences)
93     Вызывает ObjectReferenceCache->RemoveTrackedQueuedBatchObjectReference(RefHandle)
```

<a id="sym-1488922"></a>

## UE::Net::Private::FChunkedDataReader::~FChunkedDataReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 98 · function

```
UE::Net::Private::FChunkedDataReader::~FChunkedDataReader()
```

Передаёт управление ResetResolvedReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает ResetResolvedReferences()
```

<a id="sym-1488923"></a>

## UE::Net::Private::FChunkedDataReader::ProcessExportPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 103 · function

```
bool UE::Net::Private::FChunkedDataReader::ProcessExportPayload(FNetSerializationContext & Context,FRecvQueueEntry & Entry)
```

AST с фрагментами · строки 103–170

```
105 Объявляет — FNetBitStreamReader ExportsReader;
106 Вызывает ExportsReader.InitBits(Entry.Payload.GetData(), Entry.Payload.Num() * 8U)
107 Объявляет — FNetSerializationContext SubContext = Context.MakeSubContext(&ExportsReader);
109 Объявляет — FNetTraceCollector* ExportsTraceCollector = nullptr;
110 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
111   Объявляет — FNetTraceCollector ExportsTraceCollectorOnStack;
112   Записывает в ExportsTraceCollector значение &ExportsTraceCollectorOnStack
115 Вызывает SubContext.SetTraceCollector(ExportsTraceCollector)
117 Вызывает UE_NET_TRACE_NAMED_SCOPE(ExportsTraceScope, ExportsPayload, ExportsReader, ExportsTraceCollector, ENetTraceVerbosity::Trace)
119 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT {
121 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
122   Вызывает UE_NET_TRACE_EXIT_NAMED_SCOPE(ExportsTraceScope)
125   Если (FNetTraceCollector* TraceCollector = Context.GetTraceCollector())
127     Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
129     Объявляет — const uint32 LevelOffset = 3U;
130     Вызывает FNetTrace::FoldTraceCollector(TraceCollector, ExportsTraceCollector, GetBitStreamPositionForNetTrace(Reader) + MultiExportsPayLoadOffset, LevelOffset)
132     Обновляет MultiExportsPayLoadOffset операцией += с ExportsReader.GetPosBits()
132     Операция — ;
```

<a id="sym-1488924"></a>

## UE::Net::Private::FChunkedDataReader::AssemblePayloadsPendingAssembly

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 172 · function

```
void UE::Net::Private::FChunkedDataReader::AssemblePayloadsPendingAssembly(UE::Net::FNetSerializationContext & Context)
```

AST · строки 172–268

```
175 Записывает в MultiExportsPayLoadOffset значение 0U
176 Цикл с условием — while (!DataChunksPendingAssembly.IsEmpty())
178   Объявляет — const FDataChunk& CurrentChunk = DataChunksPendingAssembly.First();
180   Если (CurrentChunk.SequenceNumber != ExpectedSeq)
182     Выходит из ближайшего цикла или switch — break;
186   Если (!HasError())
188     Объявляет — bool bLocalHasError = false;
189     Если (CurrentChunk.bIsFirstChunk)
191       Объявляет — FRecvQueueEntry* CurrentEntry = ReceiveQueue.IsEmpty() ? nullptr : &ReceiveQueue.Last();
194       Если (ensure(!CurrentEntry || (CurrentEntry->RemainingByteCount == 0U)))
197         Если (!CurrentEntry || CurrentChunk.bIsExportChunk || !(CurrentEntry->bHasProcessedExports && CurrentEntry->Payload.Num() == 0U))
200           Записывает в CurrentEntry значение &ReceiveQueue.Emplace_GetRef()
202           Если (CurrentChunk.bIsExportChunk)
204             Записывает в CurrentEntry->References значение MakeUnique<FReferencesForImport>()
208         Записывает в CurrentEntry->RemainingByteCount значение ((CurrentChunk.PartCount - 1U) * FChunkedDataStreamParameters::ChunkSize) + CurrentChunk.PartByteCount
210         Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("AssemblePayloadsPendingAssembly Size: %u PartCount: %u IsExportPayload: %u"), CurrentEntry->RemainingByteCount, CurrentChunk.PartCount, CurrentChunk.bIsExportChunk)
212         Если (CurrentUndispatchedPayloadBytes + CurrentEntry->RemainingByteCount > MaxUndispatchedPayloadBytes)
214           Вызывает SetError(TEXT("Error: MaxUndispatchedPayloadBytes exceeded."))
216         Иначе
218           Вызывает CurrentEntry->Payload.Reserve(CurrentEntry->RemainingByteCount)
219           Обновляет CurrentUndispatchedPayloadBytes операцией += с CurrentEntry->RemainingByteCount
222       Иначе
224         Вызывает SetError(TEXT("Error: Encountered new payload when previous one still is not fully received, DataStream will be closed."))
227     Если (!HasError())
229       Объявляет — FRecvQueueEntry& CurrentEntry = ReceiveQueue.Last();
230       Если (ensure((uint32)CurrentChunk.PartPayload.Num() <= CurrentEntry.RemainingByteCount))
232         Вызывает CurrentEntry.Payload.Append(CurrentChunk.PartPayload)
233         Обновляет CurrentEntry.RemainingByteCount операцией -= с CurrentChunk.PartPayload.Num()
235         Если (CurrentEntry.RemainingByteCount == 0 && !CurrentEntry.bHasProcessedExports && CurrentEntry.References)
238           Если (ProcessExportPayload(Context, CurrentEntry))
241             Обновляет CurrentUndispatchedPayloadBytes операцией -= с CurrentEntry.Payload.Num()
242             Вызывает CurrentEntry.Payload.Reset()
243             Записывает в CurrentEntry.bHasProcessedExports значение true
245           Иначе
247             Вызывает SetError(TEXT("Error: Failed to ProcessExportPayload, DataStream will be closed."))
248             Записывает в bLocalHasError значение true
252       Иначе
254         Вызывает SetError(TEXT("Error: Received more data than expected when assembling payload, DataStream will be closed."))
260   Операция — ++ExpectedSeq
261   Вызывает DataChunksPendingAssembly.PopFront()
264 Если (DataChunksPendingAssembly.IsEmpty())
266   Вызывает DataChunksPendingAssembly.Trim()
```

<a id="sym-1488925"></a>

## UE::Net::Private::FChunkedDataReader::TryResolveUnresolvedMustBeMappedReferences

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 270 · function

```
bool UE::Net::Private::FChunkedDataReader::TryResolveUnresolvedMustBeMappedReferences(TArray<FNetRefHandle> & MustBeMappedReferences,EIrisAsyncLoadingPriority IrisAsyncLoadingPriority)
```

AST с фрагментами · строки 270–322

```
273 Объявляет — TArray<FNetRefHandle> Unresolved;
274 Объявляет — TArray<TPair<FNetRefHandle, UObject*>, TInlineAllocator<4>> QueuedObjectsToTrack;
276 Вызывает Unresolved.Reserve(MustBeMappedReferences.Num())
277 Вызывает QueuedObjectsToTrack.SetNum(MustBeMappedReferences.Num())
279 Записывает в ResolveContext.AsyncLoadingPriority значение ConvertAsyncLoadingPriority(IrisAsyncLoadingPriority)
280 Операция — ON_SCOPE_EXIT { ResolveContext.AsyncLoadingPriority = INDEX_NONE; }
286 Перебор — for (FNetRefHandle Handle : MustBeMappedReferences)
288   Объявляет — UObject* ResolvedObject = nullptr;
289   Объявляет — ENetObjectReferenceResolveResult ResolveResult = ObjectReferenceCache->ResolveObjectReference(FObjectReferenceCache::MakeNetObjectReference(Handle), ResolveContext, ResolvedObject);
290   Если (EnumHasAnyFlags(ResolveResult, ENetObjectReferenceResolveResult::HasUnresolvedMustBeMappedReferences) && !ObjectReferenceCache->IsNetRefHandleBroken(Handle, true))
292     Вызывает Unresolved.Add(Handle)
294   Иначе
294     Если (ResolveResult == ENetObjectReferenceResolveResult::None)
296       Вызывает QueuedObjectsToTrack.Emplace(Handle, ResolvedObject)
301 Перебор — for (TPair<FNetRefHandle, UObject*>& NetRefHandleObjectPair : QueuedObjectsToTrack)
303   Если (!ResolvedReferences.Contains(NetRefHandleObjectPair.Key))
305     Вызывает ResolvedReferences.Add(NetRefHandleObjectPair.Key)
306     Вызывает ObjectReferenceCache->AddTrackedQueuedBatchObjectReference(NetRefHandleObjectPair.Key, NetRefHandleObjectPair.Value)
310 Если (Unresolved.Num())
313   Записывает в MustBeMappedReferences значение MoveTemp(Unresolved)
315   Возвращает false
319 Вызывает MustBeMappedReferences.Reset()
321 Возвращает true
```

<a id="sym-1488926"></a>

## UE::Net::Private::FChunkedDataReader::DispatchReceivedPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 324 · function

```
UChunkedDataStream::EDispatchResult UE::Net::Private::FChunkedDataReader::DispatchReceivedPayload(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

AST · строки 324–381

```
326 Если (ReceiveQueue.IsEmpty() || HasError())
328   Возвращает UChunkedDataStream::EDispatchResult::NothingToDispatch
331 Объявляет — FRecvQueueEntry& Entry = ReceiveQueue.First();
332 Если (Entry.RemainingByteCount != 0U)
334   Возвращает UChunkedDataStream::EDispatchResult::NothingToDispatch
337 Объявляет — const bool bProcessReferences = Entry.References.IsValid();
338 Если (bProcessReferences)
340   Если (ObjectReferenceCache->ShouldAsyncLoad() && !TryResolveUnresolvedMustBeMappedReferences(Entry.References->MustBeMappedReferences, Entry.References->IrisAsyncLoadingPriority))
343     Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Waiting for %d MustBeMapped references to be resolvable"), Entry.References->MustBeMappedReferences.Num())
344     Возвращает UChunkedDataStream::EDispatchResult::WaitingForMustBeMappedReferences
348   Объявляет — FInternalNetSerializationContext InternalContext;
349   Объявляет — FInternalNetSerializationContext::FInitParameters InternalContextInitParams;
350   Записывает в InternalContextInitParams.ReplicationSystem значение ReplicationSystem
351   Записывает в InternalContextInitParams.ObjectResolveContext значение ResolveContext
352   Вызывает InternalContext.Init(InternalContextInitParams)
354   Объявляет — FNetSerializationContext Context;
355   Вызывает Context.SetLocalConnectionId(InitParams.ConnectionId)
356   Вызывает Context.SetInternalContext(&InternalContext)
359   Вызывает FIrisPackageMapExportsUtil::Dequantize(Context, Entry.References->QuantizedExports, PackageMapExports)
362 Если (Entry.Payload.Num())
364   Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Dispatching payload with %u bytes and %u potential exports"), Entry.Payload.Num(), PackageMapExports.References.Num())
365   Вызывает DispatchPayloadFunction(MakeConstArrayView(Entry.Payload))
366   Обновляет CurrentUndispatchedPayloadBytes операцией -= с Entry.Payload.Num()
369 Если (!bProcessReferences)
371   Вызывает ResetResolvedReferences()
373 Вызывает ReceiveQueue.PopFront()
375 Если (ReceiveQueue.IsEmpty())
377   Вызывает ReceiveQueue.Trim()
380 Возвращает UChunkedDataStream::EDispatchResult::Ok
```

<a id="sym-1488927"></a>

## UE::Net::Private::FChunkedDataReader::DispatchReceivedPayloads

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 383 · function

```
UChunkedDataStream::EDispatchResult UE::Net::Private::FChunkedDataReader::DispatchReceivedPayloads(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

AST · строки 383–391

```
385 Объявляет — UChunkedDataStream::EDispatchResult Result = UChunkedDataStream::EDispatchResult::Ok;
386 Цикл — for (; Result == UChunkedDataStream::EDispatchResult::Ok; Result = DispatchReceivedPayload(DispatchPayloadFunction))
390 Возвращает Result
```

<a id="sym-1488928"></a>

## UE::Net::Private::FChunkedDataReader::GetNumReceivedPayloadsPendingDispatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 393 · function

```
uint32 UE::Net::Private::FChunkedDataReader::GetNumReceivedPayloadsPendingDispatch() const
```

AST · строки 393–401

```
395 Объявляет — uint32 ReadyToDispatchCount = 0U;
396 Перебор — for (const FRecvQueueEntry& Entry : ReceiveQueue)
398   Обновляет ReadyToDispatchCount операцией += с Entry.RemainingByteCount == 0U ? 1U : 0U
400 Возвращает ReadyToDispatchCount
```

<a id="sym-1488929"></a>

## UE::Net::Private::FChunkedDataReader::ReadData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 403 · function

```
void UE::Net::Private::FChunkedDataReader::ReadData(UE::Net::FNetSerializationContext & Context)
```

AST · строки 403–488

```
405 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
408 Объявляет — FInternalNetSerializationContext InternalContext;
409 Объявляет — FInternalNetSerializationContext::FInitParameters InternalContextInitParams;
410 Записывает в InternalContextInitParams.ReplicationSystem значение ReplicationSystem
411 Записывает в InternalContextInitParams.ObjectResolveContext значение ResolveContext
412 Вызывает InternalContext.Init(InternalContextInitParams)
414 Вызывает Context.SetLocalConnectionId(InitParams.ConnectionId)
415 Вызывает Context.SetInternalContext(&InternalContext)
417 Объявляет — uint16 LastReadSeq = uint16(-1);
418 Цикл с условием — while (Reader->ReadBool())
420   Если (Reader->IsOverflown())
422     Выходит из ближайшего цикла или switch — break;
425   Вызывает UE_NET_TRACE_SCOPE(DataChunk, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
427   Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(SequenceScope, static_cast<const TCHAR*>(nullptr), *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
430   Объявляет — const bool bIsInSequence = Reader->ReadBool();
431   Объявляет — uint16 ReadSeq = 0U;
432   Если (bIsInSequence)
434     Записывает в ReadSeq значение (LastReadSeq + 1U) & FChunkedDataStreamParameters::SequenceBitMask
436   Иначе
438     Записывает в ReadSeq значение (uint16)Reader->ReadBits(FChunkedDataStreamParameters::SequenceBitCount)
441   Если (Reader->IsOverflown())
443     Выходит из ближайшего цикла или switch — break;
446   Записывает в LastReadSeq значение ReadSeq
448   Объявляет — const uint16 Seq = LastReadSeq;
449   Объявляет — const uint16 SeqDelta = (Seq - ExpectedSeq) & FChunkedDataStreamParameters::SequenceBitMask;
453   Вызывает DataChunksPendingAssembly.Reserve(FMath::Max(DataChunksPendingAssembly.Num(), (int32)(SeqDelta + 1)))
454   Цикл с условием — while ((uint32)DataChunksPendingAssembly.Num() <= SeqDelta)
456     Вызывает DataChunksPendingAssembly.Add(FDataChunk())
460   Объявляет — FDataChunk& Chunk = DataChunksPendingAssembly[SeqDelta];
461   Записывает в Chunk.SequenceNumber значение ExpectedSeq + SeqDelta
462   Вызывает Chunk.Deserialize(Context)
464   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
465     Если (FNetTrace::GetNetTraceVerbosityEnabled(ENetTraceVerbosity::VeryVerbose))
467       Объявляет — TStringBuilder<64> Builder;
468       Если (Chunk.bIsFirstChunk)
470         Вызывает Builder.Appendf(TEXT("Seq %u First part of %u"), Chunk.SequenceNumber, Chunk.PartCount)
472       Иначе
474         Вызывает Builder.Appendf(TEXT("Seq %u"), Chunk.SequenceNumber)
476       Вызывает UE_NET_TRACE_SET_SCOPE_NAME(SequenceScope, Builder.ToString())
480   Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Deserialize Seq:%u (local:%u), Expected %u"), Seq, Chunk.SequenceNumber, ExpectedSeq)
484 Вызывает AssemblePayloadsPendingAssembly(Context)
487 Вызывает Context.SetInternalContext(nullptr)
```

<a id="sym-1488930"></a>

## UE::Net::Private::FChunkedDataReader::SetError

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 490 · function

```
void UE::Net::Private::FChunkedDataReader::SetError(const FString & InErrorMessage)
```

AST · строки 490–497

```
492 Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Error, TEXT("FChunkedDataReader::ErrorEncountered() %s"), *InErrorMessage)
493 Если (!bHasError)
495   Записывает в bHasError значение true
```

<a id="sym-1488931"></a>

## UE::Net::Private::FChunkedDataReader::HasError

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.cpp, строка 499 · function

```
bool UE::Net::Private::FChunkedDataReader::HasError() const
```

AST · строки 499–502

```
501 Возвращает bHasError
```

<a id="sym-1488932"></a>

## UE::Net::Private::FChunkedDataReader::FReferencesForImport::~FReferencesForImport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 39 · function

```
UE::Net::Private::FChunkedDataReader::FReferencesForImport::~FReferencesForImport()
```

Передаёт управление FIrisPackageMapExportsUtil::FreeDynamicState с аргументами QuantizedExports. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FIrisPackageMapExportsUtil::FreeDynamicState(QuantizedExports)
```

<a id="sym-1488933"></a>

## UE::Net::Private::FChunkedDataReader::FRecvQueueEntry::GetIsProcessedExportPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 49 · function

```
bool UE::Net::Private::FChunkedDataReader::FRecvQueueEntry::GetIsProcessedExportPayload() const
```

AST · строки 49–52

```
51 Возвращает bHasProcessedExports
```

<a id="sym-1488934"></a>

## UE::Net::Private::FChunkedDataReader::FDataChunk::FDataChunk

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 62 · prototype

```
UE::Net::Private::FChunkedDataReader::FDataChunk::FDataChunk()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488917)

<a id="sym-1488935"></a>

## UE::Net::Private::FChunkedDataReader::FDataChunk::GetPartPayloadByteCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 64 · prototype

```
const uint32 UE::Net::Private::FChunkedDataReader::FDataChunk::GetPartPayloadByteCount() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488918)

<a id="sym-1488936"></a>

## UE::Net::Private::FChunkedDataReader::FDataChunk::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 65 · prototype

```
void UE::Net::Private::FChunkedDataReader::FDataChunk::Deserialize(UE::Net::FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488919)

<a id="sym-1488937"></a>

## UE::Net::Private::FChunkedDataReader::FChunkedDataReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 77 · prototype

```
UE::Net::Private::FChunkedDataReader::FChunkedDataReader(const UDataStream::FInitParameters & InParams)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488920)

<a id="sym-1488938"></a>

## UE::Net::Private::FChunkedDataReader::~FChunkedDataReader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 78 · prototype

```
UE::Net::Private::FChunkedDataReader::~FChunkedDataReader()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488922)

<a id="sym-1488939"></a>

## UE::Net::Private::FChunkedDataReader::ProcessExportPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 80 · prototype

```
bool UE::Net::Private::FChunkedDataReader::ProcessExportPayload(FNetSerializationContext & Context,FRecvQueueEntry & Entry)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488923)

<a id="sym-1488940"></a>

## UE::Net::Private::FChunkedDataReader::AssemblePayloadsPendingAssembly

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 81 · prototype

```
void UE::Net::Private::FChunkedDataReader::AssemblePayloadsPendingAssembly(UE::Net::FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488924)

<a id="sym-1488941"></a>

## UE::Net::Private::FChunkedDataReader::TryResolveUnresolvedMustBeMappedReferences

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 82 · prototype

```
bool UE::Net::Private::FChunkedDataReader::TryResolveUnresolvedMustBeMappedReferences(TArray<FNetRefHandle> & MustBeMappedReferences,EIrisAsyncLoadingPriority IrisAsyncLoadingPriority)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488925)

<a id="sym-1488942"></a>

## UE::Net::Private::FChunkedDataReader::DispatchReceivedPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 83 · prototype

```
UChunkedDataStream::EDispatchResult UE::Net::Private::FChunkedDataReader::DispatchReceivedPayload(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488926)

<a id="sym-1488943"></a>

## UE::Net::Private::FChunkedDataReader::DispatchReceivedPayloads

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 84 · prototype

```
UChunkedDataStream::EDispatchResult UE::Net::Private::FChunkedDataReader::DispatchReceivedPayloads(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488927)

<a id="sym-1488944"></a>

## UE::Net::Private::FChunkedDataReader::GetNumReceivedPayloadsPendingDispatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 86 · prototype

```
uint32 UE::Net::Private::FChunkedDataReader::GetNumReceivedPayloadsPendingDispatch() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488928)

<a id="sym-1488945"></a>

## UE::Net::Private::FChunkedDataReader::ReadData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 87 · prototype

```
void UE::Net::Private::FChunkedDataReader::ReadData(UE::Net::FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488929)

<a id="sym-1488946"></a>

## UE::Net::Private::FChunkedDataReader::SetError

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 88 · prototype

```
void UE::Net::Private::FChunkedDataReader::SetError(const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488930)

<a id="sym-1488947"></a>

## UE::Net::Private::FChunkedDataReader::HasError

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 89 · prototype

```
bool UE::Net::Private::FChunkedDataReader::HasError() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488931)

<a id="sym-1488948"></a>

## UE::Net::Private::FChunkedDataReader::ResetResolvedReferences

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataReader.h, строка 90 · prototype

```
void UE::Net::Private::FChunkedDataReader::ResetResolvedReferences()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488921)

<a id="sym-1488949"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogIrisChunkedDataStream)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1488950"></a>

## UChunkedDataStream::EnqueuePayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 11 · function

```
bool UChunkedDataStream::EnqueuePayload(const TSharedPtr<TArray64<uint8>> & Payload)
```

Возвращает результат ChunkedWriter->EnqueuePayload с аргументами Payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает ChunkedWriter->EnqueuePayload(Payload)
```

<a id="sym-1488951"></a>

## UChunkedDataStream::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 16 · function

```
void UChunkedDataStream::Init(const UDataStream::FInitParameters & Params)
```

AST · строки 16–26

```
18 Вызывает Super::Init(Params)
20 Объявляет — using namespace UE::Net::Private;
22 Записывает в PackageMap значение TObjectPtr<UIrisObjectReferencePackageMap>(NewObject<UIrisObjectReferencePackageMap>())
24 Записывает в ChunkedWriter значение new FChunkedDataWriter(Params)
25 Записывает в ChunkedReader значение new FChunkedDataReader(Params)
```

<a id="sym-1488952"></a>

## UChunkedDataStream::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 28 · function

```
void UChunkedDataStream::Deinit()
```

AST · строки 28–45

```
30 Вызывает Super::Deinit()
32 Если (ChunkedWriter)
34   Операция — delete ChunkedWriter
35   Записывает в ChunkedWriter значение nullptr
37 Если (ChunkedReader)
39   Операция — delete ChunkedReader
40   Записывает в ChunkedReader значение nullptr
44 Записывает в PackageMap значение nullptr
```

<a id="sym-1488953"></a>

## UChunkedDataStream::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 47 · function

```
UDataStream::EWriteResult UChunkedDataStream::BeginWrite(const FBeginWriteParameters & Params)
```

AST · строки 47–55

```
49 Если (ChunkedWriter != nullptr)
51   Возвращает ChunkedWriter->BeginWrite(Params)
54 Возвращает EWriteResult::NoData
```

<a id="sym-1488954"></a>

## UChunkedDataStream::WriteData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 57 · function

```
UDataStream::EWriteResult UChunkedDataStream::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

AST · строки 57–65

```
59 Если (ChunkedWriter != nullptr)
61   Возвращает ChunkedWriter->WriteData(Context, OutRecord)
64 Возвращает EWriteResult::NoData
```

<a id="sym-1488955"></a>

## UChunkedDataStream::ReadData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 67 · function

```
void UChunkedDataStream::ReadData(UE::Net::FNetSerializationContext & Context)
```

AST · строки 67–73

```
69 Если (ChunkedReader != nullptr)
71   Возвращает ChunkedReader->ReadData(Context)
```

<a id="sym-1488956"></a>

## UChunkedDataStream::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 75 · function

```
void UChunkedDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * InRecord)
```

AST · строки 75–81

```
77 Если (ChunkedWriter)
79   Вызывает ChunkedWriter->ProcessPacketDeliveryStatus(Status, InRecord)
```

<a id="sym-1488957"></a>

## UChunkedDataStream::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 83 · function

```
bool UChunkedDataStream::HasAcknowledgedAllReliableData() const
```

AST · строки 83–91

```
85 Если (ChunkedWriter)
87   Возвращает ChunkedWriter->HasAcknowledgedAllReliableData()
90 Возвращает true
```

<a id="sym-1488958"></a>

## UChunkedDataStream::DispatchReceivedPayloads

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 93 · function

```
UChunkedDataStream::EDispatchResult UChunkedDataStream::DispatchReceivedPayloads(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

AST · строки 93–101

```
95 Если (!ChunkedReader)
97   Возвращает EDispatchResult::NothingToDispatch
100 Возвращает ChunkedReader->DispatchReceivedPayloads(DispatchPayloadFunction)
```

<a id="sym-1488959"></a>

## UChunkedDataStream::DispatchReceivedPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 103 · function

```
UChunkedDataStream::EDispatchResult UChunkedDataStream::DispatchReceivedPayload(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

AST · строки 103–111

```
105 Если (!ChunkedReader)
107   Возвращает EDispatchResult::NothingToDispatch
110 Возвращает ChunkedReader->DispatchReceivedPayload(DispatchPayloadFunction)
```

<a id="sym-1488960"></a>

## UChunkedDataStream::GetNumReceivedPayloadsPendingDispatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 113 · function

```
uint32 UChunkedDataStream::GetNumReceivedPayloadsPendingDispatch() const
```

AST · строки 113–121

```
115 Если (ChunkedReader)
117   Возвращает ChunkedReader->GetNumReceivedPayloadsPendingDispatch()
120 Возвращает 0U
```

<a id="sym-1488961"></a>

## UChunkedDataStream::GetPackageMap

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 123 · function

```
UIrisObjectReferencePackageMap * UChunkedDataStream::GetPackageMap()
```

Возвращает результат PackageMap.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает PackageMap.Get()
```

<a id="sym-1488962"></a>

## UChunkedDataStream::GetPackageMap

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 128 · function

```
const UIrisObjectReferencePackageMap * UChunkedDataStream::GetPackageMap() const
```

Возвращает результат PackageMap.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает PackageMap.Get()
```

<a id="sym-1488963"></a>

## FChunkedDataStreamExportWriteScope::FChunkedDataStreamExportWriteScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 133 · function

```
FChunkedDataStreamExportWriteScope::FChunkedDataStreamExportWriteScope(UChunkedDataStream * DataStream)
```

AST · строки 133–136

```
134 Инициализирует — : WriteScope(DataStream ? DataStream->GetPackageMap() : nullptr, DataStream && DataStream->ChunkedWriter ? &DataStream->ChunkedWriter->PackageMapExports : nullptr)
135 Пустое тело функции.
```

<a id="sym-1488964"></a>

## FChunkedDataStreamExportWriteScope::GetPackageMap

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 138 · function

```
UIrisObjectReferencePackageMap * FChunkedDataStreamExportWriteScope::GetPackageMap()
```

Возвращает результат WriteScope.GetPackageMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает WriteScope.GetPackageMap()
```

<a id="sym-1488965"></a>

## FChunkedDataStreamExportReadScope::FChunkedDataStreamExportReadScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 143 · function

```
FChunkedDataStreamExportReadScope::FChunkedDataStreamExportReadScope(UChunkedDataStream * DataStream)
```

AST · строки 143–146

```
144 Инициализирует — : ReadScope(DataStream ? DataStream->GetPackageMap() : nullptr, DataStream && DataStream->ChunkedReader ? &DataStream->ChunkedReader->PackageMapExports : nullptr, DataStream && DataStream->ChunkedReader ? &DataStream->ChunkedReader->NetTokenResolveContext : nullptr)
145 Пустое тело функции.
```

<a id="sym-1488966"></a>

## FChunkedDataStreamExportReadScope::GetPackageMap

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 148 · function

```
UIrisObjectReferencePackageMap * FChunkedDataStreamExportReadScope::GetPackageMap()
```

Возвращает результат ReadScope.GetPackageMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает ReadScope.GetPackageMap()
```

<a id="sym-1488967"></a>

## UChunkedDataStream::GetQueuedByteCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 153 · function

```
uint32 UChunkedDataStream::GetQueuedByteCount() const
```

AST · строки 153–161

```
155 Если (ChunkedWriter)
157   Возвращает ChunkedWriter->GetQueuedBytes()
160 Возвращает 0U
```

<a id="sym-1488968"></a>

## UChunkedDataStream::SetMaxUndispatchedPayloadBytes

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 163 · function

```
void UChunkedDataStream::SetMaxUndispatchedPayloadBytes(uint32 MaxUndispatchedPayloadBytes)
```

AST · строки 163–169

```
165 Если (ChunkedReader)
167   Записывает в ChunkedReader->MaxUndispatchedPayloadBytes значение MaxUndispatchedPayloadBytes
```

<a id="sym-1488969"></a>

## UChunkedDataStream::SetMaxEnqueuedPayloadBytes

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 171 · function

```
void UChunkedDataStream::SetMaxEnqueuedPayloadBytes(uint32 MaxEnqueuedPayloadBytes)
```

AST · строки 171–177

```
173 Если (ChunkedWriter)
175   Записывает в ChunkedWriter->SendBufferMaxSize значение MaxEnqueuedPayloadBytes
```

<a id="sym-1488970"></a>

## UChunkedDataStream::HasError

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.cpp, строка 179 · function

```
bool UChunkedDataStream::HasError() const
```

AST · строки 179–187

```
181 Если (ChunkedReader)
183   Возвращает ChunkedReader->HasError()
186 Возвращает false
```

<a id="sym-1488971"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStreamCommon.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIrisChunkedDataStream,Log,UE_NET_CHUNKEDDATASTREAM_LOG_COMPILE_VERBOSITY)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1488972"></a>

## UE::Net::Private::FChunkedDataWriter::FDataChunk::FDataChunk

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 18 · function

```
UE::Net::Private::FChunkedDataWriter::FDataChunk::FDataChunk()
```

Границы Ctags · строки 18–26

```
25 Пустое тело функции.
```

<a id="sym-1488973"></a>

## UE::Net::Private::FChunkedDataWriter::FDataChunk::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 28 · function

```
void UE::Net::Private::FChunkedDataWriter::FDataChunk::Serialize(UE::Net::FNetSerializationContext & Context) const
```

Границы Ctags · строки 28–61

```
30 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
34 Объявляет — uint32 PartPayLoadBytesToWrite = PartByteCount;
35 Если (Writer->WriteBool(bIsFirstChunk))
37   Вызывает Writer->WriteBool(bIsExportChunk)
38   Вызывает WritePackedUint32(Writer, PartCount)
39   Записывает в PartPayLoadBytesToWrite значение PartCount > 1U ? FChunkedDataStreamParameters::ChunkSize : PartByteCount
41 Объявляет — const bool bIsFullChunk = PartByteCount == FChunkedDataStreamParameters::ChunkSize;
42 Если (!Writer->WriteBool(bIsFullChunk))
44   Вызывает WritePackedUint16(Writer, PartByteCount)
48 Вызывает UE_NET_TRACE_SCOPE(Payload, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
49 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
50   Если (bIsFirstChunk && bIsExportChunk)
52     Если (FNetTraceCollector* Collector = SrcEntry->References->TraceCollector)
54       Вызывает FNetTrace::FoldTraceCollector(Context.GetTraceCollector(), Collector, GetBitStreamPositionForNetTrace(*Writer))
59 Объявляет — const uint8* PayloadData = bIsExportChunk ? SrcEntry->References->ExportsPayload.GetData() : SrcEntry->Payload->GetData();
60 Вызывает WriteBytes(Writer, PayloadData + PayloadByteOffset, PartPayLoadBytesToWrite)
```

<a id="sym-1488974"></a>

## UE::Net::Private::FChunkedDataWriter::FChunkedDataWriter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 63 · function

```
UE::Net::Private::FChunkedDataWriter::FChunkedDataWriter(const FInitParameters & InParams)
```

AST · строки 63–68

```
64 Инициализирует — : InitParams(InParams) , ReplicationSystem(UE::Net::GetReplicationSystem(InParams.ReplicationSystemId)) , ObjectReferenceCache(&ReplicationSystem->GetReplicationSystemInternal()->GetObjectReferenceCache())
67 Пустое тело функции.
```

<a id="sym-1488975"></a>

## UE::Net::Private::FChunkedDataWriter::SplitPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 70 · function

```
bool UE::Net::Private::FChunkedDataWriter::SplitPayload(FSendQueueEntry & SrcEntry,TConstArrayView<uint8> Payload,bool bIsExportPayload)
```

AST · строки 70–110

```
72 Объявляет — const uint8* SrcPayload = Payload.GetData();
73 Объявляет — const uint32 SrcPayloadBytes = Payload.Num();
75 Объявляет — const uint32 ChunkCount = (SrcPayloadBytes + FChunkedDataStreamParameters::ChunkSize - 1U) / FChunkedDataStreamParameters::ChunkSize;
77 Вызывает DataChunksPendingSend.Reserve(DataChunksPendingSend.Num() + int32(ChunkCount))
79 Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Split Payload %u Bytes into %u chunks"), SrcPayloadBytes, ChunkCount)
81 Объявляет — uint32 CurrentOffset = 0U;
82 Цикл — for (uint32 ChunkIt = 0, ChunkEndIt = ChunkCount; ChunkIt != ChunkEndIt; ++ChunkIt)
84   Объявляет — const bool bIsFirstChunk = ChunkIt == 0U;
86   Объявляет — FDataChunk Chunk;
88   Записывает в Chunk.SrcEntry значение &SrcEntry
89   Записывает в Chunk.PartCount значение ChunkCount
90   Записывает в Chunk.bIsFirstChunk значение bIsFirstChunk ? 1U : 0U
91   Записывает в Chunk.bIsExportChunk значение bIsExportPayload ? 1U : 0U
92   Записывает в Chunk.SequenceNumber значение NextSequenceNumber++
95   Записывает в Chunk.PayloadByteOffset значение CurrentOffset
96   Записывает в Chunk.PartByteCount значение (uint16)FPlatformMath::Min(SrcPayloadBytes - CurrentOffset, FChunkedDataStreamParameters::ChunkSize)
97   Обновляет CurrentOffset операцией += с Chunk.PartByteCount
100   Если (bIsFirstChunk && Chunk.PartCount > 1U)
102     Объявляет — const uint16 LastPartByteCount = SrcPayloadBytes % FChunkedDataStreamParameters::ChunkSize;
103     Записывает в Chunk.PartByteCount значение LastPartByteCount != 0 ? LastPartByteCount : FChunkedDataStreamParameters::ChunkSize
106   Вызывает DataChunksPendingSend.Add(MoveTemp(Chunk))
109 Возвращает ChunkCount > 0
```

<a id="sym-1488976"></a>

## UE::Net::Private::FChunkedDataWriter::CreateExportPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 112 · function

```
FChunkedDataWriter::FReferencesForExport * UE::Net::Private::FChunkedDataWriter::CreateExportPayload()
```

AST с фрагментами · строки 112–194

```
114 Если (!PackageMapExports.IsEmpty() && NetTokensPendingExport.IsEmpty())
116   Объявляет — TUniquePtr<FReferencesForExport> Result = MakeUnique<FReferencesForExport>();
117   Вызывает Result->ExportsPayload.AddUninitialized(ExportsBufferMaxSize)
119   Объявляет — uint32 ExportsPayloadBytes = 0;
121   Объявляет — FNetBitStreamWriter ExportsWriter;
122   Объявляет — const uint32 MaxExportsPayloadBytes = Result->ExportsPayload.Num();
123   Вызывает ExportsWriter.InitBytes(Result->ExportsPayload.GetData(), MaxExportsPayloadBytes)
126   Объявляет — FNetSerializationContext Context(&ExportsWriter);
127   Объявляет — FInternalNetSerializationContext InternalContext(ReplicationSystem);
128   Вызывает Context.SetInternalContext(&InternalContext)
129   Вызывает Context.SetLocalConnectionId(InitParams.ConnectionId)
132   Объявляет — FIrisPackageMapExportsQuantizedType QuantizedExports = {};
135   Операция — ON_SCOPE_EXIT { FIrisPackageMapExportsUtil::FreeDynamicState(QuantizedExports); }
140   Вызывает FIrisPackageMapExportsUtil::Quantize(Context, PackageMapExports, NetTokensPendingExport, QuantizedExports)
143   Объявляет — FNetExports::FExportScope ExportScope = InitParams.NetExports->MakeExportScope(Context, Result->BatchExports);
145   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
146     Объявляет — FNetTraceCollector* LocalTraceCollector = UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace);
147     Вызывает Context.SetTraceCollector(LocalTraceCollector)
150   Объявляет — const uint32 ExportHeaderPos = ExportsWriter.GetPosBits();
152   Вызывает UE_NET_TRACE_SCOPE(ExportPayload, ExportsWriter, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
155   Вызывает ExportsWriter.WriteBits(0, FChunkedDataStreamParameters::NumBitsForExportOffset)
158   Вызывает ObjectReferenceCache->AddPendingExports(Context, MakeArrayView(QuantizedExports.ObjectReferenceStorage.GetData(), QuantizedExports.ObjectReferenceStorage.Num()))
161   Вызывает FIrisPackageMapExportsUtil::Serialize(Context, QuantizedExports)
163   Объявляет — const uint32 WrittenBitsInBatch = (ExportsWriter.GetPosBits() - ExportHeaderPos) - FChunkedDataStreamParameters::NumBitsForExportOffset;
166   Объявляет — const FObjectReferenceCache::EWriteExportsResult WriteExportResult = ObjectReferenceCache->WritePendingExports(Context, 0);
167   Если (WriteExportResult == FObjectReferenceCache::EWriteExportsResult::BitStreamOverflow)
169     Возвращает nullptr
171   Иначе
171     Если (WriteExportResult == FObjectReferenceCache::EWriteExportsResult::WroteExports)
174       Объявляет — FNetBitStreamWriteScope SizeScope(ExportsWriter, ExportHeaderPos);
175       Вызывает ExportsWriter.WriteBits(WrittenBitsInBatch, FChunkedDataStreamParameters::NumBitsForExportOffset)
177   Вызывает ExportsWriter.CommitWrites()
179   Записывает в ExportsPayloadBytes значение ExportsWriter.GetPosBytes()
181   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
182     Записывает в Result->TraceCollector значение LocalTraceCollector
183     Записывает в LocalTraceCollector значение nullptr
188   Вызывает Result->ExportsPayload.SetNum(ExportsPayloadBytes, EAllowShrinking::Yes)
190   Возвращает Result.Release()
193 Возвращает nullptr
```

<a id="sym-1488977"></a>

## UE::Net::Private::FChunkedDataWriter::ResetExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 196 · function

```
void UE::Net::Private::FChunkedDataWriter::ResetExports()
```

AST · строки 196–200

```
198 Вызывает PackageMapExports.Reset()
199 Вызывает NetTokensPendingExport.Reset()
```

<a id="sym-1488978"></a>

## UE::Net::Private::FChunkedDataWriter::EnqueuePayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 202 · function

```
bool UE::Net::Private::FChunkedDataWriter::EnqueuePayload(const TSharedPtr<TArray64<uint8>> & Payload)
```

AST с фрагментами · строки 202–237

```
204 Объявляет — uint32 TotalPayloadByteCount = (uint32)Payload->Num();
207 Если (TotalPayloadByteCount == 0U)
209   Возвращает true
212 Объявляет — bool bCanEnqueueData = (TotalPayloadByteCount + CurrentBytesInSendQueue) <= SendBufferMaxSize;
215 Объявляет — TUniquePtr<FReferencesForExport> Exports(bCanEnqueueData ? CreateExportPayload() : nullptr);
216 Если (Exports)
218   Обновляет TotalPayloadByteCount операцией += с Exports->ExportsPayload.Num()
219   Записывает в bCanEnqueueData значение (TotalPayloadByteCount + CurrentBytesInSendQueue) <= SendBufferMaxSize
222 Если (!bCanEnqueueData)
224   Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Warning, TEXT("EnqueuePayload SendBufferFull: Cannot enqueue payload with %u Bytes, CurrentBytesInSendQueue %u"), TotalPayloadByteCount, CurrentBytesInSendQueue)
225   Возвращает false
228 Объявляет — TUniquePtr<FSendQueueEntry>& NewEntry = SendQueue.Emplace_GetRef(MakeUnique<FSendQueueEntry>(Payload));
229 Записывает в NewEntry->References значение MoveTemp(Exports)
230 Обновляет CurrentBytesInSendQueue операцией += с TotalPayloadByteCount
232 Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("EnqueuePayload NewEntry %" INT64_FMT " Bytes, %u exports CurrentBytesInSendQueue %u"), Payload->Num(), PackageMapExports.References.Num(), CurrentBytesInSendQueue)
234 Вызывает ResetExports()
236 Возвращает true
```

<a id="sym-1488979"></a>

## UE::Net::Private::FChunkedDataWriter::CanSend

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 239 · function

```
bool UE::Net::Private::FChunkedDataWriter::CanSend() const
```

AST · строки 239–242

```
241 Возвращает (uint32)DataChunksPendingAck.Num() < FChunkedDataStreamParameters::MaxUnackedDataChunkCount
```

<a id="sym-1488980"></a>

## UE::Net::Private::FChunkedDataWriter::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 244 · function

```
UDataStream::EWriteResult UE::Net::Private::FChunkedDataWriter::BeginWrite(const FBeginWriteParameters & Params)
```

AST · строки 244–252

```
246 Если (SendQueue.Num() && CanSend())
248   Возвращает EWriteResult::HasMoreData
251 Возвращает EWriteResult::NoData
```

<a id="sym-1488981"></a>

## UE::Net::Private::FChunkedDataWriter::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 254 · function

```
bool UE::Net::Private::FChunkedDataWriter::HasAcknowledgedAllReliableData() const
```

Возвращает результат SendQueue.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает SendQueue.IsEmpty()
```

<a id="sym-1488982"></a>

## UE::Net::Private::FChunkedDataWriter::UpdateSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 259 · function

```
bool UE::Net::Private::FChunkedDataWriter::UpdateSendQueue()
```

AST · строки 259–282

```
261 Перебор — for (TUniquePtr<FSendQueueEntry>& Entry : SendQueue)
263   Если (Entry->RefCount == 0U)
266     Если (Entry->References)
268       Объявляет — const bool bIsExportPayload = true;
269       Вызывает SplitPayload(*Entry, Entry->References->ExportsPayload, bIsExportPayload)
271     Вызывает SplitPayload(*Entry, *Entry->Payload.Get())
272     Возвращает DataChunksPendingSend.Num() > 0
276 Если (!DataChunksPendingSend.IsEmpty())
278   Возвращает true
281 Возвращает false
```

<a id="sym-1488983"></a>

## UE::Net::Private::FChunkedDataWriter::WriteData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 284 · function

```
UDataStream::EWriteResult UE::Net::Private::FChunkedDataWriter::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

AST · строки 284–401

```
286 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
289 Если (SendQueue.Num() == 0 || Writer->GetBitsLeft() < 1U)
292   Если (SendQueue.Num() == 0)
294     Вызывает DataChunksPendingSend.Trim()
295     Вызывает DataChunksPendingAck.Trim()
298   Возвращает EWriteResult::NoData
302 Объявляет — uint32 WrittenCount = 0;
305 Объявляет — FNetBitStreamWriter SubStream = Writer->CreateSubstream(Writer->GetBitsLeft() - 1U);
306 Объявляет — FNetSerializationContext SubContext = Context.MakeSubContext(&SubStream);
308 Объявляет — uint16 PrevWrittenSeq = uint16(-1);
309 Объявляет — int32 CurrentChunkIndex = 0;
310 Объявляет — bool bHasMoreDataToSend = false;
311 Цикл — for (;;)
313   Записывает в bHasMoreDataToSend значение CanSend() && UpdateSendQueue()
314   Если (!bHasMoreDataToSend || CurrentChunkIndex >= DataChunksPendingSend.Num())
316     Выходит из ближайшего цикла или switch — break;
319   Объявляет — const FDataChunk& Chunk = DataChunksPendingSend.GetAtIndexNoCheck(CurrentChunkIndex);
320   Объявляет — const uint16 CurrentSeq = Chunk.SequenceNumber;
322   Если (IsSequenceSent(CurrentSeq))
324     Операция — ++CurrentChunkIndex
325     Переходит к следующей итерации — continue;
329   Вызывает UE_NET_TRACE_SCOPE(DataChunk, SubStream, SubContext.GetTraceCollector(), ENetTraceVerbosity::Verbose)
331   Объявляет — FNetBitStreamRollbackScope SequenceRollback(SubStream);
334   Вызывает SubStream.WriteBool(true)
337   Объявляет — const uint16 Seq = Chunk.SequenceNumber & FChunkedDataStreamParameters::SequenceBitMask;
338   Объявляет — const bool bIsInSequence = Seq == ((PrevWrittenSeq + 1U) & FChunkedDataStreamParameters::SequenceBitMask);
339   Записывает в PrevWrittenSeq значение Seq
341   Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(SequenceScope, static_cast<const TCHAR*>(nullptr), SubStream, SubContext.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
343   Если (!SubStream.WriteBool(bIsInSequence))
345     Вызывает SubStream.WriteBits(Seq, FChunkedDataStreamParameters::SequenceBitCount)
349   Вызывает Chunk.Serialize(SubContext)
351   Если (SubStream.IsOverflown())
353     Выходит из ближайшего цикла или switch — break;
356   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
357     Если (FNetTrace::GetNetTraceVerbosityEnabled(ENetTraceVerbosity::VeryVerbose))
359       Объявляет — TStringBuilder<64> Builder;
360       Если (Chunk.bIsFirstChunk)
362         Вызывает Builder.Appendf(TEXT("Seq %u First part of %u"), Chunk.SequenceNumber, Chunk.PartCount)
364       Иначе
366         Вызывает Builder.Appendf(TEXT("Seq %u"), Chunk.SequenceNumber)
368       Вызывает UE_NET_TRACE_SET_SCOPE_NAME(SequenceScope, Builder.ToString())
372   Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Serialized Seq:%u (local:%u)"), Seq, CurrentSeq)
377   Вызывает DataChunksPendingAck.Add((uint16)CurrentSeq)
378   Вызывает SetSequenceIsSent(CurrentSeq)
379   Операция — ++WrittenCount
380   Операция — ++CurrentChunkIndex
384 Если (WrittenCount)
386   Вызывает Writer->CommitSubstream(SubStream)
387   Вызывает Writer->WriteBool(false)
390   Объявляет — UPTRINT& OutRecordCount = *reinterpret_cast<UPTRINT*>(&OutRecord);
391   Записывает в OutRecordCount значение WrittenCount
393   Возвращает bHasMoreDataToSend ? EWriteResult::HasMoreData : EWriteResult::Ok
395 Иначе
397   Вызывает Writer->DiscardSubstream(SubStream)
399   Возвращает bHasMoreDataToSend ? EWriteResult::HasMoreData : EWriteResult::NoData
```

<a id="sym-1488984"></a>

## UE::Net::Private::FChunkedDataWriter::RemoveSendQueueEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 403 · function

```
void UE::Net::Private::FChunkedDataWriter::RemoveSendQueueEntry(FSendQueueEntry * SendQueueEntry)
```

AST · строки 403–410

```
405 Объявляет — const int32 Index = SendQueue.IndexOfByPredicate([SendQueueEntry](const TUniquePtr<FSendQueueEntry>& Entry) { return Entry.Get() == SendQueueEntry; });
406 Если (Index != INDEX_NONE)
408   Вызывает SendQueue.RemoveAt(Index)
```

<a id="sym-1488985"></a>

## UE::Net::Private::FChunkedDataWriter::RemoveSendQueueEntry::__anoneabc4e730102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 405 · function

```
UE::Net::Private::FChunkedDataWriter::RemoveSendQueueEntry::__anoneabc4e730102(const TUniquePtr<FSendQueueEntry>& Entry)
```

Лямбда AST · строки 405–405

```
405 Захват лямбды — [SendQueueEntry]
405 Возвращает Entry.Get() == SendQueueEntry
```

<a id="sym-1488986"></a>

## UE::Net::Private::FChunkedDataWriter::PopDeliveredChunks

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 412 · function

```
void UE::Net::Private::FChunkedDataWriter::PopDeliveredChunks()
```

AST · строки 412–447

```
414 Цикл с условием — while (!DataChunksPendingSend.IsEmpty())
416   Объявляет — const FDataChunk& CurrentChunk = DataChunksPendingSend.First();
418   Объявляет — FSendQueueEntry* SendQueueEntry = CurrentChunk.SrcEntry;
420   Объявляет — const uint32 Index = SequenceToIndex(CurrentChunk.SequenceNumber);
421   Если (!IsIndexAcked(Index))
423     Выходит из ближайшего цикла или switch — break;
426   Вызывает ClearIndexIsAcked(Index)
427   Вызывает ClearIndexIsSent(Index)
429   Вызывает DataChunksPendingSend.PopFrontNoCheck()
434   Если (SendQueueEntry->RefCount == 0U)
436     Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Completed SendQueueEntry 0x%p"), SendQueueEntry)
438     Если (SendQueueEntry->References)
440       Вызывает InitParams.NetExports->AcknowledgeBatchExports(SendQueueEntry->References->BatchExports)
441       Обновляет CurrentBytesInSendQueue операцией -= с SendQueueEntry->References->ExportsPayload.Num()
443     Обновляет CurrentBytesInSendQueue операцией -= с (uint32)SendQueueEntry->Payload->Num()
444     Вызывает RemoveSendQueueEntry(SendQueueEntry)
```

<a id="sym-1488987"></a>

## UE::Net::Private::FChunkedDataWriter::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.cpp, строка 449 · function

```
void UE::Net::Private::FChunkedDataWriter::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

AST · строки 449–477

```
452 Объявляет — uint32 RecordCount = (uint32)reinterpret_cast<UPTRINT>(Record);
454 Если (Status == UE::Net::EPacketDeliveryStatus::Lost)
456   Цикл с условием — while (RecordCount)
459     Объявляет — const uint32 LostSeq = DataChunksPendingAck.PopFrontValue();
460     Вызывает ClearSequenceIsSent(LostSeq)
461     Операция — --RecordCount
462     Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Notified Dropped Seq %u"), LostSeq)
465 Иначе
467   Цикл с условием — while (RecordCount)
469     Объявляет — const uint32 DeliveredSeq = DataChunksPendingAck.PopFrontValue();
471     Вызывает SetSequenceIsAcked(DeliveredSeq)
472     Операция — --RecordCount
473     Вызывает UE_LOG_CHUNKEDDATASTREAM_CONN(Verbose, TEXT("Notified Delivered Seq %u"), DeliveredSeq)
475   Вызывает PopDeliveredChunks()
```

<a id="sym-1488988"></a>

## UE::Net::Private::FChunkedDataWriter::FChunkedDataWriter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 24 · prototype

```
UE::Net::Private::FChunkedDataWriter::FChunkedDataWriter(const FInitParameters & InParams)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488974)

<a id="sym-1488989"></a>

## UE::Net::Private::FChunkedDataWriter::FReferencesForExport::~FReferencesForExport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 32 · function

```
UE::Net::Private::FChunkedDataWriter::FReferencesForExport::~FReferencesForExport()
```

AST · строки 32–38

```
34 Если (TraceCollector)
36   Вызывает UE_NET_TRACE_DESTROY_COLLECTOR(TraceCollector)
```

<a id="sym-1488990"></a>

## UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::FSendQueueEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 45 · function

```
UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::FSendQueueEntry()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1488991"></a>

## UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::FSendQueueEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 46 · function

```
UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::FSendQueueEntry(FSendQueueEntry && Other)
```

AST · строки 46–52

```
47 Инициализирует — : Payload(MoveTemp(Other.Payload)) , References(MoveTemp(Other.References)) , RefCount(Other.RefCount)
51 Записывает в Other.RefCount значение 0
```

<a id="sym-1488992"></a>

## UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::FSendQueueEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 54 · function

```
UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::FSendQueueEntry(const TSharedPtr<TArray64<uint8>> & InPayload)
```

AST · строки 54–57

```
55 Инициализирует — : Payload(InPayload)
56 Пустое тело функции.
```

<a id="sym-1488993"></a>

## UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::AddRef

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 59 · function

```
void UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::AddRef() const
```

AST · строки 59–62

```
61 Операция — ++RefCount
```

<a id="sym-1488994"></a>

## UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::Release

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 64 · function

```
void UE::Net::Private::FChunkedDataWriter::FSendQueueEntry::Release() const
```

AST · строки 64–67

```
66 Операция — --RefCount
```

<a id="sym-1488995"></a>

## UE::Net::Private::FChunkedDataWriter::FDataChunk::FDataChunk

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 77 · prototype

```
UE::Net::Private::FChunkedDataWriter::FDataChunk::FDataChunk()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488972)

<a id="sym-1488996"></a>

## UE::Net::Private::FChunkedDataWriter::FDataChunk::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 78 · prototype

```
void UE::Net::Private::FChunkedDataWriter::FDataChunk::Serialize(UE::Net::FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488973)

<a id="sym-1488997"></a>

## UE::Net::Private::FChunkedDataWriter::SequenceToIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 91 · function

```
uint32 UE::Net::Private::FChunkedDataWriter::SequenceToIndex(uint32 Seq) const
```

AST · строки 91–94

```
93 Возвращает Seq % FChunkedDataStreamParameters::MaxUnackedDataChunkCount
```

<a id="sym-1488998"></a>

## UE::Net::Private::FChunkedDataWriter::IsIndexAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 96 · function

```
bool UE::Net::Private::FChunkedDataWriter::IsIndexAcked(uint32 Index) const
```

AST · строки 96–99

```
98 Возвращает (Acked[Index >> 5U] & (1U << (Index & 31U))) != 0U
```

<a id="sym-1488999"></a>

## UE::Net::Private::FChunkedDataWriter::SetIndexIsAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 101 · function

```
void UE::Net::Private::FChunkedDataWriter::SetIndexIsAcked(uint32 Index)
```

AST · строки 101–104

```
103 Обновляет Acked[Index >> 5U] операцией |= с (1U << (Index & 31U))
```

<a id="sym-1489000"></a>

## UE::Net::Private::FChunkedDataWriter::SetSequenceIsAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 106 · function

```
void UE::Net::Private::FChunkedDataWriter::SetSequenceIsAcked(uint32 Seq)
```

AST · строки 106–109

```
108 Возвращает SetIndexIsAcked(SequenceToIndex(Seq))
```

