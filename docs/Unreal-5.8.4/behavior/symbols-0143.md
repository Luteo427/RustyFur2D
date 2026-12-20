# Записи 142001–143000

[По модулям](README.md) · [Предыдущий том](symbols-0142.md) · [Следующий том](symbols-0144.md)

<a id="sym-142001"></a>

## FConcertLogger::FlushLog

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 31 · prototype

```
void FConcertLogger::FlushLog()
```

[Разбор связанной реализации](symbols-0142.md#sym-141972)

<a id="sym-142002"></a>

## FConcertLogger::LogTimeOut

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 32 · prototype

```
void FConcertLogger::LogTimeOut(const TSharedRef<IConcertMessage> & Message,const FGuid & EndpointId,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141973)

<a id="sym-142003"></a>

## FConcertLogger::LogSendAck

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 33 · prototype

```
void FConcertLogger::LogSendAck(const FConcertAckData & AckData,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141974)

<a id="sym-142004"></a>

## FConcertLogger::LogSendEndpointClosed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 34 · prototype

```
void FConcertLogger::LogSendEndpointClosed(const FConcertEndpointClosedData & EndpointClosedData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141975)

<a id="sym-142005"></a>

## FConcertLogger::LogSendReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 35 · prototype

```
void FConcertLogger::LogSendReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141976)

<a id="sym-142006"></a>

## FConcertLogger::LogReceiveReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 36 · prototype

```
void FConcertLogger::LogReceiveReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141977)

<a id="sym-142007"></a>

## FConcertLogger::LogPublish

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 37 · prototype

```
void FConcertLogger::LogPublish(const TSharedRef<IConcertMessage> & Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141978)

<a id="sym-142008"></a>

## FConcertLogger::LogSend

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 38 · prototype

```
void FConcertLogger::LogSend(const TSharedRef<IConcertMessage> & Message,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141979)

<a id="sym-142009"></a>

## FConcertLogger::LogMessageReceived

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 39 · prototype

```
void FConcertLogger::LogMessageReceived(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141980)

<a id="sym-142010"></a>

## FConcertLogger::LogMessageQueued

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 40 · prototype

```
void FConcertLogger::LogMessageQueued(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141981)

<a id="sym-142011"></a>

## FConcertLogger::LogMessageDiscarded

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 41 · prototype

```
void FConcertLogger::LogMessageDiscarded(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint,const EMessageDiscardedReason Reason)
```

[Разбор связанной реализации](symbols-0142.md#sym-141982)

<a id="sym-142012"></a>

## FConcertLogger::LogProcessEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 42 · prototype

```
void FConcertLogger::LogProcessEvent(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141983)

<a id="sym-142013"></a>

## FConcertLogger::LogProcessRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 43 · prototype

```
void FConcertLogger::LogProcessRequest(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141984)

<a id="sym-142014"></a>

## FConcertLogger::LogProcessResponse

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 44 · prototype

```
void FConcertLogger::LogProcessResponse(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141985)

<a id="sym-142015"></a>

## FConcertLogger::LogProcessAck

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 45 · prototype

```
void FConcertLogger::LogProcessAck(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141986)

<a id="sym-142016"></a>

## FConcertLogger::LogRemoteEndpointDiscovery

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 46 · prototype

```
void FConcertLogger::LogRemoteEndpointDiscovery(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

[Разбор связанной реализации](symbols-0142.md#sym-141987)

<a id="sym-142017"></a>

## FConcertLogger::LogRemoteEndpointTimeOut

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 47 · prototype

```
void FConcertLogger::LogRemoteEndpointTimeOut(const FGuid & EndpointId,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141988)

<a id="sym-142018"></a>

## FConcertLogger::LogRemoteEndpointClosure

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 48 · prototype

```
void FConcertLogger::LogRemoteEndpointClosure(const FGuid & EndpointId,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141989)

<a id="sym-142019"></a>

## FConcertLogger::InternalStartLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 51 · prototype

```
void FConcertLogger::InternalStartLogging()
```

[Разбор связанной реализации](symbols-0142.md#sym-141990)

<a id="sym-142020"></a>

## FConcertLogger::InternalStopLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 52 · prototype

```
void FConcertLogger::InternalStopLogging()
```

[Разбор связанной реализации](symbols-0142.md#sym-141991)

<a id="sym-142021"></a>

## FConcertLogger::InternalFlushLog

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 53 · prototype

```
void FConcertLogger::InternalFlushLog()
```

[Разбор связанной реализации](symbols-0142.md#sym-141992)

<a id="sym-142022"></a>

## FConcertLogger::LogHeader

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 55 · prototype

```
void FConcertLogger::LogHeader()
```

[Разбор связанной реализации](symbols-0142.md#sym-141993)

<a id="sym-142023"></a>

## FConcertLogger::LogEntry

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 56 · prototype

```
void FConcertLogger::LogEntry(FConcertLog & Log)
```

[Разбор связанной реализации](symbols-0142.md#sym-141994)

<a id="sym-142024"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 21 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertClientInfo)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-142025"></a>

## FConcertInstanceInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 23 · function

```
void FConcertInstanceInfo::Initialize()
```

AST · строки 23–48

```
25 Записывает в InstanceId значение FApp::GetInstanceId()
26 Записывает в InstanceName значение FApp::GetInstanceName()
28 Если (IsRunningDedicatedServer())
30   Записывает в InstanceType значение TEXT("Server")
32 Иначе
32   Если (FApp::IsGame())
34     Записывает в InstanceType значение TEXT("Game")
36   Иначе
36     Если (IsRunningCommandlet())
38       Записывает в InstanceType значение TEXT("Commandlet")
40     Иначе
40       Если (GIsEditor)
42         Записывает в InstanceType значение TEXT("Editor")
44       Иначе
46         Записывает в InstanceType значение TEXT("Other")
```

<a id="sym-142026"></a>

## FConcertInstanceInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 50 · function

```
FText FConcertInstanceInfo::ToDisplayString() const
```

AST · строки 50–55

```
52 Объявляет — FTextBuilder TextBuilder;
53 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertInstanceInfo", "InstanceName", "Instance Name: {0}"), FText::FromString(InstanceName))
54 Возвращает TextBuilder.ToText()
```

<a id="sym-142027"></a>

## FConcertInstanceInfo::operator ==

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 57 · function

```
bool FConcertInstanceInfo::operator ==(const FConcertInstanceInfo & Other) const
```

AST · строки 57–62

```
59 Возвращает InstanceId == Other.InstanceId && InstanceName == Other.InstanceName && InstanceType == Other.InstanceType
```

<a id="sym-142028"></a>

## FConcertInstanceInfo::operator !=

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 64 · function

```
bool FConcertInstanceInfo::operator !=(const FConcertInstanceInfo & Other) const
```

AST · строки 64–67

```
66 Возвращает !operator==(Other)
```

<a id="sym-142029"></a>

## FConcertServerInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 69 · function

```
void FConcertServerInfo::Initialize()
```

AST · строки 69–75

```
71 Записывает в ServerName значение FPlatformProcess::ComputerName()
72 Вызывает InstanceInfo.Initialize()
73 Записывает в InstanceInfo.InstanceType значение TEXT("Server")
74 Записывает в ServerFlags значение EConcertServerFlags::None
```

<a id="sym-142030"></a>

## FConcertServerInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 77 · function

```
FText FConcertServerInfo::ToDisplayString() const
```

AST · строки 77–84

```
79 Объявляет — FTextBuilder TextBuilder;
80 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertServerInfo", "ServerName", "Server Name: {0}"), FText::FromString(ServerName))
81 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertServerInfo", "AdminEndpointId", "Admin Endpoint ID: {0}"), FText::FromString(AdminEndpointId.ToString()))
82 Вызывает TextBuilder.AppendLine(InstanceInfo.ToDisplayString())
83 Возвращает TextBuilder.ToText()
```

<a id="sym-142031"></a>

## FConcertClientInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 86 · function

```
void FConcertClientInfo::Initialize()
```

AST · строки 86–95

```
88 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClientInfo)
89 Вызывает InstanceInfo.Initialize()
90 Записывает в DeviceName значение FPlatformProcess::ComputerName()
91 Записывает в PlatformName значение FPlatformProperties::PlatformName()
92 Записывает в UserName значение FApp::GetSessionOwner()
93 Записывает в bHasEditorData значение WITH_EDITORONLY_DATA
94 Записывает в bRequiresCookedData значение FPlatformProperties::RequiresCookedData()
```

<a id="sym-142032"></a>

## FConcertClientInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 97 · function

```
FText FConcertClientInfo::ToDisplayString() const
```

AST · строки 97–105

```
99 Объявляет — FTextBuilder TextBuilder;
100 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertClientInfo", "DeviceName", "Device Name: {0}"), FText::FromString(DeviceName))
101 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertClientInfo", "PlatformName", "Platform Name: {0}"), FText::FromString(PlatformName))
102 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertClientInfo", "UserName", "User Name: {0}"), FText::FromString(UserName))
103 Вызывает TextBuilder.AppendLine(InstanceInfo.ToDisplayString())
104 Возвращает TextBuilder.ToText()
```

<a id="sym-142033"></a>

## FConcertClientInfo::operator ==

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 107 · function

```
bool FConcertClientInfo::operator ==(const FConcertClientInfo & Other) const
```

AST · строки 107–120

```
109 Возвращает InstanceInfo == Other.InstanceInfo && DeviceName == Other.DeviceName && PlatformName == Other.PlatformName && UserName == Other.UserName && DisplayName == Other.DisplayName && AvatarColor == Other.AvatarColor && DesktopAvatarActorClass == Other.DesktopAvatarActorClass && VRAvatarActorClass == Other.VRAvatarActorClass && Tags == Other.Tags && bHasEditorData == Other.bHasEditorData && bRequiresCookedData == Other.bRequiresCookedData
```

<a id="sym-142034"></a>

## FConcertClientInfo::operator !=

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 122 · function

```
bool FConcertClientInfo::operator !=(const FConcertClientInfo & Other) const
```

AST · строки 122–125

```
124 Возвращает !operator==(Other)
```

<a id="sym-142035"></a>

## FConcertSessionClientInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 127 · function

```
FText FConcertSessionClientInfo::ToDisplayString() const
```

AST · строки 127–133

```
129 Объявляет — FTextBuilder TextBuilder;
130 Вызывает TextBuilder.AppendLine(ClientInfo.ToDisplayString())
131 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertSessionClientInfo", "ClientEndpointId", "Client Endpoint ID: {0}"), FText::FromString(ClientEndpointId.ToString()))
132 Возвращает TextBuilder.ToText()
```

<a id="sym-142036"></a>

## FConcertSessionInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 135 · function

```
FText FConcertSessionInfo::ToDisplayString() const
```

AST · строки 135–156

```
137 Объявляет — FTextBuilder TextBuilder;
138 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertSessionInfo", "SessionId", "Session ID: {0}"), FText::FromString(SessionId.ToString()))
139 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertSessionInfo", "SessionName", "Session Name: {0}"), FText::FromString(SessionName))
140 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertSessionInfo", "OwnerUserName", "Session Owner: {0}"), FText::FromString(OwnerUserName))
141 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertSessionInfo", "ProjectName", "Session Project: {0}"), FText::FromString(Settings.ProjectName))
143 Если (VersionInfos.Num() > 0)
145   Объявляет — const FConcertSessionVersionInfo& VersionInfo = VersionInfos.Last();
146   Вызывает TextBuilder.AppendLineFormat( NSLOCTEXT("ConcertSessionInfo", "EngineVersion", "Session Engine Version: {0}.{1}.{2}-{3}"), FText::AsNumber(VersionInfo.EngineVersion.Major, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(VersionInfo.EngineVersion.Minor, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(VersionInfo.EngineVersion.Patch, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(VersionInfo.EngineVersion.Changelist, &FNumberFormattingOptions::DefaultNoGrouping()) )
154 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("ConcertSessionInfo", "ServerEndpointId", "Server Endpoint ID: {0}"), FText::FromString(ServerEndpointId.ToString()))
155 Возвращает TextBuilder.ToText()
```

<a id="sym-142037"></a>

## FConcertSessionFilter::ActivityIdPassesFilter

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 158 · function

```
bool FConcertSessionFilter::ActivityIdPassesFilter(const int64 InActivityId) const
```

AST · строки 158–172

```
160 Если (ActivityIdsToInclude.Contains(InActivityId))
162   Возвращает true
165 Если (ActivityIdsToExclude.Contains(InActivityId))
167   Возвращает false
170 Возвращает ActivityIdLowerBound <= InActivityId && ActivityIdUpperBound >= InActivityId
```

<a id="sym-142038"></a>

## UE::Concert::Compression::GetConsoleVariableCompressionType

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 189 · function

```
int32 UE::Concert::Compression::GetConsoleVariableCompressionType()
```

Возвращает результат CVarCompressionType.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает CVarCompressionType.GetValueOnAnyThread()
```

<a id="sym-142039"></a>

## UE::Concert::Compression::GetConsoleVariableCompressionFlags

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 194 · function

```
int32 UE::Concert::Compression::GetConsoleVariableCompressionFlags()
```

Возвращает результат CVarCompressionFlags.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает CVarCompressionFlags.GetValueOnAnyThread()
```

<a id="sym-142040"></a>

## UE::Concert::Compression::GetConsoleVariableCompressionSizeLimit

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 199 · function

```
int32 UE::Concert::Compression::GetConsoleVariableCompressionSizeLimit()
```

Возвращает результат CVarCompressionSizeLimit.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает CVarCompressionSizeLimit.GetValueOnAnyThread()
```

<a id="sym-142041"></a>

## PayloadDetail::ShouldCompress

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 209 · function

```
bool PayloadDetail::ShouldCompress(const FConcertSessionSerializedPayload & InPayload,EConcertPayloadCompressionType CompressionType)
```

AST · строки 209–222

```
211 Если (CompressionType == EConcertPayloadCompressionType::None)
213   Возвращает false
215 Если (CompressionType == EConcertPayloadCompressionType::Heuristic)
217   Возвращает UE::Concert::Compression::ShouldCompress(InPayload.PayloadSize)
219 Вызывает check(CompressionType == EConcertPayloadCompressionType::Always)
221 Возвращает InPayload.PayloadSize > 0
```

<a id="sym-142042"></a>

## PayloadDetail::TryCompressImpl

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 224 · function

```
bool PayloadDetail::TryCompressImpl(const UScriptStruct * InEventType,const void * InEventData,FConcertSessionSerializedPayload & InOutPayload,EConcertPayloadCompressionType CompressionType)
```

AST · строки 224–271

```
226 Записывает в InOutPayload.PayloadSize значение InOutPayload.PayloadBytes.Bytes.Num()
229 Если (ShouldCompress(InOutPayload, CompressionType))
231   Объявляет — TArray<uint8> &InBytes = InOutPayload.PayloadBytes.Bytes;
232   Объявляет — TArray<uint8> OutCompressedData;
234   Объявляет — FName NamedCompressionAlgo = UE::Concert::Compression::GetCompressionAlgorithm();
235   Объявляет — ECompressionFlags CompressFlags = UE::Concert::Compression::GetCompressionFlags();
236   Объявляет — int32 CompressedSize = FCompression::CompressMemoryBound(NamedCompressionAlgo, InOutPayload.PayloadSize, CompressFlags);
237   Вызывает OutCompressedData.SetNumUninitialized(CompressedSize)
238   Вызывает SCOPED_CONCERT_TRACE(SerializePayload_CompressMemory)
239   Если (FCompression::CompressMemory(NamedCompressionAlgo, OutCompressedData.GetData(), CompressedSize, InBytes.GetData(), InBytes.Num(), CompressFlags))
241     Объявляет — const FNumericUnit<uint64> InBytesDisplay = FUnitConversion::QuantizeUnitsToBestFit(InBytes.Num(), EUnit::Bytes);
242     Объявляет — const FNumericUnit<uint64> OutBytesDisplay = FUnitConversion::QuantizeUnitsToBestFit(CompressedSize, EUnit::Bytes);
243     Вызывает UE_LOGF(LogConcert, VeryVerbose, "Compressed payload for %ls from to %lld %ls to %lld %ls. Compression Type: %ls", *InEventType->GetName(), InBytesDisplay.Value, FUnitConversion::GetUnitDisplayString(InBytesDisplay.Units), OutBytesDisplay.Value, FUnitConversion::GetUnitDisplayString(OutBytesDisplay.Units), *NamedCompressionAlgo.ToString())
247     Вызывает OutCompressedData.SetNum(CompressedSize, EAllowShrinking::No)
248     Записывает в InOutPayload.PayloadBytes.Bytes значение MoveTemp(OutCompressedData)
249     Записывает в InOutPayload.PayloadCompressionMethod значение UE::Concert::Compression::GetCompressionFromNamedType(NamedCompressionAlgo)
250     Записывает в InOutPayload.PayloadCompressionBias значение UE::Concert::Compression::GetConcertCompressionBias(CompressFlags)
252   Иначе
254     Вызывает UE_LOGF(LogConcert, Warning, "Unable to compress data for %ls!", *InEventType->GetName())
255     Записывает в InOutPayload.PayloadCompressionMethod значение EConcertCompressionMethod::Uncompressed
256     Записывает в InOutPayload.PayloadCompressionBias значение EConcertCompressionBias::None
259 Иначе
261   Объявляет — const FNumericUnit<uint64> InBytesDisplay = FUnitConversion::QuantizeUnitsToBestFit(InOutPayload.PayloadBytes.Bytes.Num(), EUnit::Bytes);
262   Вызывает UE_LOGF(LogConcert, VeryVerbose, "Not compressing payload for %ls. Size is %lld %ls", *InEventType->GetName(), InBytesDisplay.Value, FUnitConversion::GetUnitDisplayString(InBytesDisplay.Units))
265   Записывает в InOutPayload.PayloadCompressionMethod значение EConcertCompressionMethod::Uncompressed
266   Записывает в InOutPayload.PayloadCompressionBias значение EConcertCompressionBias::None
270 Возвращает true
```

<a id="sym-142043"></a>

## PayloadDetail::DecompressImpl

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 275 · function

```
OptionalDecompressBytes PayloadDetail::DecompressImpl(const FConcertSessionSerializedPayload & InPayload)
```

AST · строки 275–297

```
277 Объявляет — EConcertCompressionMethod CompressAlgo = InPayload.PayloadCompressionMethod;
278 Если (UE::Concert::Compression::DataIsCompressed(CompressAlgo))
280   Объявляет — const TArray<uint8> &InBytes = InPayload.PayloadBytes.Bytes;
281   Объявляет — TArray<uint8> UncompressedData;
282   Вызывает UncompressedData.SetNumUninitialized(InPayload.PayloadSize)
283   Вызывает SCOPED_CONCERT_TRACE(DeserializePayload_UncompressMemory)
284   Объявляет — ECompressionFlags CompressFlags = UE::Concert::Compression::GetCoreCompressionFlags(InPayload.PayloadCompressionBias);
285   Объявляет — FName CompressType = UE::Concert::Compression::GetCompressionAlgorithm(CompressAlgo);
286   Если (FCompression::UncompressMemory(CompressType, UncompressedData.GetData(), UncompressedData.Num(), InBytes.GetData(), InBytes.Num(), CompressFlags))
288     Возвращает OptionalDecompressBytes(MoveTemp(UncompressedData))
290   Иначе
292     Вызывает UE_LOGF(LogConcert, Warning, "Unable to uncompress data for %ls!", *InPayload.PayloadTypeName.ToString())
296 Возвращает OptionalDecompressBytes{}
```

<a id="sym-142044"></a>

## PayloadDetail::SerializeImpl

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 299 · function

```
bool PayloadDetail::SerializeImpl(const UScriptStruct * InSourceEventType,const void * InSourceEventData,FConcertSessionSerializedPayload & OutSerializedData)
```

AST · строки 299–315

```
301 Если (OutSerializedData.SerializationMethod == EConcertPayloadSerializationMethod::Cbor)
303   Вызывает SCOPED_CONCERT_TRACE(ConcertPayload_SerializeBinaryCbor)
304   Объявляет — FMemoryWriter Writer(OutSerializedData.PayloadBytes.Bytes);
305   Объявляет — FCborStructSerializerBackend Serializer(Writer, EStructSerializerBackendFlags::Default);
306   Вызывает FStructSerializer::Serialize(InSourceEventData, *const_cast<UScriptStruct*>(InSourceEventType), Serializer)
307   Возвращает !Writer.GetError()
310 Вызывает SCOPED_CONCERT_TRACE(ConcertPayload_SerializeBinary)
311 Объявляет — FConcertIdentifierWriter Archive(nullptr, OutSerializedData.PayloadBytes.Bytes);
312 Вызывает Archive.SetWantBinaryPropertySerialization(true)
313 Вызывает const_cast<UScriptStruct*>(InSourceEventType)->SerializeItem(Archive, (uint8*)InSourceEventData, nullptr)
314 Возвращает !Archive.GetError()
```

<a id="sym-142045"></a>

## PayloadDetail::DeserializeImpl

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 317 · function

```
bool PayloadDetail::DeserializeImpl(const UScriptStruct * InTargetEventType,void * InOutTargetEventData,EConcertPayloadSerializationMethod SerializeMethod,const TArray<uint8> & InBytes)
```

AST · строки 317–332

```
319 Если (SerializeMethod == EConcertPayloadSerializationMethod::Cbor)
321   Вызывает SCOPED_CONCERT_TRACE(ConcertPayload_DeserializeBinaryCbor)
322   Объявляет — FMemoryReader Reader(InBytes);
323   Объявляет — FCborStructDeserializerBackend Deserializer(Reader);
324   Возвращает FStructDeserializer::Deserialize(InOutTargetEventData, *const_cast<UScriptStruct*>(InTargetEventType), Deserializer) && !Reader.GetError()
327 Вызывает SCOPED_CONCERT_TRACE(ConcertPayload_DeserializeBinary)
328 Объявляет — FConcertIdentifierReader Archive(nullptr, InBytes);
329 Вызывает Archive.SetWantBinaryPropertySerialization(true)
330 Вызывает const_cast<UScriptStruct*>(InTargetEventType)->SerializeItem(Archive, (uint8*)InOutTargetEventData, nullptr)
331 Возвращает !Archive.GetError()
```

<a id="sym-142046"></a>

## PayloadDetail::DeserializeAndDecompress

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 334 · function

```
bool PayloadDetail::DeserializeAndDecompress(const UScriptStruct * InTargetEventType,void * InOutTargetEventData,const FConcertSessionSerializedPayload & InPayload)
```

AST · строки 334–345

```
336 Объявляет — OptionalDecompressBytes DecompressedBytes = DecompressImpl(InPayload);
337 Объявляет — EConcertCompressionMethod CompressAlgo = InPayload.PayloadCompressionMethod;
339 Если ( UE::Concert::Compression::DataIsCompressed(CompressAlgo) && !DecompressedBytes.IsSet() )
341   Возвращает false
343 Объявляет — const TArray<uint8>& ByteStream = DecompressedBytes.IsSet() ? DecompressedBytes.GetValue() : InPayload.PayloadBytes.Bytes;
344 Возвращает DeserializeImpl(InTargetEventType, InOutTargetEventData, InPayload.SerializationMethod, ByteStream)
```

<a id="sym-142047"></a>

## PayloadDetail::SerializePreChecks

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 347 · function

```
bool PayloadDetail::SerializePreChecks(const UScriptStruct * InSourceEventType,const void * InSourceEventData,FConcertSessionSerializedPayload & OutSerializedData)
```

AST · строки 347–353

```
349 Записывает в OutSerializedData.PayloadSize значение 0
350 Вызывает OutSerializedData.PayloadBytes.Bytes.Reset()
352 Возвращает InSourceEventType && InSourceEventData
```

<a id="sym-142048"></a>

## PayloadDetail::DeserializePreChecks

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 355 · function

```
bool PayloadDetail::DeserializePreChecks(const UScriptStruct * InEventType,void * InOutEventData,const FConcertSessionSerializedPayload & Payload)
```

AST · строки 355–358

```
357 Возвращает InEventType && InOutEventData
```

<a id="sym-142049"></a>

## FConcertSessionSerializedPayload::SetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 362 · function

```
bool FConcertSessionSerializedPayload::SetPayload(const FStructOnScope & InPayload,EConcertPayloadCompressionType CompressionType)
```

AST · строки 362–367

```
364 Объявляет — const UStruct* PayloadStruct = InPayload.GetStruct();
365 Вызывает check(PayloadStruct->IsA<UScriptStruct>())
366 Возвращает SetPayload((UScriptStruct*)PayloadStruct, InPayload.GetStructMemory(), CompressionType)
```

<a id="sym-142050"></a>

## FConcertSessionSerializedPayload::SetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 369 · function

```
bool FConcertSessionSerializedPayload::SetPayload(const UScriptStruct * InPayloadType,const void * InPayloadData,EConcertPayloadCompressionType CompressionType)
```

AST · строки 369–376

```
371 Вызывает check(InPayloadType && InPayloadData)
372 Записывает в PayloadTypeName значение *InPayloadType->GetPathName()
373 Возвращает PayloadDetail::SerializePreChecks(InPayloadType, InPayloadData, *this) && PayloadDetail::SerializeImpl(InPayloadType, InPayloadData, *this) && PayloadDetail::TryCompressImpl(InPayloadType, InPayloadData, *this, CompressionType)
```

<a id="sym-142051"></a>

## FConcertSessionSerializedPayload::GetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 378 · function

```
bool FConcertSessionSerializedPayload::GetPayload(FStructOnScope & OutPayload) const
```

AST · строки 378–390

```
380 Объявляет — const UStruct* PayloadType = FindObject<UStruct>(nullptr, *PayloadTypeName.ToString());
381 Если (PayloadType)
383   Вызывает OutPayload.Initialize(PayloadType)
384   Объявляет — const UStruct* PayloadStruct = OutPayload.GetStruct();
385   Вызывает check(PayloadStruct->IsA<UScriptStruct>())
386   Возвращает PayloadDetail::DeserializePreChecks((UScriptStruct*)PayloadStruct, OutPayload.GetStructMemory(), *this) && PayloadDetail::DeserializeAndDecompress((UScriptStruct*)PayloadStruct, OutPayload.GetStructMemory(), *this)
389 Возвращает false
```

<a id="sym-142052"></a>

## FConcertSessionSerializedPayload::GetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 392 · function

```
bool FConcertSessionSerializedPayload::GetPayload(const UScriptStruct * InPayloadType,void * InOutPayloadData) const
```

AST · строки 392–398

```
394 Вызывает check(InPayloadType && InOutPayloadData)
395 Возвращает IsTypeChildOf(InPayloadType) && PayloadDetail::DeserializePreChecks((UScriptStruct*)InPayloadType, InOutPayloadData, *this) && PayloadDetail::DeserializeAndDecompress((UScriptStruct*)InPayloadType, InOutPayloadData, *this)
```

<a id="sym-142053"></a>

## FConcertSessionSerializedPayload::IsTypeChildOf

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertMessageData.cpp, строка 400 · function

```
bool FConcertSessionSerializedPayload::IsTypeChildOf(const UScriptStruct * InPayloadType) const
```

AST · строки 400–404

```
402 Объявляет — const UStruct* PayloadType = FindObject<UStruct>(nullptr, *PayloadTypeName.ToString());
403 Возвращает PayloadType && InPayloadType->IsChildOf(PayloadType)
```

<a id="sym-142054"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,Concert)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-142055"></a>

## ConcertServerEvents::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 5 · function

```
ConcertServerEvents::FOnLiveSessionCreated & ConcertServerEvents::OnLiveSessionCreated()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FOnLiveSessionCreated Event;
8 Возвращает Event
```

<a id="sym-142056"></a>

## ConcertServerEvents::OnArchivedSessionCreated

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 11 · function

```
ConcertServerEvents::FOnArchivedSessionCreated & ConcertServerEvents::OnArchivedSessionCreated()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FOnArchivedSessionCreated Event;
14 Возвращает Event
```

<a id="sym-142057"></a>

## ConcertServerEvents::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 17 · function

```
ConcertServerEvents::FOnLiveSessionDestroyed & ConcertServerEvents::OnLiveSessionDestroyed()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FOnLiveSessionDestroyed Event;
20 Возвращает Event
```

<a id="sym-142058"></a>

## ConcertServerEvents::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 23 · function

```
ConcertServerEvents::FOnArchivedSessionDestroyed & ConcertServerEvents::OnArchivedSessionDestroyed()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FOnArchivedSessionDestroyed Event;
26 Возвращает Event
```

<a id="sym-142059"></a>

## ConcertServerEvents::ArchiveSession_WithSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 29 · function

```
ConcertServerEvents::FArchiveSession_WithSession & ConcertServerEvents::ArchiveSession_WithSession()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FArchiveSession_WithSession Event;
32 Возвращает Event
```

<a id="sym-142060"></a>

## ConcertServerEvents::ArchiveSession_WithWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 35 · function

```
ConcertServerEvents::FArchiveSession_WithWorkingDir & ConcertServerEvents::ArchiveSession_WithWorkingDir()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static FArchiveSession_WithWorkingDir Event;
38 Возвращает Event
```

<a id="sym-142061"></a>

## ConcertServerEvents::CopySession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 41 · function

```
ConcertServerEvents::FCopySession & ConcertServerEvents::CopySession()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FCopySession Event;
44 Возвращает Event
```

<a id="sym-142062"></a>

## ConcertServerEvents::ExportSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 47 · function

```
ConcertServerEvents::FExportSession & ConcertServerEvents::ExportSession()
```

Границы Ctags · строки 47–51

```
49 Объявляет — static FExportSession Event;
50 Возвращает Event
```

<a id="sym-142063"></a>

## ConcertServerEvents::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 53 · function

```
ConcertServerEvents::FRestoreSession & ConcertServerEvents::RestoreSession()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static FRestoreSession Event;
56 Возвращает Event
```

<a id="sym-142064"></a>

## ConcertServerEvents::OnLiveSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 59 · function

```
ConcertServerEvents::FOnLiveSessionRenamed & ConcertServerEvents::OnLiveSessionRenamed()
```

Границы Ctags · строки 59–63

```
61 Объявляет — static FOnLiveSessionRenamed Event;
62 Возвращает Event
```

<a id="sym-142065"></a>

## ConcertServerEvents::OnArchivedSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertServerEvents.cpp, строка 65 · function

```
ConcertServerEvents::FOnArchivedSessionRenamed & ConcertServerEvents::OnArchivedSessionRenamed()
```

Границы Ctags · строки 65–69

```
67 Объявляет — static FOnArchivedSessionRenamed Event;
68 Возвращает Event
```

<a id="sym-142066"></a>

## FConcertSessionCommonImpl::FConcertSessionCommonImpl

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 8 · function

```
FConcertSessionCommonImpl::FConcertSessionCommonImpl(const FConcertSessionInfo & InSessionInfo)
```

AST · строки 8–11

```
9 Инициализирует — : SessionInfo(InSessionInfo)
10 Пустое тело функции.
```

<a id="sym-142067"></a>

## FConcertSessionCommonImpl::CommonStartup

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 13 · function

```
void FConcertSessionCommonImpl::CommonStartup()
```

AST · строки 13–17

```
16 Записывает в Scratchpad значение MakeShared<FConcertScratchpad, ESPMode::ThreadSafe>()
```

<a id="sym-142068"></a>

## FConcertSessionCommonImpl::CommonShutdown

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 19 · function

```
void FConcertSessionCommonImpl::CommonShutdown()
```

Передаёт управление Scratchpad.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает Scratchpad.Reset()
```

<a id="sym-142069"></a>

## FConcertSessionCommonImpl::CommonGetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 25 · function

```
TArray<FGuid> FConcertSessionCommonImpl::CommonGetSessionClientEndpointIds() const
```

AST · строки 25–30

```
27 Объявляет — TArray<FGuid> EndpointIds;
28 Вызывает SessionClients.GenerateKeyArray(EndpointIds)
29 Возвращает EndpointIds
```

<a id="sym-142070"></a>

## FConcertSessionCommonImpl::CommonGetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 32 · function

```
TArray<FConcertSessionClientInfo> FConcertSessionCommonImpl::CommonGetSessionClients() const
```

AST · строки 32–41

```
34 Объявляет — TArray<FConcertSessionClientInfo> ClientInfos;
35 Вызывает ClientInfos.Reserve(SessionClients.Num())
36 Перебор — for (const auto& SessionClientPair : SessionClients)
38   Вызывает ClientInfos.Add(SessionClientPair.Value.ClientInfo)
40 Возвращает ClientInfos
```

<a id="sym-142071"></a>

## FConcertSessionCommonImpl::CommonFindSessionClient

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 43 · function

```
bool FConcertSessionCommonImpl::CommonFindSessionClient(const FGuid & EndpointId,FConcertSessionClientInfo & OutSessionClientInfo) const
```

AST · строки 43–51

```
45 Если (const FSessionClient* FoundSessionClient = SessionClients.Find(EndpointId))
47   Записывает в OutSessionClientInfo значение FoundSessionClient->ClientInfo
48   Возвращает true
50 Возвращает false
```

<a id="sym-142072"></a>

## FConcertSessionCommonImpl::CommonGetScratchpad

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 53 · function

```
FConcertScratchpadRef FConcertSessionCommonImpl::CommonGetScratchpad() const
```

Возвращает результат Scratchpad.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Scratchpad.ToSharedRef()
```

<a id="sym-142073"></a>

## FConcertSessionCommonImpl::CommonGetClientScratchpad

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 58 · function

```
FConcertScratchpadPtr FConcertSessionCommonImpl::CommonGetClientScratchpad(const FGuid & ClientEndpointId) const
```

AST · строки 58–65

```
60 Если (const FSessionClient* FoundSessionClient = SessionClients.Find(ClientEndpointId))
62   Возвращает FoundSessionClient->Scratchpad
64 Возвращает nullptr
```

<a id="sym-142074"></a>

## FConcertSessionCommonImpl::CommonRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 67 · function

```
FDelegateHandle FConcertSessionCommonImpl::CommonRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

AST · строки 67–71

```
69 Вызывает CustomEventHandlers.FindOrAdd(EventMessageType).Add(Handler)
70 Возвращает Handler->GetHandle()
```

<a id="sym-142075"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 73 · function

```
void FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

AST · строки 73–87

```
75 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventMessageType);
76 Если (HandlerArrayPtr)
78   Цикл — for (auto It = HandlerArrayPtr->CreateIterator(); It; ++It)
80     Если ((*It)->GetHandle() == EventHandle)
82       Вызывает It.RemoveCurrent()
83       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-142076"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 89 · function

```
void FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

AST · строки 89–99

```
91 Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(EventMessageType);
92 Если (HandlerArrayPtr)
94   Вызывает HandlerArrayPtr->RemoveAllSwap([EventHandler](const TSharedPtr<IConcertSessionCustomEventHandler>& InHandler) -> bool { return InHandler->HasSameObject(EventHandler); })
```

<a id="sym-142077"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler::__anonea5200740102

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 95 · function

```
bool FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler::__anonea5200740102(const TSharedPtr<IConcertSessionCustomEventHandler>& InHandler)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [EventHandler]
96 Возвращает InHandler->HasSameObject(EventHandler)
```

<a id="sym-142078"></a>

## FConcertSessionCommonImpl::CommonClearCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 101 · function

```
void FConcertSessionCommonImpl::CommonClearCustomEventHandler(const FName & EventMessageType)
```

Передаёт управление CustomEventHandlers.Remove с аргументами EventMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает CustomEventHandlers.Remove(EventMessageType)
```

<a id="sym-142079"></a>

## FConcertSessionCommonImpl::CommonHandleCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 106 · function

```
void FConcertSessionCommonImpl::CommonHandleCustomEvent(const FConcertMessageContext & Context)
```

AST · строки 106–132

```
108 Вызывает SCOPED_CONCERT_TRACE(ConcertSession_HandleCustomEvent)
110 Объявляет — const FConcertSession_CustomEvent* Message = Context.GetMessage<FConcertSession_CustomEvent>();
111 Объявляет — FConcertScratchpadPtr SenderScratchpad = CommonGetClientScratchpad(Message->SourceEndpointId);
114 Объявляет — FStructOnScope RawPayload;
115 Если (Message->SerializedPayload.GetPayload(RawPayload))
118   Объявляет — TArray<TSharedPtr<IConcertSessionCustomEventHandler>>* HandlerArrayPtr = CustomEventHandlers.Find(RawPayload.GetStruct()->GetFName());
119   Если (HandlerArrayPtr)
121     Объявляет — FConcertSessionContext SessionContext{ Message->SourceEndpointId, Message->MessageId, Message->GetMessageFlags(), SenderScratchpad };
122     Перебор — for (const TSharedPtr<IConcertSessionCustomEventHandler>& Handler : *HandlerArrayPtr)
124       Вызывает Handler->HandleEvent(SessionContext, RawPayload.GetStructMemory())
127   Иначе
129     Вызывает UE_LOGF(LogConcert, Verbose, "No event handler for '%ls' has been registered for session '%ls'. This event will be ignored!", *RawPayload.GetStruct()->GetName(), *SessionInfo.SessionName)
```

<a id="sym-142080"></a>

## FConcertSessionCommonImpl::CommonRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 134 · function

```
void FConcertSessionCommonImpl::CommonRegisterCustomRequestHandler(const FName & RequestMessageType,const TSharedRef<IConcertSessionCustomRequestHandler> & Handler)
```

AST · строки 134–138

```
136 Вызывает UE_CLOGF(CustomRequestHandlers.Contains(RequestMessageType), LogConcert, Warning, "A request handler for '%ls' had already been registered for session '%ls'. The new handler will replace the existing one!", *RequestMessageType.ToString(), *SessionInfo.SessionName)
137 Вызывает CustomRequestHandlers.Add(RequestMessageType, Handler)
```

<a id="sym-142081"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 140 · function

```
void FConcertSessionCommonImpl::CommonUnregisterCustomRequestHandler(const FName & RequestMessageType)
```

Передаёт управление CustomRequestHandlers.Remove с аргументами RequestMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает CustomRequestHandlers.Remove(RequestMessageType)
```

<a id="sym-142082"></a>

## FConcertSessionCommonImpl::CommonHandleCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 145 · function

```
TFuture<FConcertSession_CustomResponse> FConcertSessionCommonImpl::CommonHandleCustomRequest(const FConcertMessageContext & Context)
```

AST · строки 145–178

```
147 Объявляет — const FConcertSession_CustomRequest* Message = Context.GetMessage<FConcertSession_CustomRequest>();
149 Объявляет — FConcertScratchpadPtr SenderScratchpad = CommonGetClientScratchpad(Message->SourceEndpointId);
152 Объявляет — FConcertSession_CustomResponse ResponseData;
153 Записывает в ResponseData.ResponseCode значение EConcertResponseCode::UnknownRequest
156 Объявляет — FStructOnScope RawPayload;
157 Если (Message->SerializedPayload.GetPayload(RawPayload))
160   Объявляет — TSharedPtr<IConcertSessionCustomRequestHandler> Handler = CustomRequestHandlers.FindRef(RawPayload.GetStruct()->GetFName());
161   Если (Handler.IsValid())
163     Объявляет — FStructOnScope ResponsePayload(Handler->GetResponseType());
164     Объявляет — FConcertSessionContext SessionContext{ Message->SourceEndpointId, Message->MessageId, Message->GetMessageFlags(), SenderScratchpad };
165     Вызывает ResponseData.SetResponseCode(Handler->HandleRequest(SessionContext, RawPayload.GetStructMemory(), ResponsePayload.GetStructMemory()))
166     Если (ResponseData.ResponseCode == EConcertResponseCode::Success || ResponseData.ResponseCode == EConcertResponseCode::Failed)
168       Вызывает ResponseData.SerializedPayload.SetPayload(ResponsePayload)
171   Иначе
173     Вызывает UE_LOGF(LogConcert, Warning, "No request handler for '%ls' has been registered for session '%ls'. This request will be ignored!", *RawPayload.GetStruct()->GetName(), *SessionInfo.SessionName)
177 Возвращает FConcertSession_CustomResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142083"></a>

## FConcertSessionCommonImpl::CommonBuildCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 180 · function

```
bool FConcertSessionCommonImpl::CommonBuildCustomEvent(const UScriptStruct * EventType,const void * EventData,const FGuid & SourceEndpointId,const TArray<FGuid> & DestinationEndpointIds,FConcertSession_CustomEvent & OutCustomEvent)
```

AST · строки 180–194

```
182 Объявляет — bool bSuccess = true;
185 Обновляет bSuccess операцией &= с OutCustomEvent.SerializedPayload.SetPayload(EventType, EventData)
188 Записывает в OutCustomEvent.SourceEndpointId значение SourceEndpointId
191 Записывает в OutCustomEvent.DestinationEndpointIds значение DestinationEndpointIds
193 Возвращает bSuccess
```

<a id="sym-142084"></a>

## FConcertSessionCommonImpl::CommonBuildCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 196 · function

```
bool FConcertSessionCommonImpl::CommonBuildCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & SourceEndpointId,const FGuid & DestinationEndpointId,FConcertSession_CustomRequest & OutCustomRequest)
```

AST · строки 196–210

```
198 Объявляет — bool bSuccess = true;
201 Обновляет bSuccess операцией &= с OutCustomRequest.SerializedPayload.SetPayload(RequestType, RequestData)
204 Записывает в OutCustomRequest.SourceEndpointId значение SourceEndpointId
207 Записывает в OutCustomRequest.DestinationEndpointId значение DestinationEndpointId
209 Возвращает bSuccess
```

<a id="sym-142085"></a>

## FConcertSessionCommonImpl::CommonHandleCustomResponse

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSession.cpp, строка 212 · function

```
void FConcertSessionCommonImpl::CommonHandleCustomResponse(const FConcertSession_CustomResponse & Response,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

AST · строки 212–231

```
215 Если (Response.ResponseCode != EConcertResponseCode::Success)
217   Вызывает Handler->HandleResponse(nullptr)
218   Завершает вызов без значения
222 Объявляет — FStructOnScope ResponseRawPayload;
223 Если (!Response.SerializedPayload.GetPayload(ResponseRawPayload))
225   Вызывает Handler->HandleResponse(nullptr)
226   Завершает вызов без значения
230 Вызывает Handler->HandleResponse(ResponseRawPayload.GetStructMemory())
```

<a id="sym-142086"></a>

## ConcertSettingsUtils::ValidateFileSharingPath

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSettings.cpp, строка 13 · function

```
FText ConcertSettingsUtils::ValidateFileSharingPath(const FString & Path)
```

AST · строки 13–32

```
15 Если (Path.IsEmpty())
17   Возвращает LOCTEXT("PathName_Empty", "Path name is empty.")
20 Объявляет — FText Reason;
21 Если (!FPaths::ValidatePath(Path, &Reason))
23   Возвращает FText::Format(LOCTEXT("IllegalPathName", "{0}"), Reason)
26 Если (!FPaths::DirectoryExists(Path))
28   Возвращает FText::Format(LOCTEXT("DirectoryDoesNotExist", "Path {0} does not exist."), FText::FromString(Path))
31 Возвращает FText::GetEmpty()
```

<a id="sym-142087"></a>

## ConcertSettingsUtils::ValidateDisplayName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSettings.cpp, строка 36 · function

```
FText ConcertSettingsUtils::ValidateDisplayName(const FString & Name)
```

AST · строки 36–46

```
38 Объявляет — constexpr int32 MaxDisplayNameLen = 32;
40 Если (Name.Len() > MaxDisplayNameLen)
42   Возвращает FText::Format(LOCTEXT("DisplayName_TooLong", "Too long. Limited to {0} characters!"), MaxDisplayNameLen)
45 Возвращает FText::GetEmpty()
```

<a id="sym-142088"></a>

## ConcertSettingsUtils::ValidateSessionName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertSettings.cpp, строка 49 · function

```
FText ConcertSettingsUtils::ValidateSessionName(const FString & Name)
```

AST · строки 49–77

```
51 Объявляет — constexpr int32 MaxSessionNameLen = 128;
53 Если (Name.IsEmpty())
55   Возвращает LOCTEXT("SessionName_EmptyNameError", "Name cannot be left blank!")
57 Иначе
57   Если (FChar::IsWhitespace(Name[0]))
59     Возвращает LOCTEXT("SessionName_IllegalBlankLeading", "Illegal leading white space!")
61   Иначе
61     Если (FChar::IsWhitespace(Name[Name.Len() - 1]))
63       Возвращает LOCTEXT("SessionName_IllegalBlankTrailing", "Illegal trailing white space!")
65     Иначе
65       Если (Name.Len() > MaxSessionNameLen)
67         Возвращает FText::Format(LOCTEXT("SessionName_TooLong", "Too long. Limited to {0} characters!"), MaxSessionNameLen)
70 Объявляет — FText Reason;
71 Если (!FPaths::ValidatePath(Name, &Reason))
73   Возвращает FText::Format(LOCTEXT("IllegalNameError", "{0}"), Reason)
76 Возвращает FText::GetEmpty()
```

<a id="sym-142089"></a>

## ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertTransportEvents.cpp, строка 9 · function

```
FConcertTransportLoggingEnabledChanged & ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FConcertTransportLoggingEnabledChanged Instance;
12 Возвращает Instance
```

<a id="sym-142090"></a>

## ConcertTransportEvents::OnConcertClientLogEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertTransportEvents.cpp, строка 15 · function

```
FConcertClientLogEvent & ConcertTransportEvents::OnConcertClientLogEvent()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FConcertClientLogEvent Instance;
18 Возвращает Instance
```

<a id="sym-142091"></a>

## ConcertTransportEvents::OnConcertServerLogEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertTransportEvents.cpp, строка 21 · function

```
FConcertServerLogEvent & ConcertTransportEvents::OnConcertServerLogEvent()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FConcertServerLogEvent Instance;
24 Возвращает Instance
```

<a id="sym-142092"></a>

## ConcertUtil::DeleteDirectoryTree

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertUtil.cpp, строка 10 · function

```
bool ConcertUtil::DeleteDirectoryTree(const TCHAR * InDirectoryToDelete,const TCHAR * InMoveToDirBeforeDelete)
```

AST · строки 10–29

```
12 Вызывает SCOPED_CONCERT_TRACE(ConcertUtil_DeleteDirectoryTree)
13 Объявляет — IFileManager& FileManager = IFileManager::Get();
15 Если (FileManager.DirectoryExists(InDirectoryToDelete))
18   Объявляет — const FString MoveDir = InMoveToDirBeforeDelete && FileManager.DirectoryExists(InMoveToDirBeforeDelete) ? FString(InMoveToDirBeforeDelete) : FPaths::ProjectIntermediateDir();
19   Объявляет — const FString TempDirToDelete = MoveDir / FString::Printf(TEXT("__Concert_%s"), *FGuid::NewGuid().ToString());
22   Объявляет — FString DirToDelete = FileManager.Move(*TempDirToDelete, InDirectoryToDelete, true, true, true, false) ? TempDirToDelete : InDirectoryToDelete;
25   Возвращает FileManager.DeleteDirectory(*DirToDelete, false, true)
28 Возвращает true
```

<a id="sym-142093"></a>

## ConcertUtil::Copy

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertUtil.cpp, строка 31 · function

```
bool ConcertUtil::Copy(FArchive & DstAr,FArchive & SrcAr,int64 Size)
```

AST · строки 31–55

```
33 Вызывает SCOPED_CONCERT_TRACE(ConcertUtil_Copy)
34 Вызывает check(DstAr.IsSaving() && SrcAr.IsLoading())
36 Объявляет — constexpr int64 DataChunkSize = 4 * 1024;
37 Объявляет — TArray<uint8> DataChunk;
38 Вызывает DataChunk.AddUninitialized(static_cast<int32>(DataChunkSize))
41 Объявляет — int64 ChunkCount = Size / DataChunkSize;
42 Цикл с условием — while (ChunkCount > 0)
44   Вызывает SrcAr.Serialize(DataChunk.GetData(), DataChunkSize)
45   Вызывает DstAr.Serialize(DataChunk.GetData(), DataChunkSize)
46   Операция — --ChunkCount
50 Объявляет — int64 Remaining = Size % DataChunkSize;
51 Вызывает SrcAr.Serialize(DataChunk.GetData(), Remaining)
52 Вызывает DstAr.Serialize(DataChunk.GetData(), Remaining)
54 Возвращает !SrcAr.IsError() && !DstAr.IsError()
```

<a id="sym-142094"></a>

## ConcertUtil::SetVerboseLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertUtil.cpp, строка 57 · function

```
void ConcertUtil::SetVerboseLogging(bool bInState)
```

Передаёт управление FConcertLogger::SetVerboseLogging с аргументами bInState. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FConcertLogger::SetVerboseLogging(bInState)
```

<a id="sym-142095"></a>

## ConcertUtil::CreateLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertUtil.cpp, строка 62 · function

```
IConcertTransportLoggerRef ConcertUtil::CreateLogger(const FConcertEndpointContext & InOwnerContext,FLogListener LogListenerFunc)
```

AST · строки 62–65

```
64 Возвращает FConcertLogger::CreateLogger(InOwnerContext, MoveTemp(LogListenerFunc))
```

<a id="sym-142096"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 14 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertVersion)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-142097"></a>

## ConcertVersionUtil::ValidateVersion

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 23 · function

```
bool ConcertVersionUtil::ValidateVersion(const int32 InCurrent,const int32 InOther,const FText InVersionDisplayName,const EConcertVersionValidationMode InValidationMode,bool bIsVersionPatchValue,FText * OutFailureReason)
```

AST · строки 23–71

```
27 Объявляет — const EConcertVersionValidationMode Mode = [bIsVersionPatchValue, InValidationMode]() { const bool bUseDefaultVersionValidation = CVarVersionValidation.GetValueOnAnyThread() == 0; if (bUseDefaultVersionValidation && bIsVersionPatchValue && InValidationMode == EConcertVersionValidationMode::PatchCompatible) { return EConcertVersionValidationMode::Compatible; } else if (InValidationMode == EConcertVersionValidationMode::PatchCompatible) { return EConcertVersionValidationMode::Identical; } return InValidationMode; }();
41 Выбор ветви — switch (Mode)
43   Ветка EConcertVersionValidationMode::Identical
44     Если (InOther != InCurrent)
46       Если (OutFailureReason)
48         Записывает в *OutFailureReason значение FText::Format(LOCTEXT("Error_InvalidIdenticalVersionFmt", "Invalid version for '{0}' (expected '{1}', got '{2}')"), InVersionDisplayName, FText::AsNumber(InCurrent, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(InOther, &FNumberFormattingOptions::DefaultNoGrouping()))
50       Возвращает false
52     Выходит из ближайшего цикла или switch — break;
54   Ветка EConcertVersionValidationMode::Compatible
55     Если (InOther < InCurrent)
57       Если (OutFailureReason)
59         Записывает в *OutFailureReason значение FText::Format(LOCTEXT("Error_InvalidCompatibleVersionFmt", "Invalid version for '{0}' (expected '{1}' or greater, got '{2}')"), InVersionDisplayName, FText::AsNumber(InCurrent, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(InOther, &FNumberFormattingOptions::DefaultNoGrouping()))
61       Возвращает false
63     Выходит из ближайшего цикла или switch — break;
65   Ветка default
66     Вызывает checkf(false, TEXT("Unknown EConcertVersionValidationMode!"))
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает true
```

<a id="sym-142098"></a>

## ConcertVersionUtil::ValidateVersion::__anon05ebaf360102

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 28 · function

```
ConcertVersionUtil::ValidateVersion::__anon05ebaf360102()
```

Лямбда AST · строки 28–39

```
27 Захват лямбды — [bIsVersionPatchValue, InValidationMode]
29 Объявляет — const bool bUseDefaultVersionValidation = CVarVersionValidation.GetValueOnAnyThread() == 0;
30 Если (bUseDefaultVersionValidation && bIsVersionPatchValue && InValidationMode == EConcertVersionValidationMode::PatchCompatible)
32   Возвращает EConcertVersionValidationMode::Compatible
34 Иначе
34   Если (InValidationMode == EConcertVersionValidationMode::PatchCompatible)
36     Возвращает EConcertVersionValidationMode::Identical
38 Возвращает InValidationMode
```

<a id="sym-142099"></a>

## FConcertFileVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 76 · function

```
void FConcertFileVersionInfo::Initialize()
```

AST · строки 76–82

```
78 Записывает в FileVersion значение GPackageFileUEVersion.FileVersionUE4
79 Записывает в FileVersionUE5 значение GPackageFileUEVersion.FileVersionUE5
81 Записывает в FileVersionLicensee значение GPackageFileLicenseeUEVersion
```

<a id="sym-142100"></a>

## FConcertFileVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 84 · function

```
bool FConcertFileVersionInfo::Validate(const FConcertFileVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason) const
```

AST · строки 84–91

```
86 Объявляет — const bool bIsVersionPatchValue = false;
88 Возвращает ConcertVersionUtil::ValidateVersion(FileVersion, InOther.FileVersion, LOCTEXT("UE4PackageVersionName", "UE4 Package Version"), InValidationMode, bIsVersionPatchValue, OutFailureReason) && ConcertVersionUtil::ValidateVersion(FileVersionUE5, InOther.FileVersionUE5, LOCTEXT("UE5PackageVersionName", "UE5 Package Version"), InValidationMode, bIsVersionPatchValue, OutFailureReason) && ConcertVersionUtil::ValidateVersion(FileVersionLicensee, InOther.FileVersionLicensee, LOCTEXT("LicenseePackageVersionName", "Licensee Package Version"), InValidationMode, bIsVersionPatchValue, OutFailureReason)
```

<a id="sym-142101"></a>

## FConcertEngineVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 94 · function

```
void FConcertEngineVersionInfo::Initialize(const FEngineVersion & InVersion)
```

AST · строки 94–100

```
96 Записывает в Major значение InVersion.GetMajor()
97 Записывает в Minor значение InVersion.GetMinor()
98 Записывает в Patch значение InVersion.GetPatch()
99 Записывает в Changelist значение InVersion.GetChangelist()
```

<a id="sym-142102"></a>

## FConcertEngineVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 102 · function

```
bool FConcertEngineVersionInfo::Validate(const FConcertEngineVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason) const
```

AST · строки 102–108

```
104 Возвращает ConcertVersionUtil::ValidateVersion(Major, InOther.Major, LOCTEXT("MajorEngineVersionName", "Major Engine Version"), InValidationMode, false /*bIsVersionPatchValue*/, OutFailureReason) && ConcertVersionUtil::ValidateVersion(Minor, InOther.Minor, LOCTEXT("MinorEngineVersionName", "Minor Engine Version"), InValidationMode, false /*bIsVersionPatchValue*/, OutFailureReason) && ConcertVersionUtil::ValidateVersion(Patch, InOther.Patch, LOCTEXT("PatchEngineVersionName", "Patch Engine Version"), InValidationMode, true /*bIsVersionPatchValue*/, OutFailureReason) && ConcertVersionUtil::ValidateVersion(Changelist, InOther.Changelist, LOCTEXT("ChangelistEngineVersionName", "Changelist Engine Version"), InValidationMode, true /*bIsVersionPatchValue*/, OutFailureReason)
```

<a id="sym-142103"></a>

## FConcertCustomVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 111 · function

```
void FConcertCustomVersionInfo::Initialize(const FCustomVersion & InVersion)
```

AST · строки 111–116

```
113 Записывает в FriendlyName значение InVersion.GetFriendlyName()
114 Записывает в Key значение InVersion.Key
115 Записывает в Version значение InVersion.Version
```

<a id="sym-142104"></a>

## FConcertCustomVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 118 · function

```
bool FConcertCustomVersionInfo::Validate(const FConcertCustomVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason) const
```

AST · строки 118–124

```
120 Вызывает check(Key == InOther.Key)
121 Объявляет — const bool bIsVersionPatchValue = false;
123 Возвращает ConcertVersionUtil::ValidateVersion(Version, InOther.Version, FText::AsCultureInvariant(FriendlyName.IsNone() ? Key.ToString() : FriendlyName.ToString()), InValidationMode, bIsVersionPatchValue, OutFailureReason)
```

<a id="sym-142105"></a>

## FConcertSessionVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 126 · function

```
void FConcertSessionVersionInfo::Initialize(bool bSupportMixedBuildTypes)
```

AST · строки 126–163

```
128 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertVersion)
130 Вызывает FileVersion.Initialize()
131 Вызывает EngineVersion.Initialize(FEngineVersion::Current())
133 Если (bSupportMixedBuildTypes)
143   Объявляет — FBuildVersion BuildVersion;
144   Если (FBuildVersion::TryRead(FBuildVersion::GetDefaultFileName(), BuildVersion))
149     Если (EngineVersion.Changelist >= (uint32)BuildVersion.CompatibleChangelist)
151       Записывает в EngineVersion.Changelist значение BuildVersion.Changelist
157 Объявляет — FCustomVersionContainer AllCurrentVersions = FCurrentCustomVersions::GetAll();
158 Перебор — for (const FCustomVersion& EngineCustomVersion : AllCurrentVersions.GetAllVersions())
160   Объявляет — FConcertCustomVersionInfo& CustomVersion = CustomVersions.AddDefaulted_GetRef();
161   Вызывает CustomVersion.Initialize(EngineCustomVersion)
```

<a id="sym-142106"></a>

## FConcertSessionVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 165 · function

```
bool FConcertSessionVersionInfo::Validate(const FConcertSessionVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason) const
```

AST · строки 165–224

```
167 Если (!FileVersion.Validate(InOther.FileVersion, InValidationMode, OutFailureReason))
169   Возвращает false
172 Если (!EngineVersion.Validate(InOther.EngineVersion, InValidationMode, OutFailureReason))
174   Возвращает false
177 Перебор — for (const FConcertCustomVersionInfo& CustomVersion : CustomVersions)
179   Объявляет — const FConcertCustomVersionInfo* OtherCustomVersion = InOther.CustomVersions.FindByPredicate([&CustomVersion](const FConcertCustomVersionInfo& PotentialCustomVersion) { return PotentialCustomVersion.Key == CustomVersion.Key; });
184   Если (!OtherCustomVersion)
186     Если (OutFailureReason)
188       Записывает в *OutFailureReason значение FText::Format(LOCTEXT("Error_MissingVersionFmt", "Invalid version for '{0}' (expected '{1}', got '<none>'). Do you have a required plugin disabled?"), FText::AsCultureInvariant(CustomVersion.FriendlyName.IsNone() ? CustomVersion.Key.ToString() : CustomVersion.FriendlyName.ToString()), CustomVersion.Version)
190     Возвращает false
193   Вызывает check(OtherCustomVersion && CustomVersion.Key == OtherCustomVersion->Key)
194   Если (!CustomVersion.Validate(*OtherCustomVersion, InValidationMode, OutFailureReason))
196     Возвращает false
200 Если (InValidationMode == EConcertVersionValidationMode::Identical && InOther.CustomVersions.Num() > CustomVersions.Num())
204   Если (OutFailureReason)
206     Перебор — for (const FConcertCustomVersionInfo& OtherCustomVersion : InOther.CustomVersions)
208       Объявляет — const FConcertCustomVersionInfo* CustomVersion = CustomVersions.FindByPredicate([&OtherCustomVersion](const FConcertCustomVersionInfo& PotentialCustomVersion) { return PotentialCustomVersion.Key == OtherCustomVersion.Key; });
213       Если (!CustomVersion)
215         Записывает в *OutFailureReason значение FText::Format(LOCTEXT("Error_ExtraCustomVersionFmt", "Invalid version for '{0}' (expected '<none>', got '{1}'). Do you have an extra plugin enabled?"), FText::AsCultureInvariant(OtherCustomVersion.FriendlyName.IsNone() ? OtherCustomVersion.Key.ToString() : OtherCustomVersion.FriendlyName.ToString()), OtherCustomVersion.Version)
216         Выходит из ближайшего цикла или switch — break;
220   Возвращает false
223 Возвращает true
```

<a id="sym-142107"></a>

## FConcertSessionVersionInfo::Validate::__anon05ebaf360202

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 180 · function

```
FConcertSessionVersionInfo::Validate::__anon05ebaf360202(const FConcertCustomVersionInfo& PotentialCustomVersion)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [&CustomVersion]
181 Возвращает PotentialCustomVersion.Key == CustomVersion.Key
```

<a id="sym-142108"></a>

## FConcertSessionVersionInfo::Validate::__anon05ebaf360302

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 209 · function

```
FConcertSessionVersionInfo::Validate::__anon05ebaf360302(const FConcertCustomVersionInfo& PotentialCustomVersion)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&OtherCustomVersion]
210 Возвращает PotentialCustomVersion.Key == OtherCustomVersion.Key
```

<a id="sym-142109"></a>

## FConcertSessionVersionInfo::AsText

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertVersion.cpp, строка 226 · function

```
FText FConcertSessionVersionInfo::AsText() const
```

AST · строки 226–235

```
228 Возвращает FText::Format( LOCTEXT("EngineVersionFmt", "{0}.{1}.{2}-{3}"), FText::AsNumber(EngineVersion.Major, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(EngineVersion.Minor, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(EngineVersion.Patch, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(EngineVersion.Changelist, &FNumberFormattingOptions::DefaultNoGrouping()) )
```

<a id="sym-142110"></a>

## UE::Concert::Compression::GetConsoleVariableCompressionType

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 101 · prototype

```
int32 UE::Concert::Compression::GetConsoleVariableCompressionType()
```

[Разбор связанной реализации](symbols-0143.md#sym-142038)

Комментарий исходника

```
Get the compression type from the console variable setting.
```

<a id="sym-142111"></a>

## UE::Concert::Compression::GetConsoleVariableCompressionFlags

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 104 · prototype

```
int32 UE::Concert::Compression::GetConsoleVariableCompressionFlags()
```

[Разбор связанной реализации](symbols-0143.md#sym-142039)

Комментарий исходника

```
Function to check the console variable for the compression flags. Speed vs size.
```

<a id="sym-142112"></a>

## UE::Concert::Compression::GetConsoleVariableCompressionSizeLimit

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 107 · prototype

```
int32 UE::Concert::Compression::GetConsoleVariableCompressionSizeLimit()
```

[Разбор связанной реализации](symbols-0143.md#sym-142040)

Комментарий исходника

```
Function to check the console variable for compression size limit.
```

<a id="sym-142113"></a>

## UE::Concert::Compression::ShouldCompress

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 111 · function

```
bool UE::Concert::Compression::ShouldCompress(SizeType DataSize)
```

AST · строки 111–122

```
113 Операция — static_assert(std::is_integral<SizeType>::value);
114 Объявляет — const int32 CompressionLimit = GetConsoleVariableCompressionSizeLimit();
115 Объявляет — const int32 MinLimit = 512;
116 Если (CompressionLimit <= 0)
118   Возвращает DataSize > MinLimit
120 Объявляет — const SizeType MaxPackageDataSizeForCompression = static_cast<SizeType>(CompressionLimit) * 1024 * 1024;
121 Возвращает DataSize > MinLimit && DataSize <= MaxPackageDataSizeForCompression
```

<a id="sym-142114"></a>

## UE::Concert::Compression::DataIsCompressed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 125 · function

```
bool UE::Concert::Compression::DataIsCompressed(EConcertCompressionMethod InFormat)
```

AST · строки 125–128

```
127 Возвращает InFormat == EConcertCompressionMethod::Zlib || InFormat == EConcertCompressionMethod::Oodle
```

<a id="sym-142115"></a>

## UE::Concert::Compression::DataIsUncompressed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 131 · function

```
bool UE::Concert::Compression::DataIsUncompressed(EConcertCompressionMethod InFormat)
```

Результат определяет оператор == для левого операнда InFormat и правого операнда EConcertCompressionMethod::Uncompressed.

AST · строки 131–134

```
133 Возвращает InFormat == EConcertCompressionMethod::Uncompressed
```

<a id="sym-142116"></a>

## UE::Concert::Compression::DataIsCompressedWithOodle

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 137 · function

```
bool UE::Concert::Compression::DataIsCompressedWithOodle(EConcertCompressionMethod InFormat)
```

Результат определяет оператор == для левого операнда InFormat и правого операнда EConcertCompressionMethod::Oodle.

AST · строки 137–140

```
139 Возвращает InFormat == EConcertCompressionMethod::Oodle
```

<a id="sym-142117"></a>

## UE::Concert::Compression::GetCompressionAlgorithm

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 143 · function

```
FName UE::Concert::Compression::GetCompressionAlgorithm()
```

AST · строки 143–151

```
145 Объявляет — const int32 CompressionAlgo = GetConsoleVariableCompressionType();
146 Если (CompressionAlgo == 1)
148   Возвращает NAME_Oodle
150 Возвращает NAME_Zlib
```

<a id="sym-142118"></a>

## UE::Concert::Compression::GetCompressionFlags

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 154 · function

```
ECompressionFlags UE::Concert::Compression::GetCompressionFlags()
```

AST · строки 154–166

```
156 Объявляет — const int32 CompressionFlags = GetConsoleVariableCompressionFlags();
157 Если (CompressionFlags == 0)
159   Возвращает COMPRESS_NoFlags
161 Если (CompressionFlags == 1)
163   Возвращает COMPRESS_BiasSize
165 Возвращает COMPRESS_BiasSpeed
```

<a id="sym-142119"></a>

## UE::Concert::Compression::GetCompressionAlgorithm

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 169 · function

```
FName UE::Concert::Compression::GetCompressionAlgorithm(EConcertCompressionMethod InDetails)
```

AST · строки 169–172

```
171 Возвращает DataIsCompressedWithOodle(InDetails) ? NAME_Oodle : NAME_Zlib
```

<a id="sym-142120"></a>

## UE::Concert::Compression::GetCoreCompressionFlags

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 175 · function

```
ECompressionFlags UE::Concert::Compression::GetCoreCompressionFlags(EConcertCompressionBias InBias)
```

AST · строки 175–186

```
177 Если (InBias == EConcertCompressionBias::Size)
179   Возвращает COMPRESS_BiasSize
181 Если (InBias == EConcertCompressionBias::Speed)
183   Возвращает COMPRESS_BiasSpeed
185 Возвращает COMPRESS_NoFlags
```

<a id="sym-142121"></a>

## UE::Concert::Compression::GetConcertCompressionBias

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 189 · function

```
EConcertCompressionBias UE::Concert::Compression::GetConcertCompressionBias(ECompressionFlags InFlags)
```

AST · строки 189–202

```
191 Если (InFlags == COMPRESS_BiasSize)
193   Возвращает EConcertCompressionBias::Size
196 Если (InFlags == COMPRESS_BiasSpeed)
198   Возвращает EConcertCompressionBias::Speed
201 Возвращает EConcertCompressionBias::None
```

<a id="sym-142122"></a>

## UE::Concert::Compression::GetCompressionFromNamedType

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 205 · function

```
EConcertCompressionMethod UE::Concert::Compression::GetCompressionFromNamedType(FName NamedMethod)
```

AST · строки 205–217

```
207 Вызывает check(NamedMethod == NAME_Oodle || NamedMethod == NAME_Zlib)
209 Объявляет — EConcertCompressionMethod Compressor = EConcertCompressionMethod::Zlib;
211 Если (NamedMethod == NAME_Oodle)
213   Записывает в Compressor значение EConcertCompressionMethod::Oodle
216 Возвращает Compressor
```

<a id="sym-142123"></a>

## UE::Concert::Compression::GetCompressionMethod

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 221 · function

```
EConcertCompressionMethod UE::Concert::Compression::GetCompressionMethod(SizeType DataSize)
```

AST · строки 221–234

```
223 Операция — static_assert(std::is_integral<SizeType>::value);
224 Объявляет — const int32 CompressionType = GetConsoleVariableCompressionType();
225 Если (ShouldCompress(DataSize) && CompressionType != 0)
227   Если (CompressionType == 1)
229     Возвращает EConcertCompressionMethod::Oodle
231   Возвращает EConcertCompressionMethod::Zlib
233 Возвращает EConcertCompressionMethod::Uncompressed
```

<a id="sym-142124"></a>

## FConcertSessionChallengeData::FConcertSessionChallengeData

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 252 · function

```
FConcertSessionChallengeData::FConcertSessionChallengeData()
```

AST · строки 252–256

```
254 Записывает в ChallengeKey значение FGuid::NewGuid()
255 Записывает в CreationTimeInTicks значение FDateTime::Now().GetTicks()
```

<a id="sym-142125"></a>

## FConcertSessionChallengeData::operator ==

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 258 · prototype

```
bool FConcertSessionChallengeData::operator ==(const FConcertSessionChallengeData & Other) const
```

Явное объявление · строки 258–258

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-142126"></a>

## FConcertInstanceInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 311 · prototype

```
void FConcertInstanceInfo::Initialize()
```

[Разбор связанной реализации](symbols-0143.md#sym-142025)

Комментарий исходника

```
Initialize this instance information based on the current environment
```

<a id="sym-142127"></a>

## FConcertInstanceInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 314 · prototype

```
FText FConcertInstanceInfo::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142026)

Комментарий исходника

```
Create a user friendly display string for using in things such as tooltips.
```

<a id="sym-142128"></a>

## FConcertInstanceInfo::operator ==

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 328 · prototype

```
bool FConcertInstanceInfo::operator ==(const FConcertInstanceInfo & Other) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142027)

<a id="sym-142129"></a>

## FConcertInstanceInfo::operator !=

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 329 · prototype

```
bool FConcertInstanceInfo::operator !=(const FConcertInstanceInfo & Other) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142028)

<a id="sym-142130"></a>

## FConcertServerInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 339 · prototype

```
void FConcertServerInfo::Initialize()
```

[Разбор связанной реализации](symbols-0143.md#sym-142029)

Комментарий исходника

```
Initialize this server information based on the current environment
```

<a id="sym-142131"></a>

## FConcertServerInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 342 · prototype

```
FText FConcertServerInfo::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142030)

Комментарий исходника

```
Create a user friendly display string for using in things such as tooltips.
```

<a id="sym-142132"></a>

## FConcertClientInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 367 · prototype

```
void FConcertClientInfo::Initialize()
```

[Разбор связанной реализации](symbols-0143.md#sym-142031)

Комментарий исходника

```
Initialize this client information based on the current environment
```

<a id="sym-142133"></a>

## FConcertClientInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 370 · prototype

```
FText FConcertClientInfo::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142032)

Комментарий исходника

```
Create a user friendly display string for using in things such as tooltips.
```

<a id="sym-142134"></a>

## FConcertClientInfo::operator ==

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 415 · prototype

```
bool FConcertClientInfo::operator ==(const FConcertClientInfo & Other) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142033)

<a id="sym-142135"></a>

## FConcertClientInfo::operator !=

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 416 · prototype

```
bool FConcertClientInfo::operator !=(const FConcertClientInfo & Other) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142034)

<a id="sym-142136"></a>

## FConcertSessionClientInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 426 · prototype

```
FText FConcertSessionClientInfo::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142035)

Комментарий исходника

```
Create a user friendly display string for using in things such as tooltips.
```

<a id="sym-142137"></a>

## FConcertSessionInfo::ToDisplayString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 442 · prototype

```
FText FConcertSessionInfo::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142036)

Комментарий исходника

```
Create a user friendly display string for using in things such as tooltips.
```

<a id="sym-142138"></a>

## FConcertSessionInfo::GetLastModified

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 477 · function

```
FDateTime FConcertSessionInfo::GetLastModified() const
```

Возвращает результат FDateTime с аргументами LastModifiedTicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает FDateTime(LastModifiedTicks)
```

<a id="sym-142139"></a>

## FConcertSessionInfo::SetLastModified

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 478 · function

```
void FConcertSessionInfo::SetLastModified(const FDateTime & Value)
```

AST · строки 478–478

```
478 Записывает в LastModifiedTicks значение Value.GetTicks()
```

<a id="sym-142140"></a>

## FConcertSessionInfo::SetLastModifiedToNow

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 479 · function

```
void FConcertSessionInfo::SetLastModifiedToNow()
```

AST · строки 479–479

```
479 Вызывает SetLastModified(FDateTime::Now())
```

<a id="sym-142141"></a>

## FConcertSessionFilter::ActivityIdPassesFilter

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 507 · prototype

```
bool FConcertSessionFilter::ActivityIdPassesFilter(const int64 InActivityId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142037)

Комментарий исходника

```
Return true if the given activity ID passes the ID tests of this filter.
@note This function only tests the ID conditions, not any data specific checks like bOnlyLiveData and bIncludeIgnoredActivities.
```

<a id="sym-142142"></a>

## FConcertByteArray::Serialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 543 · function

```
bool FConcertByteArray::Serialize(FArchive & Ar)
```

AST · строки 543–553

```
545 Объявляет — int32 Num = Bytes.Num();
546 Операция — Ar << Num
547 Если (Ar.IsLoading())
549   Вызывает Bytes.AddUninitialized(Num)
551 Вызывает Ar.Serialize(Bytes.GetData(), Num)
552 Возвращает true
```

<a id="sym-142143"></a>

## FConcertSessionSerializedPayload::FConcertSessionSerializedPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 574 · prototype

```
FConcertSessionSerializedPayload::FConcertSessionSerializedPayload()
```

Явное объявление · строки 574–574

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142144"></a>

## FConcertSessionSerializedPayload::FConcertSessionSerializedPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 576 · function

```
FConcertSessionSerializedPayload::FConcertSessionSerializedPayload(EConcertPayloadSerializationMethod SerializeMethod)
```

AST · строки 576–579

```
577 Инициализирует — : SerializationMethod(SerializeMethod)
578 Пустое тело функции.
```

<a id="sym-142145"></a>

## FConcertSessionSerializedPayload::SetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 582 · prototype

```
bool FConcertSessionSerializedPayload::SetPayload(const FStructOnScope & InPayload,EConcertPayloadCompressionType CompressionType=EConcertPayloadCompressionType::Heuristic)
```

[Разбор связанной реализации](symbols-0143.md#sym-142049)

Комментарий исходника

```
Initialize this payload from the given data
```

<a id="sym-142146"></a>

## FConcertSessionSerializedPayload::SetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 583 · prototype

```
bool FConcertSessionSerializedPayload::SetPayload(const UScriptStruct * InPayloadType,const void * InPayloadData,EConcertPayloadCompressionType CompressionType=EConcertPayloadCompressionType::Heuristic)
```

[Разбор связанной реализации](symbols-0143.md#sym-142050)

<a id="sym-142147"></a>

## FConcertSessionSerializedPayload::SetTypedPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 586 · function

```
bool FConcertSessionSerializedPayload::SetTypedPayload(const T & InPayloadData,EConcertPayloadCompressionType CompressType=EConcertPayloadCompressionType::Heuristic)
```

AST · строки 586–589

```
588 Возвращает SetPayload(TBaseStructure<T>::Get(), &InPayloadData, CompressType)
```

<a id="sym-142148"></a>

## FConcertSessionSerializedPayload::GetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 592 · prototype

```
bool FConcertSessionSerializedPayload::GetPayload(FStructOnScope & OutPayload) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142051)

Комментарий исходника

```
Extract the payload into an in-memory instance
```

<a id="sym-142149"></a>

## FConcertSessionSerializedPayload::GetPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 593 · prototype

```
bool FConcertSessionSerializedPayload::GetPayload(const UScriptStruct * InPayloadType,void * InOutPayloadData) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142052)

<a id="sym-142150"></a>

## FConcertSessionSerializedPayload::IsTypeChildOf

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 595 · prototype

```
bool FConcertSessionSerializedPayload::IsTypeChildOf(const UScriptStruct * InPayloadType) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142053)

<a id="sym-142151"></a>

## FConcertSessionSerializedPayload::IsTypeChildOf

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 598 · function

```
bool FConcertSessionSerializedPayload::IsTypeChildOf() const
```

AST · строки 598–601

```
600 Возвращает IsTypeChildOf(TBaseStructure<T>::Get())
```

<a id="sym-142152"></a>

## FConcertSessionSerializedPayload::GetTypedPayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 604 · function

```
bool FConcertSessionSerializedPayload::GetTypedPayload(T & OutPayloadData) const
```

AST · строки 604–607

```
606 Возвращает GetPayload(TBaseStructure<T>::Get(), &OutPayloadData)
```

<a id="sym-142153"></a>

## FConcertSessionSerializedPayload::PayloadIsCompressed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessageData.h, строка 610 · function

```
bool FConcertSessionSerializedPayload::PayloadIsCompressed() const
```

Возвращает результат UE::Concert::Compression::DataIsCompressed с аргументами PayloadCompressionMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает UE::Concert::Compression::DataIsCompressed(PayloadCompressionMethod)
```

<a id="sym-142154"></a>

## FConcertSession_CustomEvent::IsSafeToHandle

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessages.h, строка 649 · function

```
bool FConcertSession_CustomEvent::IsSafeToHandle() const
```

AST · строки 649–652

```
651 Возвращает !(UE::IsSavingPackage() || IsGarbageCollecting())
```

<a id="sym-142155"></a>

## FConcertSession_CustomRequest::IsSafeToHandle

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessages.h, строка 670 · function

```
bool FConcertSession_CustomRequest::IsSafeToHandle() const
```

AST · строки 670–673

```
672 Возвращает !(UE::IsSavingPackage() || IsGarbageCollecting())
```

<a id="sym-142156"></a>

## FConcertSession_CustomResponse::IsSafeToHandle

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessages.h, строка 691 · function

```
bool FConcertSession_CustomResponse::IsSafeToHandle() const
```

AST · строки 691–694

```
693 Возвращает !(UE::IsSavingPackage() || IsGarbageCollecting())
```

<a id="sym-142157"></a>

## FConcertSession_CustomResponse::SetResponseCode

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertMessages.h, строка 697 · function

```
void FConcertSession_CustomResponse::SetResponseCode(const EConcertSessionResponseCode InResponseCode)
```

AST · строки 697–714

```
699 Выбор ветви — switch (InResponseCode)
701   Ветка EConcertSessionResponseCode::Success
702     Записывает в ResponseCode значение EConcertResponseCode::Success
703     Выходит из ближайшего цикла или switch — break;
704   Ветка EConcertSessionResponseCode::Failed
705     Записывает в ResponseCode значение EConcertResponseCode::Failed
706     Выходит из ближайшего цикла или switch — break;
707   Ветка EConcertSessionResponseCode::InvalidRequest
708     Записывает в ResponseCode значение EConcertResponseCode::InvalidRequest
709     Выходит из ближайшего цикла или switch — break;
710   Ветка default
711     Вызывает checkf(false, TEXT("Unknown EConcertSessionResponseCode!"))
712     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-142158"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 14 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnLiveSessionCreated,bool,const IConcertServer &,TSharedRef<IConcertServerSession>)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLiveSessionCreated,bool,const IConcertServer &,TSharedRef<IConcertServerSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-142159"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 15 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_FourParams(FOnArchivedSessionCreated,bool,const IConcertServer &,const FString &,const FConcertSessionInfo &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnArchivedSessionCreated,bool,const IConcertServer &,const FString &,const FConcertSessionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-142160"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 17 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLiveSessionDestroyed,const IConcertServer &,TSharedRef<IConcertServerSession>)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLiveSessionDestroyed,const IConcertServer &,TSharedRef<IConcertServerSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142161"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 18 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnArchivedSessionDestroyed,const IConcertServer &,const FGuid &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnArchivedSessionDestroyed,const IConcertServer &,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142162"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 19 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams(FArchiveSession_WithSession,bool,const IConcertServer &,TSharedRef<IConcertServerSession>,const FString &,const FConcertSessionInfo &,const FConcertSessionFilter &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FArchiveSession_WithSession,bool,const IConcertServer &,TSharedRef<IConcertServerSession>,const FString &,const FConcertSessionInfo &,const FConcertSessionFilter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-142163"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 20 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams(FArchiveSession_WithWorkingDir,bool,const IConcertServer &,const FString &,const FString &,const FConcertSessionInfo &,const FConcertSessionFilter &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FArchiveSession_WithWorkingDir,bool,const IConcertServer &,const FString &,const FString &,const FConcertSessionInfo &,const FConcertSessionFilter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-142164"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 22 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_FiveParams(FCopySession,bool,const IConcertServer &,TSharedRef<IConcertServerSession>,const FString &,const FConcertSessionFilter &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FCopySession,bool,const IConcertServer &,TSharedRef<IConcertServerSession>,const FString &,const FConcertSessionFilter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-142165"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 23 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams(FExportSession,bool,const IConcertServer &,const FGuid &,const FString &,const FConcertSessionFilter &,bool)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FExportSession,bool,const IConcertServer &,const FGuid &,const FString &,const FConcertSessionFilter &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-142166"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 24 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_SixParams(FRestoreSession,bool,const IConcertServer &,const FGuid &,const FString &,const FConcertSessionInfo &,const FConcertSessionFilter &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FRestoreSession,bool,const IConcertServer &,const FGuid &,const FString &,const FConcertSessionInfo &,const FConcertSessionFilter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-142167"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 26 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLiveSessionRenamed,const IConcertServer &,TSharedRef<IConcertServerSession>)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLiveSessionRenamed,const IConcertServer &,TSharedRef<IConcertServerSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142168"></a>

## ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 27 · prototype

```
ConcertServerEvents::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnArchivedSessionRenamed,const IConcertServer &,const FString &,const FConcertSessionInfo &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnArchivedSessionRenamed,const IConcertServer &,const FString &,const FConcertSessionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-142169"></a>

## ConcertServerEvents::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 29 · prototype

```
FOnLiveSessionCreated & ConcertServerEvents::OnLiveSessionCreated()
```

[Разбор связанной реализации](symbols-0143.md#sym-142055)

<a id="sym-142170"></a>

## ConcertServerEvents::OnArchivedSessionCreated

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 30 · prototype

```
FOnArchivedSessionCreated & ConcertServerEvents::OnArchivedSessionCreated()
```

[Разбор связанной реализации](symbols-0143.md#sym-142056)

<a id="sym-142171"></a>

## ConcertServerEvents::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 31 · prototype

```
FOnLiveSessionDestroyed & ConcertServerEvents::OnLiveSessionDestroyed()
```

[Разбор связанной реализации](symbols-0143.md#sym-142057)

<a id="sym-142172"></a>

## ConcertServerEvents::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 32 · prototype

```
FOnArchivedSessionDestroyed & ConcertServerEvents::OnArchivedSessionDestroyed()
```

[Разбор связанной реализации](symbols-0143.md#sym-142058)

<a id="sym-142173"></a>

## ConcertServerEvents::ArchiveSession_WithSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 33 · prototype

```
FArchiveSession_WithSession & ConcertServerEvents::ArchiveSession_WithSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142059)

<a id="sym-142174"></a>

## ConcertServerEvents::ArchiveSession_WithWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 34 · prototype

```
FArchiveSession_WithWorkingDir & ConcertServerEvents::ArchiveSession_WithWorkingDir()
```

[Разбор связанной реализации](symbols-0143.md#sym-142060)

<a id="sym-142175"></a>

## ConcertServerEvents::CopySession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 35 · prototype

```
FCopySession & ConcertServerEvents::CopySession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142061)

<a id="sym-142176"></a>

## ConcertServerEvents::ExportSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 36 · prototype

```
FExportSession & ConcertServerEvents::ExportSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142062)

<a id="sym-142177"></a>

## ConcertServerEvents::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 37 · prototype

```
FRestoreSession & ConcertServerEvents::RestoreSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142063)

<a id="sym-142178"></a>

## ConcertServerEvents::OnLiveSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 38 · prototype

```
FOnLiveSessionRenamed & ConcertServerEvents::OnLiveSessionRenamed()
```

[Разбор связанной реализации](symbols-0143.md#sym-142064)

<a id="sym-142179"></a>

## ConcertServerEvents::OnArchivedSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertServerEvents.h, строка 39 · prototype

```
FOnArchivedSessionRenamed & ConcertServerEvents::OnArchivedSessionRenamed()
```

[Разбор связанной реализации](symbols-0143.md#sym-142065)

<a id="sym-142180"></a>

## FConcertSessionCommonImpl::FConcertSessionCommonImpl

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 19 · prototype

```
UE_API FConcertSessionCommonImpl::FConcertSessionCommonImpl(const FConcertSessionInfo & InSessionInfo)
```

[Разбор связанной реализации](symbols-0143.md#sym-142066)

<a id="sym-142181"></a>

## FConcertSessionCommonImpl::CommonStartup

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 21 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonStartup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142067)

<a id="sym-142182"></a>

## FConcertSessionCommonImpl::CommonShutdown

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 22 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonShutdown()
```

[Разбор связанной реализации](symbols-0143.md#sym-142068)

<a id="sym-142183"></a>

## FConcertSessionCommonImpl::CommonGetId

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 24 · function

```
const FGuid & FConcertSessionCommonImpl::CommonGetId() const
```

Границы Ctags · строки 24–27

```
26 Возвращает SessionInfo.SessionId
```

<a id="sym-142184"></a>

## FConcertSessionCommonImpl::CommonGetName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 29 · function

```
const FString & FConcertSessionCommonImpl::CommonGetName() const
```

Границы Ctags · строки 29–32

```
31 Возвращает SessionInfo.SessionName
```

<a id="sym-142185"></a>

## FConcertSessionCommonImpl::CommonSetName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 34 · function

```
void FConcertSessionCommonImpl::CommonSetName(const FString & NewName)
```

Выполняет присваивание SessionInfo.SessionName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в SessionInfo.SessionName значение NewName
```

<a id="sym-142186"></a>

## FConcertSessionCommonImpl::CommonGetSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 39 · function

```
const FConcertSessionInfo & FConcertSessionCommonImpl::CommonGetSessionInfo() const
```

Границы Ctags · строки 39–42

```
41 Возвращает SessionInfo
```

<a id="sym-142187"></a>

## FConcertSessionCommonImpl::CommonGetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 44 · prototype

```
UE_API TArray<FGuid> FConcertSessionCommonImpl::CommonGetSessionClientEndpointIds() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142069)

<a id="sym-142188"></a>

## FConcertSessionCommonImpl::CommonGetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 45 · prototype

```
UE_API TArray<FConcertSessionClientInfo> FConcertSessionCommonImpl::CommonGetSessionClients() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142070)

<a id="sym-142189"></a>

## FConcertSessionCommonImpl::CommonFindSessionClient

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 46 · prototype

```
UE_API bool FConcertSessionCommonImpl::CommonFindSessionClient(const FGuid & EndpointId,FConcertSessionClientInfo & OutSessionClientInfo) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142071)

<a id="sym-142190"></a>

## FConcertSessionCommonImpl::CommonGetScratchpad

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 48 · prototype

```
UE_API FConcertScratchpadRef FConcertSessionCommonImpl::CommonGetScratchpad() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142072)

<a id="sym-142191"></a>

## FConcertSessionCommonImpl::CommonGetClientScratchpad

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 49 · prototype

```
UE_API FConcertScratchpadPtr FConcertSessionCommonImpl::CommonGetClientScratchpad(const FGuid & ClientEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142073)

<a id="sym-142192"></a>

## FConcertSessionCommonImpl::CommonRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 51 · prototype

```
UE_API FDelegateHandle FConcertSessionCommonImpl::CommonRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142074)

<a id="sym-142193"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 52 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

[Разбор связанной реализации](symbols-0143.md#sym-142075)

<a id="sym-142194"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 53 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142076)

<a id="sym-142195"></a>

## FConcertSessionCommonImpl::CommonClearCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 54 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonClearCustomEventHandler(const FName & EventMessageType)
```

[Разбор связанной реализации](symbols-0143.md#sym-142078)

<a id="sym-142196"></a>

## FConcertSessionCommonImpl::CommonHandleCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 55 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonHandleCustomEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142079)

<a id="sym-142197"></a>

## FConcertSessionCommonImpl::CommonRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 57 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonRegisterCustomRequestHandler(const FName & RequestMessageType,const TSharedRef<IConcertSessionCustomRequestHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142080)

<a id="sym-142198"></a>

## FConcertSessionCommonImpl::CommonUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 58 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonUnregisterCustomRequestHandler(const FName & RequestMessageType)
```

[Разбор связанной реализации](symbols-0143.md#sym-142081)

<a id="sym-142199"></a>

## FConcertSessionCommonImpl::CommonHandleCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 59 · prototype

```
UE_API TFuture<FConcertSession_CustomResponse> FConcertSessionCommonImpl::CommonHandleCustomRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142082)

<a id="sym-142200"></a>

## FConcertSessionCommonImpl::CommonBuildCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 61 · prototype

```
UE_API bool FConcertSessionCommonImpl::CommonBuildCustomEvent(const UScriptStruct * EventType,const void * EventData,const FGuid & SourceEndpointId,const TArray<FGuid> & DestinationEndpointIds,FConcertSession_CustomEvent & OutCustomEvent)
```

[Разбор связанной реализации](symbols-0143.md#sym-142083)

<a id="sym-142201"></a>

## FConcertSessionCommonImpl::CommonBuildCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 62 · prototype

```
UE_API bool FConcertSessionCommonImpl::CommonBuildCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & SourceEndpointId,const FGuid & DestinationEndpointId,FConcertSession_CustomRequest & OutCustomRequest)
```

[Разбор связанной реализации](symbols-0143.md#sym-142084)

<a id="sym-142202"></a>

## FConcertSessionCommonImpl::CommonHandleCustomResponse

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSession.h, строка 63 · prototype

```
UE_API void FConcertSessionCommonImpl::CommonHandleCustomResponse(const FConcertSession_CustomResponse & Response,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142085)

<a id="sym-142203"></a>

## ConcertSettingsUtils::ValidateDisplayName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSettings.h, строка 19 · prototype

```
FText ConcertSettingsUtils::ValidateDisplayName(const FString & Name)
```

[Разбор связанной реализации](symbols-0143.md#sym-142087)

Комментарий исходника

```
Returns an error messages if the user display name is invalid, otherwise, returns an empty text.
```

<a id="sym-142204"></a>

## ConcertSettingsUtils::ValidateSessionName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSettings.h, строка 22 · prototype

```
FText ConcertSettingsUtils::ValidateSessionName(const FString & Name)
```

[Разбор связанной реализации](symbols-0143.md#sym-142088)

Комментарий исходника

```
Returns an error messages if the specified session name is invalid, otherwise, returns an empty text.
```

<a id="sym-142205"></a>

## ConcertSettingsUtils::ValidateFileSharingPath

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSettings.h, строка 25 · prototype

```
FText ConcertSettingsUtils::ValidateFileSharingPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0143.md#sym-142086)

Комментарий исходника

```
Returns an error messages if the specified path name is invalid, otherwise, returns an empty text.
```

<a id="sym-142206"></a>

## FConcertSessionSettings::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSettings.h, строка 33 · function

```
void FConcertSessionSettings::Initialize()
```

AST · строки 33–37

```
35 Записывает в ProjectName значение FApp::GetProjectName()
```

<a id="sym-142207"></a>

## FConcertSessionSettings::ValidateRequirements

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertSettings.h, строка 39 · function

```
bool FConcertSessionSettings::ValidateRequirements(const FConcertSessionSettings & Other,FText * OutFailureReason=nullptr) const
```

AST · строки 39–60

```
41 Если (ProjectName != Other.ProjectName)
43   Если (OutFailureReason)
45     Записывает в *OutFailureReason значение FText::Format(NSLOCTEXT("ConcertMain", "Error_InvalidProjectNameFmt", "Invalid project name (expected '{0}', got '{1}')"), FText::AsCultureInvariant(ProjectName), FText::AsCultureInvariant(Other.ProjectName))
47   Возвращает false
50 Если (BaseRevision != Other.BaseRevision)
52   Если (OutFailureReason)
54     Записывает в *OutFailureReason значение FText::Format(NSLOCTEXT("ConcertMain", "Error_InvalidBaseRevisionFmt", "Invalid base revision (expected '{0}', got '{1}')"), BaseRevision, Other.BaseRevision)
56   Возвращает false
59 Возвращает true
```

<a id="sym-142208"></a>

## ConcertTransportEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 76 · prototype

```
ConcertTransportEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FConcertTransportLoggingEnabledChanged,bool)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertTransportLoggingEnabledChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-142209"></a>

## ConcertTransportEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 77 · prototype

```
ConcertTransportEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FConcertClientLogEvent,const IConcertClient &,const FConcertLog &)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertClientLogEvent,const IConcertClient &,const FConcertLog &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142210"></a>

## ConcertTransportEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 78 · prototype

```
ConcertTransportEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FConcertServerLogEvent,const IConcertServer &,const FConcertLog &)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertServerLogEvent,const IConcertServer &,const FConcertLog &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142211"></a>

## ConcertTransportEvents::IsLoggingEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 80 · prototype

```
bool ConcertTransportEvents::IsLoggingEnabled()
```

[Разбор связанной реализации](symbols-0142.md#sym-141963)

<a id="sym-142212"></a>

## ConcertTransportEvents::SetLoggingEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 81 · prototype

```
void ConcertTransportEvents::SetLoggingEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0142.md#sym-141964)

<a id="sym-142213"></a>

## ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 83 · prototype

```
FConcertTransportLoggingEnabledChanged & ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent()
```

[Разбор связанной реализации](symbols-0143.md#sym-142089)

<a id="sym-142214"></a>

## ConcertTransportEvents::OnConcertClientLogEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 85 · prototype

```
FConcertClientLogEvent & ConcertTransportEvents::OnConcertClientLogEvent()
```

[Разбор связанной реализации](symbols-0143.md#sym-142090)

Комментарий исходника

```
Use this when your local instance is a client. All client-generated logs are emitted by this event.
```

<a id="sym-142215"></a>

## ConcertTransportEvents::OnConcertServerLogEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertTransportEvents.h, строка 87 · prototype

```
FConcertServerLogEvent & ConcertTransportEvents::OnConcertServerLogEvent()
```

[Разбор связанной реализации](symbols-0143.md#sym-142091)

Комментарий исходника

```
Use this when your local instance is a server. All server-generated logs are emitted by this event.
```

<a id="sym-142216"></a>

## ConcertUtil::DeleteDirectoryTree

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertUtil.h, строка 18 · prototype

```
bool ConcertUtil::DeleteDirectoryTree(const TCHAR * InDirectoryToDelete,const TCHAR * InMoveToDirBeforeDelete=nullptr)
```

[Разбор связанной реализации](symbols-0143.md#sym-142092)

Комментарий исходника

```
Delete a directory tree via a move and delete
```

<a id="sym-142217"></a>

## ConcertUtil::Copy

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertUtil.h, строка 21 · prototype

```
bool ConcertUtil::Copy(FArchive & DstAr,FArchive & SrcAr,int64 Size)
```

[Разбор связанной реализации](symbols-0143.md#sym-142093)

Комментарий исходника

```
Copy the specified data size from a source archive into a destination archive.
```

<a id="sym-142218"></a>

## ConcertUtil::SetVerboseLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertUtil.h, строка 24 · prototype

```
void ConcertUtil::SetVerboseLogging(bool bInState)
```

[Разбор связанной реализации](symbols-0143.md#sym-142094)

Комментарий исходника

```
Turn on verbose logging for all loggers (including console loggers).
```

<a id="sym-142219"></a>

## ConcertUtil::CreateLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertUtil.h, строка 27 · prototype

```
IConcertTransportLoggerRef ConcertUtil::CreateLogger(const FConcertEndpointContext & InOwnerContext,FLogListener LogListenerFunc)
```

[Разбор связанной реализации](symbols-0143.md#sym-142095)

Комментарий исходника

```
Factory function for use with FConcertTransportLoggerFactory
```

<a id="sym-142220"></a>

## FConcertFileVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 29 · prototype

```
void FConcertFileVersionInfo::Initialize()
```

[Разбор связанной реализации](symbols-0143.md#sym-142099)

Комментарий исходника

```
Initialize this version info from the compiled in data
```

<a id="sym-142221"></a>

## FConcertFileVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 32 · prototype

```
bool FConcertFileVersionInfo::Validate(const FConcertFileVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142100)

Комментарий исходника

```
Validate this version info against another
```

<a id="sym-142222"></a>

## FConcertEngineVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 54 · prototype

```
void FConcertEngineVersionInfo::Initialize(const FEngineVersion & InVersion)
```

[Разбор связанной реализации](symbols-0143.md#sym-142101)

Комментарий исходника

```
Initialize this version info from the given version
```

<a id="sym-142223"></a>

## FConcertEngineVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 57 · prototype

```
bool FConcertEngineVersionInfo::Validate(const FConcertEngineVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142102)

Комментарий исходника

```
Validate this version info against another
```

<a id="sym-142224"></a>

## FConcertCustomVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 83 · prototype

```
void FConcertCustomVersionInfo::Initialize(const FCustomVersion & InVersion)
```

[Разбор связанной реализации](symbols-0143.md#sym-142103)

Комментарий исходника

```
Initialize this version info from the given version
```

<a id="sym-142225"></a>

## FConcertCustomVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 86 · prototype

```
bool FConcertCustomVersionInfo::Validate(const FConcertCustomVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142104)

Комментарий исходника

```
Validate this version info against another
```

<a id="sym-142226"></a>

## FConcertSessionVersionInfo::Initialize

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 108 · prototype

```
void FConcertSessionVersionInfo::Initialize(bool bSupportMixedBuildTypes)
```

[Разбор связанной реализации](symbols-0143.md#sym-142105)

Комментарий исходника

```
Initialize this version info from the compiled in data
```

<a id="sym-142227"></a>

## FConcertSessionVersionInfo::Validate

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 111 · prototype

```
bool FConcertSessionVersionInfo::Validate(const FConcertSessionVersionInfo & InOther,const EConcertVersionValidationMode InValidationMode,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142106)

Комментарий исходника

```
Validate this version info against another
```

<a id="sym-142228"></a>

## FConcertSessionVersionInfo::AsText

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/ConcertVersion.h, строка 114 · prototype

```
FText FConcertSessionVersionInfo::AsText() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142109)

Комментарий исходника

```
Return the version information in string represenation.
```

<a id="sym-142229"></a>

## IConcertFileSharingService::~IConcertFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 27 · prototype

```
IConcertFileSharingService::~IConcertFileSharingService()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142230"></a>

## IConcertFileSharingService::Clone

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 30 · prototype

```
IConcertFileSharingService * IConcertFileSharingService::Clone() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142231"></a>

## IConcertFileSharingService::IsEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 33 · prototype

```
bool IConcertFileSharingService::IsEnabled() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142232"></a>

## IConcertFileSharingService::SetEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 36 · prototype

```
void IConcertFileSharingService::SetEnabled(bool bInEnabled)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142233"></a>

## IConcertFileSharingService::SetPath

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 45 · prototype

```
void IConcertFileSharingService::SetPath(const FString & FileShareRoot)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142234"></a>

## IConcertFileSharingService::GetPath

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 50 · prototype

```
FString IConcertFileSharingService::GetPath() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142235"></a>

## IConcertFileSharingService::Delete

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 53 · prototype

```
void IConcertFileSharingService::Delete(const FString & InFileId)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142236"></a>

## IConcertFileSharingService::Publish

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 62 · prototype

```
bool IConcertFileSharingService::Publish(const FString & Pathname,FString & OutFileId)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142237"></a>

## IConcertFileSharingService::Publish

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 73 · prototype

```
bool IConcertFileSharingService::Publish(FArchive & SrcAr,int64 Count,FString & OutFileId)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142238"></a>

## IConcertFileSharingService::Publish

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 81 · function

```
bool IConcertFileSharingService::Publish(FArchive & SrcAr,FString & OutFileId)
```

AST · строки 81–81

```
81 Возвращает Publish(SrcAr, SrcAr.TotalSize(), OutFileId)
```

<a id="sym-142239"></a>

## IConcertFileSharingService::CreateReader

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 89 · prototype

```
TSharedPtr<FArchive> IConcertFileSharingService::CreateReader(const FString & InFileId)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142240"></a>

## IConcertFileSharingService::CreateWriter

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertFileSharingService.h, строка 97 · prototype

```
TSharedPtr<FArchive> IConcertFileSharingService::CreateWriter(FString & OutFileId)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142241"></a>

## IConcertModule::Get

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertModule.h, строка 21 · function

```
IConcertModule & IConcertModule::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FName ModuleName = "Concert";
24 Возвращает FModuleManager::LoadModuleChecked<IConcertModule>(ModuleName)
```

<a id="sym-142242"></a>

## IConcertModule::IsAvailable

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertModule.h, строка 32 · function

```
bool IConcertModule::IsAvailable()
```

AST · строки 32–36

```
34 Объявляет — static const FName ModuleName = "Concert";
35 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-142243"></a>

## FInternalLiveSessionCreationParams::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 16 · prototype

```
FInternalLiveSessionCreationParams::DECLARE_DELEGATE(FOnSessionModified)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSessionModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-142244"></a>

## IConcertServerEventSink::GetSessionsFromPath

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 29 · prototype

```
void IConcertServerEventSink::GetSessionsFromPath(const IConcertServer & InServer,const FString & InPath,TArray<FConcertSessionInfo> & OutSessionInfos,TArray<FDateTime> * OutSessionCreationTimes=nullptr)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142245"></a>

## IConcertServerEventSink::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 36 · prototype

```
bool IConcertServerEventSink::OnLiveSessionCreated(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FInternalLiveSessionCreationParams & AdditionalParams)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142246"></a>

## IConcertServerEventSink::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 42 · prototype

```
void IConcertServerEventSink::OnLiveSessionDestroyed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142247"></a>

## IConcertServerEventSink::OnArchivedSessionCreated

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 49 · prototype

```
bool IConcertServerEventSink::OnArchivedSessionCreated(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142248"></a>

## IConcertServerEventSink::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 55 · prototype

```
void IConcertServerEventSink::OnArchivedSessionDestroyed(const IConcertServer & InServer,const FGuid & InArchivedSessionId)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142249"></a>

## IConcertServerEventSink::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 61 · prototype

```
bool IConcertServerEventSink::ArchiveSession(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142250"></a>

## IConcertServerEventSink::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 67 · prototype

```
bool IConcertServerEventSink::ArchiveSession(const IConcertServer & InServer,const FString & InLiveSessionWorkingDir,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142251"></a>

## IConcertServerEventSink::CopySession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 72 · prototype

```
bool IConcertServerEventSink::CopySession(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & NewSessionRoot,const FConcertSessionFilter & InSessionFilter)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142252"></a>

## IConcertServerEventSink::ExportSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 78 · prototype

```
bool IConcertServerEventSink::ExportSession(const IConcertServer & InServer,const FGuid & InSessionId,const FString & DestDir,const FConcertSessionFilter & InSessionFilter,bool bAnonymizeData)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142253"></a>

## IConcertServerEventSink::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 84 · prototype

```
bool IConcertServerEventSink::RestoreSession(const IConcertServer & InServer,const FGuid & InArchivedSessionId,const FString & InLiveSessionRoot,const FConcertSessionInfo & InLiveSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142254"></a>

## IConcertServerEventSink::GetUnmutedSessionActivities

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 90 · prototype

```
bool IConcertServerEventSink::GetUnmutedSessionActivities(const IConcertServer & InServer,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,TArray<FConcertSessionSerializedPayload> & OutActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,bool bIncludeDetails)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142255"></a>

## IConcertServerEventSink::OnLiveSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 95 · prototype

```
void IConcertServerEventSink::OnLiveSessionRenamed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142256"></a>

## IConcertServerEventSink::OnArchivedSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertServerEventSink.h, строка 100 · prototype

```
void IConcertServerEventSink::OnArchivedSessionRenamed(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142257"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertClientSessionTick,IConcertClientSession &,float)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientSessionTick,IConcertClientSession &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142258"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertServerSessionTick,IConcertServerSession &,float)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertServerSessionTick,IConcertServerSession &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142259"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertClientSessionConnectionChanged,IConcertClientSession &,EConcertConnectionStatus)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientSessionConnectionChanged,IConcertClientSession &,EConcertConnectionStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142260"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConcertClientSessionClientChanged,IConcertClientSession &,EConcertClientStatus,const FConcertSessionClientInfo &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientSessionClientChanged,IConcertClientSession &,EConcertClientStatus,const FConcertSessionClientInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-142261"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConcertServerSessionClientChanged,IConcertServerSession &,EConcertClientStatus,const FConcertSessionClientInfo &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertServerSessionClientChanged,IConcertServerSession &,EConcertClientStatus,const FConcertSessionClientInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-142262"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertSessionRenamed,const FString &,const FString &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertSessionRenamed,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142263"></a>

## FConcertClientInfoUpdate::ApplyTo

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 34 · function

```
bool FConcertClientInfoUpdate::ApplyTo(FConcertClientInfo & InOutInfo) const
```

AST · строки 34–62

```
36 Объявляет — bool bUpdated = false;
37 Если (DisplayName.IsSet() && DisplayName.GetValue() != InOutInfo.DisplayName)
39   Записывает в InOutInfo.DisplayName значение DisplayName.GetValue()
40   Записывает в bUpdated значение true
43 Если (AvatarColor.IsSet() && AvatarColor.GetValue() != InOutInfo.AvatarColor)
45   Записывает в InOutInfo.AvatarColor значение AvatarColor.GetValue()
46   Записывает в bUpdated значение true
49 Если (DesktopAvatarActorClass.IsSet() && DesktopAvatarActorClass.GetValue() != InOutInfo.DesktopAvatarActorClass)
51   Записывает в InOutInfo.DesktopAvatarActorClass значение DesktopAvatarActorClass.GetValue()
52   Записывает в bUpdated значение true
55 Если (VRAvatarActorClass.IsSet() && VRAvatarActorClass.GetValue() != InOutInfo.VRAvatarActorClass)
57   Записывает в InOutInfo.VRAvatarActorClass значение VRAvatarActorClass.GetValue()
58   Записывает в bUpdated значение true
61 Возвращает bUpdated
```

<a id="sym-142264"></a>

## FConcertSequencedCustomEvent::FConcertSequencedCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 69 · prototype

```
FConcertSequencedCustomEvent::FConcertSequencedCustomEvent()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142265"></a>

## FConcertSequencedCustomEvent::~FConcertSequencedCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 70 · prototype

```
FConcertSequencedCustomEvent::~FConcertSequencedCustomEvent()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142266"></a>

## FConcertSequencedCustomEvent::FConcertSequencedCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 75 · function

```
FConcertSequencedCustomEvent::FConcertSequencedCustomEvent(int32 InIndex)
```

AST · строки 75–78

```
76 Инициализирует — : Index(InIndex)
77 Пустое тело функции.
```

<a id="sym-142267"></a>

## FConcertSequencedCustomEventManager::FConcertSequencedCustomEventManager

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 87 · function

```
FConcertSequencedCustomEventManager::FConcertSequencedCustomEventManager()
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-142268"></a>

## FConcertSequencedCustomEventManager::~FConcertSequencedCustomEventManager

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 90 · prototype

```
FConcertSequencedCustomEventManager::~FConcertSequencedCustomEventManager()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142269"></a>

## FConcertSequencedCustomEventManager::AddSequencedCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 92 · function

```
FConcertSequencedCustomEvent FConcertSequencedCustomEventManager::AddSequencedCustomEvent()
```

AST · строки 92–96

```
94 Вызывает Events.Add(CurrentId, {})
95 Возвращает FConcertSequencedCustomEvent(CurrentId++)
```

<a id="sym-142270"></a>

## FConcertSequencedCustomEventManager::RemoveSequencedEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 98 · function

```
void FConcertSequencedCustomEventManager::RemoveSequencedEvent(const FConcertSequencedCustomEvent & EventDetails)
```

AST · строки 98–105

```
100 Если (EventDetails.Index == INDEX_NONE)
102   Завершает вызов без значения
104 Вызывает Events.Remove(EventDetails.Index)
```

<a id="sym-142271"></a>

## FConcertSequencedCustomEventManager::HasEventsPending

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 107 · function

```
bool FConcertSequencedCustomEventManager::HasEventsPending() const
```

AST · строки 107–110

```
109 Возвращает !Events.IsEmpty()
```

<a id="sym-142272"></a>

## FConcertSequencedCustomEventManager::PopSendEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 120 · function

```
TOptional<FPendingCustomEvent> FConcertSequencedCustomEventManager::PopSendEvent()
```

AST · строки 120–141

```
122 Объявляет — TOptional<FPendingCustomEvent> ReturnVal;
123 Если (LastSendId < CurrentId)
125   Объявляет — TOptional<FPendingCustomEvent> *CustomEvent = Events.Find(LastSendId);
127   Цикл с условием — while (!CustomEvent)
129     Операция — LastSendId++
130     Записывает в CustomEvent значение Events.Find(LastSendId)
132   Если (*CustomEvent)
135     Записывает в ReturnVal значение *CustomEvent
136     Вызывает Events.Remove(LastSendId)
137     Операция — LastSendId++
140 Возвращает ReturnVal
```

<a id="sym-142273"></a>

## FConcertSequencedCustomEventManager::FillPendingSequenceEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 143 · function

```
void FConcertSequencedCustomEventManager::FillPendingSequenceEvent(const FConcertSequencedCustomEvent & InEventId,FPendingCustomEvent InEventData)
```

AST · строки 143–150

```
145 Объявляет — TOptional<FPendingCustomEvent>* PendingEvent = Events.Find(InEventId.Index);
147 Вызывает check(PendingEvent)
148 Вызывает check(!(*PendingEvent))
149 Записывает в *PendingEvent значение MoveTemp(InEventData)
```

<a id="sym-142274"></a>

## FConcertSequencedCustomEventManager::CanSend

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 152 · function

```
bool FConcertSequencedCustomEventManager::CanSend(const FConcertSequencedCustomEvent & InEventId) const
```

Результат определяет оператор == для левого операнда InEventId.Index и правого операнда LastSendId.

AST · строки 152–155

```
154 Возвращает InEventId.Index == LastSendId
```

<a id="sym-142275"></a>

## IConcertSession::~IConcertSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 168 · prototype

```
IConcertSession::~IConcertSession()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142276"></a>

## IConcertSession::Startup

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 170 · prototype

```
void IConcertSession::Startup()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142277"></a>

## IConcertSession::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 172 · prototype

```
void IConcertSession::Shutdown()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142278"></a>

## IConcertSession::GetId

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 174 · prototype

```
const FGuid & IConcertSession::GetId() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142279"></a>

## IConcertSession::GetName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 176 · prototype

```
const FString & IConcertSession::GetName() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142280"></a>

## IConcertSession::GetSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 178 · prototype

```
const FConcertSessionInfo & IConcertSession::GetSessionInfo() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142281"></a>

## IConcertSession::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 181 · prototype

```
FString IConcertSession::GetSessionWorkingDirectory() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142282"></a>

## IConcertSession::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 184 · prototype

```
TArray<FGuid> IConcertSession::GetSessionClientEndpointIds() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142283"></a>

## IConcertSession::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 187 · prototype

```
TArray<FConcertSessionClientInfo> IConcertSession::GetSessionClients() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142284"></a>

## IConcertSession::FindSessionClient

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 190 · prototype

```
bool IConcertSession::FindSessionClient(const FGuid & EndpointId,FConcertSessionClientInfo & OutSessionClientInfo) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142285"></a>

## IConcertSession::GetScratchpad

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 195 · prototype

```
FConcertScratchpadRef IConcertSession::GetScratchpad() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142286"></a>

## IConcertSession::GetClientScratchpad

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 200 · prototype

```
FConcertScratchpadPtr IConcertSession::GetClientScratchpad(const FGuid & ClientEndpointId) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142287"></a>

## IConcertSession::RegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 207 · function

```
FDelegateHandle IConcertSession::RegisterCustomEventHandler(typename TConcertFunctionSessionCustomEventHandler<EventType>::FFuncType Func)
```

AST · строки 207–210

```
209 Возвращает InternalRegisterCustomEventHandler(EventType::StaticStruct()->GetFName(), MakeShared<TConcertFunctionSessionCustomEventHandler<EventType>>(FDelegateHandle(FDelegateHandle::GenerateNewHandle), MoveTemp(Func)))
```

<a id="sym-142288"></a>

## IConcertSession::RegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 216 · function

```
FDelegateHandle IConcertSession::RegisterCustomEventHandler(HandlerType * Handler,typename TConcertRawSessionCustomEventHandler<EventType,HandlerType>::FFuncType Func)
```

AST · строки 216–219

```
218 Возвращает InternalRegisterCustomEventHandler(EventType::StaticStruct()->GetFName(), MakeShared<TConcertRawSessionCustomEventHandler<EventType, HandlerType>>(FDelegateHandle(FDelegateHandle::GenerateNewHandle), Handler, Func))
```

<a id="sym-142289"></a>

## IConcertSession::UnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 225 · function

```
void IConcertSession::UnregisterCustomEventHandler(const FDelegateHandle EventHandle)
```

AST · строки 225–228

```
227 Вызывает InternalUnregisterCustomEventHandler(EventType::StaticStruct()->GetFName(), EventHandle)
```

<a id="sym-142290"></a>

## IConcertSession::UnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 234 · function

```
void IConcertSession::UnregisterCustomEventHandler(HandlerType * EventHandler)
```

AST · строки 234–237

```
236 Вызывает InternalUnregisterCustomEventHandler(EventType::StaticStruct()->GetFName(), EventHandler)
```

<a id="sym-142291"></a>

## IConcertSession::ClearCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 243 · function

```
void IConcertSession::ClearCustomEventHandler()
```

AST · строки 243–246

```
245 Вызывает InternalClearCustomEventHandler(EventType::StaticStruct()->GetFName())
```

<a id="sym-142292"></a>

## IConcertSession::SendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 252 · function

```
void IConcertSession::SendCustomEvent(const EventType & Event,const FGuid & DestinationEndpointId,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> SequencedId={})
```

AST · строки 252–255

```
254 Вызывает InternalSendCustomEvent(EventType::StaticStruct(), &Event, TArrayBuilder<FGuid>().Add(DestinationEndpointId), Flags, SequencedId)
```

<a id="sym-142293"></a>

## IConcertSession::SendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 261 · function

```
void IConcertSession::SendCustomEvent(const EventType & Event,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> SequencedId={})
```

AST · строки 261–264

```
263 Вызывает InternalSendCustomEvent(EventType::StaticStruct(), &Event, DestinationEndpointIds, Flags, SequencedId)
```

<a id="sym-142294"></a>

## IConcertSession::RegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 270 · function

```
void IConcertSession::RegisterCustomRequestHandler(typename TConcertFunctionSessionCustomRequestHandler<RequestType,ResponseType>::FFuncType Func)
```

AST · строки 270–273

```
272 Вызывает InternalRegisterCustomRequestHandler(RequestType::StaticStruct()->GetFName(), MakeShared<TConcertFunctionSessionCustomRequestHandler<RequestType, ResponseType>>(MoveTemp(Func)))
```

<a id="sym-142295"></a>

## IConcertSession::RegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 279 · function

```
void IConcertSession::RegisterCustomRequestHandler(HandlerType * Handler,typename TConcertRawSessionCustomRequestHandler<RequestType,ResponseType,HandlerType>::FFuncType Func)
```

AST · строки 279–282

```
281 Вызывает InternalRegisterCustomRequestHandler(RequestType::StaticStruct()->GetFName(), MakeShared<TConcertRawSessionCustomRequestHandler<RequestType, ResponseType, HandlerType>>(Handler, Func))
```

<a id="sym-142296"></a>

## IConcertSession::UnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 288 · function

```
void IConcertSession::UnregisterCustomRequestHandler()
```

AST · строки 288–291

```
290 Вызывает InternalUnregisterCustomRequestHandler(RequestType::StaticStruct()->GetFName())
```

<a id="sym-142297"></a>

## IConcertSession::SendCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 297 · function

```
TFuture<ResponseType> IConcertSession::SendCustomRequest(const RequestType & Request,const FGuid & DestinationEndpointId)
```

AST · строки 297–302

```
299 Объявляет — TSharedRef<TConcertFutureSessionCustomResponseHandler<ResponseType>> Handler = MakeShared<TConcertFutureSessionCustomResponseHandler<ResponseType>>();
300 Вызывает InternalSendCustomRequest(RequestType::StaticStruct(), &Request, DestinationEndpointId, Handler)
301 Возвращает Handler->GetFuture()
```

<a id="sym-142298"></a>

## IConcertSession::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 308 · prototype

```
FDelegateHandle IConcertSession::InternalRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142299"></a>

## IConcertSession::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 313 · prototype

```
void IConcertSession::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142300"></a>

## IConcertSession::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 314 · prototype

```
void IConcertSession::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142301"></a>

## IConcertSession::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 319 · prototype

```
void IConcertSession::InternalClearCustomEventHandler(const FName & EventMessageType)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142302"></a>

## IConcertSession::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 324 · prototype

```
void IConcertSession::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InSequenceId={})
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142303"></a>

## IConcertSession::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 329 · prototype

```
void IConcertSession::InternalRegisterCustomRequestHandler(const FName & RequestMessageType,const TSharedRef<IConcertSessionCustomRequestHandler> & Handler)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142304"></a>

## IConcertSession::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 334 · prototype

```
void IConcertSession::InternalUnregisterCustomRequestHandler(const FName & RequestMessageType)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142305"></a>

## IConcertSession::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 339 · prototype

```
void IConcertSession::InternalSendCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & DestinationEndpointId,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142306"></a>

## IConcertServerSession::~IConcertServerSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 347 · prototype

```
IConcertServerSession::~IConcertServerSession()
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142307"></a>

## IConcertServerSession::SetName

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 350 · prototype

```
void IConcertServerSession::SetName(const FString & NewName)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142308"></a>

## IConcertServerSession::GetClientAddress

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 353 · prototype

```
FMessageAddress IConcertServerSession::GetClientAddress(const FGuid & ClientEndpointId) const
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142309"></a>

## IConcertServerSession::OnTick

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 356 · prototype

```
FOnConcertServerSessionTick & IConcertServerSession::OnTick()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142310"></a>

## IConcertServerSession::OnSessionClientChanged

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 359 · prototype

```
FOnConcertServerSessionClientChanged & IConcertServerSession::OnSessionClientChanged()
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142311"></a>

## IConcertServerSession::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 362 · prototype

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & IConcertServerSession::OnConcertMessageAcknowledgementReceived()
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142312"></a>

## IConcertClientSession::~IConcertClientSession

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 369 · prototype

```
IConcertClientSession::~IConcertClientSession()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142313"></a>

## IConcertClientSession::GetConnectionStatus

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 372 · prototype

```
EConcertConnectionStatus IConcertClientSession::GetConnectionStatus() const
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142314"></a>

## IConcertClientSession::GetSessionClientEndpointId

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 375 · prototype

```
FGuid IConcertClientSession::GetSessionClientEndpointId() const
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142315"></a>

## IConcertClientSession::GetSessionServerEndpointId

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 378 · prototype

```
FGuid IConcertClientSession::GetSessionServerEndpointId() const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142316"></a>

## IConcertClientSession::GetLocalClientInfo

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 381 · prototype

```
const FConcertClientInfo & IConcertClientSession::GetLocalClientInfo() const
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142317"></a>

## IConcertClientSession::UpdateLocalClientInfo

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 384 · prototype

```
void IConcertClientSession::UpdateLocalClientInfo(const FConcertClientInfoUpdate & UpdatedFields)
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142318"></a>

## IConcertClientSession::Connect

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 387 · prototype

```
void IConcertClientSession::Connect()
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142319"></a>

## IConcertClientSession::Disconnect

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 390 · prototype

```
void IConcertClientSession::Disconnect()
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142320"></a>

## IConcertClientSession::GetSequencedEventManager

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 393 · prototype

```
FConcertSequencedCustomEventManager & IConcertClientSession::GetSequencedEventManager()
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142321"></a>

## IConcertClientSession::GetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 396 · prototype

```
EConcertSendReceiveState IConcertClientSession::GetSendReceiveState() const
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142322"></a>

## IConcertClientSession::SetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 399 · prototype

```
void IConcertClientSession::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142323"></a>

## IConcertClientSession::OnTick

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 402 · prototype

```
FOnConcertClientSessionTick & IConcertClientSession::OnTick()
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142324"></a>

## IConcertClientSession::OnConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 405 · prototype

```
FOnConcertClientSessionConnectionChanged & IConcertClientSession::OnConnectionChanged()
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142325"></a>

## IConcertClientSession::OnSessionClientChanged

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 408 · prototype

```
FOnConcertClientSessionClientChanged & IConcertClientSession::OnSessionClientChanged()
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142326"></a>

## IConcertClientSession::OnSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSession.h, строка 411 · prototype

```
FOnConcertSessionRenamed & IConcertClientSession::OnSessionRenamed()
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142327"></a>

## IConcertSessionCustomEventHandler::~IConcertSessionCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 25 · prototype

```
IConcertSessionCustomEventHandler::~IConcertSessionCustomEventHandler()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142328"></a>

## IConcertSessionCustomEventHandler::GetHandle

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 27 · prototype

```
FDelegateHandle IConcertSessionCustomEventHandler::GetHandle() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142329"></a>

## IConcertSessionCustomEventHandler::HasSameObject

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 29 · prototype

```
bool IConcertSessionCustomEventHandler::HasSameObject(const void * InObject) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142330"></a>

## IConcertSessionCustomEventHandler::HandleEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 31 · prototype

```
void IConcertSessionCustomEventHandler::HandleEvent(const FConcertSessionContext & Context,const void * EventData) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142331"></a>

## FConcertSessionCustomEventHandlerBase::FConcertSessionCustomEventHandlerBase

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 40 · function

```
FConcertSessionCustomEventHandlerBase::FConcertSessionCustomEventHandlerBase(FDelegateHandle InHandle)
```

AST · строки 40–43

```
41 Инициализирует — : Handle(MoveTemp(InHandle))
42 Пустое тело функции.
```

<a id="sym-142332"></a>

## FConcertSessionCustomEventHandlerBase::GetHandle

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 45 · function

```
FDelegateHandle FConcertSessionCustomEventHandlerBase::GetHandle() const
```

AST · строки 45–48

```
47 Возвращает Handle
```

<a id="sym-142333"></a>

## TConcertRawSessionCustomEventHandler::TConcertRawSessionCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 63 · function

```
TConcertRawSessionCustomEventHandler::TConcertRawSessionCustomEventHandler(FDelegateHandle InHandle,HandlerType * InHandler,FFuncType InFunc)
```

AST · строки 63–70

```
64 Инициализирует — : FConcertSessionCustomEventHandlerBase(MoveTemp(InHandle)) , Handler(InHandler) , Func(InFunc)
68 Вызывает check(Handler)
69 Вызывает check(Func)
```

<a id="sym-142334"></a>

## TConcertRawSessionCustomEventHandler::HasSameObject

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 72 · function

```
bool TConcertRawSessionCustomEventHandler::HasSameObject(const void * InObject) const
```

Результат определяет оператор == для левого операнда InObject и правого операнда Handler.

AST · строки 72–75

```
74 Возвращает InObject == Handler
```

<a id="sym-142335"></a>

## TConcertRawSessionCustomEventHandler::HandleEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 77 · function

```
void TConcertRawSessionCustomEventHandler::HandleEvent(const FConcertSessionContext & Context,const void * EventData) const
```

AST с фрагментами · строки 77–80

```
79 Вызывает (Handler->*Func)(Context, *(const EventType*)EventData)
```

<a id="sym-142336"></a>

## TConcertFunctionSessionCustomEventHandler::TConcertFunctionSessionCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 96 · function

```
TConcertFunctionSessionCustomEventHandler::TConcertFunctionSessionCustomEventHandler(FDelegateHandle InHandle,FFuncType InFunc)
```

AST · строки 96–101

```
97 Инициализирует — : FConcertSessionCustomEventHandlerBase(MoveTemp(InHandle)) , Func(MoveTemp(InFunc))
100 Вызывает check(Func)
```

<a id="sym-142337"></a>

## TConcertFunctionSessionCustomEventHandler::HasSameObject

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 103 · function

```
bool TConcertFunctionSessionCustomEventHandler::HasSameObject(const void * InObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–106

```
105 Возвращает false
```

<a id="sym-142338"></a>

## TConcertFunctionSessionCustomEventHandler::HandleEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 108 · function

```
void TConcertFunctionSessionCustomEventHandler::HandleEvent(const FConcertSessionContext & Context,const void * EventData) const
```

AST · строки 108–111

```
110 Вызывает Func(Context, *(const EventType*)EventData)
```

<a id="sym-142339"></a>

## IConcertSessionCustomRequestHandler::~IConcertSessionCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 122 · prototype

```
IConcertSessionCustomRequestHandler::~IConcertSessionCustomRequestHandler()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142340"></a>

## IConcertSessionCustomRequestHandler::GetResponseType

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 124 · prototype

```
UScriptStruct * IConcertSessionCustomRequestHandler::GetResponseType() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142341"></a>

## IConcertSessionCustomRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 126 · prototype

```
EConcertSessionResponseCode IConcertSessionCustomRequestHandler::HandleRequest(const FConcertSessionContext & Context,const void * RequestData,void * ResponseData) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142342"></a>

## TConcertRawSessionCustomRequestHandler::TConcertRawSessionCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 138 · function

```
TConcertRawSessionCustomRequestHandler::TConcertRawSessionCustomRequestHandler(HandlerType * InHandler,FFuncType InFunc)
```

AST · строки 138–144

```
139 Инициализирует — : Handler(InHandler) , Func(InFunc)
142 Вызывает check(Handler)
143 Вызывает check(Func)
```

<a id="sym-142343"></a>

## TConcertRawSessionCustomRequestHandler::~TConcertRawSessionCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 146 · prototype

```
TConcertRawSessionCustomRequestHandler::~TConcertRawSessionCustomRequestHandler()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142344"></a>

## TConcertRawSessionCustomRequestHandler::GetResponseType

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 148 · function

```
UScriptStruct * TConcertRawSessionCustomRequestHandler::GetResponseType() const
```

Возвращает результат ResponseType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает ResponseType::StaticStruct()
```

<a id="sym-142345"></a>

## TConcertRawSessionCustomRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 153 · function

```
EConcertSessionResponseCode TConcertRawSessionCustomRequestHandler::HandleRequest(const FConcertSessionContext & Context,const void * RequestData,void * ResponseData) const
```

AST с фрагментами · строки 153–156

```
155 Возвращает (Handler->*Func)(Context, *(const RequestType*)RequestData, *(ResponseType*)ResponseData)
```

<a id="sym-142346"></a>

## TConcertFunctionSessionCustomRequestHandler::TConcertFunctionSessionCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 172 · function

```
TConcertFunctionSessionCustomRequestHandler::TConcertFunctionSessionCustomRequestHandler(FFuncType InFunc)
```

AST · строки 172–176

```
173 Инициализирует — : Func(MoveTemp(InFunc))
175 Вызывает check(Func)
```

<a id="sym-142347"></a>

## TConcertFunctionSessionCustomRequestHandler::~TConcertFunctionSessionCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 178 · prototype

```
TConcertFunctionSessionCustomRequestHandler::~TConcertFunctionSessionCustomRequestHandler()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142348"></a>

## TConcertFunctionSessionCustomRequestHandler::GetResponseType

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 180 · function

```
UScriptStruct * TConcertFunctionSessionCustomRequestHandler::GetResponseType() const
```

Возвращает результат ResponseType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает ResponseType::StaticStruct()
```

<a id="sym-142349"></a>

## TConcertFunctionSessionCustomRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 185 · function

```
EConcertSessionResponseCode TConcertFunctionSessionCustomRequestHandler::HandleRequest(const FConcertSessionContext & Context,const void * RequestData,void * ResponseData) const
```

AST · строки 185–188

```
187 Возвращает Func(Context, *(const RequestType*)RequestData, *(ResponseType*)ResponseData)
```

<a id="sym-142350"></a>

## IConcertSessionCustomResponseHandler::~IConcertSessionCustomResponseHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 198 · prototype

```
IConcertSessionCustomResponseHandler::~IConcertSessionCustomResponseHandler()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142351"></a>

## IConcertSessionCustomResponseHandler::HandleResponse

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 200 · prototype

```
void IConcertSessionCustomResponseHandler::HandleResponse(const void * ResponseData)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142352"></a>

## TConcertFutureSessionCustomResponseHandler::~TConcertFutureSessionCustomResponseHandler

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 210 · prototype

```
TConcertFutureSessionCustomResponseHandler::~TConcertFutureSessionCustomResponseHandler()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142353"></a>

## TConcertFutureSessionCustomResponseHandler::HandleResponse

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 212 · function

```
void TConcertFutureSessionCustomResponseHandler::HandleResponse(const void * ResponseData)
```

AST · строки 212–224

```
215 Если (ResponseData != nullptr)
217   Вызывает Promise.SetValue(*(const ResponseType*)ResponseData)
219 Иначе
222   Вызывает Promise.SetValue(ResponseType())
```

<a id="sym-142354"></a>

## TConcertFutureSessionCustomResponseHandler::GetFuture

Plugins/Developer/Concert/ConcertMain/Source/Concert/Public/IConcertSessionHandler.h, строка 226 · function

```
TFuture<ResponseType> TConcertFutureSessionCustomResponseHandler::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает Promise.GetFuture()
```

<a id="sym-142355"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 30 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertClient)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-142356"></a>

## ConcertUtil::GetLogConcertPtr

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 34 · function

```
const FLogCategoryBase * ConcertUtil::GetLogConcertPtr()
```

AST · строки 34–41

```
36 Ветка препроцессора — #if NO_LOGGING
37   Возвращает nullptr
38   Ветка препроцессора — #else
39     Возвращает &LogConcert
```

<a id="sym-142357"></a>

## FConcertAutoConnection::FConcertAutoConnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 53 · function

```
FConcertAutoConnection::FConcertAutoConnection(FConcertClient * InClient,const UConcertClientConfig * InSettings)
```

AST · строки 53–70

```
54 Инициализирует — : Client(InClient) , Settings(InSettings)
58 Вызывает Client->StartDiscovery()
59 Вызывает Client->OnSessionConnectionChanged().AddRaw(this, &FConcertAutoConnection::HandleConnectionChanged)
60 Вызывает Client->OnSessionStartup().AddRaw(this, &FConcertAutoConnection::HandleSessionStartup)
62 Записывает в AutoConnectionNotification значение MakeAutoConnectNotification()
64 Записывает в AutoConnectionTickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ConcertAutoConnect"), 1, [this](float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertAutoConnection_Tick); Tick(); return true; })
```

<a id="sym-142358"></a>

## FConcertAutoConnection::FConcertAutoConnection::__anon82842d0e0102

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 65 · function

```
FConcertAutoConnection::FConcertAutoConnection::__anon82842d0e0102(float)
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [this]
66 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertAutoConnection_Tick)
67 Вызывает Tick()
68 Возвращает true
```

<a id="sym-142359"></a>

## FConcertAutoConnection::~FConcertAutoConnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 72 · function

```
FConcertAutoConnection::~FConcertAutoConnection()
```

AST · строки 72–89

```
74 Вызывает Client->StopDiscovery()
75 Вызывает Client->OnSessionConnectionChanged().RemoveAll(this)
76 Вызывает Client->OnSessionStartup().RemoveAll(this)
78 Если (AutoConnectionTickHandle.IsValid())
80   Вызывает FTSTicker::RemoveTicker(AutoConnectionTickHandle)
81   Вызывает AutoConnectionTickHandle.Reset()
84 Если (AutoConnectionNotification)
86   Вызывает AutoConnectionNotification->SetKeepOpenOnFailure(false)
87   Вызывает AutoConnectionNotification->SetComplete(GetAutoConnectionCanceledMessage(), FText::GetEmpty(), false)
```

<a id="sym-142360"></a>

## FConcertAutoConnection::GetAutoConnectionCanceledMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 92 · function

```
FText FConcertAutoConnection::GetAutoConnectionCanceledMessage() const
```

AST · строки 92–95

```
94 Возвращает FText::Format(LOCTEXT("AutoJoinSessionCanceled", "Connection to Session '{0}' Canceled."), FText::AsCultureInvariant(Settings->DefaultSessionName))
```

<a id="sym-142361"></a>

## FConcertAutoConnection::MakeAutoConnectNotification

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 97 · function

```
TUniquePtr<FAsyncTaskNotification> FConcertAutoConnection::MakeAutoConnectNotification()
```

AST · строки 97–106

```
99 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
100 Записывает в NotificationConfig.TitleText значение FText::Format(LOCTEXT("AutoJoinSession", "Joining Session '{0}' on '{1}'..."), FText::AsCultureInvariant(Settings->DefaultSessionName), FText::AsCultureInvariant((Settings->DefaultServerURL)))
101 Записывает в NotificationConfig.ProgressText значение FText::Format(LOCTEXT("LookingForServer", "Looking for Server '{0}'..."), FText::AsCultureInvariant((Settings->DefaultServerURL)))
102 Записывает в NotificationConfig.bIsHeadless значение Settings->bIsHeadless
103 Записывает в NotificationConfig.bCanCancel значение true
104 Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
105 Возвращает MakeUnique<FAsyncTaskNotification>(NotificationConfig)
```

<a id="sym-142362"></a>

## FConcertAutoConnection::SetAsyncNotificationComplete

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 108 · function

```
void FConcertAutoConnection::SetAsyncNotificationComplete(const FText & Msg,bool bSucceeded)
```

AST · строки 108–115

```
110 Если (AutoConnectionNotification.IsValid())
112   Вызывает AutoConnectionNotification->SetComplete(Msg, FText::GetEmpty(), bSucceeded)
113   Вызывает AutoConnectionNotification.Reset()
```

<a id="sym-142363"></a>

## FConcertAutoConnection::Tick

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 117 · function

```
void FConcertAutoConnection::Tick()
```

AST · строки 117–185

```
120 Если (IsConnected())
123   Если (!Settings->bAutoConnect)
125     Вызывает Client->StopAutoConnect()
127   Завершает вызов без значения
131 Если (AutoConnectionNotification.IsValid() && AutoConnectionNotification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel)
133   Вызывает SetAsyncNotificationComplete(GetAutoConnectionCanceledMessage(), false)
134   Вызывает Client->StopAutoConnect()
135   Завершает вызов без значения
139 Если (OngoingConnectionRequest.IsValid())
141   Если (OngoingConnectionRequest.IsReady())
143     Объявляет — TSharedFuture<EConcertResponseCode> SessionJoined = OngoingConnectionRequest.Get();
144     Если (SessionJoined.IsReady())
146       Объявляет — const EConcertResponseCode RequestResponseCode = SessionJoined.Get();
147       Если (RequestResponseCode != EConcertResponseCode::Success)
150         Если (RequestResponseCode == EConcertResponseCode::Failed && (!Settings->bAutoConnect || !Settings->bRetryAutoConnectOnError))
152           Вызывает check(!AutoConnectionNotification.IsValid())
153           Вызывает Client->StopAutoConnect()
154           Завершает вызов без значения
159       Записывает в OngoingConnectionRequest значение TFuture<TSharedFuture<EConcertResponseCode>>()
162   Завершает вызов без значения
166 Если (!AutoConnectionNotification.IsValid())
168   Записывает в AutoConnectionNotification значение MakeAutoConnectNotification()
171 Вызывает check(!IsConnecting())
174 Вызывает CurrentSession.Reset()
177 Перебор — for (const FConcertServerInfo& ServerInfo : Client->GetKnownServers())
179   Если (ServerInfo.ServerName == Settings->DefaultServerURL)
181     Вызывает CreateOrJoinDefaultSession(ServerInfo)
182     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-142364"></a>

## FConcertAutoConnection::IsConnected

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 187 · function

```
bool FConcertAutoConnection::IsConnected() const
```

AST · строки 187–190

```
189 Возвращает CurrentSession.IsValid() ? CurrentSession.Pin()->GetConnectionStatus() == EConcertConnectionStatus::Connected : false
```

<a id="sym-142365"></a>

## FConcertAutoConnection::IsConnecting

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 192 · function

```
bool FConcertAutoConnection::IsConnecting() const
```

AST · строки 192–195

```
194 Возвращает CurrentSession.IsValid() ? CurrentSession.Pin()->GetConnectionStatus() == EConcertConnectionStatus::Connecting : false
```

<a id="sym-142366"></a>

## FConcertAutoConnection::CreateOrJoinDefaultSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 197 · function

```
void FConcertAutoConnection::CreateOrJoinDefaultSession(const FConcertServerInfo & ServerInfo)
```

AST · строки 197–271

```
200 Записывает в AsyncRequestExecutionGuard значение MakeShared<uint8>()
201 Объявляет — TWeakPtr<uint8> AsyncRequestExecutionToken = AsyncRequestExecutionGuard;
204 Записывает в OngoingConnectionRequest значение Client->GetServerSessions(ServerInfo.AdminEndpointId) .Next([LocalSettings = Settings](FConcertAdmin_GetAllSessionsResponse Response) { FGuid DefaultSessionId; FGuid DefaultSessionToRestoreId; if (Response.ResponseCode == EConcertResponseCode::Success) { // Find our default session IDs for (const FConcertSessionInfo& SessionInfo : Response.LiveSessions) { if (SessionInfo.SessionName == LocalSettings->DefaultSessionName) { DefaultSessionId = SessionInfo.SessionId; break; } } for (const FConcertSessionInfo& SessionInfo : Response.ArchivedSessions) { if (SessionInfo.SessionName == LocalSettings->DefaultSessionToRestore) { DefaultSessionToRestoreId = SessionInfo.SessionId; break; } } } return MakeTuple(Response.ResponseCode, DefaultSessionId, DefaultSessionToRestoreId); }) .Next([this, AsyncRequestExecutionToken, ServerEndpoint = ServerInfo.AdminEndpointId](TTuple<EConcertResponseCode, FGuid, FGuid> RequestLiveSessionTuple) { const EConcertResponseCode OuterResponseCode = RequestLiveSessionTuple.Get<0>(); // The request was successful and execution not dismissed. (and 'this' is also valid) if (OuterResponseCode == EConcertResponseCode::Success && AsyncRequestExecutionToken.IsValid()) { const FGuid DefaultSessionId = RequestLiveSessionTuple.Get<1>(); const FGuid DefaultSessionToRestoreId = RequestLiveSessionTuple.Get<2>(); // We found the default session, join it. if (DefaultSessionId.IsValid()) { return Client->InternalJoinSession(ServerEndpoint, DefaultSessionId, MoveTemp(AutoConnectionNotification)).Share(); } // We found the default session to restore, restore and join it. if (DefaultSessionToRestoreId.IsValid()) { FConcertCopySessionArgs RestoreSessionArgs; RestoreSessionArgs.bAutoConnect = true; RestoreSessionArgs.SessionId = DefaultSessionToRestoreId; RestoreSessionArgs.SessionName = Settings->DefaultSessionName; RestoreSessionArgs.ArchiveNameOverride = Settings->DefaultSaveSessionAs; return Client->InternalCopySession(ServerEndpoint, RestoreSessionArgs, /*bRestoreOnlyConstraint*/true, MoveTemp(AutoConnectionNotification)).Share(); } // No session found to join or restore, so create a new one. { FConcertCreateSessionArgs CreateSessionArgs; CreateSessionArgs.SessionName = Settings->DefaultSessionName; CreateSessionArgs.ArchiveNameOverride = Settings->DefaultSaveSessionAs; return Client->InternalCreateSession(ServerEndpoint, CreateSessionArgs, MoveTemp(AutoConnectionNotification)).Share(); } } else // Request failed, was canceled or the captured 'this' was deleted. { return MakeFulfilledPromise<EConcertResponseCode>(OuterResponseCode == EConcertResponseCode::Success ? EConcertResponseCode::Failed : OuterResponseCode).GetFuture().Share(); } })
```

<a id="sym-142367"></a>

## FConcertAutoConnection::CreateOrJoinDefaultSession::__anon82842d0e0202

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 206 · function

```
FConcertAutoConnection::CreateOrJoinDefaultSession::__anon82842d0e0202(FConcertAdmin_GetAllSessionsResponse Response)
```

Лямбда AST · строки 206–230

```
205 Захват лямбды — [LocalSettings = Settings]
207 Объявляет — FGuid DefaultSessionId;
208 Объявляет — FGuid DefaultSessionToRestoreId;
209 Если (Response.ResponseCode == EConcertResponseCode::Success)
212   Перебор — for (const FConcertSessionInfo& SessionInfo : Response.LiveSessions)
214     Если (SessionInfo.SessionName == LocalSettings->DefaultSessionName)
216       Записывает в DefaultSessionId значение SessionInfo.SessionId
217       Выходит из ближайшего цикла или switch — break;
220   Перебор — for (const FConcertSessionInfo& SessionInfo : Response.ArchivedSessions)
222     Если (SessionInfo.SessionName == LocalSettings->DefaultSessionToRestore)
224       Записывает в DefaultSessionToRestoreId значение SessionInfo.SessionId
225       Выходит из ближайшего цикла или switch — break;
229 Возвращает MakeTuple(Response.ResponseCode, DefaultSessionId, DefaultSessionToRestoreId)
```

<a id="sym-142368"></a>

## FConcertAutoConnection::CreateOrJoinDefaultSession::__anon82842d0e0302

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 232 · function

```
FConcertAutoConnection::CreateOrJoinDefaultSession::__anon82842d0e0302(TTuple<EConcertResponseCode, FGuid, FGuid> RequestLiveSessionTuple)
```

Лямбда AST · строки 232–270

```
231 Захват лямбды — [this, AsyncRequestExecutionToken, ServerEndpoint = ServerInfo.AdminEndpointId]
233 Объявляет — const EConcertResponseCode OuterResponseCode = RequestLiveSessionTuple.Get<0>();
236 Если (OuterResponseCode == EConcertResponseCode::Success && AsyncRequestExecutionToken.IsValid())
238   Объявляет — const FGuid DefaultSessionId = RequestLiveSessionTuple.Get<1>();
239   Объявляет — const FGuid DefaultSessionToRestoreId = RequestLiveSessionTuple.Get<2>();
242   Если (DefaultSessionId.IsValid())
244     Возвращает Client->InternalJoinSession(ServerEndpoint, DefaultSessionId, MoveTemp(AutoConnectionNotification)).Share()
248   Если (DefaultSessionToRestoreId.IsValid())
250     Объявляет — FConcertCopySessionArgs RestoreSessionArgs;
251     Записывает в RestoreSessionArgs.bAutoConnect значение true
252     Записывает в RestoreSessionArgs.SessionId значение DefaultSessionToRestoreId
253     Записывает в RestoreSessionArgs.SessionName значение Settings->DefaultSessionName
254     Записывает в RestoreSessionArgs.ArchiveNameOverride значение Settings->DefaultSaveSessionAs
255     Возвращает Client->InternalCopySession(ServerEndpoint, RestoreSessionArgs, /*bRestoreOnlyConstraint*/true, MoveTemp(AutoConnectionNotification)).Share()
260   Объявляет — FConcertCreateSessionArgs CreateSessionArgs;
261   Записывает в CreateSessionArgs.SessionName значение Settings->DefaultSessionName
262   Записывает в CreateSessionArgs.ArchiveNameOverride значение Settings->DefaultSaveSessionAs
263   Возвращает Client->InternalCreateSession(ServerEndpoint, CreateSessionArgs, MoveTemp(AutoConnectionNotification)).Share()
266 Иначе
268   Возвращает MakeFulfilledPromise<EConcertResponseCode>(OuterResponseCode == EConcertResponseCode::Success ? EConcertResponseCode::Failed : OuterResponseCode).GetFuture().Share()
```

<a id="sym-142369"></a>

## FConcertAutoConnection::HandleConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 273 · function

```
void FConcertAutoConnection::HandleConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

AST · строки 273–282

```
276 Если (CurrentSession.IsValid() && CurrentSession.Pin().Get() == &InSession && (ConnectionStatus == EConcertConnectionStatus::Connected || ConnectionStatus == EConcertConnectionStatus::Disconnected))
280   Записывает в OngoingConnectionRequest значение TFuture<TSharedFuture<EConcertResponseCode>>()
```

<a id="sym-142370"></a>

## FConcertAutoConnection::HandleSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 284 · function

```
void FConcertAutoConnection::HandleSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

Выполняет присваивание CurrentSession из InSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в CurrentSession значение InSession
```

<a id="sym-142371"></a>

## FConcertPendingConnection::FConcertPendingConnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 311 · function

```
FConcertPendingConnection::FConcertPendingConnection(FConcertClient * InClient,const FConfig & InConfig)
```

AST · строки 311–315

```
312 Инициализирует — : Client(InClient) , Config(InConfig)
314 Пустое тело функции.
```

<a id="sym-142372"></a>

## FConcertPendingConnection::~FConcertPendingConnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 317 · function

```
FConcertPendingConnection::~FConcertPendingConnection()
```

AST · строки 317–335

```
319 Если (ConnectionTick.IsValid())
321   Вызывает FTSTicker::RemoveTicker(ConnectionTick)
324 Если (ConnectionTasks.Num() > 0)
327   Вызывает Notification->SetKeepOpenOnFailure(false)
330   Вызывает ConnectionTasks[0]->Abort()
333   Вызывает SetResult(EConcertResponseCode::Failed, GetCanceledError())
```

<a id="sym-142373"></a>

## FConcertPendingConnection::Execute

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 338 · function

```
TFuture<EConcertResponseCode> FConcertPendingConnection::Execute(TArray<TUniquePtr<IConcertClientConnectionTask>> && InConnectionTasks,TUniquePtr<FAsyncTaskNotification> OngoingNotification)
```

AST · строки 338–368

```
340 Вызывает checkf(ConnectionTasks.Num() == 0, TEXT("Execute has already been called!"))
341 Записывает в ConnectionTasks значение MoveTemp(InConnectionTasks)
342 Вызывает checkf(ConnectionTasks.Num() != 0, TEXT("Execute was not given any tasks!"))
345 Записывает в Notification значение MoveTemp(OngoingNotification)
346 Если (!Notification.IsValid())
348   Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
349   Записывает в NotificationConfig.TitleText значение Config.PendingTitleText.Get(FText::GetEmpty())
350   Записывает в NotificationConfig.bIsHeadless значение Client->GetConfiguration()->bIsHeadless
351   Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
352   Записывает в Notification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
354 Вызывает Notification->SetCanCancel(TAttribute<bool>(this, &FConcertPendingConnection::CanCancel))
355 Вызывает Notification->SetKeepOpenOnFailure(!Config.bIsAutoConnection)
356 Вызывает Notification->SetProgressText(ConnectionTasks[0]->GetDescription())
358 Вызывает ConnectionTasks[0]->Execute()
360 Записывает в ConnectionTick значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ConcertPendingConnection"), 0.1f, [this](float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertPendingConnection_Tick); Tick(); return true; })
367 Возвращает ConnectionResult.GetFuture()
```

<a id="sym-142374"></a>

## FConcertPendingConnection::Execute::__anon82842d0e0402

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 361 · function

```
FConcertPendingConnection::Execute::__anon82842d0e0402(float)
```

Лямбда AST · строки 361–365

```
360 Захват лямбды — [this]
362 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertPendingConnection_Tick)
363 Вызывает Tick()
364 Возвращает true
```

<a id="sym-142375"></a>

## FConcertPendingConnection::GetCanceledError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 371 · function

```
FConcertConnectionError FConcertPendingConnection::GetCanceledError()
```

AST · строки 371–374

```
373 Возвращает FConcertConnectionError{ ConcertUtil::CancelCode, LOCTEXT("ConnectionProcessCanceled", "Connection Process Canceled") }
```

<a id="sym-142376"></a>

## FConcertPendingConnection::CanCancel

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 376 · function

```
bool FConcertPendingConnection::CanCancel() const
```

AST · строки 376–379

```
378 Возвращает ConnectionTasks.Num() > 0 && ConnectionTasks[0]->CanCancel()
```

<a id="sym-142377"></a>

## FConcertPendingConnection::Tick

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 381 · function

```
void FConcertPendingConnection::Tick()
```

AST · строки 381–454

```
383 Объявляет — auto GetTaskAction = [](EAsyncTaskNotificationPromptAction InPromptAction) ->EConcertConnectionTaskAction { switch (InPromptAction) { case EAsyncTaskNotificationPromptAction::None: return EConcertConnectionTaskAction::None; case EAsyncTaskNotificationPromptAction::Cancel: return EConcertConnectionTaskAction::Cancel; case EAsyncTaskNotificationPromptAction::Continue: return EConcertConnectionTaskAction::Continue; // unattended case resolve as a continue default: return EConcertConnectionTaskAction::Continue; } };
400 Вызывает check(ConnectionTasks.Num() > 0)
402 Объявляет — EAsyncTaskNotificationPromptAction PromptAction = Notification->GetPromptAction();
403 Объявляет — EConcertConnectionTaskAction TaskAction = GetTaskAction(PromptAction);
404 Объявляет — const bool bCanceled = TaskAction == EConcertConnectionTaskAction::Cancel;
405 Объявляет — EConcertResponseCode TaskStatus = ConnectionTasks[0]->GetStatus();
406 Если (bCanceled)
408   Если (TaskStatus == EConcertResponseCode::Pending)
410     Вызывает ConnectionTasks[0]->Tick(TaskAction)
413   Вызывает SetResultAndDelete(EConcertResponseCode::Failed, bCanceled, GetCanceledError())
414   Завершает вызов без значения
418 Выбор ветви — switch (TaskStatus)
421   Ветка EConcertResponseCode::Pending
422     Вызывает ConnectionTasks[0]->Tick(TaskAction)
423     Завершает вызов без значения
425   Ветка EConcertResponseCode::InvalidRequest
427     Объявляет — FAsyncNotificationStateData StateData(Config.PendingTitleText.Get(FText::GetEmpty()), ConnectionTasks[0]->GetError().ErrorText, EAsyncTaskNotificationState::Prompt);
428     Записывает в StateData.PromptText значение ConnectionTasks[0]->GetPrompt()
429     Записывает в StateData.HyperlinkText значение LOCTEXT("PendingConnectionFailureDetails", "See Details...")
430     Записывает в StateData.Hyperlink значение ConnectionTasks[0]->GetErrorDelegate()
431     Вызывает Notification->SetNotificationState(StateData)
432     Вызывает ConnectionTasks[0]->Tick(TaskAction)
433     Завершает вызов без значения
436   Ветка EConcertResponseCode::Success
437     Вызывает ConnectionTasks.RemoveAt(0, EAllowShrinking::No)
438     Если (ConnectionTasks.Num() > 0)
440       Вызывает Notification->SetNotificationState(FAsyncNotificationStateData(Config.PendingTitleText.Get(FText::GetEmpty()), ConnectionTasks[0]->GetDescription(), EAsyncTaskNotificationState::Pending))
441       Вызывает ConnectionTasks[0]->Execute()
443     Иначе
446       Вызывает SetResultAndDelete(EConcertResponseCode::Success, bCanceled)
448     Завершает вызов без значения
450   Ветка default
451     Вызывает SetResultAndDelete(TaskStatus, bCanceled, ConnectionTasks[0]->GetError(), ConnectionTasks[0]->GetErrorDelegate())
452     Завершает вызов без значения
```

<a id="sym-142378"></a>

## FConcertPendingConnection::Tick::__anon82842d0e0502

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 384 · function

```
EConcertConnectionTaskAction FConcertPendingConnection::Tick::__anon82842d0e0502(EAsyncTaskNotificationPromptAction InPromptAction)
```

Лямбда AST · строки 384–397

```
383 Захват лямбды — []
385 Выбор ветви — switch (InPromptAction)
387   Ветка EAsyncTaskNotificationPromptAction::None
388     Возвращает EConcertConnectionTaskAction::None
389   Ветка EAsyncTaskNotificationPromptAction::Cancel
390     Возвращает EConcertConnectionTaskAction::Cancel
391   Ветка EAsyncTaskNotificationPromptAction::Continue
392     Возвращает EConcertConnectionTaskAction::Continue
394   Ветка default
395     Возвращает EConcertConnectionTaskAction::Continue
```

<a id="sym-142379"></a>

## FConcertPendingConnection::SetResult

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 457 · function

```
void FConcertPendingConnection::SetResult(const EConcertResponseCode InResult,const FConcertConnectionError InError=FConcertConnectionError (),const FSimpleDelegate & InErrorDelegate=FSimpleDelegate ())
```

AST · строки 457–477

```
459 Если (InResult == EConcertResponseCode::Success)
461   Вызывает Notification->SetComplete(Config.SuccessTitleText.Get(FText::GetEmpty()), FText(), /*bSuccess*/true)
463 Иначе
465   Вызывает Client->InternalDisconnectSession()
466   Если (InResult == EConcertResponseCode::Failed)
468     Вызывает Notification->SetKeepOpenOnFailure(Config.KeepNotificationOpenOnError)
470   Вызывает Notification->SetHyperlink(InErrorDelegate, LOCTEXT("PendingConnectionFailureDetails", "See Details..."))
471   Вызывает Notification->SetComplete(Config.FailureTitleText.Get(FText::GetEmpty()), InError.ErrorText, /*bSuccess*/false)
474 Вызывает ConnectionTasks.Reset()
475 Вызывает ConnectionResult.SetValue(InResult)
476 Вызывает Client->SetLastConnectionError(InError)
```

<a id="sym-142380"></a>

## FConcertPendingConnection::SetResultAndDelete

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 480 · function

```
void FConcertPendingConnection::SetResultAndDelete(const EConcertResponseCode InResult,bool bWasCanceled,const FConcertConnectionError InError=FConcertConnectionError (),const FSimpleDelegate & InErrorDelegate=FSimpleDelegate ())
```

AST · строки 480–491

```
483 Вызывает SetResult(InResult, InError, InErrorDelegate)
484 Вызывает check(Client->PendingConnection.Get() == this)
486 Если (bWasCanceled)
488   Вызывает Client->AutoConnection.Reset()
490 Вызывает Client->PendingConnection.Reset()
```

<a id="sym-142381"></a>

## TConcertClientConnectionRequestTask::TConcertClientConnectionRequestTask

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 505 · function

```
TConcertClientConnectionRequestTask::TConcertClientConnectionRequestTask(FConcertClient * InClient,RequestType && InRequest,const FGuid & InServerAdminEndpointId)
```

AST · строки 505–511

```
506 Инициализирует — : Client(InClient) , Request(MoveTemp(InRequest)) , ServerAdminEndpointId(InServerAdminEndpointId) , AsyncRequestExecutionGuard(MakeShared<uint8>(0))
510 Пустое тело функции.
```

<a id="sym-142382"></a>

## TConcertClientConnectionRequestTask::Abort

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 513 · function

```
void TConcertClientConnectionRequestTask::Abort()
```

Передаёт управление Result.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает Result.Reset()
```

<a id="sym-142383"></a>

## TConcertClientConnectionRequestTask::Tick

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 518 · function

```
void TConcertClientConnectionRequestTask::Tick(EConcertConnectionTaskAction TaskAction)
```

AST · строки 518–520

```
519 Пустое тело функции.
```

<a id="sym-142384"></a>

## TConcertClientConnectionRequestTask::CanCancel

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 522 · function

```
bool TConcertClientConnectionRequestTask::CanCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 522–525

```
524 Возвращает true
```

<a id="sym-142385"></a>

## TConcertClientConnectionRequestTask::GetStatus

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 527 · function

```
EConcertResponseCode TConcertClientConnectionRequestTask::GetStatus() const
```

AST · строки 527–544

```
529 Если (Result.IsValid())
531   Если (!Result.IsReady())
533     Возвращает EConcertResponseCode::Pending
536   Объявляет — TSharedFuture<EConcertResponseCode> SessionJoined = Result.Get();
537   Если (SessionJoined.IsValid())
539     Возвращает SessionJoined.IsReady() ? SessionJoined.Get() : EConcertResponseCode::Pending
543 Возвращает EConcertResponseCode::Failed
```

<a id="sym-142386"></a>

## TConcertClientConnectionRequestTask::GetPrompt

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 546 · function

```
FText TConcertClientConnectionRequestTask::GetPrompt() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–550

```
549 Возвращает FText::GetEmpty()
```

<a id="sym-142387"></a>

## TConcertClientConnectionRequestTask::GetError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 552 · function

```
FConcertConnectionError TConcertClientConnectionRequestTask::GetError() const
```

AST · строки 552–555

```
554 Возвращает Result.IsValid() ? ConnectionError : FConcertConnectionError{ConcertUtil::ConectionAttemptAbortedErrorCode ,LOCTEXT("RemoteConnectionAttemptAborted", "Remote Connection Attempt Aborted.") }
```

<a id="sym-142388"></a>

## TConcertClientConnectionRequestTask::GetErrorDelegate

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 557 · function

```
FSimpleDelegate TConcertClientConnectionRequestTask::GetErrorDelegate() const
```

Возвращает результат FSimpleDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает FSimpleDelegate()
```

<a id="sym-142389"></a>

## TConcertClientConnectionRequestTask::GetDescription

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 562 · function

```
FText TConcertClientConnectionRequestTask::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "AttemptingRemoteConnection", "Attempting Remote Connection...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает LOCTEXT("AttemptingRemoteConnection", "Attempting Remote Connection...")
```

<a id="sym-142390"></a>

## TConcertClientConnectionRequestTask::GetServerNotRespondingErrorMessage

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 567 · function

```
FConcertConnectionError TConcertClientConnectionRequestTask::GetServerNotRespondingErrorMessage()
```

AST · строки 567–570

```
569 Возвращает FConcertConnectionError{ ConcertUtil::ServerNotRespondingErrorCode, LOCTEXT("JoinTask_ServerNotResponding", "Server Not Responding") }
```

<a id="sym-142391"></a>

## FConcertClientJoinSessionTask::FConcertClientJoinSessionTask

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 584 · function

```
FConcertClientJoinSessionTask::FConcertClientJoinSessionTask(FConcertClient * InClient,FConcertAdmin_FindSessionRequest && InRequest,const FGuid & InServerAdminEndpointId,TSharedRef<FText> OutResolvedSessionName)
```

AST · строки 584–588

```
585 Инициализирует — : TConcertClientConnectionRequestTask(InClient, MoveTemp(InRequest), InServerAdminEndpointId) , ResolvedSessionName(MoveTemp(OutResolvedSessionName))
587 Пустое тело функции.
```

<a id="sym-142392"></a>

## FConcertClientJoinSessionTask::Execute

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 590 · function

```
void FConcertClientJoinSessionTask::Execute()
```

AST · строки 590–624

```
592 Объявляет — TWeakPtr<uint8> AsyncExecutionToken = AsyncRequestExecutionGuard;
593 Записывает в Result значение Client->ClientAdminEndpoint->SendRequest<FConcertAdmin_FindSessionRequest, FConcertAdmin_SessionInfoResponse>(Request, ServerAdminEndpointId) .Next([this, AsyncExecutionToken](const FConcertAdmin_SessionInfoResponse& SessionInfoResponse) { if (!AsyncExecutionToken.IsValid()) // The task was canceled/aborted and the object deleted. Don't care about the return value/error.
				{
					return MakeFulfilledPromise<EConcertResponseCode>(EConcertResponseCode::Failed).GetFuture().Share();
				}

				*ResolvedSessionName = FText::AsCultureInvariant(SessionInfoResponse.SessionInfo.SessionName);
				if (SessionInfoResponse.ResponseCode == EConcertResponseCode::Success)
				{
					if (SessionInfoResponse.FileShare.bFileShareEnabled && Client->FileSharingService)
					{
						// Enable the file sharing service.
						Client->FileSharingService->SetEnabled(true);

						// Clean-up the challenge file we originally generated when we joined the session.
						Client->FileSharingService->Delete(SessionInfoResponse.FileShare.Challenge.Path);
					}

					// If CreateClientSession() returns a failure, it is because the server did not reply to the 'join session' event and the endpoint timed out or the connection was canceled/aborted (for which there is a special message already). ConnectionError = GetServerNotRespondingErrorMessage(); return Client->CreateClientSession(SessionInfoResponse.SessionInfo).Share(); } else { ConnectionError.ErrorCode = ConcertUtil::ServerErrorCode; ConnectionError.ErrorText = SessionInfoResponse.Reason; return MakeFulfilledPromise<EConcertResponseCode>(SessionInfoResponse.ResponseCode).GetFuture().Share(); } })
```

<a id="sym-142393"></a>

## FConcertClientJoinSessionTask::Execute::__anon82842d0e0602

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 595 · function

```
FConcertClientJoinSessionTask::Execute::__anon82842d0e0602(const FConcertAdmin_SessionInfoResponse& SessionInfoResponse)
```

Лямбда AST · строки 595–623

```
594 Захват лямбды — [this, AsyncExecutionToken]
596 Если (!AsyncExecutionToken.IsValid())
598   Возвращает MakeFulfilledPromise<EConcertResponseCode>(EConcertResponseCode::Failed).GetFuture().Share()
601 Записывает в *ResolvedSessionName значение FText::AsCultureInvariant(SessionInfoResponse.SessionInfo.SessionName)
602 Если (SessionInfoResponse.ResponseCode == EConcertResponseCode::Success)
604   Если (SessionInfoResponse.FileShare.bFileShareEnabled && Client->FileSharingService)
607     Вызывает Client->FileSharingService->SetEnabled(true)
610     Вызывает Client->FileSharingService->Delete(SessionInfoResponse.FileShare.Challenge.Path)
614   Записывает в ConnectionError значение GetServerNotRespondingErrorMessage()
615   Возвращает Client->CreateClientSession(SessionInfoResponse.SessionInfo).Share()
617 Иначе
619   Записывает в ConnectionError.ErrorCode значение ConcertUtil::ServerErrorCode
620   Записывает в ConnectionError.ErrorText значение SessionInfoResponse.Reason
621   Возвращает MakeFulfilledPromise<EConcertResponseCode>(SessionInfoResponse.ResponseCode).GetFuture().Share()
```

<a id="sym-142394"></a>

## FConcertClientCreateSessionTask::FConcertClientCreateSessionTask

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 632 · function

```
FConcertClientCreateSessionTask::FConcertClientCreateSessionTask(FConcertClient * InClient,FConcertAdmin_CreateSessionRequest && InRequest,const FGuid & InServerAdminEndpointId)
```

AST · строки 632–635

```
633 Инициализирует — : TConcertClientConnectionRequestTask(InClient, MoveTemp(InRequest), InServerAdminEndpointId)
634 Пустое тело функции.
```

<a id="sym-142395"></a>

## FConcertClientCreateSessionTask::Execute

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 637 · function

```
void FConcertClientCreateSessionTask::Execute()
```

AST · строки 637–669

```
639 Объявляет — TWeakPtr<uint8> AsyncExecutionToken = AsyncRequestExecutionGuard;
640 Записывает в Result значение Client->ClientAdminEndpoint->SendRequest<FConcertAdmin_CreateSessionRequest, FConcertAdmin_SessionInfoResponse>(Request, ServerAdminEndpointId) .Next([this, AsyncExecutionToken](const FConcertAdmin_SessionInfoResponse& SessionInfoResponse) { if (!AsyncExecutionToken.IsValid()) // The task was canceled/aborted and the object deleted. Don't care about the return value/error.
				{
					return MakeFulfilledPromise<EConcertResponseCode>(EConcertResponseCode::Failed).GetFuture().Share();
				}
				else if (SessionInfoResponse.ResponseCode == EConcertResponseCode::Success)
				{
					if (SessionInfoResponse.FileShare.bFileShareEnabled && Client->FileSharingService)
					{
						// Enable the file sharing service.
						Client->FileSharingService->SetEnabled(true);

						// Clean-up the challenge file we originally generated when we joined the session.
						Client->FileSharingService->Delete(SessionInfoResponse.FileShare.Challenge.Path);
					}

					// If CreateClientSession() returns a failure, it is because the server did not reply to the 'join session' event and the endpoint timed out or the connection was canceled/aborted (for which there is a special message already). ConnectionError = GetServerNotRespondingErrorMessage(); return Client->CreateClientSession(SessionInfoResponse.SessionInfo).Share(); } else { ConnectionError.ErrorCode = ConcertUtil::ServerErrorCode; ConnectionError.ErrorText = SessionInfoResponse.Reason; return MakeFulfilledPromise<EConcertResponseCode>(SessionInfoResponse.ResponseCode).GetFuture().Share(); } })
```

<a id="sym-142396"></a>

## FConcertClientCreateSessionTask::Execute::__anon82842d0e0702

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 642 · function

```
FConcertClientCreateSessionTask::Execute::__anon82842d0e0702(const FConcertAdmin_SessionInfoResponse& SessionInfoResponse)
```

Лямбда AST · строки 642–668

```
641 Захват лямбды — [this, AsyncExecutionToken]
643 Если (!AsyncExecutionToken.IsValid())
645   Возвращает MakeFulfilledPromise<EConcertResponseCode>(EConcertResponseCode::Failed).GetFuture().Share()
647 Иначе
647   Если (SessionInfoResponse.ResponseCode == EConcertResponseCode::Success)
649     Если (SessionInfoResponse.FileShare.bFileShareEnabled && Client->FileSharingService)
652       Вызывает Client->FileSharingService->SetEnabled(true)
655       Вызывает Client->FileSharingService->Delete(SessionInfoResponse.FileShare.Challenge.Path)
659     Записывает в ConnectionError значение GetServerNotRespondingErrorMessage()
660     Возвращает Client->CreateClientSession(SessionInfoResponse.SessionInfo).Share()
662   Иначе
664     Записывает в ConnectionError.ErrorCode значение ConcertUtil::ServerErrorCode
665     Записывает в ConnectionError.ErrorText значение SessionInfoResponse.Reason
666     Возвращает MakeFulfilledPromise<EConcertResponseCode>(SessionInfoResponse.ResponseCode).GetFuture().Share()
```

<a id="sym-142397"></a>

## FConcertClientPaths::FConcertClientPaths

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 672 · function

```
FConcertClientPaths::FConcertClientPaths(const FString & InRole)
```

AST · строки 672–675

```
673 Инициализирует — : WorkingDir(FPaths::ProjectIntermediateDir() / TEXT("Concert") / InRole / FApp::GetInstanceId().ToString())
674 Пустое тело функции.
```

<a id="sym-142398"></a>

## UE::ConcertClient::Private::ForceHitch

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 687 · function

```
void UE::ConcertClient::Private::ForceHitch()
```

AST · строки 687–690

```
689 Вызывает FPlatformProcess::Sleep(CVarLongHitchDuration.GetValueOnAnyThread())
```

<a id="sym-142399"></a>

## UE::ConcertClient::Private::MakeFileSharingChallenge

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 696 · function

```
FConcertSessionFileShare UE::ConcertClient::Private::MakeFileSharingChallenge(TSharedPtr<IConcertFileSharingService> & SharingService,const FDirectoryPath & FileShareRoot)
```

AST · строки 696–723

```
698 Объявляет — FConcertSessionFileShare FileShare;
699 Записывает в FileShare.bFileShareEnabled значение false
702 Если (SharingService)
704   Записывает в FileShare.FileShareRoot значение FileShareRoot.Path
706   Вызывает SharingService->SetPath(FileShareRoot.Path)
708   Объявляет — TSharedPtr<FArchive> Writer = SharingService->CreateWriter(FileShare.Challenge.Path);
709   Если (Writer)
711     Записывает в FileShare.bFileShareEnabled значение true
712     Операция — *Writer << FileShare.Challenge.Data.ChallengeKey
713     Операция — *Writer << FileShare.Challenge.Data.CreationTimeInTicks
717 Если (!FileShare.bFileShareEnabled)
719   Вызывает UE_LOGF(LogConcert, Display, "File sharing is disabled this client.")
722 Возвращает FileShare
```

<a id="sym-142400"></a>

## FConcertClientServerDiscoveryThread::FConcertClientServerDiscoveryThread

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 730 · function

```
FConcertClientServerDiscoveryThread::FConcertClientServerDiscoveryThread(TSharedPtr<IConcertLocalEndpoint> InClientAdminEndpoint,FString InRole,FString InAuthKey,int32 TimeoutInSeconds)
```

AST · строки 730–741

```
731 Инициализирует — : bIsRunning(false) , bStopRequested(false) , ClientAdminEndpoint(MoveTemp(InClientAdminEndpoint))
735 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("ConcertClient Server Discovery Thread")))
737 Записывает в DiscoveryEventData.CurrentRole значение MoveTemp(InRole)
738 Записывает в DiscoveryEventData.CurrentAuthKey значение MoveTemp(InAuthKey)
739 Записывает в DiscoveryEventData.DiscoveryTimeoutSeconds значение TimeoutInSeconds
740 Вызывает ClientAdminEndpoint->RegisterEventHandler<FConcertAdmin_ServerDiscoveredEvent>(this, &FConcertClientServerDiscoveryThread::HandleServerDiscoveryEvent)
```

<a id="sym-142401"></a>

## FConcertClientServerDiscoveryThread::~FConcertClientServerDiscoveryThread

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 743 · function

```
FConcertClientServerDiscoveryThread::~FConcertClientServerDiscoveryThread()
```

AST · строки 743–751

```
745 Если (Thread)
747   Вызывает Thread->Kill(true)
748   Записывает в Thread значение nullptr
```

<a id="sym-142402"></a>

## FConcertClientServerDiscoveryThread::UnregisterHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 753 · function

```
void FConcertClientServerDiscoveryThread::UnregisterHandler()
```

AST · строки 753–761

```
755 Если (ClientAdminEndpoint.IsValid())
757   Вызывает ClientAdminEndpoint->UnregisterEventHandler<FConcertAdmin_ServerDiscoveredEvent>()
760 Вызывает ClientAdminEndpoint.Reset()
```

<a id="sym-142403"></a>

## FConcertClientServerDiscoveryThread::IsRunning

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 763 · function

```
bool FConcertClientServerDiscoveryThread::IsRunning() const
```

AST · строки 763–766

```
765 Возвращает Thread && bIsRunning
```

<a id="sym-142404"></a>

## FConcertClientServerDiscoveryThread::SetDiscoveryEventInformation

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 772 · function

```
void FConcertClientServerDiscoveryThread::SetDiscoveryEventInformation(FString InRole,FString InAuthKey,int32 TimeoutInSeconds)
```

AST · строки 772–778

```
774 Объявляет — FScopeLock DiscoveryDataLock(&DiscoveryEventDataCS);
775 Записывает в DiscoveryEventData.CurrentRole значение MoveTemp(InRole)
776 Записывает в DiscoveryEventData.CurrentAuthKey значение MoveTemp(InAuthKey)
777 Записывает в DiscoveryEventData.DiscoveryTimeoutSeconds значение TimeoutInSeconds
```

<a id="sym-142405"></a>

## FConcertClientServerDiscoveryThread::HasServerListChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 786 · function

```
bool FConcertClientServerDiscoveryThread::HasServerListChanged() const
```

AST · строки 786–789

```
788 Возвращает bServersUpdated
```

<a id="sym-142406"></a>

## FConcertClientServerDiscoveryThread::ResetServerListChange

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 794 · function

```
void FConcertClientServerDiscoveryThread::ResetServerListChange()
```

Выполняет присваивание bServersUpdated из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 794–797

```
796 Записывает в bServersUpdated значение false
```

<a id="sym-142407"></a>

## FConcertClientServerDiscoveryThread::GetKnownServers

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 801 · function

```
TArray<FConcertServerInfo> FConcertClientServerDiscoveryThread::GetKnownServers()
```

AST · строки 801–811

```
803 Объявляет — FScopeLock KnownServersLock(&KnownServersCS);
804 Объявляет — TArray<FConcertServerInfo> ServerArray;
805 Вызывает ServerArray.Empty(KnownServers.Num())
806 Перебор — for (const auto& Server : KnownServers)
808   Вызывает ServerArray.Emplace(Server.Value.ServerInfo)
810 Возвращает ServerArray
```

<a id="sym-142408"></a>

## FConcertClientServerDiscoveryThread::Init

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 814 · function

```
bool FConcertClientServerDiscoveryThread::Init()
```

AST · строки 814–818

```
816 Записывает в bIsRunning значение true
817 Возвращает true
```

<a id="sym-142409"></a>

## FConcertClientServerDiscoveryThread::Run

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 824 · function

```
uint32 FConcertClientServerDiscoveryThread::Run()
```

AST · строки 824–834

```
826 Цикл с условием — while (!bStopRequested)
828   Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
829   Вызывает SendDiscoverServersEvent()
830   Вызывает TimeoutDiscovery(UtcNow)
831   Вызывает FPlatformProcess::SleepNoStats(1.0f)
833 Возвращает 0
```

<a id="sym-142410"></a>

## FConcertClientServerDiscoveryThread::Stop

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 837 · function

```
void FConcertClientServerDiscoveryThread::Stop()
```

AST · строки 837–841

```
839 Вызывает UnregisterHandler()
840 Записывает в bStopRequested значение true
```

<a id="sym-142411"></a>

## FConcertClientServerDiscoveryThread::Exit

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 844 · function

```
void FConcertClientServerDiscoveryThread::Exit()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 844–847

```
846 Записывает в bIsRunning значение false
```

<a id="sym-142412"></a>

## FConcertClientServerDiscoveryThread::SetServersUpdatedFlag

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 854 · function

```
void FConcertClientServerDiscoveryThread::SetServersUpdatedFlag()
```

Выполняет присваивание bServersUpdated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 854–857

```
856 Записывает в bServersUpdated значение true
```

<a id="sym-142413"></a>

## FConcertClientServerDiscoveryThread::HandleServerDiscoveryEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 862 · function

```
void FConcertClientServerDiscoveryThread::HandleServerDiscoveryEvent(const FConcertMessageContext & Context)
```

AST · строки 862–884

```
864 Объявляет — const FConcertAdmin_ServerDiscoveredEvent* Message = Context.GetMessage<FConcertAdmin_ServerDiscoveredEvent>();
866 Если (Message->ConcertProtocolVersion != EConcertMessageVersion::LatestVersion)
868   Завершает вызов без значения
871 Объявляет — FScopeLock KnownServersLock(&KnownServersCS);
872 Объявляет — FKnownServer* Info = KnownServers.Find(Message->ConcertEndpointId);
873 Если (Info == nullptr)
875   Вызывает UE_LOGF(LogConcert, Display, "Server %ls discovered.", *Message->ServerName)
876   Вызывает KnownServers.Emplace(Message->ConcertEndpointId, FKnownServer{ Context.UtcNow, FConcertServerInfo{ Message->ConcertEndpointId, Message->ServerName, Message->InstanceInfo, Message->ServerFlags } })
878   Вызывает SetServersUpdatedFlag()
880 Иначе
882   Записывает в Info->LastDiscoveryTime значение Context.UtcNow
```

<a id="sym-142414"></a>

## FConcertClientServerDiscoveryThread::SendDiscoverServersEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 890 · function

```
void FConcertClientServerDiscoveryThread::SendDiscoverServersEvent()
```

AST с фрагментами · строки 890–901

```
892 Объявляет — FScopeLock DiscoveryDataLock(&DiscoveryEventDataCS);
893 Объявляет — FConcertAdmin_DiscoverServersEvent DiscoverServersEvent;
894 Записывает в DiscoverServersEvent.ConcertProtocolVersion значение EConcertMessageVersion::LatestVersion
895 Записывает в DiscoverServersEvent.RequiredRole значение DiscoveryEventData.CurrentRole
895 Операция — ;
896 Записывает в DiscoverServersEvent.RequiredVersion значение VERSION_STRINGIFY(ENGINE_MAJOR_VERSION)
896 Вызывает TEXT(".")
896 Вызывает VERSION_STRINGIFY(ENGINE_MINOR_VERSION)
897 Записывает в DiscoverServersEvent.ClientAuthenticationKey значение DiscoveryEventData.CurrentAuthKey
900 Вызывает ClientAdminEndpoint->PublishEvent(DiscoverServersEvent)
```

<a id="sym-142415"></a>

## FConcertClientServerDiscoveryThread::TimeoutDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 906 · function

```
void FConcertClientServerDiscoveryThread::TimeoutDiscovery(const FDateTime & UtcNow)
```

AST · строки 906–937

```
908 Объявляет — int32 TimeoutInSeconds = 5;
910 Объявляет — FScopeLock DiscoveryDataLock(&DiscoveryEventDataCS);
911 Записывает в TimeoutInSeconds значение DiscoveryEventData.DiscoveryTimeoutSeconds
914 Объявляет — const FTimespan DiscoveryTimeoutSpan = FTimespan(0, 0, TimeoutInSeconds);
915 Если (DiscoveryTimeoutSpan.IsZero())
917   Завершает вызов без значения
920 Объявляет — FScopeLock KnownServersLock(&KnownServersCS);
921 Объявляет — bool TimeoutOccurred = false;
922 Цикл — for (auto It = KnownServers.CreateIterator(); It; ++It)
924   Если (It->Value.LastDiscoveryTime + DiscoveryTimeoutSpan <= UtcNow)
926     Записывает в TimeoutOccurred значение true
927     Вызывает UE_LOGF(LogConcert, Display, "Server %ls lost.", *It->Value.ServerInfo.ServerName)
928     Вызывает It.RemoveCurrent()
929     Переходит к следующей итерации — continue;
933 Если (TimeoutOccurred)
935   Вызывает SetServersUpdatedFlag()
```

<a id="sym-142416"></a>

## FConcertClient::FConcertClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 992 · function

```
FConcertClient::FConcertClient(const FString & InRole,const TSharedPtr<IConcertEndpointProvider> & InEndpointProvider)
```

AST · строки 992–1000

```
993 Инициализирует — : Role(InRole) , Paths(InRole) , EndpointProvider(InEndpointProvider) , DiscoveryCount(0) , bClientSessionPendingDestroy(false)
998 Пустое тело функции.
```

<a id="sym-142417"></a>

## FConcertClient::~FConcertClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1002 · function

```
FConcertClient::~FConcertClient()
```

AST · строки 1002–1006

```
1005 Вызывает check(!ClientAdminEndpoint.IsValid())
```

<a id="sym-142418"></a>

## FConcertClient::GetRole

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1008 · function

```
const FString & FConcertClient::GetRole() const
```

Границы Ctags · строки 1008–1011

```
1010 Возвращает Role
```

<a id="sym-142419"></a>

## FConcertClient::Configure

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1013 · function

```
void FConcertClient::Configure(const UConcertClientConfig * InSettings)
```

AST · строки 1013–1026

```
1015 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1017 Вызывает ClientInfo.Initialize()
1018 Вызывает check(InSettings != nullptr)
1019 Записывает в Settings значение TStrongObjectPtr<const UConcertClientConfig>(InSettings)
1021 Записывает в ClientInfo.DisplayName значение Settings->ClientSettings.DisplayName.IsEmpty() ? ClientInfo.UserName : Settings->ClientSettings.DisplayName
1022 Записывает в ClientInfo.AvatarColor значение Settings->ClientSettings.AvatarColor
1023 Записывает в ClientInfo.DesktopAvatarActorClass значение Settings->ClientSettings.DesktopAvatarActorClass.ToString()
1024 Записывает в ClientInfo.VRAvatarActorClass значение Settings->ClientSettings.VRAvatarActorClass.ToString()
1025 Записывает в ClientInfo.Tags значение Settings->ClientSettings.Tags
```

<a id="sym-142420"></a>

## FConcertClient::IsConfigured

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1028 · function

```
bool FConcertClient::IsConfigured() const
```

AST · строки 1028–1032

```
1031 Возвращает Settings && ClientInfo.InstanceInfo.InstanceId.IsValid()
```

<a id="sym-142421"></a>

## FConcertClient::GetConfiguration

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1034 · function

```
const UConcertClientConfig * FConcertClient::GetConfiguration() const
```

Возвращает результат Settings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1037

```
1036 Возвращает Settings.Get()
```

<a id="sym-142422"></a>

## FConcertClient::GetClientInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1039 · function

```
const FConcertClientInfo & FConcertClient::GetClientInfo() const
```

Границы Ctags · строки 1039–1045

```
1044 Возвращает ClientSession ? ClientSession->GetLocalClientInfo() : ClientInfo
```

<a id="sym-142423"></a>

## FConcertClient::IsStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1047 · function

```
bool FConcertClient::IsStarted() const
```

Возвращает результат ClientAdminEndpoint.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает ClientAdminEndpoint.IsValid()
```

<a id="sym-142424"></a>

## FConcertClient::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1052 · function

```
void FConcertClient::Startup()
```

AST · строки 1052–1069

```
1054 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1055 Вызывает check(IsConfigured())
1056 Если (!ClientAdminEndpoint.IsValid() && EndpointProvider.IsValid())
1059   Записывает в ClientAdminEndpoint значение EndpointProvider->CreateLocalEndpoint(TEXT("Admin"), Settings->EndpointSettings, [this](const FConcertEndpointContext& Context) { return ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertClientLogEvent().Broadcast(*this, Log); }); })
1068 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConcertClient::OnEndFrame)
```

<a id="sym-142425"></a>

## FConcertClient::Startup::__anon82842d0e0802

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1060 · function

```
FConcertClient::Startup::__anon82842d0e0802(const FConcertEndpointContext& Context)
```

Лямбда AST · строки 1060–1065

```
1059 Захват лямбды — [this]
1061 Возвращает ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertClientLogEvent().Broadcast(*this, Log); })
```

<a id="sym-142426"></a>

## FConcertClient::Startup::__anon82842d0e0802::__anon82842d0e0902

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1062 · function

```
FConcertClient::Startup::__anon82842d0e0802::__anon82842d0e0902(const FConcertLog& Log)
```

Лямбда AST · строки 1062–1064

```
1061 Захват лямбды — [this]
1063 Вызывает ConcertTransportEvents::OnConcertClientLogEvent().Broadcast(*this, Log)
```

<a id="sym-142427"></a>

## FConcertClient::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1071 · function

```
void FConcertClient::Shutdown()
```

AST · строки 1071–1094

```
1073 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
1076 Вызывает AutoConnection.Reset()
1078 Цикл с условием — while (IsDiscoveryEnabled())
1080   Вызывает StopDiscovery()
1082 Вызывает ClientAdminEndpoint.Reset()
1084 Если (ClientSession.IsValid())
1086   Вызывает ClientSession->Disconnect()
1087   Вызывает OnSessionShutdownDelegate.Broadcast(ClientSession.ToSharedRef())
1088   Вызывает ClientSession->Shutdown()
1089   Вызывает ClientSession.Reset()
1093 Вызывает ConcertUtil::DeleteDirectoryTree(*Paths.GetWorkingDir())
```

<a id="sym-142428"></a>

## FConcertClient::IsDiscoveryEnabled

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1096 · function

```
bool FConcertClient::IsDiscoveryEnabled() const
```

Результат определяет оператор > для левого операнда DiscoveryCount и правого операнда 0.

AST · строки 1096–1099

```
1098 Возвращает DiscoveryCount > 0
```

<a id="sym-142429"></a>

## FConcertClient::StartDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1101 · function

```
void FConcertClient::StartDiscovery()
```

AST · строки 1101–1124

```
1103 Операция — ++DiscoveryCount
1104 Если (ClientAdminEndpoint.IsValid() && !DiscoveryTick.IsValid())
1106   Записывает в ServerDiscoveryThread значение MakeUnique<FConcertClientServerDiscoveryThread>(ClientAdminEndpoint, Role, Settings->ClientSettings.ClientAuthenticationKey, Settings->ClientSettings.DiscoveryTimeoutSeconds)
1108   Записывает в DiscoveryTick значение FTSTicker::GetCoreTicker().AddTicker(TEXT("Discovery"), 1, [this](float DeltaSeconds) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertClient_Discovery_Tick); if (ServerDiscoveryThread) { ServerDiscoveryThread->SetDiscoveryEventInformation(Role, Settings->ClientSettings.ClientAuthenticationKey, Settings->ClientSettings.DiscoveryTimeoutSeconds); if (ServerDiscoveryThread->HasServerListChanged()) { ServerDiscoveryThread->ResetServerListChange(); ServersUpdatedDelegate.Broadcast(); } } return true; })
```

<a id="sym-142430"></a>

## FConcertClient::StartDiscovery::__anon82842d0e0a02

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1108 · function

```
FConcertClient::StartDiscovery::__anon82842d0e0a02(float DeltaSeconds)
```

Лямбда AST · строки 1108–1122

```
1108 Захват лямбды — [this]
1109 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertClient_Discovery_Tick)
1111 Если (ServerDiscoveryThread)
1113   Вызывает ServerDiscoveryThread->SetDiscoveryEventInformation(Role, Settings->ClientSettings.ClientAuthenticationKey, Settings->ClientSettings.DiscoveryTimeoutSeconds)
1114   Если (ServerDiscoveryThread->HasServerListChanged())
1116     Вызывает ServerDiscoveryThread->ResetServerListChange()
1117     Вызывает ServersUpdatedDelegate.Broadcast()
1121 Возвращает true
```

<a id="sym-142431"></a>

## FConcertClient::StopDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1126 · function

```
void FConcertClient::StopDiscovery()
```

AST · строки 1126–1145

```
1128 Вызывает check(IsDiscoveryEnabled())
1129 Операция — --DiscoveryCount
1130 Если (DiscoveryCount > 0)
1132   Завершает вызов без значения
1135 Если (ServerDiscoveryThread)
1137   Вызывает ServerDiscoveryThread->Stop()
1140 Если (DiscoveryTick.IsValid())
1142   Вызывает FTSTicker::RemoveTicker(DiscoveryTick)
1143   Вызывает DiscoveryTick.Reset()
```

<a id="sym-142432"></a>

## FConcertClient::CanAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1147 · function

```
bool FConcertClient::CanAutoConnect() const
```

AST · строки 1147–1150

```
1149 Возвращает IsConfigured() && Settings && !Settings->DefaultServerURL.IsEmpty() && !Settings->DefaultSessionName.IsEmpty()
```

<a id="sym-142433"></a>

## FConcertClient::IsAutoConnecting

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1152 · function

```
bool FConcertClient::IsAutoConnecting() const
```

Возвращает результат AutoConnection.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1155

```
1154 Возвращает AutoConnection.IsValid()
```

<a id="sym-142434"></a>

## FConcertClient::StartAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1157 · function

```
void FConcertClient::StartAutoConnect()
```

AST · строки 1157–1172

```
1159 Вызывает check(IsStarted())
1161 Если (AutoConnection.IsValid())
1163   Завершает вызов без значения
1166 Если (CanAutoConnect())
1169   Вызывает PendingConnection.Reset()
1170   Записывает в AutoConnection значение MakeUnique<FConcertAutoConnection>(this, Settings.Get())
```

<a id="sym-142435"></a>

## FConcertClient::StopAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1174 · function

```
void FConcertClient::StopAutoConnect()
```

AST · строки 1174–1182

```
1176 Если (IsAutoConnecting())
1179   Вызывает PendingConnection.Reset()
1181 Вызывает AutoConnection.Reset()
```

<a id="sym-142436"></a>

## FConcertClient::GetLastConnectionError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1184 · function

```
FConcertConnectionError FConcertClient::GetLastConnectionError() const
```

AST · строки 1184–1187

```
1186 Возвращает LastConnectionError
```

<a id="sym-142437"></a>

## FConcertClient::GetKnownServers

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1189 · function

```
TArray<FConcertServerInfo> FConcertClient::GetKnownServers() const
```

AST · строки 1189–1196

```
1191 Если (ServerDiscoveryThread)
1193   Возвращает ServerDiscoveryThread->GetKnownServers()
1195 Возвращает {}
```

<a id="sym-142438"></a>

## FConcertClient::OnKnownServersUpdated

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1198 · function

```
FSimpleMulticastDelegate & FConcertClient::OnKnownServersUpdated()
```

Границы Ctags · строки 1198–1201

```
1200 Возвращает ServersUpdatedDelegate
```

<a id="sym-142439"></a>

## FConcertClient::OnSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1203 · function

```
FOnConcertClientSessionStartupOrShutdown & FConcertClient::OnSessionStartup()
```

Границы Ctags · строки 1203–1206

```
1205 Возвращает OnSessionStartupDelegate
```

<a id="sym-142440"></a>

## FConcertClient::OnSessionShutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1208 · function

```
FOnConcertClientSessionStartupOrShutdown & FConcertClient::OnSessionShutdown()
```

Границы Ctags · строки 1208–1211

```
1210 Возвращает OnSessionShutdownDelegate
```

<a id="sym-142441"></a>

## FConcertClient::OnGetPreConnectionTasks

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1213 · function

```
FOnConcertClientSessionGetPreConnectionTasks & FConcertClient::OnGetPreConnectionTasks()
```

Границы Ctags · строки 1213–1216

```
1215 Возвращает OnGetPreConnectionTasksDelegate
```

<a id="sym-142442"></a>

## FConcertClient::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1218 · function

```
FOnConcertClientSessionConnectionChanged & FConcertClient::OnSessionConnectionChanged()
```

Границы Ctags · строки 1218–1221

```
1220 Возвращает OnSessionConnectionChangedDelegate
```

<a id="sym-142443"></a>

## FConcertClient::SetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1223 · function

```
void FConcertClient::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

AST · строки 1223–1232

```
1225 Записывает в FileSharingService значение MoveTemp(InFileSharingService)
1227 Если (FileSharingService)
1230   Вызывает FileSharingService->SetEnabled(false)
```

<a id="sym-142444"></a>

## FConcertClient::GetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1234 · function

```
TSharedPtr<IConcertFileSharingService> FConcertClient::GetFileSharingService() const
```

AST · строки 1234–1237

```
1236 Возвращает FileSharingService
```

<a id="sym-142445"></a>

## FConcertClient::GetSessionConnectionStatus

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1239 · function

```
EConcertConnectionStatus FConcertClient::GetSessionConnectionStatus() const
```

AST · строки 1239–1242

```
1241 Возвращает ClientSession.IsValid() ? ClientSession->GetConnectionStatus() : EConcertConnectionStatus::Disconnected
```

<a id="sym-142446"></a>

## FConcertClient::CreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1244 · function

```
TFuture<EConcertResponseCode> FConcertClient::CreateSession(const FGuid & ServerAdminEndpointId,const FConcertCreateSessionArgs & CreateSessionArgs)
```

AST · строки 1244–1251

```
1246 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1249 Вызывает AutoConnection.Reset()
1250 Возвращает InternalCreateSession(ServerAdminEndpointId, CreateSessionArgs)
```

<a id="sym-142447"></a>

## FConcertClient::JoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1253 · function

```
TFuture<EConcertResponseCode> FConcertClient::JoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

AST · строки 1253–1260

```
1255 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1258 Вызывает AutoConnection.Reset()
1259 Возвращает InternalJoinSession(ServerAdminEndpointId, SessionId)
```

<a id="sym-142448"></a>

## FConcertClient::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1262 · function

```
TFuture<EConcertResponseCode> FConcertClient::RestoreSession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & RestoreSessionArgs)
```

AST · строки 1262–1272

```
1264 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1267 Если (RestoreSessionArgs.bAutoConnect)
1269   Вызывает AutoConnection.Reset()
1271 Возвращает InternalCopySession(ServerAdminEndpointId, RestoreSessionArgs, /*bRestoreOnlyConstraint*/true)
```

<a id="sym-142449"></a>

## FConcertClient::CopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1274 · function

```
TFuture<EConcertResponseCode> FConcertClient::CopySession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & CopySessionArgs)
```

AST · строки 1274–1284

```
1276 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1279 Если (CopySessionArgs.bAutoConnect)
1281   Вызывает AutoConnection.Reset()
1283 Возвращает InternalCopySession(ServerAdminEndpointId, CopySessionArgs, /*bRestoreOnlyConstraint*/false)
```

<a id="sym-142450"></a>

## FConcertClient::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1286 · function

```
TFuture<EConcertResponseCode> FConcertClient::ArchiveSession(const FGuid & ServerAdminEndpointId,const FConcertArchiveSessionArgs & ArchiveSessionArgs)
```

AST · строки 1286–1318

```
1288 Объявляет — FConcertAdmin_ArchiveSessionRequest ArchiveSessionRequest;
1289 Записывает в ArchiveSessionRequest.SessionId значение ArchiveSessionArgs.SessionId
1290 Записывает в ArchiveSessionRequest.ArchiveNameOverride значение ArchiveSessionArgs.ArchiveNameOverride
1291 Записывает в ArchiveSessionRequest.SessionFilter значение ArchiveSessionArgs.SessionFilter
1294 Записывает в ArchiveSessionRequest.UserName значение ClientInfo.UserName
1295 Записывает в ArchiveSessionRequest.DeviceName значение ClientInfo.DeviceName
1297 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1298 Записывает в NotificationConfig.bIsHeadless значение Settings->bIsHeadless
1299 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1300 Записывает в NotificationConfig.TitleText значение LOCTEXT("ArchivingSession", "Archiving Session...")
1301 Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
1303 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
1305 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_ArchiveSessionRequest, FConcertAdmin_ArchiveSessionResponse>(ArchiveSessionRequest, ServerAdminEndpointId) .Next([this, Notification = MoveTemp(Notification)](const FConcertAdmin_ArchiveSessionResponse& RequestResponse) mutable { if (RequestResponse.ResponseCode == EConcertResponseCode::Success) { Notification.SetComplete(FText::Format(LOCTEXT("ArchivedSessionFmt", "Archived Session '{0}' as '{1}"), FText::FromString(RequestResponse.SessionName), FText::FromString(RequestResponse.ArchiveName)), FText(), true); } else { Notification.SetComplete(FText::Format(LOCTEXT("FailedToArchiveSessionFmt", "Failed to Archive Session '{0}'"), FText::FromString(RequestResponse.SessionName)), RequestResponse.Reason, false); } return RequestResponse.ResponseCode; })
```

<a id="sym-142451"></a>

## FConcertClient::ArchiveSession::__anon82842d0e0b02

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1307 · function

```
FConcertClient::ArchiveSession::__anon82842d0e0b02(const FConcertAdmin_ArchiveSessionResponse& RequestResponse)
```

Лямбда AST · строки 1307–1317

```
1306 Захват лямбды — [this, Notification = MoveTemp(Notification)]
1308 Если (RequestResponse.ResponseCode == EConcertResponseCode::Success)
1310   Вызывает Notification.SetComplete(FText::Format(LOCTEXT("ArchivedSessionFmt", "Archived Session '{0}' as '{1}"), FText::FromString(RequestResponse.SessionName), FText::FromString(RequestResponse.ArchiveName)), FText(), true)
1312 Иначе
1314   Вызывает Notification.SetComplete(FText::Format(LOCTEXT("FailedToArchiveSessionFmt", "Failed to Archive Session '{0}'"), FText::FromString(RequestResponse.SessionName)), RequestResponse.Reason, false)
1316 Возвращает RequestResponse.ResponseCode
```

<a id="sym-142452"></a>

## FConcertClient::RenameSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1320 · function

```
TFuture<EConcertResponseCode> FConcertClient::RenameSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

AST · строки 1320–1351

```
1322 Объявляет — FConcertAdmin_RenameSessionRequest RenameSessionRequest;
1323 Записывает в RenameSessionRequest.SessionId значение SessionId
1324 Записывает в RenameSessionRequest.NewName значение NewName
1327 Записывает в RenameSessionRequest.UserName значение ClientInfo.UserName
1328 Записывает в RenameSessionRequest.DeviceName значение ClientInfo.DeviceName
1330 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1331 Записывает в NotificationConfig.bIsHeadless значение Settings->bIsHeadless
1332 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1333 Записывает в NotificationConfig.TitleText значение LOCTEXT("RenamingSession", "Renaming Session...")
1334 Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
1336 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
1338 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_RenameSessionRequest, FConcertAdmin_RenameSessionResponse>(RenameSessionRequest, ServerAdminEndpointId) .Next([this, NewName, Notification = MoveTemp(Notification)](const FConcertAdmin_RenameSessionResponse& RequestResponse) mutable { if (RequestResponse.ResponseCode == EConcertResponseCode::Success) { Notification.SetComplete(FText::Format(LOCTEXT("RenamedSessionFmt", "Renamed Session '{0}' as '{1}'"), FText::AsCultureInvariant(RequestResponse.OldName), FText::AsCultureInvariant(NewName)), FText(), true); } else { Notification.SetComplete(FText::Format(LOCTEXT("FailedToRenameSessionFmt", "Failed to Rename Session '{0}' as '{1}'"), FText::AsCultureInvariant(RequestResponse.OldName), FText::AsCultureInvariant(NewName)), RequestResponse.Reason, false); } return RequestResponse.ResponseCode; })
```

<a id="sym-142453"></a>

## FConcertClient::RenameSession::__anon82842d0e0c02

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1340 · function

```
FConcertClient::RenameSession::__anon82842d0e0c02(const FConcertAdmin_RenameSessionResponse& RequestResponse)
```

Лямбда AST · строки 1340–1350

```
1339 Захват лямбды — [this, NewName, Notification = MoveTemp(Notification)]
1341 Если (RequestResponse.ResponseCode == EConcertResponseCode::Success)
1343   Вызывает Notification.SetComplete(FText::Format(LOCTEXT("RenamedSessionFmt", "Renamed Session '{0}' as '{1}'"), FText::AsCultureInvariant(RequestResponse.OldName), FText::AsCultureInvariant(NewName)), FText(), true)
1345 Иначе
1347   Вызывает Notification.SetComplete(FText::Format(LOCTEXT("FailedToRenameSessionFmt", "Failed to Rename Session '{0}' as '{1}'"), FText::AsCultureInvariant(RequestResponse.OldName), FText::AsCultureInvariant(NewName)), RequestResponse.Reason, false)
1349 Возвращает RequestResponse.ResponseCode
```

<a id="sym-142454"></a>

## FConcertClient::DeleteSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1353 · function

```
TFuture<EConcertResponseCode> FConcertClient::DeleteSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

AST · строки 1353–1383

```
1355 Объявляет — FConcertAdmin_DeleteSessionRequest DeleteSessionRequest;
1356 Записывает в DeleteSessionRequest.SessionId значение SessionId
1359 Записывает в DeleteSessionRequest.UserName значение ClientInfo.UserName
1360 Записывает в DeleteSessionRequest.DeviceName значение ClientInfo.DeviceName
1362 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1363 Записывает в NotificationConfig.bIsHeadless значение Settings->bIsHeadless
1364 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1365 Записывает в NotificationConfig.TitleText значение LOCTEXT("DeletingSession", "Deleting Session...")
1366 Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
1368 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
1370 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_DeleteSessionRequest, FConcertAdmin_DeleteSessionResponse>(DeleteSessionRequest, ServerAdminEndpointId) .Next([this, Notification = MoveTemp(Notification)](const FConcertAdmin_DeleteSessionResponse& RequestResponse) mutable { if (RequestResponse.ResponseCode == EConcertResponseCode::Success) { Notification.SetComplete(FText::Format(LOCTEXT("DeletedSessionFmt", "Deleted Session '{0}'"), FText::FromString(RequestResponse.SessionName)), FText(), true); } else { Notification.SetComplete(FText::Format(LOCTEXT("FailedToDeleteSessionFmt", "Failed to Delete Session '{0}'"), FText::FromString(RequestResponse.SessionName)), RequestResponse.Reason, false); } return RequestResponse.ResponseCode; })
```

<a id="sym-142455"></a>

## FConcertClient::DeleteSession::__anon82842d0e0d02

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1372 · function

```
FConcertClient::DeleteSession::__anon82842d0e0d02(const FConcertAdmin_DeleteSessionResponse& RequestResponse)
```

Лямбда AST · строки 1372–1382

```
1371 Захват лямбды — [this, Notification = MoveTemp(Notification)]
1373 Если (RequestResponse.ResponseCode == EConcertResponseCode::Success)
1375   Вызывает Notification.SetComplete(FText::Format(LOCTEXT("DeletedSessionFmt", "Deleted Session '{0}'"), FText::FromString(RequestResponse.SessionName)), FText(), true)
1377 Иначе
1379   Вызывает Notification.SetComplete(FText::Format(LOCTEXT("FailedToDeleteSessionFmt", "Failed to Delete Session '{0}'"), FText::FromString(RequestResponse.SessionName)), RequestResponse.Reason, false)
1381 Возвращает RequestResponse.ResponseCode
```

<a id="sym-142456"></a>

## FConcertClient::BatchDeleteSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1385 · function

```
TFuture<FConcertAdmin_BatchDeleteSessionResponse> FConcertClient::BatchDeleteSessions(const FGuid & ServerAdminEndpointId,const FConcertBatchDeleteSessionsArgs & BatchDeletionArgs)
```

AST · строки 1385–1429

```
1387 Объявляет — FConcertAdmin_BatchDeleteSessionRequest DeleteSessionRequest;
1388 Записывает в DeleteSessionRequest.SessionIds значение BatchDeletionArgs.SessionIds
1389 Записывает в DeleteSessionRequest.Flags значение BatchDeletionArgs.Flags
1392 Записывает в DeleteSessionRequest.UserName значение ClientInfo.UserName
1393 Записывает в DeleteSessionRequest.DeviceName значение ClientInfo.DeviceName
1395 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1396 Записывает в NotificationConfig.bIsHeadless значение Settings->bIsHeadless
1397 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1398 Записывает в NotificationConfig.TitleText значение LOCTEXT("DeletingSessions", "Deleting Sessions...")
1399 Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
1401 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
1403 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_BatchDeleteSessionRequest, FConcertAdmin_BatchDeleteSessionResponse>(DeleteSessionRequest, ServerAdminEndpointId) .Next([this, NumRequested = DeleteSessionRequest.SessionIds.Num(), Notification = MoveTemp(Notification)](const FConcertAdmin_BatchDeleteSessionResponse& RequestResponse) mutable { if (RequestResponse.ResponseCode == EConcertResponseCode::Success) { const bool bDeletedAll = RequestResponse.DeletedItems.Num() == NumRequested; const FText Message = bDeletedAll ? FText::Format(LOCTEXT("DeletedSessionsFmt.All", "Deleted {0} Sessions"), RequestResponse.DeletedItems.Num()) : FText::Format(LOCTEXT("DeletedSessionsFmt.Some", "Deleted {0} of {1} Sessions"), RequestResponse.DeletedItems.Num(), NumRequested); const FText ProgressText = bDeletedAll ? FText::GetEmpty() : [&RequestResponse]() { TArray<FString> SessionNames; Algo::Transform(RequestResponse.NotOwnedByClient, SessionNames, [](const FDeletedSessionInfo& Skipped){ return Skipped.SessionName; }); return FText::FromString(FString::Join(SessionNames, TEXT(", "))); }(); Notification.SetComplete(Message, ProgressText, true); } else { Notification.SetComplete(LOCTEXT("FailedToDeleteSessionsFmt", "Failed to Delete Sessions"), RequestResponse.Reason, false); } return RequestResponse; })
```

<a id="sym-142457"></a>

## FConcertClient::BatchDeleteSessions::__anon82842d0e0e02

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1405 · function

```
FConcertClient::BatchDeleteSessions::__anon82842d0e0e02(const FConcertAdmin_BatchDeleteSessionResponse& RequestResponse)
```

Лямбда AST · строки 1405–1428

```
1404 Захват лямбды — [this, NumRequested = DeleteSessionRequest.SessionIds.Num(), Notification = MoveTemp(Notification)]
1406 Если (RequestResponse.ResponseCode == EConcertResponseCode::Success)
1408   Объявляет — const bool bDeletedAll = RequestResponse.DeletedItems.Num() == NumRequested;
1409   Объявляет — const FText Message = bDeletedAll ? FText::Format(LOCTEXT("DeletedSessionsFmt.All", "Deleted {0} Sessions"), RequestResponse.DeletedItems.Num()) : FText::Format(LOCTEXT("DeletedSessionsFmt.Some", "Deleted {0} of {1} Sessions"), RequestResponse.DeletedItems.Num(), NumRequested);
1412   Объявляет — const FText ProgressText = bDeletedAll ? FText::GetEmpty() : [&RequestResponse]() { TArray<FString> SessionNames; Algo::Transform(RequestResponse.NotOwnedByClient, SessionNames, [](const FDeletedSessionInfo& Skipped){ return Skipped.SessionName; }); return FText::FromString(FString::Join(SessionNames, TEXT(", "))); }();
1420   Вызывает Notification.SetComplete(Message, ProgressText, true)
1422 Иначе
1424   Вызывает Notification.SetComplete(LOCTEXT("FailedToDeleteSessionsFmt", "Failed to Delete Sessions"), RequestResponse.Reason, false)
1427 Возвращает RequestResponse
```

<a id="sym-142458"></a>

## FConcertClient::BatchDeleteSessions::__anon82842d0e0e02::__anon82842d0e0f02

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1415 · function

```
FConcertClient::BatchDeleteSessions::__anon82842d0e0e02::__anon82842d0e0f02()
```

Лямбда AST · строки 1415–1419

```
1414 Захват лямбды — [&RequestResponse]
1416 Объявляет — TArray<FString> SessionNames;
1417 Вызывает Algo::Transform(RequestResponse.NotOwnedByClient, SessionNames, [](const FDeletedSessionInfo& Skipped){ return Skipped.SessionName; })
1418 Возвращает FText::FromString(FString::Join(SessionNames, TEXT(", ")))
```

<a id="sym-142459"></a>

## FConcertClient::BatchDeleteSessions::__anon82842d0e0e02::__anon82842d0e0f02::__anon82842d0e1002

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1417 · function

```
FConcertClient::BatchDeleteSessions::__anon82842d0e0e02::__anon82842d0e0f02::__anon82842d0e1002(const FDeletedSessionInfo& Skipped)
```

Лямбда AST · строки 1417–1417

```
1417 Захват лямбды — []
1417 Возвращает Skipped.SessionName
```

<a id="sym-142460"></a>

## FConcertClient::DisconnectSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1431 · function

```
void FConcertClient::DisconnectSession()
```

AST · строки 1431–1439

```
1434 Вызывает AutoConnection.Reset()
1435 Вызывает InternalDisconnectSession()
1438 Вызывает PendingConnection.Reset()
```

<a id="sym-142461"></a>

## FConcertClient::GetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1441 · function

```
EConcertSendReceiveState FConcertClient::GetSendReceiveState() const
```

AST · строки 1441–1448

```
1443 Если (ClientSession.IsValid())
1445   Возвращает ClientSession->GetSendReceiveState()
1447 Возвращает EConcertSendReceiveState::Default
```

<a id="sym-142462"></a>

## FConcertClient::SetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1450 · function

```
void FConcertClient::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

AST · строки 1450–1456

```
1452 Если (ClientSession.IsValid())
1454   Вызывает ClientSession->SetSendReceiveState(InSendReceiveState)
```

<a id="sym-142463"></a>

## FConcertClient::IsOwnerOf

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1458 · function

```
bool FConcertClient::IsOwnerOf(const FConcertSessionInfo & InSessionInfo) const
```

AST · строки 1458–1461

```
1460 Возвращает ClientInfo.UserName == InSessionInfo.OwnerUserName && ClientInfo.DeviceName == InSessionInfo.OwnerDeviceName
```

<a id="sym-142464"></a>

## FConcertClient::GetCurrentSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1463 · function

```
TSharedPtr<IConcertClientSession> FConcertClient::GetCurrentSession() const
```

AST · строки 1463–1466

```
1465 Возвращает ClientSession
```

<a id="sym-142465"></a>

## FConcertClient::MountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1468 · function

```
TFuture<FConcertAdmin_MountSessionRepositoryResponse> FConcertClient::MountSessionRepository(const FGuid & ServerAdminEndpointId,const FString & RepositoryRootDir,const FGuid & RepositoryId,bool bCreateIfNotExist,bool bAsDefault) const
```

AST · строки 1468–1478

```
1470 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1472 Объявляет — FConcertAdmin_MountSessionRepositoryRequest MountRepositoryRequest;
1473 Записывает в MountRepositoryRequest.RepositoryId значение RepositoryId
1474 Записывает в MountRepositoryRequest.RepositoryRootDir значение RepositoryRootDir
1475 Записывает в MountRepositoryRequest.bCreateIfNotExist значение bCreateIfNotExist
1476 Записывает в MountRepositoryRequest.bAsServerDefault значение bAsDefault
1477 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_MountSessionRepositoryRequest, FConcertAdmin_MountSessionRepositoryResponse>(MountRepositoryRequest, ServerAdminEndpointId)
```

<a id="sym-142466"></a>

## FConcertClient::GetSessionRepositories

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1480 · function

```
TFuture<FConcertAdmin_GetSessionRepositoriesResponse> FConcertClient::GetSessionRepositories(const FGuid & ServerAdminEndpointId) const
```

AST · строки 1480–1486

```
1482 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1484 Объявляет — FConcertAdmin_GetSessionRepositoriesRequest GetRepositoryRequest;
1485 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_GetSessionRepositoriesRequest, FConcertAdmin_GetSessionRepositoriesResponse>(GetRepositoryRequest, ServerAdminEndpointId)
```

<a id="sym-142467"></a>

## FConcertClient::DropSessionRepositories

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1488 · function

```
TFuture<FConcertAdmin_DropSessionRepositoriesResponse> FConcertClient::DropSessionRepositories(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & RepositoryIds) const
```

AST · строки 1488–1495

```
1490 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1492 Объявляет — FConcertAdmin_DropSessionRepositoriesRequest DropRepositoryRequest;
1493 Записывает в DropRepositoryRequest.RepositoryIds значение RepositoryIds
1494 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_DropSessionRepositoriesRequest, FConcertAdmin_DropSessionRepositoriesResponse>(DropRepositoryRequest, ServerAdminEndpointId)
```

<a id="sym-142468"></a>

## FConcertClient::GetServerSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1497 · function

```
TFuture<FConcertAdmin_GetAllSessionsResponse> FConcertClient::GetServerSessions(const FGuid & ServerAdminEndpointId) const
```

AST · строки 1497–1503

```
1499 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1501 Объявляет — FConcertAdmin_GetAllSessionsRequest GetSessionsRequest = FConcertAdmin_GetAllSessionsRequest();
1502 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_GetAllSessionsRequest, FConcertAdmin_GetAllSessionsResponse>(GetSessionsRequest, ServerAdminEndpointId)
```

<a id="sym-142469"></a>

## FConcertClient::GetLiveSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1505 · function

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertClient::GetLiveSessions(const FGuid & ServerAdminEndpointId) const
```

AST · строки 1505–1511

```
1507 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1509 Объявляет — FConcertAdmin_GetLiveSessionsRequest GetLiveSessionsRequest;
1510 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_GetLiveSessionsRequest, FConcertAdmin_GetSessionsResponse>(GetLiveSessionsRequest, ServerAdminEndpointId)
```

<a id="sym-142470"></a>

## FConcertClient::GetArchivedSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1513 · function

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertClient::GetArchivedSessions(const FGuid & ServerAdminEndpointId) const
```

AST · строки 1513–1519

```
1515 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1517 Объявляет — FConcertAdmin_GetArchivedSessionsRequest GetArchivedSessionsRequest;
1518 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_GetArchivedSessionsRequest, FConcertAdmin_GetSessionsResponse>(GetArchivedSessionsRequest, ServerAdminEndpointId)
```

<a id="sym-142471"></a>

## FConcertClient::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1521 · function

```
TFuture<FConcertAdmin_GetSessionClientsResponse> FConcertClient::GetSessionClients(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

AST · строки 1521–1528

```
1523 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1525 Объявляет — FConcertAdmin_GetSessionClientsRequest GetSessionClientsRequest;
1526 Записывает в GetSessionClientsRequest.SessionId значение SessionId
1527 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_GetSessionClientsRequest, FConcertAdmin_GetSessionClientsResponse>(GetSessionClientsRequest, ServerAdminEndpointId)
```

<a id="sym-142472"></a>

## FConcertClient::GetSessionActivities

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1530 · function

```
TFuture<FConcertAdmin_GetSessionActivitiesResponse> FConcertClient::GetSessionActivities(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,bool bIncludeDetails) const
```

AST · строки 1530–1540

```
1532 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClient)
1534 Объявляет — FConcertAdmin_GetSessionActivitiesRequest GetSessionActivitiesRequest;
1535 Записывает в GetSessionActivitiesRequest.SessionId значение SessionId
1536 Записывает в GetSessionActivitiesRequest.FromActivityId значение FromActivityId
1537 Записывает в GetSessionActivitiesRequest.ActivityCount значение ActivityCount
1538 Записывает в GetSessionActivitiesRequest.bIncludeDetails значение bIncludeDetails
1539 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_GetSessionActivitiesRequest, FConcertAdmin_GetSessionActivitiesResponse>(GetSessionActivitiesRequest, ServerAdminEndpointId)
```

<a id="sym-142473"></a>

## FConcertClient::InternalCreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1542 · function

```
TFuture<EConcertResponseCode> FConcertClient::InternalCreateSession(const FGuid & ServerAdminEndpointId,const FConcertCreateSessionArgs & CreateSessionArgs,TUniquePtr<FAsyncTaskNotification> OngoingNotification)
```

AST · строки 1542–1588

```
1545 Записывает в LastConnectionError значение FConcertConnectionError()
1548 Вызывает PendingConnection.Reset()
1551 Объявляет — TArray<TUniquePtr<IConcertClientConnectionTask>> ConnectionTasks;
1554 Вызывает OnGetPreConnectionTasksDelegate.Broadcast(*this, ConnectionTasks)
1559 Объявляет — FConcertAdmin_CreateSessionRequest CreateSessionRequest;
1560 Записывает в CreateSessionRequest.SessionName значение CreateSessionArgs.SessionName
1561 Записывает в CreateSessionRequest.OwnerClientInfo значение ClientInfo
1562 Вызывает CreateSessionRequest.VersionInfo.Initialize(GetConfiguration()->ClientSettings.bSupportMixedBuildTypes)
1565 Вызывает CreateSessionRequest.SessionSettings.Initialize()
1566 Записывает в CreateSessionRequest.SessionSettings.ArchiveNameOverride значение CreateSessionArgs.ArchiveNameOverride
1568 Если (GetConfiguration()->ClientSettings.bEnableFileSharing)
1570   Записывает в CreateSessionRequest.FileShare значение UE::ConcertClient::Private::MakeFileSharingChallenge(FileSharingService, GetConfiguration()->ClientSettings.CloudFileSharingPath)
1573 Вызывает ConnectionTasks.Emplace(MakeUnique<FConcertClientCreateSessionTask>(this, MoveTemp(CreateSessionRequest), ServerAdminEndpointId))
1577 Объявляет — const FText SessionNameText = FText::FromString(CreateSessionArgs.SessionName);
1578 Объявляет — FConcertPendingConnection::FConfig PendingConnectionConfig;
1579 Записывает в PendingConnectionConfig.PendingTitleText значение FText::Format(LOCTEXT("CreatingSessionFmt", "Creating Session '{0}'..."), SessionNameText)
1580 Записывает в PendingConnectionConfig.SuccessTitleText значение FText::Format(LOCTEXT("CreatedSessionFmt", "Created Session '{0}'"), SessionNameText)
1581 Записывает в PendingConnectionConfig.FailureTitleText значение FText::Format(LOCTEXT("FailedToCreateSessionFmt", "Failed to Create Session '{0}'"), SessionNameText)
1582 Записывает в PendingConnectionConfig.KeepNotificationOpenOnError значение TAttribute<bool>::Create([KeepErrorOnScreen = !Settings->bRetryAutoConnectOnError] { return KeepErrorOnScreen; })
1583 Записывает в PendingConnectionConfig.bIsAutoConnection значение AutoConnection.IsValid()
1586 Записывает в PendingConnection значение MakeShared<FConcertPendingConnection>(this, PendingConnectionConfig)
1587 Возвращает PendingConnection->Execute(MoveTemp(ConnectionTasks), MoveTemp(OngoingNotification))
```

<a id="sym-142474"></a>

## FConcertClient::InternalCreateSession::__anon82842d0e1102

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1582 · function

```
FConcertClient::InternalCreateSession::__anon82842d0e1102
```

Лямбда AST · строки 1582–1582

```
1582 Захват лямбды — [KeepErrorOnScreen = !Settings->bRetryAutoConnectOnError]
1582 Возвращает KeepErrorOnScreen
```

<a id="sym-142475"></a>

## FConcertClient::InternalJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1590 · function

```
TFuture<EConcertResponseCode> FConcertClient::InternalJoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,TUniquePtr<FAsyncTaskNotification> OngoingNotification)
```

AST · строки 1590–1637

```
1593 Записывает в LastConnectionError значение FConcertConnectionError()
1596 Вызывает PendingConnection.Reset()
1599 Объявляет — TArray<TUniquePtr<IConcertClientConnectionTask>> ConnectionTasks;
1602 Вызывает OnGetPreConnectionTasksDelegate.Broadcast(*this, ConnectionTasks)
1605 Объявляет — TSharedRef<FText> ResolvedSessionName = MakeShared<FText>();
1610 Объявляет — FConcertAdmin_FindSessionRequest FindSessionRequest;
1611 Записывает в FindSessionRequest.SessionId значение SessionId
1612 Записывает в FindSessionRequest.OwnerClientInfo значение ClientInfo
1613 Вызывает FindSessionRequest.VersionInfo.Initialize(GetConfiguration()->ClientSettings.bSupportMixedBuildTypes)
1616 Вызывает FindSessionRequest.SessionSettings.Initialize()
1618 Если (GetConfiguration()->ClientSettings.bEnableFileSharing)
1620   Записывает в FindSessionRequest.FileShare значение UE::ConcertClient::Private::MakeFileSharingChallenge(FileSharingService, GetConfiguration()->ClientSettings.CloudFileSharingPath)
1623 Вызывает ConnectionTasks.Emplace(MakeUnique<FConcertClientJoinSessionTask>(this, MoveTemp(FindSessionRequest), ServerAdminEndpointId, ResolvedSessionName))
1627 Объявляет — FConcertPendingConnection::FConfig PendingConnectionConfig;
1628 Записывает в PendingConnectionConfig.PendingTitleText значение LOCTEXT("JoiningSession", "Joining Session...")
1629 Вызывает PendingConnectionConfig.SuccessTitleText.Bind(TAttribute<FText>::FGetter::CreateLambda([ResolvedSessionName]() { return FText::Format(LOCTEXT("JoinedSessionFmt", "Joined Session '{0}'"), *ResolvedSessionName); }))
1630 Вызывает PendingConnectionConfig.FailureTitleText.Bind(TAttribute<FText>::FGetter::CreateLambda([ResolvedSessionName]() { return ResolvedSessionName->IsEmpty() ? LOCTEXT("FailedToJoinSession", "Failed to Join Session") : FText::Format(LOCTEXT("FailedToJoinSessionFmt", "Failed to Join Session '{0}'"), *ResolvedSessionName); }))
1631 Записывает в PendingConnectionConfig.KeepNotificationOpenOnError значение TAttribute<bool>::Create([KeepErrorOnScreen = !Settings->bRetryAutoConnectOnError] { return KeepErrorOnScreen; })
1632 Записывает в PendingConnectionConfig.bIsAutoConnection значение AutoConnection.IsValid()
1635 Записывает в PendingConnection значение MakeShared<FConcertPendingConnection>(this, PendingConnectionConfig)
1636 Возвращает PendingConnection->Execute(MoveTemp(ConnectionTasks), MoveTemp(OngoingNotification))
```

<a id="sym-142476"></a>

## FConcertClient::InternalJoinSession::__anon82842d0e1202

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1629 · function

```
FConcertClient::InternalJoinSession::__anon82842d0e1202()
```

Лямбда AST · строки 1629–1629

```
1629 Захват лямбды — [ResolvedSessionName]
1629 Возвращает FText::Format(LOCTEXT("JoinedSessionFmt", "Joined Session '{0}'"), *ResolvedSessionName)
```

<a id="sym-142477"></a>

## FConcertClient::InternalJoinSession::__anon82842d0e1302

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1630 · function

```
FConcertClient::InternalJoinSession::__anon82842d0e1302()
```

Лямбда AST · строки 1630–1630

```
1630 Захват лямбды — [ResolvedSessionName]
1630 Возвращает ResolvedSessionName->IsEmpty() ? LOCTEXT("FailedToJoinSession", "Failed to Join Session") : FText::Format(LOCTEXT("FailedToJoinSessionFmt", "Failed to Join Session '{0}'"), *ResolvedSessionName)
```

<a id="sym-142478"></a>

## FConcertClient::InternalJoinSession::__anon82842d0e1402

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1631 · function

```
FConcertClient::InternalJoinSession::__anon82842d0e1402
```

Лямбда AST · строки 1631–1631

```
1631 Захват лямбды — [KeepErrorOnScreen = !Settings->bRetryAutoConnectOnError]
1631 Возвращает KeepErrorOnScreen
```

<a id="sym-142479"></a>

## FConcertClient::InternalCopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1639 · function

```
TFuture<EConcertResponseCode> FConcertClient::InternalCopySession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & CopySessionArgs,bool bRestoreOnlyConstraint,TUniquePtr<FAsyncTaskNotification> OngoingNotification)
```

AST · строки 1639–1684

```
1641 Объявляет — FConcertAdmin_CopySessionRequest CopySessionRequest;
1642 Записывает в CopySessionRequest.SessionId значение CopySessionArgs.SessionId
1643 Записывает в CopySessionRequest.SessionName значение CopySessionArgs.SessionName
1644 Записывает в CopySessionRequest.SessionFilter значение CopySessionArgs.SessionFilter
1645 Записывает в CopySessionRequest.bRestoreOnly значение bRestoreOnlyConstraint
1646 Записывает в CopySessionRequest.OwnerClientInfo значение ClientInfo
1647 Вызывает CopySessionRequest.VersionInfo.Initialize(GetConfiguration()->ClientSettings.bSupportMixedBuildTypes)
1650 Вызывает CopySessionRequest.SessionSettings.Initialize()
1651 Записывает в CopySessionRequest.SessionSettings.ArchiveNameOverride значение CopySessionArgs.ArchiveNameOverride
1653 Объявляет — TUniquePtr<FAsyncTaskNotification> Notification = MoveTemp(OngoingNotification);
1654 Если (!Notification.IsValid())
1656   Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1657   Записывает в NotificationConfig.bIsHeadless значение Settings->bIsHeadless
1658   Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1659   Записывает в NotificationConfig.TitleText значение bRestoreOnlyConstraint ? LOCTEXT("RestoringSession", "Restoring Session...") : LOCTEXT("CopyingSession", "Copying Session...")
1660   Записывает в NotificationConfig.LogCategory значение ConcertUtil::GetLogConcertPtr()
1661   Записывает в Notification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
1664 Возвращает ClientAdminEndpoint->SendRequest<FConcertAdmin_CopySessionRequest, FConcertAdmin_SessionInfoResponse>(CopySessionRequest, ServerAdminEndpointId) .Next([this, Notification = MoveTemp(Notification), bAutoConnect = CopySessionArgs.bAutoConnect, bRestoreOnly = bRestoreOnlyConstraint](const FConcertAdmin_SessionInfoResponse& RequestResponse) mutable { if (RequestResponse.ResponseCode == EConcertResponseCode::Success) { if (bAutoConnect) { InternalJoinSession(RequestResponse.ConcertEndpointId, RequestResponse.SessionInfo.SessionId, MoveTemp(Notification)); } else { Notification->SetComplete(FText::Format(bRestoreOnly ? LOCTEXT("RestoreSessionFmt", "Restored Session '{0}'") : LOCTEXT("CopySessionFmt", "Copied Session '{0}'"), FText::FromString(RequestResponse.SessionInfo.SessionName)), FText(), true); } } else { Notification->SetComplete(bRestoreOnly ? LOCTEXT("FailedToRestoreSession", "Failed to Restore Session") : LOCTEXT("FailedToCopySession", "Failed to Copy Session"), RequestResponse.Reason, false); } return RequestResponse.ResponseCode; })
```

<a id="sym-142480"></a>

## FConcertClient::InternalCopySession::__anon82842d0e1502

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1666 · function

```
FConcertClient::InternalCopySession::__anon82842d0e1502(const FConcertAdmin_SessionInfoResponse& RequestResponse)
```

Лямбда AST · строки 1666–1683

```
1665 Захват лямбды — [this, Notification = MoveTemp(Notification), bAutoConnect = CopySessionArgs.bAutoConnect, bRestoreOnly = bRestoreOnlyConstraint]
1667 Если (RequestResponse.ResponseCode == EConcertResponseCode::Success)
1669   Если (bAutoConnect)
1671     Вызывает InternalJoinSession(RequestResponse.ConcertEndpointId, RequestResponse.SessionInfo.SessionId, MoveTemp(Notification))
1673   Иначе
1675     Вызывает Notification->SetComplete(FText::Format(bRestoreOnly ? LOCTEXT("RestoreSessionFmt", "Restored Session '{0}'") : LOCTEXT("CopySessionFmt", "Copied Session '{0}'"), FText::FromString(RequestResponse.SessionInfo.SessionName)), FText(), true)
1678 Иначе
1680   Вызывает Notification->SetComplete(bRestoreOnly ? LOCTEXT("FailedToRestoreSession", "Failed to Restore Session") : LOCTEXT("FailedToCopySession", "Failed to Copy Session"), RequestResponse.Reason, false)
1682 Возвращает RequestResponse.ResponseCode
```

<a id="sym-142481"></a>

## FConcertClient::InternalDisconnectSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1686 · function

```
void FConcertClient::InternalDisconnectSession()
```

AST · строки 1686–1703

```
1688 Если (ClientSession.IsValid())
1690   Вызывает ClientSession->Disconnect()
1691   Вызывает OnSessionShutdownDelegate.Broadcast(ClientSession.ToSharedRef())
1692   Вызывает ClientSession->Shutdown()
1693   Вызывает ClientSession.Reset()
1696   Если (FileSharingService)
1698     Вызывает FileSharingService->SetEnabled(false)
1702 Записывает в bClientSessionPendingDestroy значение false
```

<a id="sym-142482"></a>

## FConcertClient::SetLastConnectionError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1705 · function

```
void FConcertClient::SetLastConnectionError(FConcertConnectionError LastError)
```

AST · строки 1705–1708

```
1707 Записывает в LastConnectionError значение MoveTemp(LastError)
```

<a id="sym-142483"></a>

## FConcertClient::OnEndFrame

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1710 · function

```
void FConcertClient::OnEndFrame()
```

AST · строки 1710–1717

```
1712 Если (bClientSessionPendingDestroy)
1714   Вызывает InternalDisconnectSession()
1715   Записывает в bClientSessionPendingDestroy значение false
```

<a id="sym-142484"></a>

## FConcertClient::CreateClientSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1719 · function

```
TFuture<EConcertResponseCode> FConcertClient::CreateClientSession(const FConcertSessionInfo & SessionInfo)
```

AST · строки 1719–1745

```
1721 Вызывает check(SessionInfo.SessionId.IsValid() && !SessionInfo.SessionName.IsEmpty())
1723 Вызывает InternalDisconnectSession()
1724 Записывает в ClientSession значение MakeShared<FConcertClientSession>( SessionInfo, ClientInfo, Settings->ClientSettings, EndpointProvider->CreateLocalEndpoint(SessionInfo.SessionName, Settings->EndpointSettings, [this](const FConcertEndpointContext& Context) { return ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertClientLogEvent().Broadcast(*this, Log); }); }), Paths.GetSessionWorkingDir(SessionInfo.SessionId))
1735 Вызывает OnSessionStartupDelegate.Broadcast(ClientSession.ToSharedRef())
1736 Вызывает ClientSession->OnConnectionChanged().AddRaw(this, &FConcertClient::HandleSessionConnectionChanged)
1737 Вызывает ClientSession->Startup()
1738 Вызывает ClientSession->Connect()
1741 Вызывает check(!ConnectionPromise.IsValid())
1742 Записывает в ConnectionPromise значение MakeUnique<TPromise<EConcertResponseCode>>()
1744 Возвращает ConnectionPromise->GetFuture()
```

<a id="sym-142485"></a>

## FConcertClient::CreateClientSession::__anon82842d0e1602

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1728 · function

```
FConcertClient::CreateClientSession::__anon82842d0e1602(const FConcertEndpointContext& Context)
```

Лямбда AST · строки 1728–1732

```
1728 Захват лямбды — [this]
1729 Возвращает ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertClientLogEvent().Broadcast(*this, Log); })
```

<a id="sym-142486"></a>

## FConcertClient::CreateClientSession::__anon82842d0e1602::__anon82842d0e1702

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1730 · function

```
FConcertClient::CreateClientSession::__anon82842d0e1602::__anon82842d0e1702(const FConcertLog& Log)
```

Лямбда AST · строки 1730–1731

```
1729 Захват лямбды — [this]
1730 Вызывает ConcertTransportEvents::OnConcertClientLogEvent().Broadcast(*this, Log)
```

<a id="sym-142487"></a>

## FConcertClient::HandleSessionConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1747 · function

```
void FConcertClient::HandleSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus Status)
```

AST · строки 1747–1767

```
1750 Если (Status == EConcertConnectionStatus::Disconnected)
1752   Записывает в bClientSessionPendingDestroy значение true
1753   Если (ConnectionPromise)
1755     Вызывает ConnectionPromise->SetValue(EConcertResponseCode::Failed)
1756     Вызывает ConnectionPromise.Reset()
1759 Иначе
1759   Если (Status == EConcertConnectionStatus::Connected)
1761     Вызывает check(ConnectionPromise.IsValid())
1762     Вызывает ConnectionPromise->SetValue(EConcertResponseCode::Success)
1763     Вызывает ConnectionPromise.Reset()
1766 Вызывает OnSessionConnectionChangedDelegate.Broadcast(InSession, Status)
```

<a id="sym-142488"></a>

## UE::ConcertClient::VPRoleEvaluator

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.cpp, строка 1771 · function

```
FOnConcertEvaluateHasRole & UE::ConcertClient::VPRoleEvaluator()
```

Границы Ctags · строки 1771–1775

```
1773 Объявляет — static FOnConcertEvaluateHasRole RoleEvaluator;
1774 Возвращает RoleEvaluator
```

<a id="sym-142489"></a>

## FConcertClientPaths::FConcertClientPaths

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 24 · prototype

```
FConcertClientPaths::FConcertClientPaths(const FString & InRole)
```

[Разбор связанной реализации](symbols-0143.md#sym-142397)

<a id="sym-142490"></a>

## FConcertClientPaths::GetWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 27 · function

```
const FString & FConcertClientPaths::GetWorkingDir() const
```

Границы Ctags · строки 27–30

```
29 Возвращает WorkingDir
```

<a id="sym-142491"></a>

## FConcertClientPaths::GetSessionWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 33 · function

```
FString FConcertClientPaths::GetSessionWorkingDir(const FGuid & InSessionId) const
```

AST · строки 33–36

```
35 Возвращает WorkingDir / InSessionId.ToString()
```

<a id="sym-142492"></a>

## FConcertClient::FConcertClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 47 · prototype

```
FConcertClient::FConcertClient(const FString & InRole,const TSharedPtr<IConcertEndpointProvider> & InEndpointProvider)
```

[Разбор связанной реализации](symbols-0143.md#sym-142416)

<a id="sym-142493"></a>

## FConcertClient::~FConcertClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 48 · prototype

```
FConcertClient::~FConcertClient()
```

[Разбор связанной реализации](symbols-0143.md#sym-142417)

<a id="sym-142494"></a>

## FConcertClient::GetRole

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 50 · prototype

```
const FString & FConcertClient::GetRole() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142418)

<a id="sym-142495"></a>

## FConcertClient::Configure

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 52 · prototype

```
void FConcertClient::Configure(const UConcertClientConfig * InSettings)
```

[Разбор связанной реализации](symbols-0143.md#sym-142419)

<a id="sym-142496"></a>

## FConcertClient::IsConfigured

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 53 · prototype

```
bool FConcertClient::IsConfigured() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142420)

<a id="sym-142497"></a>

## FConcertClient::GetConfiguration

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 54 · prototype

```
const UConcertClientConfig * FConcertClient::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142421)

<a id="sym-142498"></a>

## FConcertClient::GetClientInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 55 · prototype

```
const FConcertClientInfo & FConcertClient::GetClientInfo() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142422)

<a id="sym-142499"></a>

## FConcertClient::IsStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 57 · prototype

```
bool FConcertClient::IsStarted() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142423)

<a id="sym-142500"></a>

## FConcertClient::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 58 · prototype

```
void FConcertClient::Startup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142424)

<a id="sym-142501"></a>

## FConcertClient::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 59 · prototype

```
void FConcertClient::Shutdown()
```

[Разбор связанной реализации](symbols-0143.md#sym-142427)

<a id="sym-142502"></a>

## FConcertClient::IsDiscoveryEnabled

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 61 · prototype

```
bool FConcertClient::IsDiscoveryEnabled() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142428)

<a id="sym-142503"></a>

## FConcertClient::StartDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 62 · prototype

```
void FConcertClient::StartDiscovery()
```

[Разбор связанной реализации](symbols-0143.md#sym-142429)

<a id="sym-142504"></a>

## FConcertClient::StopDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 63 · prototype

```
void FConcertClient::StopDiscovery()
```

[Разбор связанной реализации](symbols-0143.md#sym-142431)

<a id="sym-142505"></a>

## FConcertClient::CanAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 65 · prototype

```
bool FConcertClient::CanAutoConnect() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142432)

<a id="sym-142506"></a>

## FConcertClient::IsAutoConnecting

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 66 · prototype

```
bool FConcertClient::IsAutoConnecting() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142433)

<a id="sym-142507"></a>

## FConcertClient::StartAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 67 · prototype

```
void FConcertClient::StartAutoConnect()
```

[Разбор связанной реализации](symbols-0143.md#sym-142434)

<a id="sym-142508"></a>

## FConcertClient::StopAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 68 · prototype

```
void FConcertClient::StopAutoConnect()
```

[Разбор связанной реализации](symbols-0143.md#sym-142435)

<a id="sym-142509"></a>

## FConcertClient::GetLastConnectionError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 69 · prototype

```
FConcertConnectionError FConcertClient::GetLastConnectionError() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142436)

<a id="sym-142510"></a>

## FConcertClient::GetKnownServers

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 71 · prototype

```
TArray<FConcertServerInfo> FConcertClient::GetKnownServers() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142437)

<a id="sym-142511"></a>

## FConcertClient::OnKnownServersUpdated

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 72 · prototype

```
FSimpleMulticastDelegate & FConcertClient::OnKnownServersUpdated()
```

[Разбор связанной реализации](symbols-0143.md#sym-142438)

<a id="sym-142512"></a>

## FConcertClient::OnSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 74 · prototype

```
FOnConcertClientSessionStartupOrShutdown & FConcertClient::OnSessionStartup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142439)

<a id="sym-142513"></a>

## FConcertClient::OnSessionShutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 75 · prototype

```
FOnConcertClientSessionStartupOrShutdown & FConcertClient::OnSessionShutdown()
```

[Разбор связанной реализации](symbols-0143.md#sym-142440)

<a id="sym-142514"></a>

## FConcertClient::OnGetPreConnectionTasks

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 77 · prototype

```
FOnConcertClientSessionGetPreConnectionTasks & FConcertClient::OnGetPreConnectionTasks()
```

[Разбор связанной реализации](symbols-0143.md#sym-142441)

<a id="sym-142515"></a>

## FConcertClient::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 78 · prototype

```
FOnConcertClientSessionConnectionChanged & FConcertClient::OnSessionConnectionChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142442)

<a id="sym-142516"></a>

## FConcertClient::SetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 79 · prototype

```
void FConcertClient::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

[Разбор связанной реализации](symbols-0143.md#sym-142443)

<a id="sym-142517"></a>

## FConcertClient::GetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 80 · prototype

```
TSharedPtr<IConcertFileSharingService> FConcertClient::GetFileSharingService() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142444)

<a id="sym-142518"></a>

## FConcertClient::GetSessionConnectionStatus

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 82 · prototype

```
EConcertConnectionStatus FConcertClient::GetSessionConnectionStatus() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142445)

<a id="sym-142519"></a>

## FConcertClient::CreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 83 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::CreateSession(const FGuid & ServerAdminEndpointId,const FConcertCreateSessionArgs & CreateSessionArgs)
```

[Разбор связанной реализации](symbols-0143.md#sym-142446)

<a id="sym-142520"></a>

## FConcertClient::JoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 84 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::JoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0143.md#sym-142447)

<a id="sym-142521"></a>

## FConcertClient::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 85 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::RestoreSession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & RestoreSessionArgs)
```

[Разбор связанной реализации](symbols-0143.md#sym-142448)

<a id="sym-142522"></a>

## FConcertClient::CopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 86 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::CopySession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & CopySessionArgs)
```

[Разбор связанной реализации](symbols-0143.md#sym-142449)

<a id="sym-142523"></a>

## FConcertClient::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 87 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::ArchiveSession(const FGuid & ServerAdminEndpointId,const FConcertArchiveSessionArgs & ArchiveSessionArgs)
```

[Разбор связанной реализации](symbols-0143.md#sym-142450)

<a id="sym-142524"></a>

## FConcertClient::RenameSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 88 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::RenameSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

[Разбор связанной реализации](symbols-0143.md#sym-142452)

<a id="sym-142525"></a>

## FConcertClient::DeleteSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 89 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::DeleteSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0143.md#sym-142454)

<a id="sym-142526"></a>

## FConcertClient::BatchDeleteSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 90 · prototype

```
TFuture<FConcertAdmin_BatchDeleteSessionResponse> FConcertClient::BatchDeleteSessions(const FGuid & ServerAdminEndpointId,const FConcertBatchDeleteSessionsArgs & BatchDeletionArgs)
```

[Разбор связанной реализации](symbols-0143.md#sym-142456)

<a id="sym-142527"></a>

## FConcertClient::DisconnectSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 91 · prototype

```
void FConcertClient::DisconnectSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142460)

<a id="sym-142528"></a>

## FConcertClient::GetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 93 · prototype

```
EConcertSendReceiveState FConcertClient::GetSendReceiveState() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142461)

<a id="sym-142529"></a>

## FConcertClient::SetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 94 · prototype

```
void FConcertClient::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

[Разбор связанной реализации](symbols-0143.md#sym-142462)

<a id="sym-142530"></a>

## FConcertClient::IsOwnerOf

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 96 · prototype

```
bool FConcertClient::IsOwnerOf(const FConcertSessionInfo & InSessionInfo) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142463)

<a id="sym-142531"></a>

## FConcertClient::GetCurrentSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 97 · prototype

```
TSharedPtr<IConcertClientSession> FConcertClient::GetCurrentSession() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142464)

<a id="sym-142532"></a>

## FConcertClient::MountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 99 · prototype

```
TFuture<FConcertAdmin_MountSessionRepositoryResponse> FConcertClient::MountSessionRepository(const FGuid & ServerAdminEndpointId,const FString & RepositoryRootDir,const FGuid & RepositoryId,bool bCreateIfNotExist,bool bAsDefault) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142465)

<a id="sym-142533"></a>

## FConcertClient::GetSessionRepositories

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 100 · prototype

```
TFuture<FConcertAdmin_GetSessionRepositoriesResponse> FConcertClient::GetSessionRepositories(const FGuid & ServerAdminEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142466)

<a id="sym-142534"></a>

## FConcertClient::DropSessionRepositories

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 101 · prototype

```
TFuture<FConcertAdmin_DropSessionRepositoriesResponse> FConcertClient::DropSessionRepositories(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & RepositoryIds) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142467)

<a id="sym-142535"></a>

## FConcertClient::GetServerSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 102 · prototype

```
TFuture<FConcertAdmin_GetAllSessionsResponse> FConcertClient::GetServerSessions(const FGuid & ServerAdminEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142468)

<a id="sym-142536"></a>

## FConcertClient::GetLiveSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 103 · prototype

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertClient::GetLiveSessions(const FGuid & ServerAdminEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142469)

<a id="sym-142537"></a>

## FConcertClient::GetArchivedSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 104 · prototype

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertClient::GetArchivedSessions(const FGuid & ServerAdminEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142470)

<a id="sym-142538"></a>

## FConcertClient::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 105 · prototype

```
TFuture<FConcertAdmin_GetSessionClientsResponse> FConcertClient::GetSessionClients(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142471)

<a id="sym-142539"></a>

## FConcertClient::GetSessionActivities

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 106 · prototype

```
TFuture<FConcertAdmin_GetSessionActivitiesResponse> FConcertClient::GetSessionActivities(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,bool bIncludeDetails) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142472)

<a id="sym-142540"></a>

## FConcertClient::InternalCreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 117 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::InternalCreateSession(const FGuid & ServerAdminEndpointId,const FConcertCreateSessionArgs & CreateSessionArgs,TUniquePtr<FAsyncTaskNotification> OngoingNotification=nullptr)
```

[Разбор связанной реализации](symbols-0143.md#sym-142473)

<a id="sym-142541"></a>

## FConcertClient::InternalJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 118 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::InternalJoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,TUniquePtr<FAsyncTaskNotification> OngoingNotification=nullptr)
```

[Разбор связанной реализации](symbols-0143.md#sym-142475)

<a id="sym-142542"></a>

## FConcertClient::InternalCopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 119 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::InternalCopySession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & CopySessionArgs,bool bRestoreOnlyConstraint,TUniquePtr<FAsyncTaskNotification> OngoingNotification=nullptr)
```

[Разбор связанной реализации](symbols-0143.md#sym-142479)

<a id="sym-142543"></a>

## FConcertClient::InternalDisconnectSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 120 · prototype

```
void FConcertClient::InternalDisconnectSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142481)

<a id="sym-142544"></a>

## FConcertClient::SetLastConnectionError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 123 · prototype

```
void FConcertClient::SetLastConnectionError(FConcertConnectionError LastError)
```

[Разбор связанной реализации](symbols-0143.md#sym-142482)

Комментарий исходника

```
Set the connection error.
```

<a id="sym-142545"></a>

## FConcertClient::OnEndFrame

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 126 · prototype

```
void FConcertClient::OnEndFrame()
```

[Разбор связанной реализации](symbols-0143.md#sym-142483)

<a id="sym-142546"></a>

## FConcertClient::CreateClientSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 129 · prototype

```
TFuture<EConcertResponseCode> FConcertClient::CreateClientSession(const FConcertSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0143.md#sym-142484)

Комментарий исходника

```
Create a Concert client session based on the session information provided. The future is set when the client connection is established or has failed.
```

<a id="sym-142547"></a>

## FConcertClient::HandleSessionConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClient.h, строка 132 · prototype

```
void FConcertClient::HandleSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus Status)
```

[Разбор связанной реализации](symbols-0143.md#sym-142487)

Комментарий исходника

```
Internal handler bound to the current session (if any) to propagate via our own OnSessionConnectionChanged delegate
```

<a id="sym-142548"></a>

## FConcertClientModule::StartupModule

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientModule.cpp, строка 18 · function

```
void FConcertClientModule::StartupModule()
```

AST · строки 18–21

```
20 Записывает в EndpointProvider значение IConcertTransportModule::Get().CreateEndpointProvider()
```

<a id="sym-142549"></a>

## FConcertClientModule::ShutdownModule

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientModule.cpp, строка 23 · function

```
void FConcertClientModule::ShutdownModule()
```

Передаёт управление EndpointProvider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает EndpointProvider.Reset()
```

<a id="sym-142550"></a>

## FConcertClientModule::CreateClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientModule.cpp, строка 28 · function

```
IConcertClientRef FConcertClientModule::CreateClient(const FString & InRole)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FConcertClient, ESPMode::ThreadSafe>(InRole, EndpointProvider)
```

<a id="sym-142551"></a>

## FConcertClientSession::FConcertClientSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 21 · function

```
FConcertClientSession::FConcertClientSession(const FConcertSessionInfo & InSessionInfo,const FConcertClientInfo & InClientInfo,const FConcertClientSettings & InSettings,TSharedPtr<IConcertLocalEndpoint> InClientSessionEndpoint,const FString & InSessionDirectory)
```

AST · строки 21–31

```
22 Инициализирует — : FConcertSessionCommonImpl(InSessionInfo) , ClientInfo(InClientInfo) , ConnectionStatus(EConcertConnectionStatus::Disconnected) , ClientSessionEndpoint(MoveTemp(InClientSessionEndpoint)) , LastConnectionTick(0) , SessionTickFrequency(0, 0, InSettings.SessionTickFrequencySeconds) , SessionDirectory(InSessionDirectory)
30 Записывает в SendReceiveState значение GetDefaultSendReceiveState()
```

<a id="sym-142552"></a>

## FConcertClientSession::~FConcertClientSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 33 · function

```
FConcertClientSession::~FConcertClientSession()
```

AST · строки 33–37

```
36 Вызывает check(!SessionTick.IsValid())
```

<a id="sym-142553"></a>

## UE::ConcertClientSession::Private::SendAnalyticsSessionStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 41 · function

```
void UE::ConcertClientSession::Private::SendAnalyticsSessionStarted(const FString & SessionIdString)
```

AST · строки 41–51

```
43 Если (!FEngineAnalytics::IsAvailable())
45   Завершает вызов без значения
47 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
48 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SessionID"), SessionIdString))
50 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Usage.MultiUser.SessionStarted"), EventAttributes)
```

<a id="sym-142554"></a>

## FConcertClientSession::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 54 · function

```
void FConcertClientSession::Startup()
```

AST · строки 54–87

```
57 Если (!SessionTick.IsValid())
59   Вызывает CommonStartup()
62   Вызывает ClientSessionEndpoint->OnRemoteEndpointConnectionChanged().AddRaw(this, &FConcertClientSession::HandleRemoteConnectionChanged)
65   Вызывает ClientSessionEndpoint->RegisterEventHandler<FConcertSession_JoinSessionResultEvent>(this, &FConcertClientSession::HandleJoinSessionResultEvent)
66   Вызывает ClientSessionEndpoint->RegisterEventHandler<FConcertSession_ClientListUpdatedEvent>(this, &FConcertClientSession::HandleClientListUpdatedEvent)
67   Вызывает ClientSessionEndpoint->RegisterEventHandler<FConcertSession_SessionRenamedEvent>(this, &FConcertClientSession::HandleSessionRenamedEvent)
68   Вызывает ClientSessionEndpoint->RegisterEventHandler<FConcertSession_UpdateClientInfoEvent>(this, &FConcertClientSession::HandleClientInfoUpdatedEvent)
71   Вызывает ClientSessionEndpoint->RegisterEventHandler<FConcertSession_CustomEvent>(this, &FConcertClientSession::CommonHandleCustomEvent)
72   Вызывает ClientSessionEndpoint->RegisterRequestHandler<FConcertSession_CustomRequest, FConcertSession_CustomResponse>(this, &FConcertClientSession::CommonHandleCustomRequest)
75   Записывает в SessionTick значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ClientSession"), 0, [this](float DeltaSeconds) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertClientSession_Tick); const FDateTime UtcNow = FDateTime::UtcNow(); TickConnection(DeltaSeconds, UtcNow); return true; })
83   Объявляет — FString SessionIdString = SessionInfo.SessionId.ToString();
84   Вызывает UE_LOGF(LogConcert, Display, "Initialized Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionIdString, *SessionInfo.OwnerUserName)
85   Вызывает UE::ConcertClientSession::Private::SendAnalyticsSessionStarted(SessionIdString)
```

<a id="sym-142555"></a>

## FConcertClientSession::Startup::__anon923055720102

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 76 · function

```
FConcertClientSession::Startup::__anon923055720102(float DeltaSeconds)
```

Лямбда AST · строки 76–81

```
75 Захват лямбды — [this]
77 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertClientSession_Tick)
78 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
79 Вызывает TickConnection(DeltaSeconds, UtcNow)
80 Возвращает true
```

<a id="sym-142556"></a>

## FConcertClientSession::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 89 · function

```
void FConcertClientSession::Shutdown()
```

AST · строки 89–114

```
91 Если (SessionTick.IsValid())
94   Вызывает ClientSessionEndpoint->OnRemoteEndpointConnectionChanged().RemoveAll(this)
97   Вызывает ClientSessionEndpoint->UnregisterEventHandler<FConcertSession_JoinSessionResultEvent>()
98   Вызывает ClientSessionEndpoint->UnregisterEventHandler<FConcertSession_ClientListUpdatedEvent>()
99   Вызывает ClientSessionEndpoint->UnregisterEventHandler<FConcertSession_SessionRenamedEvent>()
100   Вызывает ClientSessionEndpoint->UnregisterEventHandler<FConcertSession_UpdateClientInfoEvent>()
103   Вызывает ClientSessionEndpoint->UnregisterEventHandler<FConcertSession_CustomEvent>()
104   Вызывает ClientSessionEndpoint->UnregisterRequestHandler<FConcertSession_CustomRequest>()
107   Вызывает FTSTicker::RemoveTicker(SessionTick)
108   Вызывает SessionTick.Reset()
110   Вызывает CommonShutdown()
112   Вызывает UE_LOGF(LogConcert, Display, "Shutdown Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
```

<a id="sym-142557"></a>

## FConcertClientSession::Connect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 116 · function

```
void FConcertClientSession::Connect()
```

AST · строки 116–126

```
118 Если (ConnectionStatus == EConcertConnectionStatus::Disconnected)
121   Записывает в ConnectionStatus значение EConcertConnectionStatus::Connecting
122   Вызывает OnConnectionChangedDelegate.Broadcast(*this, ConnectionStatus)
123   Вызывает UE_LOGF(LogConcert, Display, "Connecting to Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
124   Вызывает SendConnectionRequest()
```

<a id="sym-142558"></a>

## FConcertClientSession::Disconnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 128 · function

```
void FConcertClientSession::Disconnect()
```

AST · строки 128–144

```
130 Если (ConnectionStatus != EConcertConnectionStatus::Disconnected)
132   Если (ConnectionStatus == EConcertConnectionStatus::Connected)
134     Вызывает SendDisconnection()
136   Записывает в ConnectionStatus значение EConcertConnectionStatus::Disconnected
137   Вызывает UpdateSessionClients(TArray<FConcertSessionClientInfo>())
140   Вызывает OnConnectionChangedDelegate.Broadcast(*this, ConnectionStatus)
142   Вызывает UE_LOGF(LogConcert, Display, "Disconnected from Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
```

<a id="sym-142559"></a>

## FConcertClientSession::GetDefaultSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 146 · function

```
EConcertSendReceiveState FConcertClientSession::GetDefaultSendReceiveState()
```

AST · строки 146–168

```
148 Объявляет — FOnConcertEvaluateHasRole& OnEvaluateRole = UE::ConcertClient::VPRoleEvaluator();
149 Если (!OnEvaluateRole.IsBound())
151   Возвращает EConcertSendReceiveState::Default
154 Объявляет — const UConcertClientConfig* ClientConfig = GetDefault<UConcertClientConfig>();
155 Объявляет — const bool bIsReadOnly = OnEvaluateRole.Execute(ClientConfig->ReadOnlyAssignment);
156 Объявляет — const bool bIsSendOnly = OnEvaluateRole.Execute(ClientConfig->SendOnlyAssignment);
159 Если (bIsSendOnly && !bIsReadOnly)
161   Возвращает EConcertSendReceiveState::SendOnly
163 Если (bIsReadOnly && !bIsSendOnly)
165   Возвращает EConcertSendReceiveState::ReceiveOnly
167 Возвращает EConcertSendReceiveState::Default
```

<a id="sym-142560"></a>

## FConcertClientSession::GetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 170 · function

```
EConcertSendReceiveState FConcertClientSession::GetSendReceiveState() const
```

AST · строки 170–173

```
172 Возвращает SendReceiveState
```

<a id="sym-142561"></a>

## LogSendReceiveStateChange

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 175 · function

```
void LogSendReceiveStateChange(FConcertSessionInfo SessionInfo,EConcertSendReceiveState InState)
```

AST · строки 175–197

```
179 Объявляет — FString State = [InState]() { if (InState == EConcertSendReceiveState::Default) { return FString("Resumed"); } else if (InState == EConcertSendReceiveState::SendOnly) { return FString("SendOnly"); } return FString("ReceiveOnly"); }();
191 Вызывает UE_LOGF(LogConcert, Display, "%ls Concert session '%ls' (Id: %ls, Owner: %ls).", *State, *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
```

<a id="sym-142562"></a>

## LogSendReceiveStateChange::__anon923055720202

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 180 · function

```
LogSendReceiveStateChange::__anon923055720202()
```

Лямбда AST · строки 180–190

```
179 Захват лямбды — [InState]
181 Если (InState == EConcertSendReceiveState::Default)
183   Возвращает FString("Resumed")
185 Иначе
185   Если (InState == EConcertSendReceiveState::SendOnly)
187     Возвращает FString("SendOnly")
189 Возвращает FString("ReceiveOnly")
```

<a id="sym-142563"></a>

## FConcertClientSession::SetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 199 · function

```
void FConcertClientSession::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

AST · строки 199–203

```
201 Записывает в SendReceiveState значение InSendReceiveState
202 Вызывает LogSendReceiveStateChange(SessionInfo, SendReceiveState)
```

<a id="sym-142564"></a>

## FConcertClientSession::OnTick

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 205 · function

```
FOnConcertClientSessionTick & FConcertClientSession::OnTick()
```

Границы Ctags · строки 205–208

```
207 Возвращает OnTickDelegate
```

<a id="sym-142565"></a>

## FConcertClientSession::OnConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 210 · function

```
FOnConcertClientSessionConnectionChanged & FConcertClientSession::OnConnectionChanged()
```

Границы Ctags · строки 210–213

```
212 Возвращает OnConnectionChangedDelegate
```

<a id="sym-142566"></a>

## FConcertClientSession::OnSessionClientChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 215 · function

```
FOnConcertClientSessionClientChanged & FConcertClientSession::OnSessionClientChanged()
```

Границы Ctags · строки 215–218

```
217 Возвращает OnSessionClientChangedDelegate
```

<a id="sym-142567"></a>

## FConcertClientSession::OnSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 220 · function

```
FOnConcertSessionRenamed & FConcertClientSession::OnSessionRenamed()
```

Границы Ctags · строки 220–223

```
222 Возвращает OnSessionRenamedDelegate
```

<a id="sym-142568"></a>

## FConcertClientSession::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 225 · function

```
FString FConcertClientSession::GetSessionWorkingDirectory() const
```

AST · строки 225–228

```
227 Возвращает SessionDirectory
```

<a id="sym-142569"></a>

## FConcertClientSession::SendNextCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 230 · function

```
void FConcertClientSession::SendNextCustomEvent(const FConcertSequencedCustomEventManager::FPendingCustomEvent & PendingEvent)
```

Передаёт управление ClientSessionEndpoint->SendEvent с аргументами PendingEvent.CustomEvent, PendingEvent.ServerEndpointId, PendingEvent.Flags, PendingEvent.Annotations. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает ClientSessionEndpoint->SendEvent(PendingEvent.CustomEvent, PendingEvent.ServerEndpointId, PendingEvent.Flags, PendingEvent.Annotations)
```

<a id="sym-142570"></a>

## FConcertClientSession::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 235 · function

```
void FConcertClientSession::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InSequenceId)
```

AST · строки 235–287

```
237 Если (DestinationEndpointIds.Num() == 0)
239   Если (InSequenceId)
241     Вызывает CustomEventSequenceManager.RemoveSequencedEvent(*InSequenceId)
243   Завершает вызов без значения
246 Если (ConnectionStatus == EConcertConnectionStatus::Disconnected)
248   Завершает вызов без значения
252 Объявляет — FConcertSession_CustomEvent CustomEvent;
253 Вызывает CommonBuildCustomEvent(EventType, EventData, GetSessionClientEndpointId(), DestinationEndpointIds, CustomEvent)
256 Объявляет — TMap<FName, FString> Annotations;
257 Если (EnumHasAnyFlags(Flags, EConcertMessageFlags::UniqueId))
259   Вызывает Annotations.Add(ConcertClientMessageIdName, FGuid::NewGuid().ToString())
262 Операция — using FPendingEvent = FConcertSequencedCustomEventManager::FPendingCustomEvent;
263 Объявляет — FPendingEvent InEvent{ MoveTemp(CustomEvent), Flags, MoveTemp(Annotations), SessionInfo.ServerEndpointId };
270 Объявляет — const bool bNotReliablyOrdered = !EnumHasAnyFlags(Flags, EConcertMessageFlags::ReliableOrdered);
271 Объявляет — const bool bHasCustomEventsPending = CustomEventSequenceManager.HasEventsPending();
273 Если (!bHasCustomEventsPending || bNotReliablyOrdered)
276   Вызывает SendNextCustomEvent(InEvent)
277   Завершает вызов без значения
280 Объявляет — FConcertSequencedCustomEvent EventId = InSequenceId ? *InSequenceId : CustomEventSequenceManager.AddSequencedCustomEvent();
281 Вызывает CustomEventSequenceManager.FillPendingSequenceEvent(EventId, MoveTemp(InEvent))
283 Цикл с условием — while (TOptional<FPendingEvent> NextToSend = CustomEventSequenceManager.PopSendEvent())
285   Вызывает SendNextCustomEvent(*NextToSend)
```

<a id="sym-142571"></a>

## FConcertClientSession::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 289 · function

```
void FConcertClientSession::InternalSendCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & DestinationEndpointId,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

AST · строки 289–304

```
294 Объявляет — FConcertSession_CustomRequest CustomRequest;
295 Вызывает CommonBuildCustomRequest(RequestType, RequestData, GetSessionClientEndpointId(), DestinationEndpointId, CustomRequest)
298 Вызывает ClientSessionEndpoint->SendRequest<FConcertSession_CustomRequest, FConcertSession_CustomResponse>(CustomRequest, SessionInfo.ServerEndpointId) .Next([Handler](const FConcertSession_CustomResponse& Response) { // Handle the response CommonHandleCustomResponse(Response, Handler); })
```

<a id="sym-142572"></a>

## FConcertClientSession::InternalSendCustomRequest::__anon923055720302

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 300 · function

```
FConcertClientSession::InternalSendCustomRequest::__anon923055720302(const FConcertSession_CustomResponse& Response)
```

Лямбда AST · строки 300–303

```
299 Захват лямбды — [Handler]
302 Вызывает CommonHandleCustomResponse(Response, Handler)
```

<a id="sym-142573"></a>

## FConcertClientSession::UpdateLocalClientInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 306 · function

```
void FConcertClientSession::UpdateLocalClientInfo(const FConcertClientInfoUpdate & UpdatedFields)
```

AST · строки 306–316

```
308 Объявляет — bool bUpdated = UpdatedFields.ApplyTo(ClientInfo);
309 Если (bUpdated)
312   Объявляет — FConcertSession_UpdateClientInfoEvent ClientInfoUpdateEvent;
313   Записывает в ClientInfoUpdateEvent.SessionClient значение FConcertSessionClientInfo{GetSessionClientEndpointId(), ClientInfo}
314   Вызывает ClientSessionEndpoint->SendEvent(ClientInfoUpdateEvent, SessionInfo.ServerEndpointId)
```

<a id="sym-142574"></a>

## FConcertClientSession::HandleClientInfoUpdatedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 318 · function

```
void FConcertClientSession::HandleClientInfoUpdatedEvent(const FConcertMessageContext & Context)
```

AST · строки 318–326

```
320 Объявляет — const FConcertSession_UpdateClientInfoEvent* Message = Context.GetMessage<FConcertSession_UpdateClientInfoEvent>();
321 Если (FSessionClient* SessionClient = SessionClients.Find(Message->SessionClient.ClientEndpointId))
323   Записывает в SessionClient->ClientInfo.ClientInfo значение Message->SessionClient.ClientInfo
324   Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Updated, SessionClient->ClientInfo)
```

<a id="sym-142575"></a>

## FConcertClientSession::HandleRemoteConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 328 · function

```
void FConcertClientSession::HandleRemoteConnectionChanged(const FConcertEndpointContext & RemoteEndpointContext,EConcertRemoteEndpointConnection Connection)
```

AST · строки 328–334

```
330 Если (RemoteEndpointContext.EndpointId == SessionInfo.ServerEndpointId && (Connection == EConcertRemoteEndpointConnection::TimedOut || Connection == EConcertRemoteEndpointConnection::ClosedRemotely))
332   Вызывает Disconnect()
```

<a id="sym-142576"></a>

## FConcertClientSession::HandleJoinSessionResultEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 336 · function

```
void FConcertClientSession::HandleJoinSessionResultEvent(const FConcertMessageContext & Context)
```

AST · строки 336–372

```
338 Объявляет — const FConcertSession_JoinSessionResultEvent* Message = Context.GetMessage<FConcertSession_JoinSessionResultEvent>();
341 Если (Message->SessionServerEndpointId != SessionInfo.ServerEndpointId)
343   Завершает вызов без значения
347 Если (ConnectionStatus != EConcertConnectionStatus::Connecting)
349   Завершает вызов без значения
353 Вызывает check(Message->ConcertProtocolVersion == EConcertMessageVersion::LatestVersion)
356 Выбор ветви — switch (Message->ConnectionResult)
359   Ветка EConcertConnectionResult::ConnectionRefused
360     Записывает в ConnectionStatus значение EConcertConnectionStatus::Disconnected
361     Вызывает OnConnectionChangedDelegate.Broadcast(*this, ConnectionStatus)
362     Вызывает UE_LOGF(LogConcert, Display, "Disconnected from Concert session '%ls' (Id: %ls, Owner: %ls): Connection Refused.", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
363     Выходит из ближайшего цикла или switch — break;
364   Ветка EConcertConnectionResult::AlreadyConnected
366   Ветка EConcertConnectionResult::ConnectionAccepted
367     Вызывает ConnectionAccepted(Message->SessionClients)
368     Выходит из ближайшего цикла или switch — break;
369   Ветка default
370     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-142577"></a>

## FConcertClientSession::HandleClientListUpdatedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 374 · function

```
void FConcertClientSession::HandleClientListUpdatedEvent(const FConcertMessageContext & Context)
```

AST · строки 374–381

```
376 Объявляет — const FConcertSession_ClientListUpdatedEvent* Message = Context.GetMessage<FConcertSession_ClientListUpdatedEvent>();
378 Вызывает check(Message->ConcertEndpointId == SessionInfo.ServerEndpointId)
380 Вызывает UpdateSessionClients(Message->SessionClients)
```

<a id="sym-142578"></a>

## FConcertClientSession::HandleSessionRenamedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 383 · function

```
void FConcertClientSession::HandleSessionRenamedEvent(const FConcertMessageContext & Context)
```

AST · строки 383–391

```
385 Объявляет — const FConcertSession_SessionRenamedEvent* Message = Context.GetMessage<FConcertSession_SessionRenamedEvent>();
386 Вызывает check(Message->ConcertEndpointId == SessionInfo.ServerEndpointId)
388 Объявляет — FString OldName = SessionInfo.SessionName;
389 Записывает в SessionInfo.SessionName значение Message->NewName
390 Вызывает OnSessionRenamedDelegate.Broadcast(OldName, Message->NewName)
```

<a id="sym-142579"></a>

## FConcertClientSession::TickConnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 393 · function

```
void FConcertClientSession::TickConnection(float DeltaSeconds,const FDateTime & UtcNow)
```

AST · строки 393–414

```
395 Если (LastConnectionTick + SessionTickFrequency <= UtcNow)
397   Выбор ветви — switch (ConnectionStatus)
399     Ветка EConcertConnectionStatus::Connecting
400       Вызывает SendConnectionRequest()
401       Выходит из ближайшего цикла или switch — break;
402     Ветка default
404       Выходит из ближайшего цикла или switch — break;
406   Записывает в LastConnectionTick значение UtcNow
410 Если (ConnectionStatus == EConcertConnectionStatus::Connected)
412   Вызывает OnTickDelegate.Broadcast(*this, DeltaSeconds)
```

<a id="sym-142580"></a>

## FConcertClientSession::SendConnectionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 416 · function

```
void FConcertClientSession::SendConnectionRequest()
```

AST · строки 416–423

```
418 Объявляет — FConcertSession_DiscoverAndJoinSessionEvent DiscoverAndJoinSessionEvent;
419 Записывает в DiscoverAndJoinSessionEvent.ConcertProtocolVersion значение EConcertMessageVersion::LatestVersion
420 Записывает в DiscoverAndJoinSessionEvent.SessionServerEndpointId значение SessionInfo.ServerEndpointId
421 Записывает в DiscoverAndJoinSessionEvent.ClientInfo значение ClientInfo
422 Вызывает ClientSessionEndpoint->PublishEvent(DiscoverAndJoinSessionEvent)
```

<a id="sym-142581"></a>

## FConcertClientSession::SendDisconnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 425 · function

```
void FConcertClientSession::SendDisconnection()
```

AST · строки 425–430

```
427 Объявляет — FConcertSession_LeaveSessionEvent LeaveSessionEvent;
428 Записывает в LeaveSessionEvent.SessionServerEndpointId значение SessionInfo.ServerEndpointId
429 Вызывает ClientSessionEndpoint->SendEvent(LeaveSessionEvent, SessionInfo.ServerEndpointId)
```

<a id="sym-142582"></a>

## FConcertClientSession::ConnectionAccepted

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 432 · function

```
void FConcertClientSession::ConnectionAccepted(const TArray<FConcertSessionClientInfo> & InSessionClients)
```

AST · строки 432–443

```
434 Вызывает check(ConnectionStatus != EConcertConnectionStatus::Connected)
435 Записывает в ConnectionStatus значение EConcertConnectionStatus::Connected
438 Вызывает OnConnectionChangedDelegate.Broadcast(*this, ConnectionStatus)
440 Вызывает UE_LOGF(LogConcert, Display, "Connected to Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
442 Вызывает UpdateSessionClients(InSessionClients)
```

<a id="sym-142583"></a>

## FConcertClientSession::UpdateSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.cpp, строка 445 · function

```
void FConcertClientSession::UpdateSessionClients(const TArray<FConcertSessionClientInfo> & InSessionClients)
```

AST · строки 445–483

```
448 Объявляет — TSet<FGuid> AvailableClientIds;
449 Вызывает AvailableClientIds.Reserve(InSessionClients.Num())
450 Перебор — for (const FConcertSessionClientInfo& SessionClientInfo : InSessionClients)
452   Если (ClientSessionEndpoint->GetEndpointContext().EndpointId != SessionClientInfo.ClientEndpointId)
454     Вызывает AvailableClientIds.Add(SessionClientInfo.ClientEndpointId)
456     Если (SessionClients.Contains(SessionClientInfo.ClientEndpointId))
461     Иначе
463       Объявляет — const FSessionClient& SessionClient = SessionClients.Add(SessionClientInfo.ClientEndpointId, FSessionClient{ SessionClientInfo, MakeShared<FConcertScratchpad, ESPMode::ThreadSafe>() });
464       Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Connected, SessionClientInfo)
465       Вызывает UE_LOGF(LogConcert, Display, "User '%ls' (Endpoint: %ls) joined Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionClient.ClientInfo.ClientInfo.UserName, *SessionClient.ClientInfo.ClientEndpointId.ToString(), *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
471 Цикл — for (auto SessionClientIt = SessionClients.CreateIterator(); SessionClientIt; ++SessionClientIt)
473   Если (!AvailableClientIds.Contains(SessionClientIt.Key()))
476     Объявляет — FSessionClient SessionClient = MoveTemp(SessionClientIt.Value());
477     Вызывает SessionClientIt.RemoveCurrent()
479     Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Disconnected, SessionClient.ClientInfo)
480     Вызывает UE_LOGF(LogConcert, Display, "User '%ls' (Endpoint: %ls) left Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionClient.ClientInfo.ClientInfo.UserName, *SessionClient.ClientInfo.ClientEndpointId.ToString(), *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
```

<a id="sym-142584"></a>

## FConcertClientSession::FConcertClientSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 22 · prototype

```
FConcertClientSession::FConcertClientSession(const FConcertSessionInfo & InSessionInfo,const FConcertClientInfo & InClientInfo,const FConcertClientSettings & InSettings,TSharedPtr<IConcertLocalEndpoint> InClientSessionEndpoint,const FString & InSessionDirectory)
```

[Разбор связанной реализации](symbols-0143.md#sym-142551)

<a id="sym-142585"></a>

## FConcertClientSession::~FConcertClientSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 23 · prototype

```
FConcertClientSession::~FConcertClientSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142552)

<a id="sym-142586"></a>

## FConcertClientSession::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 25 · prototype

```
void FConcertClientSession::Startup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142554)

<a id="sym-142587"></a>

## FConcertClientSession::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 26 · prototype

```
void FConcertClientSession::Shutdown()
```

[Разбор связанной реализации](symbols-0143.md#sym-142556)

<a id="sym-142588"></a>

## FConcertClientSession::GetId

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 28 · function

```
const FGuid & FConcertClientSession::GetId() const
```

Возвращает результат CommonGetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–31

```
30 Возвращает CommonGetId()
```

<a id="sym-142589"></a>

## FConcertClientSession::GetName

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 33 · function

```
const FString & FConcertClientSession::GetName() const
```

Возвращает результат CommonGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–36

```
35 Возвращает CommonGetName()
```

<a id="sym-142590"></a>

## FConcertClientSession::GetSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 38 · function

```
const FConcertSessionInfo & FConcertClientSession::GetSessionInfo() const
```

Возвращает результат CommonGetSessionInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает CommonGetSessionInfo()
```

<a id="sym-142591"></a>

## FConcertClientSession::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 43 · function

```
TArray<FGuid> FConcertClientSession::GetSessionClientEndpointIds() const
```

Возвращает результат CommonGetSessionClientEndpointIds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает CommonGetSessionClientEndpointIds()
```

<a id="sym-142592"></a>

## FConcertClientSession::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 48 · function

```
TArray<FConcertSessionClientInfo> FConcertClientSession::GetSessionClients() const
```

Возвращает результат CommonGetSessionClients без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает CommonGetSessionClients()
```

<a id="sym-142593"></a>

## FConcertClientSession::FindSessionClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 53 · function

```
bool FConcertClientSession::FindSessionClient(const FGuid & EndpointId,FConcertSessionClientInfo & OutSessionClientInfo) const
```

Возвращает результат CommonFindSessionClient с аргументами EndpointId, OutSessionClientInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает CommonFindSessionClient(EndpointId, OutSessionClientInfo)
```

<a id="sym-142594"></a>

## FConcertClientSession::GetScratchpad

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 58 · function

```
FConcertScratchpadRef FConcertClientSession::GetScratchpad() const
```

Возвращает результат CommonGetScratchpad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает CommonGetScratchpad()
```

<a id="sym-142595"></a>

## FConcertClientSession::GetClientScratchpad

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 63 · function

```
FConcertScratchpadPtr FConcertClientSession::GetClientScratchpad(const FGuid & ClientEndpointId) const
```

Возвращает результат CommonGetClientScratchpad с аргументами ClientEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает CommonGetClientScratchpad(ClientEndpointId)
```

<a id="sym-142596"></a>

## FConcertClientSession::GetConnectionStatus

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 68 · function

```
EConcertConnectionStatus FConcertClientSession::GetConnectionStatus() const
```

AST · строки 68–71

```
70 Возвращает ConnectionStatus
```

<a id="sym-142597"></a>

## FConcertClientSession::GetSessionClientEndpointId

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 73 · function

```
FGuid FConcertClientSession::GetSessionClientEndpointId() const
```

AST · строки 73–76

```
75 Возвращает ClientSessionEndpoint->GetEndpointContext().EndpointId
```

<a id="sym-142598"></a>

## FConcertClientSession::GetSessionServerEndpointId

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 78 · function

```
FGuid FConcertClientSession::GetSessionServerEndpointId() const
```

AST · строки 78–81

```
80 Возвращает SessionInfo.ServerEndpointId
```

<a id="sym-142599"></a>

## FConcertClientSession::GetLocalClientInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 83 · function

```
const FConcertClientInfo & FConcertClientSession::GetLocalClientInfo() const
```

Границы Ctags · строки 83–86

```
85 Возвращает ClientInfo
```

<a id="sym-142600"></a>

## FConcertClientSession::UpdateLocalClientInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 88 · prototype

```
void FConcertClientSession::UpdateLocalClientInfo(const FConcertClientInfoUpdate & UpdatedFields)
```

[Разбор связанной реализации](symbols-0143.md#sym-142573)

<a id="sym-142601"></a>

## FConcertClientSession::Connect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 90 · prototype

```
void FConcertClientSession::Connect()
```

[Разбор связанной реализации](symbols-0143.md#sym-142557)

<a id="sym-142602"></a>

## FConcertClientSession::Disconnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 91 · prototype

```
void FConcertClientSession::Disconnect()
```

[Разбор связанной реализации](symbols-0143.md#sym-142558)

<a id="sym-142603"></a>

## FConcertClientSession::GetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 93 · prototype

```
EConcertSendReceiveState FConcertClientSession::GetSendReceiveState() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142560)

<a id="sym-142604"></a>

## FConcertClientSession::SetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 94 · prototype

```
void FConcertClientSession::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

[Разбор связанной реализации](symbols-0143.md#sym-142563)

<a id="sym-142605"></a>

## FConcertClientSession::OnTick

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 96 · prototype

```
FOnConcertClientSessionTick & FConcertClientSession::OnTick()
```

[Разбор связанной реализации](symbols-0143.md#sym-142564)

<a id="sym-142606"></a>

## FConcertClientSession::OnConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 97 · prototype

```
FOnConcertClientSessionConnectionChanged & FConcertClientSession::OnConnectionChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142565)

<a id="sym-142607"></a>

## FConcertClientSession::OnSessionClientChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 98 · prototype

```
FOnConcertClientSessionClientChanged & FConcertClientSession::OnSessionClientChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142566)

<a id="sym-142608"></a>

## FConcertClientSession::OnSessionRenamed

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 99 · prototype

```
FOnConcertSessionRenamed & FConcertClientSession::OnSessionRenamed()
```

[Разбор связанной реализации](symbols-0143.md#sym-142567)

<a id="sym-142609"></a>

## FConcertClientSession::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 100 · prototype

```
FString FConcertClientSession::GetSessionWorkingDirectory() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142568)

<a id="sym-142610"></a>

## FConcertClientSession::GetSequencedEventManager

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 102 · function

```
FConcertSequencedCustomEventManager & FConcertClientSession::GetSequencedEventManager()
```

Границы Ctags · строки 102–105

```
104 Возвращает CustomEventSequenceManager
```

<a id="sym-142611"></a>

## FConcertClientSession::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 108 · function

```
FDelegateHandle FConcertClientSession::InternalRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

Возвращает результат CommonRegisterCustomEventHandler с аргументами EventMessageType, Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает CommonRegisterCustomEventHandler(EventMessageType, Handler)
```

<a id="sym-142612"></a>

## FConcertClientSession::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 113 · function

```
void FConcertClientSession::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

Передаёт управление CommonUnregisterCustomEventHandler с аргументами EventMessageType, EventHandle. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает CommonUnregisterCustomEventHandler(EventMessageType, EventHandle)
```

<a id="sym-142613"></a>

## FConcertClientSession::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 118 · function

```
void FConcertClientSession::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

Передаёт управление CommonUnregisterCustomEventHandler с аргументами EventMessageType, EventHandler. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает CommonUnregisterCustomEventHandler(EventMessageType, EventHandler)
```

<a id="sym-142614"></a>

## FConcertClientSession::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 123 · function

```
void FConcertClientSession::InternalClearCustomEventHandler(const FName & EventMessageType)
```

Передаёт управление CommonClearCustomEventHandler с аргументами EventMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает CommonClearCustomEventHandler(EventMessageType)
```

<a id="sym-142615"></a>

## FConcertClientSession::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 128 · prototype

```
void FConcertClientSession::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InSequencedId={})
```

[Разбор связанной реализации](symbols-0143.md#sym-142570)

<a id="sym-142616"></a>

## FConcertClientSession::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 130 · function

```
void FConcertClientSession::InternalRegisterCustomRequestHandler(const FName & RequestMessageType,const TSharedRef<IConcertSessionCustomRequestHandler> & Handler)
```

Передаёт управление CommonRegisterCustomRequestHandler с аргументами RequestMessageType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает CommonRegisterCustomRequestHandler(RequestMessageType, Handler)
```

<a id="sym-142617"></a>

## FConcertClientSession::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 135 · function

```
void FConcertClientSession::InternalUnregisterCustomRequestHandler(const FName & RequestMessageType)
```

Передаёт управление CommonUnregisterCustomRequestHandler с аргументами RequestMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает CommonUnregisterCustomRequestHandler(RequestMessageType)
```

<a id="sym-142618"></a>

## FConcertClientSession::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 140 · prototype

```
void FConcertClientSession::InternalSendCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & DestinationEndpointId,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142571)

<a id="sym-142619"></a>

## FConcertClientSession::SendNextCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 144 · prototype

```
void FConcertClientSession::SendNextCustomEvent(const FConcertSequencedCustomEventManager::FPendingCustomEvent & PendingEvent)
```

[Разбор связанной реализации](symbols-0143.md#sym-142569)

<a id="sym-142620"></a>

## FConcertClientSession::HandleRemoteConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 147 · prototype

```
void FConcertClientSession::HandleRemoteConnectionChanged(const FConcertEndpointContext & RemoteEndpointContext,EConcertRemoteEndpointConnection Connection)
```

[Разбор связанной реализации](symbols-0143.md#sym-142575)

<a id="sym-142621"></a>

## FConcertClientSession::HandleJoinSessionResultEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 150 · prototype

```
void FConcertClientSession::HandleJoinSessionResultEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142576)

<a id="sym-142622"></a>

## FConcertClientSession::HandleClientListUpdatedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 153 · prototype

```
void FConcertClientSession::HandleClientListUpdatedEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142577)

<a id="sym-142623"></a>

## FConcertClientSession::HandleSessionRenamedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 156 · prototype

```
void FConcertClientSession::HandleSessionRenamedEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142578)

<a id="sym-142624"></a>

## FConcertClientSession::HandleClientInfoUpdatedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 159 · prototype

```
void FConcertClientSession::HandleClientInfoUpdatedEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142574)

<a id="sym-142625"></a>

## FConcertClientSession::TickConnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 162 · prototype

```
void FConcertClientSession::TickConnection(float DeltaSeconds,const FDateTime & UtcNow)
```

[Разбор связанной реализации](symbols-0143.md#sym-142579)

<a id="sym-142626"></a>

## FConcertClientSession::SendConnectionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 165 · prototype

```
void FConcertClientSession::SendConnectionRequest()
```

[Разбор связанной реализации](symbols-0143.md#sym-142580)

<a id="sym-142627"></a>

## FConcertClientSession::SendDisconnection

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 168 · prototype

```
void FConcertClientSession::SendDisconnection()
```

[Разбор связанной реализации](symbols-0143.md#sym-142581)

<a id="sym-142628"></a>

## FConcertClientSession::ConnectionAccepted

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 171 · prototype

```
void FConcertClientSession::ConnectionAccepted(const TArray<FConcertSessionClientInfo> & InSessionClients)
```

[Разбор связанной реализации](symbols-0143.md#sym-142582)

<a id="sym-142629"></a>

## FConcertClientSession::UpdateSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 174 · prototype

```
void FConcertClientSession::UpdateSessionClients(const TArray<FConcertSessionClientInfo> & InSessionClients)
```

[Разбор связанной реализации](symbols-0143.md#sym-142583)

<a id="sym-142630"></a>

## FConcertClientSession::GetDefaultSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSession.h, строка 177 · prototype

```
EConcertSendReceiveState FConcertClientSession::GetDefaultSendReceiveState()
```

[Разбор связанной реализации](symbols-0143.md#sym-142559)

Комментарий исходника

```
Gets the default send receive state from the project settings.
```

<a id="sym-142631"></a>

## UConcertClientConfig::UConcertClientConfig

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Private/ConcertClientSettings.cpp, строка 7 · function

```
UConcertClientConfig::UConcertClientConfig()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-142632"></a>

## FConcertClientSettings::FConcertClientSettings

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/ConcertClientSettings.h, строка 23 · function

```
FConcertClientSettings::FConcertClientSettings()
```

AST · строки 23–32

```
24 Инициализирует — : DisplayName() , AvatarColor(1.0f, 1.0f, 1.0f, 1.0f) , DesktopAvatarActorClass(TEXT("/ConcertSyncClient/DesktopPresence.DesktopPresence_C")) , VRAvatarActorClass(TEXT("/ConcertSyncClient/VRPresence.VRPresence_C")) , ServerPort(0) , DiscoveryTimeoutSeconds(5) , SessionTickFrequencySeconds(1) , LatencyCompensationMs(0)
32 Пустое тело функции.
```

<a id="sym-142633"></a>

## FConcertSourceControlSettings::FConcertSourceControlSettings

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/ConcertClientSettings.h, строка 130 · function

```
FConcertSourceControlSettings::FConcertSourceControlSettings()
```

AST · строки 130–132

```
131 Инициализирует — : ValidationMode(EConcertSourceValidationMode::Soft)
132 Пустое тело функции.
```

<a id="sym-142634"></a>

## UConcertClientConfig::UConcertClientConfig

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/ConcertClientSettings.h, строка 150 · prototype

```
UE_API UConcertClientConfig::UConcertClientConfig()
```

[Разбор связанной реализации](symbols-0143.md#sym-142631)

<a id="sym-142635"></a>

## UConcertClientConfig::IsEditorOnly

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/ConcertClientSettings.h, строка 158 · function

```
bool UConcertClientConfig::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–161

```
160 Возвращает true
```

<a id="sym-142636"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertClientSessionStartupOrShutdown,TSharedRef<IConcertClientSession>)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientSessionStartupOrShutdown,TSharedRef<IConcertClientSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-142637"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertClientSessionGetPreConnectionTasks,const IConcertClient &,TArray<TUniquePtr<IConcertClientConnectionTask>> &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientSessionGetPreConnectionTasks,const IConcertClient &,TArray<TUniquePtr<IConcertClientConnectionTask>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-142638"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnConcertEvaluateHasRole,const FGameplayTagContainer &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnConcertEvaluateHasRole,const FGameplayTagContainer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-142639"></a>

## UE::ConcertClient::VPRoleEvaluator

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 25 · prototype

```
FOnConcertEvaluateHasRole & UE::ConcertClient::VPRoleEvaluator()
```

[Разбор связанной реализации](symbols-0143.md#sym-142488)

<a id="sym-142640"></a>

## IConcertClientConnectionTask::~IConcertClientConnectionTask

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 64 · prototype

```
IConcertClientConnectionTask::~IConcertClientConnectionTask()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142641"></a>

## IConcertClientConnectionTask::Execute

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 70 · prototype

```
void IConcertClientConnectionTask::Execute()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142642"></a>

## IConcertClientConnectionTask::Abort

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 76 · prototype

```
void IConcertClientConnectionTask::Abort()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142643"></a>

## IConcertClientConnectionTask::Tick

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 81 · prototype

```
void IConcertClientConnectionTask::Tick(EConcertConnectionTaskAction TaskAction)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142644"></a>

## IConcertClientConnectionTask::CanCancel

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 86 · prototype

```
bool IConcertClientConnectionTask::CanCancel() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142645"></a>

## IConcertClientConnectionTask::GetStatus

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 92 · prototype

```
EConcertResponseCode IConcertClientConnectionTask::GetStatus() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142646"></a>

## IConcertClientConnectionTask::GetDescription

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 97 · prototype

```
FText IConcertClientConnectionTask::GetDescription() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142647"></a>

## IConcertClientConnectionTask::GetPrompt

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 102 · prototype

```
FText IConcertClientConnectionTask::GetPrompt() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142648"></a>

## IConcertClientConnectionTask::GetError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 107 · prototype

```
FConcertConnectionError IConcertClientConnectionTask::GetError() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142649"></a>

## IConcertClientConnectionTask::GetErrorDelegate

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 112 · prototype

```
FSimpleDelegate IConcertClientConnectionTask::GetErrorDelegate() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142650"></a>

## IConcertClient::~IConcertClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 164 · prototype

```
IConcertClient::~IConcertClient()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142651"></a>

## IConcertClient::GetRole

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 169 · prototype

```
const FString & IConcertClient::GetRole() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142652"></a>

## IConcertClient::Configure

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 175 · prototype

```
void IConcertClient::Configure(const UConcertClientConfig * InSettings)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142653"></a>

## IConcertClient::IsConfigured

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 180 · prototype

```
bool IConcertClient::IsConfigured() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142654"></a>

## IConcertClient::GetConfiguration

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 185 · prototype

```
const UConcertClientConfig * IConcertClient::GetConfiguration() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142655"></a>

## IConcertClient::GetClientInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 191 · prototype

```
const FConcertClientInfo & IConcertClient::GetClientInfo() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142656"></a>

## IConcertClient::IsStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 196 · prototype

```
bool IConcertClient::IsStarted() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142657"></a>

## IConcertClient::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 202 · prototype

```
void IConcertClient::Startup()
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142658"></a>

## IConcertClient::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 209 · prototype

```
void IConcertClient::Shutdown()
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142659"></a>

## IConcertClient::IsDiscoveryEnabled

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 214 · prototype

```
bool IConcertClient::IsDiscoveryEnabled() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142660"></a>

## IConcertClient::StartDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 221 · prototype

```
void IConcertClient::StartDiscovery()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142661"></a>

## IConcertClient::StopDiscovery

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 226 · prototype

```
void IConcertClient::StopDiscovery()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142662"></a>

## IConcertClient::CanAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 231 · prototype

```
bool IConcertClient::CanAutoConnect() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142663"></a>

## IConcertClient::IsAutoConnecting

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 236 · prototype

```
bool IConcertClient::IsAutoConnecting() const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142664"></a>

## IConcertClient::StartAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 241 · prototype

```
void IConcertClient::StartAutoConnect()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142665"></a>

## IConcertClient::StopAutoConnect

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 246 · prototype

```
void IConcertClient::StopAutoConnect()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142666"></a>

## IConcertClient::GetLastConnectionError

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 252 · prototype

```
FConcertConnectionError IConcertClient::GetLastConnectionError() const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142667"></a>

## IConcertClient::GetKnownServers

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 257 · prototype

```
TArray<FConcertServerInfo> IConcertClient::GetKnownServers() const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142668"></a>

## IConcertClient::OnKnownServersUpdated

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 262 · prototype

```
FSimpleMulticastDelegate & IConcertClient::OnKnownServersUpdated()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142669"></a>

## IConcertClient::OnSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 267 · prototype

```
FOnConcertClientSessionStartupOrShutdown & IConcertClient::OnSessionStartup()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142670"></a>

## IConcertClient::OnSessionShutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 272 · prototype

```
FOnConcertClientSessionStartupOrShutdown & IConcertClient::OnSessionShutdown()
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142671"></a>

## IConcertClient::OnGetPreConnectionTasks

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 277 · prototype

```
FOnConcertClientSessionGetPreConnectionTasks & IConcertClient::OnGetPreConnectionTasks()
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142672"></a>

## IConcertClient::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 282 · prototype

```
FOnConcertClientSessionConnectionChanged & IConcertClient::OnSessionConnectionChanged()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142673"></a>

## IConcertClient::SetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 288 · prototype

```
void IConcertClient::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142674"></a>

## IConcertClient::GetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 293 · prototype

```
TSharedPtr<IConcertFileSharingService> IConcertClient::GetFileSharingService() const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142675"></a>

## IConcertClient::GetSessionConnectionStatus

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 299 · prototype

```
EConcertConnectionStatus IConcertClient::GetSessionConnectionStatus() const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142676"></a>

## IConcertClient::CreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 308 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::CreateSession(const FGuid & ServerAdminEndpointId,const FConcertCreateSessionArgs & CreateSessionArgs)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142677"></a>

## IConcertClient::JoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 317 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::JoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142678"></a>

## IConcertClient::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 326 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::RestoreSession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & RestoreSessionArgs)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142679"></a>

## IConcertClient::CopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 336 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::CopySession(const FGuid & ServerAdminEndpointId,const FConcertCopySessionArgs & CopySessionArgs)
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142680"></a>

## IConcertClient::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 344 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::ArchiveSession(const FGuid & ServerAdminEndpointId,const FConcertArchiveSessionArgs & ArchiveSessionArgs)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142681"></a>

## IConcertClient::RenameSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 354 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::RenameSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142682"></a>

## IConcertClient::DeleteSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 363 · prototype

```
TFuture<EConcertResponseCode> IConcertClient::DeleteSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142683"></a>

## IConcertClient::BatchDeleteSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 372 · prototype

```
TFuture<FConcertAdmin_BatchDeleteSessionResponse> IConcertClient::BatchDeleteSessions(const FGuid & ServerAdminEndpointId,const FConcertBatchDeleteSessionsArgs & BatchDeletionArgs)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142684"></a>

## IConcertClient::DisconnectSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 377 · prototype

```
void IConcertClient::DisconnectSession()
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142685"></a>

## IConcertClient::GetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 380 · prototype

```
EConcertSendReceiveState IConcertClient::GetSendReceiveState() const
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142686"></a>

## IConcertClient::SetSendReceiveState

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 383 · prototype

```
void IConcertClient::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142687"></a>

## IConcertClient::IsOwnerOf

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 388 · prototype

```
bool IConcertClient::IsOwnerOf(const FConcertSessionInfo & InSessionInfo) const
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142688"></a>

## IConcertClient::GetCurrentSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 393 · prototype

```
TSharedPtr<IConcertClientSession> IConcertClient::GetCurrentSession() const
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142689"></a>

## IConcertClient::MountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 408 · prototype

```
TFuture<FConcertAdmin_MountSessionRepositoryResponse> IConcertClient::MountSessionRepository(const FGuid & ServerAdminEndpointId,const FString & RepositoryRootDir,const FGuid & RepositoryId,bool bCreateIfNotExist,bool bAsDefault=false) const
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142690"></a>

## IConcertClient::GetSessionRepositories

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 413 · prototype

```
TFuture<FConcertAdmin_GetSessionRepositoriesResponse> IConcertClient::GetSessionRepositories(const FGuid & ServerAdminEndpointId) const
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142691"></a>

## IConcertClient::DropSessionRepositories

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 419 · prototype

```
TFuture<FConcertAdmin_DropSessionRepositoriesResponse> IConcertClient::DropSessionRepositories(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & RepositoryIds) const
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142692"></a>

## IConcertClient::GetServerSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 426 · prototype

```
TFuture<FConcertAdmin_GetAllSessionsResponse> IConcertClient::GetServerSessions(const FGuid & ServerAdminEndpointId) const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142693"></a>

## IConcertClient::GetLiveSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 433 · prototype

```
TFuture<FConcertAdmin_GetSessionsResponse> IConcertClient::GetLiveSessions(const FGuid & ServerAdminEndpointId) const
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142694"></a>

## IConcertClient::GetArchivedSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 440 · prototype

```
TFuture<FConcertAdmin_GetSessionsResponse> IConcertClient::GetArchivedSessions(const FGuid & ServerAdminEndpointId) const
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142695"></a>

## IConcertClient::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 448 · prototype

```
TFuture<FConcertAdmin_GetSessionClientsResponse> IConcertClient::GetSessionClients(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142696"></a>

## IConcertClient::GetSessionActivities

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClient.h, строка 463 · prototype

```
TFuture<FConcertAdmin_GetSessionActivitiesResponse> IConcertClient::GetSessionActivities(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,bool bIncludeDetails) const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142697"></a>

## IConcertClientModule::Get

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClientModule.h, строка 26 · function

```
IConcertClientModule & IConcertClientModule::Get()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const FName ModuleName = "ConcertClient";
29 Возвращает FModuleManager::LoadModuleChecked<IConcertClientModule>(ModuleName)
```

<a id="sym-142698"></a>

## IConcertClientModule::IsAvailable

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClientModule.h, строка 37 · function

```
bool IConcertClientModule::IsAvailable()
```

AST · строки 37–41

```
39 Объявляет — static const FName ModuleName = "ConcertClient";
40 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-142699"></a>

## IConcertClientModule::CreateClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/Public/IConcertClientModule.h, строка 48 · prototype

```
IConcertClientRef IConcertClientModule::CreateClient(const FString & InRole)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142700"></a>

## ConcertServerUtil::GetServerSystemMutexName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 32 · function

```
const TCHAR * ConcertServerUtil::GetServerSystemMutexName()
```

Возвращает результат TEXT с аргументами "Unreal_ConcertServer_67822dAB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–36

```
35 Возвращает TEXT("Unreal_ConcertServer_67822dAB")
```

<a id="sym-142701"></a>

## ConcertServerUtil::GetArchiveName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 38 · function

```
FString ConcertServerUtil::GetArchiveName(const FString & SessionName,const FConcertSessionSettings & Settings)
```

AST · строки 38–48

```
40 Если (Settings.ArchiveNameOverride.IsEmpty())
42   Возвращает FString::Printf(TEXT("%s_%s"), *SessionName, *FDateTime::UtcNow().ToString())
44 Иначе
46   Возвращает Settings.ArchiveNameOverride
```

<a id="sym-142702"></a>

## ConcertServerUtil::GetSessionRepositoryDatabasePathname

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 50 · function

```
FString ConcertServerUtil::GetSessionRepositoryDatabasePathname(const FString & Role)
```

AST · строки 50–53

```
52 Возвращает FPaths::ProjectSavedDir() / Role / TEXT("Repositories.json")
```

<a id="sym-142703"></a>

## ConcertServerUtil::SaveSessionRepositoryDatabase

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 55 · function

```
bool ConcertServerUtil::SaveSessionRepositoryDatabase(const FString & Role,const FConcertServerSessionRepositoryDatabase & RepositoryDb)
```

AST · строки 55–67

```
57 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*GetSessionRepositoryDatabasePathname(Role))))
59   Объявляет — FJsonStructSerializerBackend Backend(*FileWriter, EStructSerializerBackendFlags::Default);
60   Вызывает FStructSerializer::Serialize(RepositoryDb, Backend)
62   Вызывает FileWriter->Close()
63   Возвращает !FileWriter->IsError()
66 Возвращает false
```

<a id="sym-142704"></a>

## ConcertServerUtil::LoadSessionRepositoryDatabase

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 69 · function

```
bool ConcertServerUtil::LoadSessionRepositoryDatabase(const FString & Role,FConcertServerSessionRepositoryDatabase & RepositoryDb)
```

AST · строки 69–81

```
71 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*GetSessionRepositoryDatabasePathname(Role))))
73   Объявляет — FJsonStructDeserializerBackend Backend(*FileReader);
74   Вызывает FStructDeserializer::Deserialize(RepositoryDb, Backend)
76   Вызывает FileReader->Close()
77   Возвращает !FileReader->IsError()
80 Возвращает false
```

<a id="sym-142705"></a>

## FConcertServer::FConcertServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 84 · function

```
FConcertServer::FConcertServer(const FString & InRole,const FConcertSessionFilter & InAutoArchiveSessionFilter,IConcertServerEventSink * InEventSink,const TSharedPtr<IConcertEndpointProvider> & InEndpointProvider)
```

AST · строки 84–92

```
85 Инициализирует — : Role(InRole) , DefaultSessionRepositoryStatus(LOCTEXT("SessionRepository_NotConfigured", "Repository not configured.")) , AutoArchiveSessionFilter(InAutoArchiveSessionFilter) , EventSink(InEventSink) , EndpointProvider(InEndpointProvider)
91 Вызывает check(EventSink)
```

<a id="sym-142706"></a>

## FConcertServer::~FConcertServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 94 · function

```
FConcertServer::~FConcertServer()
```

AST · строки 94–98

```
97 Вызывает check(!ServerAdminEndpoint.IsValid())
```

<a id="sym-142707"></a>

## FConcertServer::GetRole

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 100 · function

```
const FString & FConcertServer::GetRole() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Role
```

<a id="sym-142708"></a>

## FConcertServer::Configure

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 105 · function

```
void FConcertServer::Configure(const UConcertServerConfig * InSettings)
```

AST · строки 105–141

```
107 Вызывает check(!Settings)
109 Вызывает ServerInfo.Initialize()
110 Вызывает check(InSettings != nullptr)
111 Записывает в Settings значение TStrongObjectPtr<const UConcertServerConfig>(InSettings)
113 Если (!InSettings->ServerName.IsEmpty())
115   Записывает в ServerInfo.ServerName значение InSettings->ServerName
118 Если (InSettings->ServerSettings.bIgnoreSessionSettingsRestriction)
120   Обновляет ServerInfo.ServerFlags операцией |= с EConcertServerFlags::IgnoreSessionRequirement
123 Если (Settings->bEnableFileSharing && FileSharingService)
125   Вызывает FileSharingService->SetEnabled(true)
126   Вызывает FileSharingService->SetPath(Settings->RootFileSharingPath.Path)
129 Записывает в SessionRepositoryRootDir значение FPaths::ProjectSavedDir() / Role / TEXT("Sessions")
130 Если (!Settings->SessionRepositoryRootDir.IsEmpty())
132   Если (IFileManager::Get().DirectoryExists(*Settings->SessionRepositoryRootDir) || IFileManager::Get().MakeDirectory(*Settings->SessionRepositoryRootDir, /*Tree*/true))
134     Записывает в SessionRepositoryRootDir значение Settings->SessionRepositoryRootDir
136   Иначе
138     Вызывает UE_LOGF(LogConcert, Warning, "Invalid session repository root directory. Falling back on %ls default.", *SessionRepositoryRootDir)
```

<a id="sym-142709"></a>

## FConcertServer::IsConfigured

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 143 · function

```
bool FConcertServer::IsConfigured() const
```

AST · строки 143–147

```
146 Возвращает Settings && ServerInfo.InstanceInfo.InstanceId.IsValid()
```

<a id="sym-142710"></a>

## FConcertServer::GetConfiguration

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 149 · function

```
const UConcertServerConfig * FConcertServer::GetConfiguration() const
```

Возвращает результат Settings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает Settings.Get()
```

<a id="sym-142711"></a>

## FConcertServer::GetServerInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 154 · function

```
const FConcertServerInfo & FConcertServer::GetServerInfo() const
```

Границы Ctags · строки 154–157

```
156 Возвращает ServerInfo
```

<a id="sym-142712"></a>

## FConcertServer::SetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 159 · function

```
void FConcertServer::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

AST · строки 159–167

```
161 Записывает в FileSharingService значение MoveTemp(InFileSharingService)
162 Если (FileSharingService && Settings && Settings->bEnableFileSharing)
164   Вызывает FileSharingService->SetEnabled(true)
165   Вызывает FileSharingService->SetPath(Settings->RootFileSharingPath.Path)
```

<a id="sym-142713"></a>

## FConcertServer::GetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 169 · function

```
TSharedPtr<IConcertFileSharingService> FConcertServer::GetFileSharingService() const
```

AST · строки 169–172

```
171 Возвращает FileSharingService
```

<a id="sym-142714"></a>

## FConcertServer::GetRemoteAdminEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 174 · function

```
TArray<FConcertEndpointContext> FConcertServer::GetRemoteAdminEndpoints() const
```

AST · строки 174–181

```
176 Если (IsStarted())
178   Возвращает ServerAdminEndpoint->GetRemoteEndpoints()
180 Возвращает {}
```

<a id="sym-142715"></a>

## FConcertServer::OnRemoteEndpointConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 183 · function

```
FOnConcertRemoteEndpointConnectionChanged & FConcertServer::OnRemoteEndpointConnectionChanged()
```

Границы Ctags · строки 183–186

```
185 Возвращает OnConcertRemoteEndpointConnectionChangedDelegate
```

<a id="sym-142716"></a>

## FConcertServer::GetRemoteAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 188 · function

```
FMessageAddress FConcertServer::GetRemoteAddress(const FGuid & AdminEndpointId) const
```

AST · строки 188–195

```
190 Если (IsStarted())
192   Возвращает ServerAdminEndpoint->GetRemoteAddress(AdminEndpointId)
194 Возвращает {}
```

<a id="sym-142717"></a>

## FConcertServer::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 197 · function

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & FConcertServer::OnConcertMessageAcknowledgementReceived()
```

Границы Ctags · строки 197–200

```
199 Возвращает OnConcertMessageAcknowledgementReceivedFromLocalEndpoint
```

<a id="sym-142718"></a>

## FConcertServer::IsStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 202 · function

```
bool FConcertServer::IsStarted() const
```

Возвращает результат ServerAdminEndpoint.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает ServerAdminEndpoint.IsValid()
```

<a id="sym-142719"></a>

## FConcertServer::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 207 · function

```
void FConcertServer::Startup()
```

AST · строки 207–307

```
209 Вызывает check(IsConfigured())
210 Если (!ServerAdminEndpoint.IsValid() && EndpointProvider.IsValid())
213   Записывает в ServerAdminEndpoint значение EndpointProvider->CreateLocalEndpoint(TEXT("Admin"), Settings->EndpointSettings, [this](const FConcertEndpointContext& Context) { return ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertServerLogEvent().Broadcast(*this, Log); }); })
220   Записывает в ServerInfo.AdminEndpointId значение ServerAdminEndpoint->GetEndpointContext().EndpointId
221   Вызывает ServerAdminEndpoint->OnConcertMessageAcknowledgementReceived().AddLambda( [this](const FConcertEndpointContext& LocalEndpoint, const FConcertEndpointContext& RemoteEndpoint, const TSharedRef<IConcertMessage>& AckedMessage, const FConcertMessageContext& MessageContext) { OnConcertMessageAcknowledgementReceivedFromLocalEndpoint.Broadcast(LocalEndpoint, RemoteEndpoint, AckedMessage, MessageContext); })
226   Вызывает ServerAdminEndpoint->OnRemoteEndpointConnectionChanged().AddLambda([this](const FConcertEndpointContext& Context, EConcertRemoteEndpointConnection Connection) { OnConcertRemoteEndpointConnectionChangedDelegate.Broadcast(Context, Connection); })
232   Вызывает ServerAdminEndpoint->SubscribeEventHandler<FConcertAdmin_DiscoverServersEvent>(this, &FConcertServer::HandleDiscoverServersEvent)
235   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_CreateSessionRequest, FConcertAdmin_SessionInfoResponse>(this, &FConcertServer::HandleCreateSessionRequest)
236   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_FindSessionRequest, FConcertAdmin_SessionInfoResponse>(this, &FConcertServer::HandleFindSessionRequest)
237   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_CopySessionRequest, FConcertAdmin_SessionInfoResponse>(this, &FConcertServer::HandleCopySessionRequest)
238   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_ArchiveSessionRequest, FConcertAdmin_ArchiveSessionResponse>(this, &FConcertServer::HandleArchiveSessionRequest)
239   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_RenameSessionRequest, FConcertAdmin_RenameSessionResponse>(this, &FConcertServer::HandleRenameSessionRequest)
240   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_DeleteSessionRequest, FConcertAdmin_DeleteSessionResponse>(this, &FConcertServer::HandleDeleteSessionRequest)
241   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_BatchDeleteSessionRequest, FConcertAdmin_BatchDeleteSessionResponse>(this, &FConcertServer::HandleBatchDeleteSessionRequest)
243   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_GetAllSessionsRequest, FConcertAdmin_GetAllSessionsResponse>(this, &FConcertServer::HandleGetAllSessionsRequest)
244   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_GetLiveSessionsRequest, FConcertAdmin_GetSessionsResponse>(this, &FConcertServer::HandleGetLiveSessionsRequest)
245   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_GetArchivedSessionsRequest, FConcertAdmin_GetSessionsResponse>(this, &FConcertServer::HandleGetArchivedSessionsRequest)
246   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_GetSessionClientsRequest, FConcertAdmin_GetSessionClientsResponse>(this, &FConcertServer::HandleGetSessionClientsRequest)
247   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_GetSessionActivitiesRequest, FConcertAdmin_GetSessionActivitiesResponse>(this, &FConcertServer::HandleGetSessionActivitiesRequest)
248   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_MountSessionRepositoryRequest, FConcertAdmin_MountSessionRepositoryResponse>(this, &FConcertServer::HandleMountSessionRepositoryRequest)
249   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_GetSessionRepositoriesRequest, FConcertAdmin_GetSessionRepositoriesResponse>(this, &FConcertServer::HandleGetSessionRepositoriesRequest)
250   Вызывает ServerAdminEndpoint->RegisterRequestHandler<FConcertAdmin_DropSessionRepositoriesRequest, FConcertAdmin_DropSessionRepositoriesResponse>(this, &FConcertServer::HandleDropSessionRepositoriesRequest)
254   Объявляет — FSystemWideCriticalSection ScopedSystemWideMutex(ConcertServerUtil::GetServerSystemMutexName());
257   Объявляет — FConcertServerSessionRepositoryDatabase SessionRepositoryDb;
258   Вызывает ConcertServerUtil::LoadSessionRepositoryDatabase(Role, SessionRepositoryDb)
261   Объявляет — int RemovedNum = SessionRepositoryDb.Repositories.RemoveAll([](const FConcertServerSessionRepository& RemoveCandidate) { if (!RemoveCandidate.RepositoryRootDir.IsEmpty()) // Under a single standard root? { FString Pathname = RemoveCandidate.RepositoryRootDir / RemoveCandidate.RepositoryId.ToString(); return !IFileManager::Get().DirectoryExists(*Pathname); } return false; // Not under a single root (Multi-User backward compatibility mode) leave it. });
270   Если (RemovedNum)
272     Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
276   Объявляет — TArray<FString> ExpiredDirectories;
277   Вызывает IFileManager::Get().IterateDirectory(*GetSessionRepositoriesRootDir(), [this, &SessionRepositoryDb, &ExpiredDirectories](const TCHAR* Pathname, bool bIsDirectory) { if (bIsDirectory) { // Check if the repository is still mapped. FString RootReposDir = GetSessionRepositoriesRootDir(); if (!SessionRepositoryDb.Repositories.ContainsByPredicate([&RootReposDir, Pathname](const FConcertServerSessionRepository& Repository) { return RootReposDir / Repository.RepositoryId.ToString() == Pathname; })) { ExpiredDirectories.Emplace(Pathname); // The visited directory was not found in the list of mapped repositories. } } return true; })
292   Перебор — for (const FString& Dir : ExpiredDirectories)
294     Объявляет — FGuid Dummy;
295     Если (FGuid::Parse(FPaths::GetPathLeaf(Dir), Dummy))
297       Вызывает ConcertUtil::DeleteDirectoryTree(*Dir)
303   Вызывает MountDefaultSessionRepository(Settings.Get())
305   Вызывает OnConcertServerStartupDelegate.Broadcast()
```

<a id="sym-142720"></a>

## FConcertServer::Startup::__anon85ed913e0102

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 214 · function

```
FConcertServer::Startup::__anon85ed913e0102(const FConcertEndpointContext& Context)
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — [this]
215 Возвращает ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertServerLogEvent().Broadcast(*this, Log); })
```

<a id="sym-142721"></a>

## FConcertServer::Startup::__anon85ed913e0102::__anon85ed913e0202

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 216 · function

```
FConcertServer::Startup::__anon85ed913e0102::__anon85ed913e0202(const FConcertLog& Log)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Вызывает ConcertTransportEvents::OnConcertServerLogEvent().Broadcast(*this, Log)
```

<a id="sym-142722"></a>

## FConcertServer::Startup::__anon85ed913e0302

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 223 · function

```
FConcertServer::Startup::__anon85ed913e0302(const FConcertEndpointContext& LocalEndpoint, const FConcertEndpointContext& RemoteEndpoint, const TSharedRef<IConcertMessage>& AckedMessage, const FConcertMessageContext& MessageContext)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [this]
224 Вызывает OnConcertMessageAcknowledgementReceivedFromLocalEndpoint.Broadcast(LocalEndpoint, RemoteEndpoint, AckedMessage, MessageContext)
```

<a id="sym-142723"></a>

## FConcertServer::Startup::__anon85ed913e0402

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 227 · function

```
FConcertServer::Startup::__anon85ed913e0402(const FConcertEndpointContext& Context, EConcertRemoteEndpointConnection Connection)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this]
228 Вызывает OnConcertRemoteEndpointConnectionChangedDelegate.Broadcast(Context, Connection)
```

<a id="sym-142724"></a>

## FConcertServer::Startup::__anon85ed913e0502

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 262 · function

```
FConcertServer::Startup::__anon85ed913e0502(const FConcertServerSessionRepository& RemoveCandidate)
```

Лямбда AST · строки 262–269

```
261 Захват лямбды — []
263 Если (!RemoveCandidate.RepositoryRootDir.IsEmpty())
265   Объявляет — FString Pathname = RemoveCandidate.RepositoryRootDir / RemoveCandidate.RepositoryId.ToString();
266   Возвращает !IFileManager::Get().DirectoryExists(*Pathname)
268 Возвращает false
```

<a id="sym-142725"></a>

## FConcertServer::Startup::__anon85ed913e0602

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 278 · function

```
FConcertServer::Startup::__anon85ed913e0602(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 278–289

```
277 Захват лямбды — [this, &SessionRepositoryDb, &ExpiredDirectories]
279 Если (bIsDirectory)
282   Объявляет — FString RootReposDir = GetSessionRepositoriesRootDir();
283   Если (!SessionRepositoryDb.Repositories.ContainsByPredicate([&RootReposDir, Pathname](const FConcertServerSessionRepository& Repository) { return RootReposDir / Repository.RepositoryId.ToString() == Pathname; }))
285     Вызывает ExpiredDirectories.Emplace(Pathname)
288 Возвращает true
```

<a id="sym-142726"></a>

## FConcertServer::Startup::__anon85ed913e0602::__anon85ed913e0702

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 283 · function

```
FConcertServer::Startup::__anon85ed913e0602::__anon85ed913e0702(const FConcertServerSessionRepository& Repository)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [&RootReposDir, Pathname]
283 Возвращает RootReposDir / Repository.RepositoryId.ToString() == Pathname
```

<a id="sym-142727"></a>

## FConcertServer::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 309 · function

```
void FConcertServer::Shutdown()
```

AST · строки 309–388

```
312 Если (ServerAdminEndpoint.IsValid())
315   Вызывает ServerAdminEndpoint->UnsubscribeEventHandler<FConcertAdmin_DiscoverServersEvent>()
318   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_CreateSessionRequest>()
319   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_FindSessionRequest>()
320   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_CopySessionRequest>()
321   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_ArchiveSessionRequest>()
322   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_RenameSessionRequest>()
323   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_DeleteSessionRequest>()
325   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_GetAllSessionsRequest>()
326   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_GetLiveSessionsRequest>()
327   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_GetArchivedSessionsRequest>()
328   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_GetSessionClientsRequest>()
329   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_GetSessionActivitiesRequest>()
330   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_MountSessionRepositoryRequest>()
331   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_GetSessionRepositoriesRequest>()
332   Вызывает ServerAdminEndpoint->UnregisterRequestHandler<FConcertAdmin_DropSessionRepositoriesRequest>()
334   Вызывает ServerAdminEndpoint.Reset()
339 Объявляет — TArray<FGuid> LiveSessionIds;
340 Вызывает LiveSessions.GetKeys(LiveSessionIds)
341 Перебор — for (const FGuid& LiveSessionId : LiveSessionIds)
343   Объявляет — bool bDeleteSessionData = false;
344   Если (Settings->bAutoArchiveOnShutdown)
346     Записывает в bDeleteSessionData значение ArchiveLiveSession(LiveSessionId, FString(), AutoArchiveSessionFilter).IsValid()
348   Вызывает DestroyLiveSession(LiveSessionId, bDeleteSessionData)
350 Вызывает LiveSessions.Reset()
355 Объявляет — TArray<FGuid> ArchivedSessionIds;
356 Вызывает ArchivedSessions.GetKeys(ArchivedSessionIds)
357 Перебор — for (const FGuid& ArchivedSessionId : ArchivedSessionIds)
359   Вызывает DestroyArchivedSession(ArchivedSessionId, /*bDeleteSessionData*/false)
361 Вызывает ArchivedSessions.Reset()
365 Объявляет — FSystemWideCriticalSection ScopedSystemWideMutex(ConcertServerUtil::GetServerSystemMutexName());
368 Объявляет — FConcertServerSessionRepositoryDatabase SessionRepositoryDb;
369 Вызывает ConcertServerUtil::LoadSessionRepositoryDatabase(Role, SessionRepositoryDb)
370 Объявляет — bool bSaveRepositoryDatabase = false;
373 Объявляет — int32 ProcessId = FPlatformProcess::GetCurrentProcessId();
374 Перебор — for (FConcertServerSessionRepository& Repository : SessionRepositoryDb.Repositories)
376   Если (Repository.bMounted && Repository.ProcessId == ProcessId)
378     Записывает в Repository.bMounted значение false
379     Записывает в Repository.ProcessId значение 0
380     Записывает в bSaveRepositoryDatabase значение true
384 Если (bSaveRepositoryDatabase)
386   Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
```

<a id="sym-142728"></a>

## FConcertServer::GetLiveSessionIdByName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 390 · function

```
FGuid FConcertServer::GetLiveSessionIdByName(const FString & InName) const
```

AST · строки 390–400

```
392 Перебор — for (const auto& LiveSessionPair : LiveSessions)
394   Если (LiveSessionPair.Value->GetName() == InName)
396     Возвращает LiveSessionPair.Key
399 Возвращает FGuid()
```

<a id="sym-142729"></a>

## FConcertServer::GetArchivedSessionIdByName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 402 · function

```
FGuid FConcertServer::GetArchivedSessionIdByName(const FString & InName) const
```

AST · строки 402–412

```
404 Перебор — for (const auto& ArchivedSessionPair : ArchivedSessions)
406   Если (ArchivedSessionPair.Value.SessionName == InName)
408     Возвращает ArchivedSessionPair.Key
411 Возвращает FGuid()
```

<a id="sym-142730"></a>

## FConcertServer::CreateSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 414 · function

```
FConcertSessionInfo FConcertServer::CreateSessionInfo() const
```

AST · строки 414–423

```
416 Объявляет — FConcertSessionInfo SessionInfo;
417 Записывает в SessionInfo.ServerInstanceId значение ServerInfo.InstanceInfo.InstanceId
418 Записывает в SessionInfo.OwnerInstanceId значение ServerInfo.InstanceInfo.InstanceId
419 Записывает в SessionInfo.OwnerUserName значение FApp::GetSessionOwner()
420 Записывает в SessionInfo.OwnerDeviceName значение FPlatformProcess::ComputerName()
421 Записывает в SessionInfo.SessionId значение FGuid::NewGuid()
422 Возвращает SessionInfo
```

<a id="sym-142731"></a>

## FConcertServer::CreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 425 · function

```
TSharedPtr<IConcertServerSession> FConcertServer::CreateSession(const FConcertSessionInfo & SessionInfo,FText & OutFailureReason)
```

AST · строки 425–466

```
427 Если (!SessionInfo.SessionId.IsValid() || SessionInfo.SessionName.IsEmpty())
429   Записывает в OutFailureReason значение LOCTEXT("Error_CreateSession_EmptySessionIdOrName", "Empty session ID or name")
430   Вызывает UE_LOGF(LogConcert, Error, "An attempt to create a session was made, but the session info was missing an ID or name!")
431   Возвращает nullptr
434 Если (!Settings->ServerSettings.bIgnoreSessionSettingsRestriction && SessionInfo.VersionInfos.Num() == 0)
436   Записывает в OutFailureReason значение LOCTEXT("Error_CreateSession_EmptyVersionInfo", "Empty version info")
437   Вызывает UE_LOGF(LogConcert, Error, "An attempt to create a session was made, but the session info was missing version info!")
438   Возвращает nullptr
441 Если (LiveSessions.Contains(SessionInfo.SessionId))
443   Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_CreateSession_AlreadyExists", "Session '{0}' already exists"), FText::AsCultureInvariant(SessionInfo.SessionId.ToString()))
444   Вызывает UE_LOGF(LogConcert, Error, "An attempt to create a session with ID '%ls' was made, but that session already exists!", *SessionInfo.SessionId.ToString())
445   Возвращает nullptr
448 Если (GetLiveSessionIdByName(SessionInfo.SessionName).IsValid())
450   Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_CreateSession_AlreadyExists", "Session '{0}' already exists"), FText::AsCultureInvariant(SessionInfo.SessionName))
451   Вызывает UE_LOGF(LogConcert, Error, "An attempt to create a session with name '%ls' was made, but that session already exists!", *SessionInfo.SessionName)
452   Возвращает nullptr
458 Если (!DefaultSessionRepository && !MountDefaultSessionRepository(Settings.Get()))
460   Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_CreateSession_NoRepository", "Session '{0}' could not be created. The default repository used to store sessions files is not mounted. Reason: {1}"), FText::AsCultureInvariant(SessionInfo.SessionName), DefaultSessionRepositoryStatus)
461   Вызывает UE_LOGF(LogConcert, Error, "An attempt to create a session with name '%ls' was made, but the server did not have any repository mounted to store it! The repository may already be mounted by another process.", *SessionInfo.SessionName)
462   Возвращает nullptr
465 Возвращает CreateLiveSession(SessionInfo, DefaultSessionRepository.GetValue())
```

<a id="sym-142732"></a>

## FConcertServer::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 468 · function

```
TSharedPtr<IConcertServerSession> FConcertServer::RestoreSession(const FGuid & SessionId,const FConcertSessionInfo & SessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

AST · строки 468–478

```
470 Если (ArchivedSessions.Contains(SessionId))
472   Возвращает CopySession(SessionId, SessionInfo, SessionFilter, OutFailureReason)
475 Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_RestoreSession_NotFound", "Session '{0}' not found"), FText::AsCultureInvariant(SessionId.ToString()))
476 Вызывает UE_LOGF(LogConcert, Error, "An attempt to restore session '%ls' was made, but that session could not be found!", *SessionId.ToString())
477 Возвращает nullptr
```

<a id="sym-142733"></a>

## FConcertServer::CopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 480 · function

```
TSharedPtr<IConcertServerSession> FConcertServer::CopySession(const FGuid & SrcSessionId,const FConcertSessionInfo & NewSessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

AST · строки 480–530

```
482 Если (!NewSessionInfo.SessionId.IsValid() || NewSessionInfo.SessionName.IsEmpty())
484   Записывает в OutFailureReason значение LOCTEXT("Error_CopySession_EmptySessionIdOrName", "Empty session ID or name")
485   Вызывает UE_LOGF(LogConcert, Error, "An attempt to copy a session was made, but the session info was missing an ID or name!")
486   Возвращает nullptr
488 Иначе
488   Если (!Settings->ServerSettings.bIgnoreSessionSettingsRestriction && NewSessionInfo.VersionInfos.Num() == 0)
490     Записывает в OutFailureReason значение LOCTEXT("Error_CopySession_EmptyVersionInfo", "Empty version info")
491     Вызывает UE_LOGF(LogConcert, Error, "An attempt to copy a session was made, but the session info was missing version info!")
492     Возвращает nullptr
494   Иначе
494     Если (LiveSessions.Contains(NewSessionInfo.SessionId))
496       Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_CopySession_AlreadyExists", "Session '{0}' already exists"), FText::AsCultureInvariant(NewSessionInfo.SessionId.ToString()))
497       Вызывает UE_LOGF(LogConcert, Error, "An attempt to copy a session with ID '%ls' was made, but that session already exists!", *NewSessionInfo.SessionId.ToString())
498       Возвращает nullptr
500     Иначе
500       Если (GetLiveSessionIdByName(NewSessionInfo.SessionName).IsValid())
502         Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_CopySession_AlreadyExists", "Session '{0}' already exists"), FText::AsCultureInvariant(NewSessionInfo.SessionName))
503         Вызывает UE_LOGF(LogConcert, Error, "An attempt to copy a session with name '%ls' was made, but that session already exists!", *NewSessionInfo.SessionName)
504         Возвращает nullptr
506       Иначе
506         Если (ArchivedSessions.Contains(SrcSessionId))
508           Возвращает RestoreArchivedSession(SrcSessionId, NewSessionInfo, SessionFilter, OutFailureReason)
510         Иначе
510           Если (TSharedPtr<IConcertServerSession> LiveSession = LiveSessions.FindRef(SrcSessionId))
513             Объявляет — const FConcertSessionInfo& LiveSessionInfo = LiveSession->GetSessionInfo();
514             Объявляет — const FConcertServerSessionRepository& CopySessionRepository = DefaultSessionRepository.IsSet() ? DefaultSessionRepository.GetValue() : GetSessionRepository(LiveSession->GetSessionInfo().SessionId);
515             Если (EventSink->CopySession(*this, LiveSession.ToSharedRef(), CopySessionRepository.GetSessionWorkingDir(NewSessionInfo.SessionId), SessionFilter))
517               Вызывает UE_LOGF(LogConcert, Display, "Live session '%ls' (%ls) was copied as '%ls' (%ls)", *LiveSessionInfo.SessionName, *LiveSessionInfo.SessionId.ToString(), *NewSessionInfo.SessionName, *NewSessionInfo.SessionId.ToString())
518               Возвращает CreateLiveSession(NewSessionInfo, CopySessionRepository)
520             Иначе
522               Вызывает UE_LOGF(LogConcert, Error, "An attempt to copy a session '%ls' was made, but failed!", *SrcSessionId.ToString())
523               Возвращает nullptr
527 Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_CopySession_NotFound", "Session '{0}' not found"), FText::AsCultureInvariant(SrcSessionId.ToString()))
528 Вызывает UE_LOGF(LogConcert, Error, "An attempt to copy a session '%ls' was made, but that session could not be found!", *SrcSessionId.ToString())
529 Возвращает nullptr
```

<a id="sym-142734"></a>

## FConcertServer::RecoverSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 532 · function

```
void FConcertServer::RecoverSessions(const FConcertServerSessionRepository & InRepository,bool bCleanupExpiredSessions)
```

AST · строки 532–615

```
535 Объявляет — TArray<FConcertSessionInfo> LiveSessionInfos;
536 Объявляет — TArray<FDateTime> LiveSessionCreationTimes;
537 Вызывает EventSink->GetSessionsFromPath(*this, InRepository.WorkingDir, LiveSessionInfos, &LiveSessionCreationTimes)
538 Вызывает UpdateLastModified(LiveSessionInfos, LiveSessionCreationTimes)
541 Перебор — for (FConcertSessionInfo& LiveSessionInfo : LiveSessionInfos)
544   Записывает в LiveSessionInfo.ServerInstanceId значение ServerInfo.InstanceInfo.InstanceId
545   Если (!LiveSessions.Contains(LiveSessionInfo.SessionId) && !GetLiveSessionIdByName(LiveSessionInfo.SessionName).IsValid() && CreateLiveSession(LiveSessionInfo, InRepository))
547     Вызывает UE_LOGF(LogConcert, Display, "Live session '%ls' (%ls) was recovered.", *LiveSessionInfo.SessionName, *LiveSessionInfo.SessionId.ToString())
551 Если (bCleanupExpiredSessions && Settings->NumSessionsToKeep == 0)
553   Вызывает ConcertUtil::DeleteDirectoryTree(*InRepository.SavedDir)
555 Иначе
558   Объявляет — TArray<FConcertSessionInfo> ArchivedSessionInfos;
559   Объявляет — TArray<FDateTime> ArchivedSessionCreationTimes;
562   Вызывает EventSink->GetSessionsFromPath(*this, InRepository.SavedDir, ArchivedSessionInfos, &ArchivedSessionCreationTimes)
563   Вызывает check(ArchivedSessionInfos.Num() == ArchivedSessionCreationTimes.Num())
564   Вызывает UpdateLastModified(ArchivedSessionInfos, ArchivedSessionCreationTimes)
567   Если (bCleanupExpiredSessions && Settings->NumSessionsToKeep > 0 && ArchivedSessionInfos.Num() > Settings->NumSessionsToKeep)
569     Операция — typedef TTuple<int32, FDateTime> FSavedSessionInfo;
572     Объявляет — TArray<FSavedSessionInfo> SortedSessions;
573     Цикл — for (int32 LiveSessionInfoIndex = 0; LiveSessionInfoIndex < ArchivedSessionInfos.Num(); ++LiveSessionInfoIndex)
575       Вызывает SortedSessions.Add(MakeTuple(LiveSessionInfoIndex, ArchivedSessionCreationTimes[LiveSessionInfoIndex]))
577     Вызывает SortedSessions.Sort([](const FSavedSessionInfo& InOne, const FSavedSessionInfo& InTwo) { return InOne.Value < InTwo.Value; })
583     Объявляет — TArray<FConcertSessionInfo> ArchivedSessionsToKeep;
585     Объявляет — const int32 FirstSortedSessionIndexToKeep = SortedSessions.Num() - Settings->NumSessionsToKeep;
586     Цикл — for (int32 SortedSessionIndex = FirstSortedSessionIndexToKeep; SortedSessionIndex < SortedSessions.Num(); ++SortedSessionIndex)
588       Вызывает ArchivedSessionsToKeep.Add(ArchivedSessionInfos[SortedSessions[SortedSessionIndex].Key])
590     Вызывает SortedSessions.RemoveAt(FirstSortedSessionIndexToKeep, Settings->NumSessionsToKeep, EAllowShrinking::No)
594     Перебор — for (const FSavedSessionInfo& SortedSession : SortedSessions)
596       Вызывает ConcertUtil::DeleteDirectoryTree(*InRepository.GetSessionSavedDir(ArchivedSessionInfos[SortedSession.Key].SessionId))
600     Записывает в ArchivedSessionInfos значение MoveTemp(ArchivedSessionsToKeep)
601     Вызывает ArchivedSessionCreationTimes.Reset()
605   Перебор — for (FConcertSessionInfo& ArchivedSessionInfo : ArchivedSessionInfos)
608     Записывает в ArchivedSessionInfo.ServerInstanceId значение ServerInfo.InstanceInfo.InstanceId
609     Если (!ArchivedSessions.Contains(ArchivedSessionInfo.SessionId) && !GetArchivedSessionIdByName(ArchivedSessionInfo.SessionName).IsValid() && CreateArchivedSession(ArchivedSessionInfo))
611       Вызывает UE_LOGF(LogConcert, Display, "Archived session '%ls' (%ls) was discovered.", *ArchivedSessionInfo.SessionName, *ArchivedSessionInfo.SessionId.ToString())
```

<a id="sym-142735"></a>

## FConcertServer::RecoverSessions::__anon85ed913e0802

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 578 · function

```
FConcertServer::RecoverSessions::__anon85ed913e0802(const FSavedSessionInfo& InOne, const FSavedSessionInfo& InTwo)
```

Лямбда AST · строки 578–580

```
577 Захват лямбды — []
579 Возвращает InOne.Value < InTwo.Value
```

<a id="sym-142736"></a>

## FConcertServer::UpdateLastModified

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 617 · function

```
void FConcertServer::UpdateLastModified(TArray<FConcertSessionInfo> & SessionInfos,const TArray<FDateTime> & SessionCreationTimes)
```

AST · строки 617–623

```
619 Цикл — for (int32 i = 0; i < SessionInfos.Num(); ++i)
621   Вызывает SessionInfos[i].SetLastModified(SessionCreationTimes[i])
```

<a id="sym-142737"></a>

## FConcertServer::ArchiveOfflineSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 625 · function

```
void FConcertServer::ArchiveOfflineSessions(const FConcertServerSessionRepository & InRepository)
```

AST · строки 625–647

```
628 Объявляет — TArray<FConcertSessionInfo> LiveSessionInfos;
629 Вызывает EventSink->GetSessionsFromPath(*this, InRepository.WorkingDir, LiveSessionInfos)
632 Перебор — for (FConcertSessionInfo& LiveSessionInfo : LiveSessionInfos)
634   Записывает в LiveSessionInfo.ServerInstanceId значение ServerInfo.InstanceInfo.InstanceId
635   Объявляет — FConcertSessionInfo ArchivedSessionInfo = LiveSessionInfo;
636   Записывает в ArchivedSessionInfo.SessionId значение FGuid::NewGuid()
637   Записывает в ArchivedSessionInfo.SessionName значение ConcertServerUtil::GetArchiveName(LiveSessionInfo.SessionName, LiveSessionInfo.Settings)
638   Вызывает ArchivedSessionInfo.SetLastModifiedToNow()
640   Если (EventSink->ArchiveSession(*this, InRepository.GetSessionWorkingDir(LiveSessionInfo.SessionId), InRepository.GetSessionSavedDir(ArchivedSessionInfo.SessionId), ArchivedSessionInfo, AutoArchiveSessionFilter))
642     Вызывает UE_LOGF(LogConcert, Display, "Deleting %ls", *InRepository.GetSessionWorkingDir(LiveSessionInfo.SessionId))
643     Вызывает ConcertUtil::DeleteDirectoryTree(*InRepository.GetSessionWorkingDir(LiveSessionInfo.SessionId))
644     Вызывает UE_LOGF(LogConcert, Display, "Live session '%ls' (%ls) was archived on reboot.", *LiveSessionInfo.SessionName, *LiveSessionInfo.SessionId.ToString())
```

<a id="sym-142738"></a>

## FConcertServer::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 649 · function

```
FGuid FConcertServer::ArchiveSession(const FGuid & SessionId,const FString & ArchiveNameOverride,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason,FGuid ArchiveSessionIdOverride)
```

AST · строки 649–665

```
651 Если (GetArchivedSessionIdByName(ArchiveNameOverride).IsValid())
653   Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_ArchiveSession_AlreadyExists", "Archived session '{0}' already exists"), FText::AsCultureInvariant(ArchiveNameOverride))
654   Возвращает FGuid()
657 Объявляет — const FGuid ArchivedSessionId = ArchiveLiveSession(SessionId, ArchiveNameOverride, SessionFilter, MoveTemp(ArchiveSessionIdOverride));
658 Если (!ArchivedSessionId.IsValid())
660   Записывает в OutFailureReason значение LOCTEXT("Error_ArchiveSession_FailedToCopy", "Could not copy session data to the archive")
661   Возвращает FGuid()
664 Возвращает ArchivedSessionId
```

<a id="sym-142739"></a>

## FConcertServer::ExportSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 667 · function

```
bool FConcertServer::ExportSession(const FGuid & SessionId,const FConcertSessionFilter & SessionFilter,const FString & DestDir,bool bAnonymizeData,FText & OutFailureReason)
```

Возвращает результат EventSink->ExportSession с аргументами *this, SessionId, DestDir, SessionFilter, bAnonymizeData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает EventSink->ExportSession(*this, SessionId, DestDir, SessionFilter, bAnonymizeData)
```

<a id="sym-142740"></a>

## FConcertServer::RenameSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 672 · function

```
bool FConcertServer::RenameSession(const FGuid & SessionId,const FString & NewName,FText & OutFailureReason)
```

AST · строки 672–687

```
677 Объявляет — FConcertAdmin_RenameSessionRequest Request;
678 Записывает в Request.SessionId значение SessionId
679 Записывает в Request.NewName значение NewName
680 Записывает в Request.UserName значение TEXT("Admin")
681 Записывает в Request.DeviceName значение FString()
682 Объявляет — bool bCheckPermissions = false;
684 Объявляет — FConcertAdmin_RenameSessionResponse Response = RenameSessionInternal(Request, bCheckPermissions);
685 Записывает в OutFailureReason значение Response.Reason
686 Возвращает Response.ResponseCode == EConcertResponseCode::Success
```

<a id="sym-142741"></a>

## FConcertServer::DestroySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 689 · function

```
bool FConcertServer::DestroySession(const FGuid & SessionId,FText & OutFailureReason)
```

AST · строки 689–703

```
694 Объявляет — FConcertAdmin_DeleteSessionRequest Request;
695 Записывает в Request.SessionId значение SessionId
696 Записывает в Request.UserName значение TEXT("Admin")
697 Записывает в Request.DeviceName значение FString()
698 Объявляет — bool bCheckPermissions = false;
700 Объявляет — FConcertAdmin_DeleteSessionResponse Response = DeleteSessionInternal(Request, bCheckPermissions);
701 Записывает в OutFailureReason значение Response.Reason
702 Возвращает Response.ResponseCode == EConcertResponseCode::Success
```

<a id="sym-142742"></a>

## FConcertServer::OnConcertServerSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 705 · function

```
FOnConcertServerSessionStartup & FConcertServer::OnConcertServerSessionStartup()
```

Границы Ctags · строки 705–708

```
707 Возвращает OnConcertServerSessionStartupDelegate
```

<a id="sym-142743"></a>

## FConcertServer::OnConcertServerStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 710 · function

```
FOnConcertServerStartup & FConcertServer::OnConcertServerStartup()
```

Границы Ctags · строки 710–713

```
712 Возвращает OnConcertServerStartupDelegate
```

<a id="sym-142744"></a>

## FConcertServer::OnConcertParticipantCanJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 715 · function

```
FOnConcertParticipantCanJoinSession & FConcertServer::OnConcertParticipantCanJoinSession()
```

Границы Ctags · строки 715–718

```
717 Возвращает OnConcertParticipantCanJoinSessionDelegate
```

<a id="sym-142745"></a>

## FConcertServer::GetLiveSessionInfos

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 720 · function

```
TArray<FConcertSessionInfo> FConcertServer::GetLiveSessionInfos() const
```

AST · строки 720–729

```
722 Объявляет — TArray<FConcertSessionInfo> SessionsInfo;
723 Вызывает SessionsInfo.Reserve(LiveSessions.Num())
724 Перебор — for (auto& SessionPair : LiveSessions)
726   Вызывает SessionsInfo.Add(SessionPair.Value->GetSessionInfo())
728 Возвращает SessionsInfo
```

<a id="sym-142746"></a>

## FConcertServer::GetArchivedSessionInfos

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 731 · function

```
TArray<FConcertSessionInfo> FConcertServer::GetArchivedSessionInfos() const
```

AST · строки 731–740

```
733 Объявляет — TArray<FConcertSessionInfo> SessionsInfo;
734 Вызывает SessionsInfo.Reserve(ArchivedSessions.Num())
735 Перебор — for (auto& SessionPair : ArchivedSessions)
737   Вызывает SessionsInfo.Add(SessionPair.Value)
739 Возвращает SessionsInfo
```

<a id="sym-142747"></a>

## FConcertServer::GetLiveSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 742 · function

```
TArray<TSharedPtr<IConcertServerSession>> FConcertServer::GetLiveSessions() const
```

AST · строки 742–751

```
744 Объявляет — TArray<TSharedPtr<IConcertServerSession>> SessionsArray;
745 Вызывает SessionsArray.Reserve(LiveSessions.Num())
746 Перебор — for (auto& SessionPair : LiveSessions)
748   Вызывает SessionsArray.Add(SessionPair.Value)
750 Возвращает SessionsArray
```

<a id="sym-142748"></a>

## FConcertServer::GetLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 753 · function

```
TSharedPtr<IConcertServerSession> FConcertServer::GetLiveSession(const FGuid & SessionId) const
```

Возвращает результат LiveSessions.FindRef с аргументами SessionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает LiveSessions.FindRef(SessionId)
```

<a id="sym-142749"></a>

## FConcertServer::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 758 · function

```
TOptional<FConcertSessionInfo> FConcertServer::GetArchivedSessionInfo(const FGuid & SessionId) const
```

AST · строки 758–762

```
760 Объявляет — const FConcertSessionInfo* SessionInfo = ArchivedSessions.Find(SessionId);
761 Возвращает SessionInfo ? *SessionInfo : TOptional<FConcertSessionInfo>{}
```

<a id="sym-142750"></a>

## FConcertServer::GetSessionRepositoriesRootDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 764 · function

```
const FString & FConcertServer::GetSessionRepositoriesRootDir() const
```

Границы Ctags · строки 764–767

```
766 Возвращает SessionRepositoryRootDir
```

<a id="sym-142751"></a>

## FConcertServer::GetSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 769 · function

```
const FConcertServerSessionRepository & FConcertServer::GetSessionRepository(const FGuid & SessionId) const
```

Границы Ctags · строки 769–778

```
771 Объявляет — const FConcertServerSessionRepository* SessionRepository = MountedSessionRepositories.FindByPredicate([SessionId](const FConcertServerSessionRepository& MountedRepository) { return IFileManager::Get().DirectoryExists(*MountedRepository.GetSessionWorkingDir(SessionId)) || IFileManager::Get().DirectoryExists(*MountedRepository.GetSessionSavedDir(SessionId)); });
776 Вызывает check(SessionRepository)
777 Возвращает *SessionRepository
```

<a id="sym-142752"></a>

## FConcertServer::GetSessionRepository::__anon85ed913e0902

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 772 · function

```
FConcertServer::GetSessionRepository::__anon85ed913e0902(const FConcertServerSessionRepository& MountedRepository)
```

Лямбда AST · строки 772–774

```
771 Захват лямбды — [SessionId]
773 Возвращает IFileManager::Get().DirectoryExists(*MountedRepository.GetSessionWorkingDir(SessionId)) || IFileManager::Get().DirectoryExists(*MountedRepository.GetSessionSavedDir(SessionId))
```

<a id="sym-142753"></a>

## FConcertServer::GetSessionSavedDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 780 · function

```
FString FConcertServer::GetSessionSavedDir(const FGuid & SessionId) const
```

AST · строки 780–783

```
782 Возвращает GetSessionRepository(SessionId).GetSessionSavedDir(SessionId)
```

<a id="sym-142754"></a>

## FConcertServer::GetSessionWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 785 · function

```
FString FConcertServer::GetSessionWorkingDir(const FGuid & SessionId) const
```

AST · строки 785–788

```
787 Возвращает GetSessionRepository(SessionId).GetSessionWorkingDir(SessionId)
```

<a id="sym-142755"></a>

## FConcertServer::MountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 790 · function

```
EConcertSessionRepositoryMountResponseCode FConcertServer::MountSessionRepository(FConcertServerSessionRepository Repository,bool bCreateIfNotExist,bool bCleanWorkingDir,bool bCleanExpiredSessions,bool bSearchByPaths,bool bAsDefault)
```

AST с фрагментами · строки 790–882

```
792 Объявляет — EConcertSessionRepositoryMountResponseCode MountStatus = EConcertSessionRepositoryMountResponseCode::Mounted;
793 Объявляет — FText MountStatusText = LOCTEXT("SessionRepository_Mounted", "Repository mounted.");
794 Объявляет — bool bAlreadyMountedByThisProcess = false;
799 Объявляет — FSystemWideCriticalSection ScopedSystemWideMutex(ConcertServerUtil::GetServerSystemMutexName());
800 Объявляет — FConcertServerSessionRepositoryDatabase SessionRepositoryDb;
801 Вызывает ConcertServerUtil::LoadSessionRepositoryDatabase(Role, SessionRepositoryDb)
803 Вызывает check(!Repository.bMounted && Repository.ProcessId == 0)
806 Если (FConcertServerSessionRepository* ExistingRepository = SessionRepositoryDb.Repositories.FindByPredicate( [&Repository, bSearchByPaths](const FConcertServerSessionRepository& Candidate){ return bSearchByPaths ? Candidate.WorkingDir == Repository.WorkingDir && Candidate.SavedDir == Repository.SavedDir : Candidate.RepositoryId == Repository.RepositoryId; }))
809   Если (!ExistingRepository->bMounted || !FPlatformProcess::IsApplicationRunning(ExistingRepository->ProcessId))
811     Вызывает check(Repository.RepositoryRootDir == ExistingRepository->RepositoryRootDir)
812     Записывает в ExistingRepository->bMounted значение true
813     Записывает в ExistingRepository->ProcessId значение FPlatformProcess::GetCurrentProcessId()
814     Записывает в Repository значение *ExistingRepository
815     Вызывает MountedSessionRepositories.Add(Repository)
816     Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
818   Иначе
818     Если (ExistingRepository->ProcessId == FPlatformProcess::GetCurrentProcessId() && MountedSessionRepositories.ContainsByPredicate([&Repository](const FConcertServerSessionRepository& MatchCandidate){ return MatchCandidate.RepositoryId == Repository.RepositoryId; }))
821       Вызывает UE_LOGF(LogConcert, Display, "Remounted repository %ls. The repository is already mounted by this process.", *Repository.RepositoryId.ToString())
822       Записывает в bAlreadyMountedByThisProcess значение true
824     Иначе
826       Вызывает UE_LOGF(LogConcert, Warning, "Failed to mount repository %ls. The repository is already mounted by another process.", *Repository.RepositoryId.ToString())
827       Записывает в MountStatus значение EConcertSessionRepositoryMountResponseCode::AlreadyMounted
828       Записывает в MountStatusText значение LOCTEXT("SessionRepository_AlreadyMounted", "Repository locked by another process.")
831 Иначе
831   Если (bCreateIfNotExist)
833     Записывает в Repository.bMounted значение true
834     Записывает в Repository.ProcessId значение FPlatformProcess::GetCurrentProcessId()
835     Вызывает MountedSessionRepositories.Add(Repository)
836     Вызывает SessionRepositoryDb.Repositories.Add(Repository)
837     Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
839   Иначе
841     Вызывает UE_LOGF(LogConcert, Warning, "Failed to mount repository %ls. The repository was not found.", *Repository.RepositoryId.ToString())
842     Записывает в MountStatus значение EConcertSessionRepositoryMountResponseCode::NotFound
843     Записывает в MountStatusText значение LOCTEXT("SessionRepository_NotFound", "Repository not found.")
848 Если (bAsDefault)
850   Если (MountStatus == EConcertSessionRepositoryMountResponseCode::Mounted)
852     Записывает в DefaultSessionRepository значение Repository
853     Вызывает UE_LOGF(LogConcert, Display, "Default session repository %ls set successfully.", *Repository.RepositoryId.ToString())
855   Иначе
857     Вызывает DefaultSessionRepository.Reset()
858     Вызывает UE_LOGF(LogConcert, Warning, "Default session repository %ls failed to mount.", *Repository.RepositoryId.ToString())
860   Записывает в DefaultSessionRepositoryStatus значение MountStatusText
864 Если (MountStatus == EConcertSessionRepositoryMountResponseCode::Mounted && !bAlreadyMountedByThisProcess)
867   Если (bCleanWorkingDir)
869     Вызывает ConcertUtil::DeleteDirectoryTree(*Repository.WorkingDir)
871   Иначе
871     Если (Settings->bAutoArchiveOnReboot)
874       Вызывает ArchiveOfflineSessions(Repository)
878   Вызывает RecoverSessions(Repository, bCleanExpiredSessions)
881 Возвращает MountStatus
```

<a id="sym-142756"></a>

## FConcertServer::MountSessionRepository::__anon85ed913e0a02

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 807 · function

```
FConcertServer::MountSessionRepository::__anon85ed913e0a02(const FConcertServerSessionRepository& Candidate)
```

Лямбда AST · строки 807–807

```
807 Захват лямбды — [&Repository, bSearchByPaths]
807 Возвращает bSearchByPaths ? Candidate.WorkingDir == Repository.WorkingDir && Candidate.SavedDir == Repository.SavedDir : Candidate.RepositoryId == Repository.RepositoryId
```

<a id="sym-142757"></a>

## FConcertServer::MountSessionRepository::__anon85ed913e0b02

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 819 · function

```
FConcertServer::MountSessionRepository::__anon85ed913e0b02(const FConcertServerSessionRepository& MatchCandidate)
```

Лямбда AST · строки 819–819

```
819 Захват лямбды — [&Repository]
819 Возвращает MatchCandidate.RepositoryId == Repository.RepositoryId
```

<a id="sym-142758"></a>

## FConcertServer::UnmountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 884 · function

```
bool FConcertServer::UnmountSessionRepository(const FGuid & RepositoryId,bool bDropped)
```

AST с фрагментами · строки 884–962

```
887 Объявляет — int32 Index = MountedSessionRepositories.IndexOfByPredicate([&RepositoryId](const FConcertServerSessionRepository& MatchCandidate) { return RepositoryId == MatchCandidate.RepositoryId; });
888 Если (Index == INDEX_NONE)
890   Возвращает false
893 Объявляет — FConcertServerSessionRepository& Repository = MountedSessionRepositories[Index];
894 Вызывает check(Repository.bMounted)
895 Вызывает check(Repository.ProcessId == FPlatformProcess::GetCurrentProcessId())
898 Объявляет — TArray<FGuid> LiveSessionIds;
899 Вызывает LiveSessions.GetKeys(LiveSessionIds)
900 Перебор — for (const FGuid& LiveSessionId : LiveSessionIds)
902   Объявляет — const FConcertServerSessionRepository& SessionRepository = GetSessionRepository(LiveSessionId);
903   Если (SessionRepository.RepositoryId == RepositoryId)
905     Вызывает DestroyLiveSession(LiveSessionId, /*bDeleteSessionData*/bDropped)
910 Объявляет — TArray<FGuid> ArchivedSessionIds;
911 Вызывает ArchivedSessions.GetKeys(ArchivedSessionIds)
912 Перебор — for (const FGuid& ArchivedSessionId : ArchivedSessionIds)
914   Объявляет — const FConcertServerSessionRepository& SessionRepository = GetSessionRepository(ArchivedSessionId);
915   Если (SessionRepository.RepositoryId == RepositoryId)
917     Вызывает DestroyArchivedSession(ArchivedSessionId, /*bDeleteSessionData*/bDropped)
921 Если (DefaultSessionRepository && DefaultSessionRepository->RepositoryId == RepositoryId)
923   Вызывает DefaultSessionRepository.Reset()
924   Записывает в DefaultSessionRepositoryStatus значение LOCTEXT("SessionRepository_Unmounted", "Repository unmounted.")
925   Вызывает UE_LOGF(LogConcert, Warning, "Default repository %ls unmounted. No session will be created until a mounted repository is set as default", *RepositoryId.ToString())
927 Иначе
929   Вызывает UE_LOGF(LogConcert, Display, "Repository %ls unmounted.", *RepositoryId.ToString())
932 Если (bDropped && !Repository.RepositoryRootDir.IsEmpty())
934   Объявляет — FString RepositoryDir = Repository.RepositoryRootDir / Repository.RepositoryId.ToString();
935   Если (ConcertUtil::DeleteDirectoryTree(*RepositoryDir))
937     Вызывает UE_LOGF(LogConcert, Display, "Repository %ls deleted.", *Repository.RepositoryId.ToString())
942 Вызывает MountedSessionRepositories.RemoveAt(Index)
946 Объявляет — FSystemWideCriticalSection ScopedSystemWideMutex(ConcertServerUtil::GetServerSystemMutexName());
947 Объявляет — FConcertServerSessionRepositoryDatabase SessionRepositoryDb;
948 Вызывает ConcertServerUtil::LoadSessionRepositoryDatabase(Role, SessionRepositoryDb)
949 Если (bDropped)
951   Вызывает SessionRepositoryDb.Repositories.RemoveAll([&RepositoryId](const FConcertServerSessionRepository& RemoveCandidate) { return RepositoryId == RemoveCandidate.RepositoryId; })
953 Иначе
953   Если (FConcertServerSessionRepository* UnmountedRepo = SessionRepositoryDb.Repositories.FindByPredicate([&RepositoryId](const FConcertServerSessionRepository& MatchRepository) { return RepositoryId == MatchRepository.RepositoryId; }))
955     Записывает в UnmountedRepo->bMounted значение false
956     Записывает в UnmountedRepo->ProcessId значение 0
958 Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
961 Возвращает true
```

<a id="sym-142759"></a>

## FConcertServer::UnmountSessionRepository::__anon85ed913e0c02

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 887 · function

```
FConcertServer::UnmountSessionRepository::__anon85ed913e0c02(const FConcertServerSessionRepository& MatchCandidate)
```

Лямбда AST · строки 887–887

```
887 Захват лямбды — [&RepositoryId]
887 Возвращает RepositoryId == MatchCandidate.RepositoryId
```

<a id="sym-142760"></a>

## FConcertServer::UnmountSessionRepository::__anon85ed913e0d02

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 951 · function

```
FConcertServer::UnmountSessionRepository::__anon85ed913e0d02(const FConcertServerSessionRepository& RemoveCandidate)
```

Лямбда AST · строки 951–951

```
951 Захват лямбды — [&RepositoryId]
951 Возвращает RepositoryId == RemoveCandidate.RepositoryId
```

<a id="sym-142761"></a>

## FConcertServer::UnmountSessionRepository::__anon85ed913e0e02

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 953 · function

```
FConcertServer::UnmountSessionRepository::__anon85ed913e0e02(const FConcertServerSessionRepository& MatchRepository)
```

Лямбда AST · строки 953–953

```
953 Захват лямбды — [&RepositoryId]
953 Возвращает RepositoryId == MatchRepository.RepositoryId
```

<a id="sym-142762"></a>

## FConcertServer::MountDefaultSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 964 · function

```
bool FConcertServer::MountDefaultSessionRepository(const UConcertServerConfig * ServerConfig)
```

AST · строки 964–985

```
966 Если (DefaultSessionRepository)
968   Возвращает true
972 Если (!ServerConfig->WorkingDir.IsEmpty() || !ServerConfig->ArchiveDir.IsEmpty())
974   Объявляет — FConcertServerSessionRepository Repository(Role, FGuid::NewGuid(), ServerConfig->WorkingDir, ServerConfig->ArchiveDir);
975   Возвращает MountSessionRepository(MoveTemp(Repository), /*bCreateIfNotExist*/true, ServerConfig->bCleanWorkingDir, /*bCleanupExpiredSession*/true, /*bSearchByPath*/true, /*bAsDefault*/true) == EConcertSessionRepositoryMountResponseCode::Mounted
978 Иначе
978   Если (ServerConfig->bMountDefaultSessionRepository)
980     Объявляет — FConcertServerSessionRepository Repository(GetSessionRepositoriesRootDir(), FGuid());
981     Возвращает MountSessionRepository(MoveTemp(Repository), /*bCreateIfNotExist*/true, ServerConfig->bCleanWorkingDir, /*bCleanupExpiredSession*/true, /*bSearchByPath*/false, /*bAsDefault*/true) == EConcertSessionRepositoryMountResponseCode::Mounted
984 Возвращает false
```

<a id="sym-142763"></a>

## FConcertServer::HandleDiscoverServersEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 987 · function

```
void FConcertServer::HandleDiscoverServersEvent(const FConcertMessageContext & Context)
```

AST с фрагментами · строки 987–1006

```
989 Объявляет — const FConcertAdmin_DiscoverServersEvent* Message = Context.GetMessage<FConcertAdmin_DiscoverServersEvent>();
991 Если (Message->ConcertProtocolVersion == EConcertMessageVersion::LatestVersion && ServerAdminEndpoint.IsValid() && Message->RequiredRole == Role && Message->RequiredVersion == VERSION_STRINGIFY(ENGINE_MAJOR_VERSION)
996   Если (Settings->AuthorizedClientKeys.Num() == 0 || Settings->AuthorizedClientKeys.Contains(Message->ClientAuthenticationKey))
998     Объявляет — FConcertAdmin_ServerDiscoveredEvent DiscoveryInfo;
999     Записывает в DiscoveryInfo.ConcertProtocolVersion значение EConcertMessageVersion::LatestVersion
1000     Записывает в DiscoveryInfo.ServerName значение ServerInfo.ServerName
1001     Записывает в DiscoveryInfo.InstanceInfo значение ServerInfo.InstanceInfo
1002     Записывает в DiscoveryInfo.ServerFlags значение ServerInfo.ServerFlags
1003     Вызывает ServerAdminEndpoint->SendEvent(DiscoveryInfo, Context.SenderConcertEndpointId)
```

<a id="sym-142764"></a>

## FConcertServer::HandleMountSessionRepositoryRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1008 · function

```
TFuture<FConcertAdmin_MountSessionRepositoryResponse> FConcertServer::HandleMountSessionRepositoryRequest(const FConcertMessageContext & Context)
```

AST · строки 1008–1025

```
1010 Объявляет — const FConcertAdmin_MountSessionRepositoryRequest* Message = Context.GetMessage<FConcertAdmin_MountSessionRepositoryRequest>();
1012 Объявляет — FConcertAdmin_MountSessionRepositoryResponse ResponseData;
1013 Если (Message->RepositoryRootDir.IsEmpty())
1015   Объявляет — FConcertServerSessionRepository Repository(GetSessionRepositoriesRootDir(), Message->RepositoryId);
1016   Записывает в ResponseData.MountStatus значение MountSessionRepository(MoveTemp(Repository), Message->bCreateIfNotExist, /*bCleanWorkingDir*/false, /*bCleanExpiredSessions*/false, /*bSearchByPaths*/false, Message->bAsServerDefault)
1018 Иначе
1020   Объявляет — FConcertServerSessionRepository Repository(Message->RepositoryRootDir, Message->RepositoryId);
1021   Записывает в ResponseData.MountStatus значение MountSessionRepository(MoveTemp(Repository), Message->bCreateIfNotExist, /*bCleanWorkingDir*/false, /*bCleanExpiredSessions*/false, /*bSearchByPaths*/false, Message->bAsServerDefault)
1024 Возвращает FConcertAdmin_MountSessionRepositoryResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142765"></a>

## FConcertServer::HandleGetSessionRepositoriesRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1027 · function

```
TFuture<FConcertAdmin_GetSessionRepositoriesResponse> FConcertServer::HandleGetSessionRepositoriesRequest(const FConcertMessageContext & Context)
```

AST · строки 1027–1056

```
1030 Объявляет — FSystemWideCriticalSection ScopedSystemWideMutex(ConcertServerUtil::GetServerSystemMutexName());
1033 Объявляет — FConcertServerSessionRepositoryDatabase SessionRepositoryDb;
1034 Вызывает ConcertServerUtil::LoadSessionRepositoryDatabase(Role, SessionRepositoryDb)
1035 Объявляет — bool bDatabaseUpdated = false;
1038 Объявляет — FConcertAdmin_GetSessionRepositoriesResponse ResponseData;
1039 Перебор — for (FConcertServerSessionRepository& Repository : SessionRepositoryDb.Repositories)
1041   Если (Repository.bMounted && !FPlatformProcess::IsApplicationRunning(Repository.ProcessId))
1043     Записывает в Repository.bMounted значение false
1044     Записывает в Repository.ProcessId значение 0
1045     Записывает в bDatabaseUpdated значение true
1047   Вызывает ResponseData.SessionRepositories.Add(FConcertSessionRepositoryInfo{Repository.RepositoryId, Repository.bMounted})
1050 Если (bDatabaseUpdated)
1052   Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
1055 Возвращает FConcertAdmin_GetSessionRepositoriesResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142766"></a>

## FConcertServer::HandleDropSessionRepositoriesRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1058 · function

```
TFuture<FConcertAdmin_DropSessionRepositoriesResponse> FConcertServer::HandleDropSessionRepositoriesRequest(const FConcertMessageContext & Context)
```

AST · строки 1058–1111

```
1060 Объявляет — const FConcertAdmin_DropSessionRepositoriesRequest* Message = Context.GetMessage<FConcertAdmin_DropSessionRepositoriesRequest>();
1061 Объявляет — FConcertAdmin_DropSessionRepositoriesResponse ResponseData;
1064 Перебор — for (const FGuid& RepositoryId : Message->RepositoryIds)
1066   Если (UnmountSessionRepository(RepositoryId, /*bDropped*/true))
1068     Вызывает ResponseData.DroppedRepositoryIds.Add(RepositoryId)
1074 Объявляет — FSystemWideCriticalSection ScopedSystemWideMutex(ConcertServerUtil::GetServerSystemMutexName());
1075 Объявляет — FConcertServerSessionRepositoryDatabase SessionRepositoryDb;
1076 Вызывает ConcertServerUtil::LoadSessionRepositoryDatabase(Role, SessionRepositoryDb)
1079 Перебор — for (const FGuid& RepositoryId : Message->RepositoryIds)
1081   Объявляет — int32 Index = SessionRepositoryDb.Repositories.IndexOfByPredicate([&RepositoryId](const FConcertServerSessionRepository& Repository) { return Repository.RepositoryId == RepositoryId; });
1082   Если (Index == INDEX_NONE)
1084     Вызывает ResponseData.DroppedRepositoryIds.Add(RepositoryId)
1085     Переходит к следующей итерации — continue;
1088   Объявляет — FConcertServerSessionRepository& Repository = SessionRepositoryDb.Repositories[Index];
1089   Если (!Repository.bMounted || !FPlatformProcess::IsApplicationRunning(Repository.ProcessId))
1092     Если (!Repository.RepositoryRootDir.IsEmpty())
1094       Объявляет — FString ReposDir = Repository.RepositoryRootDir / Repository.RepositoryId.ToString();
1095       Вызывает ConcertUtil::DeleteDirectoryTree(*ReposDir)
1099     Вызывает SessionRepositoryDb.Repositories.RemoveAt(Index)
1100     Вызывает ResponseData.DroppedRepositoryIds.Add(RepositoryId)
1104 Если (ResponseData.DroppedRepositoryIds.Num())
1106   Вызывает ConcertServerUtil::SaveSessionRepositoryDatabase(Role, SessionRepositoryDb)
1110 Возвращает FConcertAdmin_DropSessionRepositoriesResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142767"></a>

## FConcertServer::HandleDropSessionRepositoriesRequest::__anon85ed913e0f02

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1081 · function

```
FConcertServer::HandleDropSessionRepositoriesRequest::__anon85ed913e0f02(const FConcertServerSessionRepository& Repository)
```

Лямбда AST · строки 1081–1081

```
1081 Захват лямбды — [&RepositoryId]
1081 Возвращает Repository.RepositoryId == RepositoryId
```

<a id="sym-142768"></a>

## FConcertServer::ValidateFileSharing

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1114 · function

```
EConcertResponseCode FConcertServer::ValidateFileSharing(const FConcertSessionFileShare & InRequest,FConcertSessionFileShare & OutFileShare,FText & OutFailureReason)
```

AST · строки 1114–1165

```
1117 Записывает в OutFileShare.bFileShareEnabled значение false
1118 Записывает в OutFileShare.FileShareRoot значение TEXT("")
1121 Если (FileSharingService && InRequest.bFileShareEnabled && Settings->bEnableFileSharing)
1124   Записывает в OutFileShare.Challenge значение InRequest.Challenge
1126   Объявляет — FString BaseDir = FPaths::ConvertRelativePathToFull(Settings->RootFileSharingPath.Path);
1127   Объявляет — FString Normalized = FPaths::ConvertRelativePathToFull(InRequest.Challenge.Path);
1129   Если (!BaseDir.IsEmpty() && FPaths::IsUnderDirectory(Normalized, BaseDir))
1131     Объявляет — TSharedPtr<FArchive> Reader = FileSharingService->CreateReader(Normalized);
1132     Если (Reader)
1134       Объявляет — FConcertSessionChallengeData ChallengeData;
1135       Операция — *Reader << ChallengeData.ChallengeKey
1136       Операция — *Reader << ChallengeData.CreationTimeInTicks
1138       Если (ChallengeData == InRequest.Challenge.Data)
1141         Записывает в OutFileShare.bFileShareEnabled значение true
1142         Записывает в OutFileShare.FileShareRoot значение Settings->RootFileSharingPath.Path
1147   Если (!OutFileShare.bFileShareEnabled)
1149     Записывает в OutFailureReason значение LOCTEXT("Error_FailedChallenge", "The client failed to prove they could support file sharing.")
1150     Возвращает EConcertResponseCode::Failed
1153 Иначе
1153   Если (FileSharingService && FileSharingService->IsEnabled() && Settings->bEnableFileSharing)
1155     Записывает в OutFailureReason значение LOCTEXT("Error_NoFileSharing", "The server is setup for file sharing. Clients joining a session must support file sharing.")
1156     Возвращает EConcertResponseCode::Failed
1158   Иначе
1158     Если (InRequest.bFileShareEnabled)
1160       Записывает в OutFailureReason значение LOCTEXT("Error_FileSharingFromClient", "The client asked for file sharing but the server does not support it.")
1161       Возвращает EConcertResponseCode::Failed
1164 Возвращает EConcertResponseCode::Success
```

<a id="sym-142769"></a>

## FConcertServer::FillSessionResponseInfoFromFileShareChallenge

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1168 · function

```
bool FConcertServer::FillSessionResponseInfoFromFileShareChallenge(const TCreateOrJoinMessage * Message,FConcertAdmin_SessionInfoResponse & ResponseData,const FConcertSessionInfo & SessionInfo)
```

AST · строки 1168–1191

```
1170 Объявляет — const TCHAR* ServerSessionNamePtr = *SessionInfo.SessionName;
1172 Если (Message->FileShare.bFileShareEnabled)
1174   Вызывает UE_LOGF(LogConcert, Display, "Validating file sharing challenge from user %ls to join session %ls (Id: %ls, Owner: %ls)", *Message->OwnerClientInfo.UserName, ServerSessionNamePtr, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
1177 Записывает в ResponseData.ResponseCode значение ValidateFileSharing(Message->FileShare, ResponseData.FileShare, ResponseData.Reason)
1179 Если (ResponseData.ResponseCode != EConcertResponseCode::Success)
1181   Вызывает UE_LOGF(LogConcert, Display, "Refusing user %ls to join session %ls because of failed file share challenge. (Id: %ls, Owner: %ls, Reason: %ls)", *Message->OwnerClientInfo.UserName, ServerSessionNamePtr, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName, *ResponseData.Reason.ToString())
1183 Иначе
1186   Записывает в ResponseData.SessionInfo значение SessionInfo
1187   Вызывает UE_LOGF(LogConcert, Display, "Allowing user %ls to join session %ls.  File sharing is %ls. (Id: %ls, Owner: %ls)", *Message->OwnerClientInfo.UserName, ServerSessionNamePtr, ResponseData.FileShare.bFileShareEnabled ? TEXT("enabled") : TEXT("disabled"), *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
1190 Возвращает ResponseData.ResponseCode == EConcertResponseCode::Success
```

<a id="sym-142770"></a>

## FConcertServer::HandleCreateSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1193 · function

```
TFuture<FConcertAdmin_SessionInfoResponse> FConcertServer::HandleCreateSessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1193–1231

```
1195 Объявляет — const FConcertAdmin_CreateSessionRequest* Message = Context.GetMessage<FConcertAdmin_CreateSessionRequest>();
1198 Объявляет — FConcertAdmin_SessionInfoResponse ResponseData;
1201 Объявляет — FText CreateFailureReason;
1202 Объявляет — TSharedPtr<IConcertServerSession> NewServerSession;
1204 Объявляет — FConcertSessionInfo SessionInfo = CreateSessionInfo();
1205 Записывает в SessionInfo.OwnerInstanceId значение Message->OwnerClientInfo.InstanceInfo.InstanceId
1206 Записывает в SessionInfo.OwnerUserName значение Message->OwnerClientInfo.UserName
1207 Записывает в SessionInfo.OwnerDeviceName значение Message->OwnerClientInfo.DeviceName
1208 Записывает в SessionInfo.SessionName значение Message->SessionName
1209 Записывает в SessionInfo.Settings значение Message->SessionSettings
1210 Вызывает SessionInfo.VersionInfos.Add(Message->VersionInfo)
1211 Если (FillSessionResponseInfoFromFileShareChallenge(Message, ResponseData, SessionInfo))
1214   Записывает в SessionInfo.FileSharing значение ResponseData.FileShare
1215   Записывает в NewServerSession значение CreateSession(SessionInfo, CreateFailureReason)
1216   Если (NewServerSession)
1218     Записывает в ResponseData.SessionInfo значение NewServerSession->GetSessionInfo()
1223 Если (!NewServerSession)
1225   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1226   Записывает в ResponseData.Reason значение CreateFailureReason
1227   Вызывает UE_LOGF(LogConcert, Display, "Session creation failed. (User: %ls, Reason: %ls)", *Message->OwnerClientInfo.UserName, *ResponseData.Reason.ToString())
1230 Возвращает FConcertAdmin_SessionInfoResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142771"></a>

## FConcertServer::HandleFindSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1233 · function

```
TFuture<FConcertAdmin_SessionInfoResponse> FConcertServer::HandleFindSessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1233–1253

```
1235 Объявляет — const FConcertAdmin_FindSessionRequest* Message = Context.GetMessage<FConcertAdmin_FindSessionRequest>();
1237 Объявляет — FConcertAdmin_SessionInfoResponse ResponseData;
1240 Объявляет — TSharedPtr<IConcertServerSession> ServerSession = GetLiveSession(Message->SessionId);
1241 Если (CanJoinSession(ServerSession, Message->SessionSettings, Message->VersionInfo, Message->ConcertEndpointId, Message->OwnerClientInfo, &ResponseData.Reason))
1243   Вызывает FillSessionResponseInfoFromFileShareChallenge(Message, ResponseData, ServerSession->GetSessionInfo())
1245 Иначе
1247   Объявляет — const TCHAR* ServerSessionNamePtr = ServerSession ? *ServerSession->GetName() : TEXT("<unknown>");
1248   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1249   Вызывает UE_LOGF(LogConcert, Display, "Refusing user %ls to join session %ls (Id: %ls, Owner: %ls, Reason: %ls)", *Message->OwnerClientInfo.UserName, ServerSessionNamePtr, *Message->SessionId.ToString(), ServerSession ? *ServerSession->GetSessionInfo().OwnerUserName : TEXT("unknown owner"), *ResponseData.Reason.ToString())
1252 Возвращает FConcertAdmin_SessionInfoResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142772"></a>

## FConcertServer::HandleCopySessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1255 · function

```
TFuture<FConcertAdmin_SessionInfoResponse> FConcertServer::HandleCopySessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1255–1290

```
1257 Объявляет — const FConcertAdmin_CopySessionRequest* Message = Context.GetMessage<FConcertAdmin_CopySessionRequest>();
1260 Объявляет — FText FailureReason;
1261 Объявляет — TSharedPtr<IConcertServerSession> NewServerSession;
1263 Объявляет — FConcertSessionInfo SessionInfo = CreateSessionInfo();
1264 Записывает в SessionInfo.OwnerInstanceId значение Message->OwnerClientInfo.InstanceInfo.InstanceId
1265 Записывает в SessionInfo.OwnerUserName значение Message->OwnerClientInfo.UserName
1266 Записывает в SessionInfo.OwnerDeviceName значение Message->OwnerClientInfo.DeviceName
1267 Записывает в SessionInfo.SessionName значение Message->SessionName
1268 Записывает в SessionInfo.Settings значение Message->SessionSettings
1269 Вызывает SessionInfo.VersionInfos.Add(Message->VersionInfo)
1270 Записывает в NewServerSession значение Message->bRestoreOnly ? RestoreSession(Message->SessionId, SessionInfo, Message->SessionFilter, FailureReason) : CopySession(Message->SessionId, SessionInfo, Message->SessionFilter, FailureReason)
1276 Объявляет — FConcertAdmin_SessionInfoResponse ResponseData;
1277 Если (NewServerSession)
1279   Записывает в ResponseData.SessionInfo значение NewServerSession->GetSessionInfo()
1280   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1282 Иначе
1284   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1285   Записывает в ResponseData.Reason значение FailureReason
1286   Вызывает UE_LOGF(LogConcert, Display, "Session copy failed. (User: %ls, Reason: %ls)", *Message->OwnerClientInfo.UserName, *ResponseData.Reason.ToString())
1289 Возвращает FConcertAdmin_SessionInfoResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142773"></a>

## FConcertServer::HandleArchiveSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1292 · function

```
TFuture<FConcertAdmin_ArchiveSessionResponse> FConcertServer::HandleArchiveSessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1292–1329

```
1294 Объявляет — const FConcertAdmin_ArchiveSessionRequest* Message = Context.GetMessage<FConcertAdmin_ArchiveSessionRequest>();
1296 Объявляет — FConcertAdmin_ArchiveSessionResponse ResponseData;
1299 Объявляет — TSharedPtr<IConcertServerSession> ServerSession = GetLiveSession(Message->SessionId);
1300 Записывает в ResponseData.SessionId значение Message->SessionId
1301 Записывает в ResponseData.SessionName значение ServerSession ? ServerSession->GetName() : TEXT("<unknown>")
1302 Если (ServerSession)
1304   Объявляет — FText FailureReason;
1305   Объявляет — const FGuid ArchivedSessionId = ArchiveSession(Message->SessionId, Message->ArchiveNameOverride, Message->SessionFilter, FailureReason);
1306   Если (ArchivedSessionId.IsValid())
1308     Объявляет — const FConcertSessionInfo& ArchivedSessionInfo = ArchivedSessions.FindChecked(ArchivedSessionId);
1309     Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1310     Записывает в ResponseData.ArchiveId значение ArchivedSessionId
1311     Записывает в ResponseData.ArchiveName значение ArchivedSessionInfo.SessionName
1312     Вызывает UE_LOGF(LogConcert, Display, "User %ls archived session %ls (%ls) as %ls (%ls)", *Message->UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString(), *ResponseData.ArchiveName, *ResponseData.ArchiveId.ToString())
1314   Иначе
1316     Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1317     Записывает в ResponseData.Reason значение FailureReason
1318     Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to archive session %ls (Id: %ls, Reason: %ls)", *Message->UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString(), *ResponseData.Reason.ToString())
1321 Иначе
1323   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1324   Записывает в ResponseData.Reason значение LOCTEXT("Error_SessionDoesNotExist", "Session does not exist.")
1325   Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to archive session %ls (Id: %ls, Reason: %ls)", *Message->UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString(), *ResponseData.Reason.ToString())
1328 Возвращает FConcertAdmin_ArchiveSessionResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142774"></a>

## FConcertServer::HandleRenameSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1331 · function

```
TFuture<FConcertAdmin_RenameSessionResponse> FConcertServer::HandleRenameSessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1331–1334

```
1333 Возвращает FConcertAdmin_RenameSessionResponse::AsFuture(RenameSessionInternal(*Context.GetMessage<FConcertAdmin_RenameSessionRequest>(), /*bCheckPermission*/true))
```

<a id="sym-142775"></a>

## FConcertServer::RenameSessionInternal

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1336 · function

```
FConcertAdmin_RenameSessionResponse FConcertServer::RenameSessionInternal(const FConcertAdmin_RenameSessionRequest & Request,bool bCheckPermission)
```

AST · строки 1336–1395

```
1338 Объявляет — FConcertAdmin_RenameSessionResponse ResponseData;
1339 Записывает в ResponseData.SessionId значение Request.SessionId
1340 Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1342 Если (TSharedPtr<IConcertServerSession> ServerSession = GetLiveSession(Request.SessionId))
1344   Записывает в ResponseData.OldName значение ServerSession->GetName()
1346   Если (bCheckPermission && !IsRequestFromSessionOwner(ServerSession, Request.UserName, Request.DeviceName))
1348     Записывает в ResponseData.Reason значение LOCTEXT("Error_Rename_InvalidPerms_NotOwner", "Not the session owner.")
1349     Вызывает UE_LOGF(LogConcert, Error, "User %ls failed to rename live session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ServerSession->GetName(), *ResponseData.SessionId.ToString(), *ServerSession->GetSessionInfo().OwnerUserName, *ResponseData.Reason.ToString())
1351   Иначе
1351     Если (GetLiveSessionIdByName(Request.NewName).IsValid())
1353       Записывает в ResponseData.Reason значение FText::Format(LOCTEXT("Error_Rename_SessionAlreadyExists", "Session '{0}' already exists"), FText::AsCultureInvariant(Request.NewName))
1354       Вызывает UE_LOGF(LogConcert, Error, "User %ls failed to rename live session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ServerSession->GetName(), *ResponseData.SessionId.ToString(), *ServerSession->GetSessionInfo().OwnerUserName, *ResponseData.Reason.ToString())
1356     Иначе
1358       Вызывает ServerSession->SetName(Request.NewName)
1359       Вызывает EventSink->OnLiveSessionRenamed(*this, ServerSession.ToSharedRef())
1361       Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1362       Вызывает UE_LOGF(LogConcert, Display, "User %ls renamed live session %ls from %ls to %ls", *Request.UserName, *ResponseData.SessionId.ToString(), *ResponseData.OldName, *ServerSession->GetName())
1365 Иначе
1365   Если (FConcertSessionInfo* ArchivedSessionInfo = ArchivedSessions.Find(Request.SessionId))
1367     Записывает в ResponseData.OldName значение ArchivedSessionInfo->SessionName
1369     Если (bCheckPermission && (ArchivedSessionInfo->OwnerUserName != Request.UserName || ArchivedSessionInfo->OwnerDeviceName != Request.DeviceName))
1371       Записывает в ResponseData.Reason значение LOCTEXT("Error_Rename_InvalidPerms_NotOwner", "Not the session owner.")
1372       Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to rename archived session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ArchivedSessionInfo->SessionName, *ResponseData.SessionId.ToString(), *ArchivedSessionInfo->OwnerUserName, *ResponseData.Reason.ToString())
1374     Иначе
1374       Если (GetArchivedSessionIdByName(Request.NewName).IsValid())
1376         Записывает в ResponseData.Reason значение FText::Format(LOCTEXT("Error_Rename_ArchiveAlreadyExists", "Archive '{0}' already exists"), FText::AsCultureInvariant(Request.NewName))
1377         Вызывает UE_LOGF(LogConcert, Error, "User %ls failed to rename archived session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ArchivedSessionInfo->SessionName, *ResponseData.SessionId.ToString(), *ArchivedSessionInfo->OwnerUserName, *ResponseData.Reason.ToString())
1379       Иначе
1381         Записывает в ArchivedSessionInfo->SessionName значение Request.NewName
1382         Вызывает EventSink->OnArchivedSessionRenamed(*this, GetSessionSavedDir(Request.SessionId), *ArchivedSessionInfo)
1384         Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1385         Вызывает UE_LOGF(LogConcert, Display, "User %ls renamed archived session %ls from %ls to %ls", *Request.UserName, *ResponseData.SessionId.ToString(), *ResponseData.OldName, *Request.NewName)
1388   Иначе
1390     Записывает в ResponseData.Reason значение LOCTEXT("Error_Rename_DoesNotExist", "Session does not exist.")
1391     Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to rename session (Id: %ls, Reason: %ls)", *Request.UserName, *ResponseData.SessionId.ToString(), *ResponseData.Reason.ToString())
1394 Возвращает ResponseData
```

<a id="sym-142776"></a>

## FConcertServer::HandleBatchDeleteSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1397 · function

```
TFuture<FConcertAdmin_BatchDeleteSessionResponse> FConcertServer::HandleBatchDeleteSessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1397–1432

```
1399 Объявляет — FConcertAdmin_BatchDeleteSessionResponse ResponseData;
1400 Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1402 Объявляет — const FConcertAdmin_BatchDeleteSessionRequest& Request = *Context.GetMessage<FConcertAdmin_BatchDeleteSessionRequest>();
1403 Объявляет — TMap<FGuid, FString> SessionNames;
1404 Если (ValidateBatchDeletionRequest(Request, ResponseData, SessionNames))
1406   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1407   Объявляет — FConcertAdmin_DeleteSessionRequest DeleteSingleSessionRequest;
1408   Перебор — for (const FGuid& SessionToDelete : Request.SessionIds)
1410     Объявляет — const bool bSkip = ResponseData.NotOwnedByClient.ContainsByPredicate([&SessionToDelete](const FDeletedSessionInfo& Info ){ return Info.SessionId == SessionToDelete; });
1411     Если (bSkip)
1413       Переходит к следующей итерации — continue;
1416     Записывает в DeleteSingleSessionRequest.SessionId значение SessionToDelete
1417     Объявляет — const FConcertAdmin_DeleteSessionResponse DeleteResponse = DeleteSessionInternal(DeleteSingleSessionRequest, false);
1418     Если (DeleteResponse.ResponseCode == EConcertResponseCode::Success)
1420       Вызывает ResponseData.DeletedItems.Add({ SessionToDelete, SessionNames[SessionToDelete] })
1422     Иначе
1425       Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1426       Выходит из ближайшего цикла или switch — break;
1431 Возвращает FConcertAdmin_BatchDeleteSessionResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142777"></a>

## FConcertServer::HandleBatchDeleteSessionRequest::__anon85ed913e1002

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1410 · function

```
FConcertServer::HandleBatchDeleteSessionRequest::__anon85ed913e1002(const FDeletedSessionInfo& Info )
```

Лямбда AST · строки 1410–1410

```
1410 Захват лямбды — [&SessionToDelete]
1410 Возвращает Info.SessionId == SessionToDelete
```

<a id="sym-142778"></a>

## FConcertServer::ValidateBatchDeletionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1434 · function

```
bool FConcertServer::ValidateBatchDeletionRequest(const FConcertAdmin_BatchDeleteSessionRequest & Request,FConcertAdmin_BatchDeleteSessionResponse & OutResponse,TMap<FGuid,FString> & PreparedSessionInfo) const
```

AST · строки 1434–1481

```
1436 Объявляет — TArray<FDeletedSessionInfo> NotOwnedByClient;
1437 Перебор — for (const FGuid& SessionToDelete : Request.SessionIds)
1439   Если (TSharedPtr<IConcertServerSession> ServerSession = GetLiveSession(SessionToDelete))
1441     Объявляет — const bool bHasPermission = IsRequestFromSessionOwner(ServerSession, Request.UserName, Request.DeviceName);
1442     Если (!bHasPermission && (Request.Flags & EBatchSessionDeletionFlags::SkipForbiddenSessions) != EBatchSessionDeletionFlags::Strict)
1444       Вызывает NotOwnedByClient.Add({ SessionToDelete, ServerSession->GetName() })
1446     Иначе
1446       Если (!bHasPermission)
1448         Записывает в OutResponse.Reason значение LOCTEXT("Error_BatchDelete_InvalidPerms_NotOwner", "Not the session owner.")
1449         Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete live session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ServerSession->GetName(), *SessionToDelete.ToString(), *ServerSession->GetSessionInfo().OwnerUserName, *OutResponse.Reason.ToString())
1450         Возвращает false
1453     Вызывает PreparedSessionInfo.Add(SessionToDelete, ServerSession->GetName())
1455   Иначе
1455     Если (const FConcertSessionInfo* ArchivedSessionInfo = ArchivedSessions.Find(SessionToDelete))
1457       Объявляет — const bool bHasPermission = IsRequestFromSessionOwner(*ArchivedSessionInfo, Request.UserName, Request.DeviceName);
1458       Если (!bHasPermission && (Request.Flags & EBatchSessionDeletionFlags::SkipForbiddenSessions) != EBatchSessionDeletionFlags::Strict)
1460         Вызывает NotOwnedByClient.Add({ SessionToDelete, ArchivedSessionInfo->SessionName })
1462       Иначе
1462         Если (!bHasPermission)
1464           Записывает в OutResponse.Reason значение LOCTEXT("Error_BatchDelete_InvalidPerms_NotOwner", "Not the session owner.")
1465           Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete live session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ArchivedSessionInfo->SessionName, *SessionToDelete.ToString(), *ArchivedSessionInfo->OwnerUserName, *OutResponse.Reason.ToString())
1466           Возвращает false
1469       Вызывает PreparedSessionInfo.Add(SessionToDelete, ArchivedSessionInfo->SessionName)
1471     Иначе
1473       Записывает в OutResponse.Reason значение FText::Format(LOCTEXT("Error_BatchDelete_SessionDoesNotExist", "Session ID {0} does not exist."), FText::FromString(SessionToDelete.ToString()))
1474       Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete session (Id: %ls, Reason: %ls)", *Request.UserName, *SessionToDelete.ToString(), *OutResponse.Reason.ToString())
1475       Возвращает false
1479 Записывает в OutResponse.NotOwnedByClient значение MoveTemp(NotOwnedByClient)
1480 Возвращает true
```

<a id="sym-142779"></a>

## FConcertServer::HandleDeleteSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1483 · function

```
TFuture<FConcertAdmin_DeleteSessionResponse> FConcertServer::HandleDeleteSessionRequest(const FConcertMessageContext & Context)
```

AST · строки 1483–1486

```
1485 Возвращает FConcertAdmin_DeleteSessionResponse::AsFuture(DeleteSessionInternal(*Context.GetMessage<FConcertAdmin_DeleteSessionRequest>(), /*bCheckPermission*/true))
```

<a id="sym-142780"></a>

## FConcertServer::DeleteSessionInternal

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1488 · function

```
FConcertAdmin_DeleteSessionResponse FConcertServer::DeleteSessionInternal(const FConcertAdmin_DeleteSessionRequest & Request,bool bCheckPermission)
```

AST · строки 1488–1541

```
1490 Объявляет — FConcertAdmin_DeleteSessionResponse ResponseData;
1491 Записывает в ResponseData.SessionId значение Request.SessionId
1492 Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1494 Если (TSharedPtr<IConcertServerSession> ServerSession = GetLiveSession(Request.SessionId))
1496   Записывает в ResponseData.SessionName значение ServerSession->GetName()
1498   Если (bCheckPermission && !IsRequestFromSessionOwner(ServerSession, Request.UserName, Request.DeviceName))
1500     Записывает в ResponseData.Reason значение LOCTEXT("Error_Delete_InvalidPerms_NotOwner", "Not the session owner.")
1501     Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete live session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString(), *ServerSession->GetSessionInfo().OwnerUserName, *ResponseData.Reason.ToString())
1503   Иначе
1503     Если (!DestroyLiveSession(Request.SessionId, /*bDeleteSessionData*/true))
1505       Записывает в ResponseData.Reason значение LOCTEXT("Error_Delete_SessionFailedToDestroy", "Failed to destroy session.")
1506       Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete live session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString(), *ServerSession->GetSessionInfo().OwnerUserName, *ResponseData.Reason.ToString())
1508     Иначе
1510       Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1511       Вызывает UE_LOGF(LogConcert, Display, "User %ls deleted live session %ls (%ls)", *Request.UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString())
1514 Иначе
1514   Если (const FConcertSessionInfo* ArchivedSessionInfo = ArchivedSessions.Find(Request.SessionId))
1516     Записывает в ResponseData.SessionName значение ArchivedSessionInfo->SessionName
1518     Если (bCheckPermission && (ArchivedSessionInfo->OwnerUserName != Request.UserName || ArchivedSessionInfo->OwnerDeviceName != Request.DeviceName))
1520       Записывает в ResponseData.Reason значение LOCTEXT("Error_Delete_InvalidPerms_NotOwner", "Not the session owner.")
1521       Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete archived session '%ls' (Id: %ls, Owner: %ls, Reason: %ls)", *Request.UserName, *ArchivedSessionInfo->SessionName, *ResponseData.SessionId.ToString(), *ArchivedSessionInfo->OwnerUserName, *ResponseData.Reason.ToString())
1523     Иначе
1523       Если (!DestroyArchivedSession(Request.SessionId, /*bDeleteSessionData*/true))
1525         Записывает в ResponseData.Reason значение LOCTEXT("Error_Delete_SessionFailedToDestroy", "Failed to destroy session.")
1526         Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete archived session '%ls' (Id: %ls, Reason: %ls)", *Request.UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString(), *ResponseData.Reason.ToString())
1528       Иначе
1530         Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1531         Вызывает UE_LOGF(LogConcert, Display, "User %ls deleted archived session %ls (%ls)", *Request.UserName, *ResponseData.SessionName, *ResponseData.SessionId.ToString())
1534   Иначе
1536     Записывает в ResponseData.Reason значение LOCTEXT("Error_Delete_SessionDoesNotExist", "Session does not exist.")
1537     Вызывает UE_LOGF(LogConcert, Display, "User %ls failed to delete session (Id: %ls, Reason: %ls)", *Request.UserName, *ResponseData.SessionId.ToString(), *ResponseData.Reason.ToString())
1540 Возвращает ResponseData
```

<a id="sym-142781"></a>

## FConcertServer::HandleGetAllSessionsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1543 · function

```
TFuture<FConcertAdmin_GetAllSessionsResponse> FConcertServer::HandleGetAllSessionsRequest(const FConcertMessageContext & Context)
```

AST · строки 1543–1555

```
1545 Объявляет — const FConcertAdmin_GetAllSessionsRequest* Message = Context.GetMessage<FConcertAdmin_GetAllSessionsRequest>();
1547 Объявляет — FConcertAdmin_GetAllSessionsResponse ResponseData;
1548 Записывает в ResponseData.LiveSessions значение GetLiveSessionInfos()
1549 Перебор — for (const auto& ArchivedSessionPair : ArchivedSessions)
1551   Вызывает ResponseData.ArchivedSessions.Add(ArchivedSessionPair.Value)
1554 Возвращает FConcertAdmin_GetAllSessionsResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142782"></a>

## FConcertServer::HandleGetLiveSessionsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1557 · function

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertServer::HandleGetLiveSessionsRequest(const FConcertMessageContext & Context)
```

AST · строки 1557–1565

```
1559 Объявляет — const FConcertAdmin_GetLiveSessionsRequest* Message = Context.GetMessage<FConcertAdmin_GetLiveSessionsRequest>();
1561 Объявляет — FConcertAdmin_GetSessionsResponse ResponseData;
1562 Записывает в ResponseData.Sessions значение GetLiveSessionInfos()
1564 Возвращает FConcertAdmin_GetSessionsResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142783"></a>

## FConcertServer::HandleGetArchivedSessionsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1567 · function

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertServer::HandleGetArchivedSessionsRequest(const FConcertMessageContext & Context)
```

AST · строки 1567–1578

```
1569 Объявляет — FConcertAdmin_GetSessionsResponse ResponseData;
1571 Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1572 Перебор — for (const auto& ArchivedSessionPair : ArchivedSessions)
1574   Вызывает ResponseData.Sessions.Add(ArchivedSessionPair.Value)
1577 Возвращает FConcertAdmin_GetSessionsResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142784"></a>

## FConcertServer::HandleGetSessionClientsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1580 · function

```
TFuture<FConcertAdmin_GetSessionClientsResponse> FConcertServer::HandleGetSessionClientsRequest(const FConcertMessageContext & Context)
```

AST · строки 1580–1588

```
1582 Объявляет — const FConcertAdmin_GetSessionClientsRequest* Message = Context.GetMessage<FConcertAdmin_GetSessionClientsRequest>();
1584 Объявляет — FConcertAdmin_GetSessionClientsResponse ResponseData;
1585 Записывает в ResponseData.SessionClients значение ConcertUtil::GetSessionClients(*this, Message->SessionId)
1587 Возвращает FConcertAdmin_GetSessionClientsResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142785"></a>

## FConcertServer::HandleGetSessionActivitiesRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1590 · function

```
TFuture<FConcertAdmin_GetSessionActivitiesResponse> FConcertServer::HandleGetSessionActivitiesRequest(const FConcertMessageContext & Context)
```

AST · строки 1590–1607

```
1592 Объявляет — FConcertAdmin_GetSessionActivitiesResponse ResponseData;
1594 Объявляет — const FConcertAdmin_GetSessionActivitiesRequest* Message = Context.GetMessage<FConcertAdmin_GetSessionActivitiesRequest>();
1595 Если (EventSink->GetUnmutedSessionActivities(*this, Message->SessionId, Message->FromActivityId, Message->ActivityCount, ResponseData.Activities, ResponseData.EndpointClientInfoMap, Message->bIncludeDetails))
1597   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Success
1599 Иначе
1601   Записывает в ResponseData.ResponseCode значение EConcertResponseCode::Failed
1602   Записывает в ResponseData.Reason значение LOCTEXT("Error_SessionActivities_SessionDoesNotExist", "Session does not exist or its database is corrupted.")
1603   Вызывает UE_LOGF(LogConcert, Display, "Failed to fetch activities from session (Id: %ls, Reason: %ls)", *Message->SessionId.ToString(), *ResponseData.Reason.ToString())
1606 Возвращает FConcertAdmin_GetSessionActivitiesResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142786"></a>

## FConcertServer::CanJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1609 · function

```
bool FConcertServer::CanJoinSession(const TSharedPtr<IConcertServerSession> & ServerSession,const FConcertSessionSettings & SessionSettings,const FConcertSessionVersionInfo & SessionVersionInfo,const FGuid & EndpointId,const FConcertClientInfo & ClientInfo,FText * OutFailureReason)
```

AST · строки 1609–1644

```
1611 Если (!ServerSession)
1613   Если (OutFailureReason)
1615     Записывает в *OutFailureReason значение LOCTEXT("Error_CanJoinSession_UnknownSession", "Unknown session")
1617   Возвращает false
1620 Если (OnConcertParticipantCanJoinSessionDelegate.IsBound())
1622   Если (!OnConcertParticipantCanJoinSessionDelegate.Execute(ServerSession->GetId(), EndpointId, ClientInfo, OutFailureReason))
1624     Возвращает false
1628 Если (Settings->ServerSettings.bIgnoreSessionSettingsRestriction)
1630   Возвращает true
1633 Если (!ServerSession->GetSessionInfo().Settings.ValidateRequirements(SessionSettings, OutFailureReason))
1635   Возвращает false
1638 Если (ServerSession->GetSessionInfo().VersionInfos.Num() > 0 && !ServerSession->GetSessionInfo().VersionInfos.Last().Validate(SessionVersionInfo, EConcertVersionValidationMode::PatchCompatible, OutFailureReason))
1640   Возвращает false
1643 Возвращает true
```

<a id="sym-142787"></a>

## FConcertServer::IsRequestFromSessionOwner

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1646 · function

```
bool FConcertServer::IsRequestFromSessionOwner(const TSharedPtr<IConcertServerSession> & SessionToDelete,const FString & FromUserName,const FString & FromDeviceName) const
```

AST · строки 1646–1654

```
1648 Если (SessionToDelete)
1650   Объявляет — const FConcertSessionInfo& SessionInfo = SessionToDelete->GetSessionInfo();
1651   Возвращает IsRequestFromSessionOwner(SessionInfo, FromUserName, FromDeviceName)
1653 Возвращает false
```

<a id="sym-142788"></a>

## FConcertServer::IsRequestFromSessionOwner

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1656 · function

```
bool FConcertServer::IsRequestFromSessionOwner(const FConcertSessionInfo & SessionInfo,const FString & FromUserName,const FString & FromDeviceName) const
```

AST · строки 1656–1659

```
1658 Возвращает SessionInfo.OwnerUserName == FromUserName && SessionInfo.OwnerDeviceName == FromDeviceName
```

<a id="sym-142789"></a>

## FConcertServer::CreateLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1661 · function

```
TSharedPtr<IConcertServerSession> FConcertServer::CreateLiveSession(const FConcertSessionInfo & SessionInfo,const FConcertServerSessionRepository & InRepository)
```

AST · строки 1661–1706

```
1663 Вызывает check(SessionInfo.SessionId.IsValid() && !SessionInfo.SessionName.IsEmpty())
1664 Вызывает check(!LiveSessions.Contains(SessionInfo.SessionId) && !GetLiveSessionIdByName(SessionInfo.SessionName).IsValid())
1667 Объявляет — FConcertSessionInfo LiveSessionInfo = SessionInfo;
1668 Если (Settings->ServerSettings.bIgnoreSessionSettingsRestriction)
1670   Вызывает UE_CLOGF(LiveSessionInfo.VersionInfos.Num() > 0, LogConcert, Warning, "Clearing version information when creating session '%ls' due to -CONCERTIGNORE. This session will be unversioned!", *LiveSessionInfo.SessionName)
1671   Вызывает LiveSessionInfo.VersionInfos.Reset()
1674 Объявляет — TSharedPtr<IConcertLocalEndpoint> SessionEndpoint = EndpointProvider->CreateLocalEndpoint(LiveSessionInfo.SessionName, Settings->EndpointSettings, [this](const FConcertEndpointContext& Context) { return ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertServerLogEvent().Broadcast(*this, Log); }); });
1681 Вызывает SessionEndpoint->OnConcertMessageAcknowledgementReceived().AddLambda( [this](const FConcertEndpointContext& LocalEndpoint, const FConcertEndpointContext& RemoteEndpoint, const TSharedRef<IConcertMessage>& AckedMessage, const FConcertMessageContext& MessageContext) { OnConcertMessageAcknowledgementReceivedFromLocalEndpoint.Broadcast(LocalEndpoint, RemoteEndpoint, AckedMessage, MessageContext); })
1687 Объявляет — TSharedPtr<FConcertServerSession> LiveSession = MakeShared<FConcertServerSession>( LiveSessionInfo, Settings->ServerSettings, SessionEndpoint, InRepository.GetSessionWorkingDir(LiveSessionInfo.SessionId) );
1694 Объявляет — FInternalLiveSessionCreationParams CreationParams;
1695 Вызывает CreationParams.OnModifiedCallback.BindSP(LiveSession.Get(), &FConcertServerSession::SetLastModifiedToNow)
1697 Если (EventSink->OnLiveSessionCreated(*this, LiveSession.ToSharedRef(), CreationParams))
1699   Вызывает LiveSessions.Add(LiveSessionInfo.SessionId, LiveSession)
1700   Вызывает LiveSession->Startup()
1701   Вызывает OnConcertServerSessionStartupDelegate.Broadcast(LiveSession)
1702   Возвращает LiveSession
1705 Возвращает nullptr
```

<a id="sym-142790"></a>

## FConcertServer::CreateLiveSession::__anon85ed913e1102

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1675 · function

```
FConcertServer::CreateLiveSession::__anon85ed913e1102(const FConcertEndpointContext& Context)
```

Лямбда AST · строки 1675–1680

```
1674 Захват лямбды — [this]
1676 Возвращает ConcertUtil::CreateLogger(Context, [this](const FConcertLog& Log) { ConcertTransportEvents::OnConcertServerLogEvent().Broadcast(*this, Log); })
```

<a id="sym-142791"></a>

## FConcertServer::CreateLiveSession::__anon85ed913e1102::__anon85ed913e1202

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1677 · function

```
FConcertServer::CreateLiveSession::__anon85ed913e1102::__anon85ed913e1202(const FConcertLog& Log)
```

Лямбда AST · строки 1677–1679

```
1676 Захват лямбды — [this]
1678 Вызывает ConcertTransportEvents::OnConcertServerLogEvent().Broadcast(*this, Log)
```

<a id="sym-142792"></a>

## FConcertServer::CreateLiveSession::__anon85ed913e1302

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1683 · function

```
FConcertServer::CreateLiveSession::__anon85ed913e1302(const FConcertEndpointContext& LocalEndpoint, const FConcertEndpointContext& RemoteEndpoint, const TSharedRef<IConcertMessage>& AckedMessage, const FConcertMessageContext& MessageContext)
```

Лямбда AST · строки 1683–1685

```
1682 Захват лямбды — [this]
1684 Вызывает OnConcertMessageAcknowledgementReceivedFromLocalEndpoint.Broadcast(LocalEndpoint, RemoteEndpoint, AckedMessage, MessageContext)
```

<a id="sym-142793"></a>

## FConcertServer::DestroyLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1708 · function

```
bool FConcertServer::DestroyLiveSession(const FGuid & LiveSessionId,const bool bDeleteSessionData)
```

AST · строки 1708–1726

```
1710 Объявляет — TSharedPtr<IConcertServerSession> LiveSession = LiveSessions.FindRef(LiveSessionId);
1711 Если (LiveSession)
1713   Вызывает EventSink->OnLiveSessionDestroyed(*this, LiveSession.ToSharedRef())
1714   Вызывает LiveSession->Shutdown()
1715   Вызывает LiveSessions.Remove(LiveSessionId)
1717   Если (bDeleteSessionData)
1719     Вызывает ConcertUtil::DeleteDirectoryTree(*GetSessionWorkingDir(LiveSessionId))
1722   Возвращает true
1725 Возвращает false
```

<a id="sym-142794"></a>

## FConcertServer::ArchiveLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1728 · function

```
FGuid FConcertServer::ArchiveLiveSession(const FGuid & LiveSessionId,const FString & ArchivedSessionNameOverride,const FConcertSessionFilter & SessionFilter,FGuid ArchiveSessionIdOverride)
```

AST · строки 1728–1760

```
1730 Объявляет — TSharedPtr<IConcertServerSession> LiveSession = LiveSessions.FindRef(LiveSessionId);
1731 Если (LiveSession)
1733   Объявляет — FString ArchivedSessionName = ArchivedSessionNameOverride;
1734   Если (ArchivedSessionName.IsEmpty())
1736     Записывает в ArchivedSessionName значение ConcertServerUtil::GetArchiveName(*LiveSession->GetName(), LiveSession->GetSessionInfo().Settings)
1739   Объявляет — const FGuid ArchivedSessionId = GetArchivedSessionIdByName(ArchivedSessionName);
1740   Вызывает DestroyArchivedSession(ArchivedSessionId, /*bDeleteSessionData*/true)
1744   Объявляет — const FConcertServerSessionRepository& SessionRepository = GetSessionRepository(LiveSession->GetSessionInfo().SessionId);
1746   Объявляет — FConcertSessionInfo ArchivedSessionInfo = LiveSession->GetSessionInfo();
1747   Записывает в ArchivedSessionInfo.SessionId значение ensure(ArchiveSessionIdOverride.IsValid()) ? MoveTemp(ArchiveSessionIdOverride) : FGuid::NewGuid()
1748   Записывает в ArchivedSessionInfo.SessionName значение MoveTemp(ArchivedSessionName)
1749   Если (EventSink->ArchiveSession(*this, LiveSession.ToSharedRef(), SessionRepository.GetSessionSavedDir(ArchivedSessionInfo.SessionId), ArchivedSessionInfo, SessionFilter))
1751     Вызывает UE_LOGF(LogConcert, Display, "Live session '%ls' (%ls) was archived as '%ls' (%ls)", *LiveSession->GetName(), *LiveSession->GetId().ToString(), *ArchivedSessionInfo.SessionName, *ArchivedSessionInfo.SessionId.ToString())
1752     Если (CreateArchivedSession(ArchivedSessionInfo))
1754       Возвращает ArchivedSessionInfo.SessionId
1759 Возвращает FGuid()
```

<a id="sym-142795"></a>

## FConcertServer::CreateArchivedSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1762 · function

```
bool FConcertServer::CreateArchivedSession(const FConcertSessionInfo & SessionInfo)
```

AST · строки 1762–1769

```
1764 Вызывает check(SessionInfo.SessionId.IsValid() && !SessionInfo.SessionName.IsEmpty())
1765 Вызывает check(!ArchivedSessions.Contains(SessionInfo.SessionId) && !GetArchivedSessionIdByName(SessionInfo.SessionName).IsValid())
1767 Вызывает ArchivedSessions.Add(SessionInfo.SessionId, SessionInfo)
1768 Возвращает EventSink->OnArchivedSessionCreated(*this, GetSessionSavedDir(SessionInfo.SessionId), SessionInfo)
```

<a id="sym-142796"></a>

## FConcertServer::DestroyArchivedSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1771 · function

```
bool FConcertServer::DestroyArchivedSession(const FGuid & ArchivedSessionId,const bool bDeleteSessionData)
```

AST · строки 1771–1787

```
1773 Если (ArchivedSessions.Contains(ArchivedSessionId))
1775   Вызывает EventSink->OnArchivedSessionDestroyed(*this, ArchivedSessionId)
1776   Вызывает ArchivedSessions.Remove(ArchivedSessionId)
1778   Если (bDeleteSessionData)
1780     Вызывает ConcertUtil::DeleteDirectoryTree(*GetSessionSavedDir(ArchivedSessionId))
1783   Возвращает true
1786 Возвращает false
```

<a id="sym-142797"></a>

## FConcertServer::RestoreArchivedSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.cpp, строка 1789 · function

```
TSharedPtr<IConcertServerSession> FConcertServer::RestoreArchivedSession(const FGuid & ArchivedSessionId,const FConcertSessionInfo & NewSessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

AST · строки 1789–1857

```
1791 Вызывает check(NewSessionInfo.SessionId.IsValid())
1793 Если (const FConcertSessionInfo* ArchivedSessionInfo = ArchivedSessions.Find(ArchivedSessionId))
1796   Объявляет — const FConcertServerSessionRepository& ArchivedSessionRepository = GetSessionRepository(ArchivedSessionId);
1798   Объявляет — FString LiveSessionName = NewSessionInfo.SessionName;
1799   Если (LiveSessionName.IsEmpty())
1801     Записывает в LiveSessionName значение ArchivedSessionInfo->SessionName
1804   Объявляет — const FGuid LiveSessionId = GetLiveSessionIdByName(LiveSessionName);
1805   Вызывает DestroyLiveSession(LiveSessionId, /*bDeleteSessionData*/true)
1808   Объявляет — FConcertSessionInfo LiveSessionInfo = NewSessionInfo;
1810   Записывает в LiveSessionInfo.SessionId значение FGuid::NewGuid()
1811   Записывает в LiveSessionInfo.SessionName значение MoveTemp(LiveSessionName)
1812   Записывает в LiveSessionInfo.VersionInfos значение ArchivedSessionInfo->VersionInfos
1813   Вызывает LiveSessionInfo.SetLastModifiedToNow()
1817   Если (Settings->ServerSettings.bIgnoreSessionSettingsRestriction)
1819     Вызывает UE_CLOGF(LiveSessionInfo.VersionInfos.Num() > 0, LogConcert, Warning, "Clearing version information when restoring session '%ls' due to -CONCERTIGNORE. This may lead to instability and crashes!", *NewSessionInfo.SessionName)
1820     Вызывает LiveSessionInfo.VersionInfos.Reset()
1822   Иначе
1822     Если (NewSessionInfo.VersionInfos.Num() > 0)
1824       Вызывает check(NewSessionInfo.VersionInfos.Num() == 1)
1825       Объявляет — const FConcertSessionVersionInfo& NewVersionInfo = NewSessionInfo.VersionInfos[0];
1827       Если (LiveSessionInfo.VersionInfos.Num() > 0)
1829         Если (!LiveSessionInfo.VersionInfos.Last().Validate(NewVersionInfo, EConcertVersionValidationMode::Compatible, &OutFailureReason))
1831           Вызывает UE_LOGF(LogConcert, Error, "An attempt to restore session '%ls' was rejected due to a versioning incompatibility: %ls", *NewSessionInfo.SessionName, *OutFailureReason.ToString())
1832           Возвращает nullptr
1835         Если (!LiveSessionInfo.VersionInfos.Last().Validate(NewVersionInfo, EConcertVersionValidationMode::Identical))
1837           Вызывает LiveSessionInfo.VersionInfos.Add(NewVersionInfo)
1840       Иначе
1842         Вызывает LiveSessionInfo.VersionInfos.Add(NewVersionInfo)
1847   Объявляет — const FConcertServerSessionRepository& RestoredSessionRepository = DefaultSessionRepository.IsSet() ? DefaultSessionRepository.GetValue() : ArchivedSessionRepository;
1848   Если (EventSink->RestoreSession(*this, ArchivedSessionId, RestoredSessionRepository.GetSessionWorkingDir(LiveSessionInfo.SessionId), LiveSessionInfo, SessionFilter))
1850     Вызывает UE_LOGF(LogConcert, Display, "Archived session '%ls' (%ls) was restored as '%ls' (%ls)", *ArchivedSessionInfo->SessionName, *ArchivedSessionInfo->SessionId.ToString(), *LiveSessionInfo.SessionName, *LiveSessionInfo.SessionId.ToString())
1851     Возвращает CreateLiveSession(LiveSessionInfo, RestoredSessionRepository)
1855 Записывает в OutFailureReason значение LOCTEXT("Error_RestoreSession_FailedToCopy", "Could not copy session data from the archive")
1856 Возвращает nullptr
```

<a id="sym-142798"></a>

## FConcertServer::FConcertServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 19 · prototype

```
FConcertServer::FConcertServer(const FString & InRole,const FConcertSessionFilter & InAutoArchiveSessionFilter,IConcertServerEventSink * InEventSink,const TSharedPtr<IConcertEndpointProvider> & InEndpointProvider)
```

[Разбор связанной реализации](symbols-0143.md#sym-142705)

<a id="sym-142799"></a>

## FConcertServer::~FConcertServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 20 · prototype

```
FConcertServer::~FConcertServer()
```

[Разбор связанной реализации](symbols-0143.md#sym-142706)

<a id="sym-142800"></a>

## FConcertServer::GetRole

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 22 · prototype

```
const FString & FConcertServer::GetRole() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142707)

<a id="sym-142801"></a>

## FConcertServer::Configure

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 24 · prototype

```
void FConcertServer::Configure(const UConcertServerConfig * InSettings)
```

[Разбор связанной реализации](symbols-0143.md#sym-142708)

<a id="sym-142802"></a>

## FConcertServer::IsConfigured

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 25 · prototype

```
bool FConcertServer::IsConfigured() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142709)

<a id="sym-142803"></a>

## FConcertServer::GetConfiguration

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 26 · prototype

```
const UConcertServerConfig * FConcertServer::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142710)

<a id="sym-142804"></a>

## FConcertServer::GetServerInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 27 · prototype

```
const FConcertServerInfo & FConcertServer::GetServerInfo() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142711)

<a id="sym-142805"></a>

## FConcertServer::SetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 29 · prototype

```
void FConcertServer::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

[Разбор связанной реализации](symbols-0143.md#sym-142712)

<a id="sym-142806"></a>

## FConcertServer::GetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 30 · prototype

```
TSharedPtr<IConcertFileSharingService> FConcertServer::GetFileSharingService() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142713)

<a id="sym-142807"></a>

## FConcertServer::GetRemoteAdminEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 32 · prototype

```
TArray<FConcertEndpointContext> FConcertServer::GetRemoteAdminEndpoints() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142714)

<a id="sym-142808"></a>

## FConcertServer::OnRemoteEndpointConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 33 · prototype

```
FOnConcertRemoteEndpointConnectionChanged & FConcertServer::OnRemoteEndpointConnectionChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142715)

<a id="sym-142809"></a>

## FConcertServer::GetRemoteAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 34 · prototype

```
FMessageAddress FConcertServer::GetRemoteAddress(const FGuid & AdminEndpointId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142716)

<a id="sym-142810"></a>

## FConcertServer::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 35 · prototype

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & FConcertServer::OnConcertMessageAcknowledgementReceived()
```

[Разбор связанной реализации](symbols-0143.md#sym-142717)

<a id="sym-142811"></a>

## FConcertServer::IsStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 37 · prototype

```
bool FConcertServer::IsStarted() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142718)

<a id="sym-142812"></a>

## FConcertServer::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 38 · prototype

```
void FConcertServer::Startup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142719)

<a id="sym-142813"></a>

## FConcertServer::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 39 · prototype

```
void FConcertServer::Shutdown()
```

[Разбор связанной реализации](symbols-0143.md#sym-142727)

<a id="sym-142814"></a>

## FConcertServer::GetLiveSessionIdByName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 41 · prototype

```
FGuid FConcertServer::GetLiveSessionIdByName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142728)

<a id="sym-142815"></a>

## FConcertServer::GetArchivedSessionIdByName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 42 · prototype

```
FGuid FConcertServer::GetArchivedSessionIdByName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142729)

<a id="sym-142816"></a>

## FConcertServer::CreateSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 44 · prototype

```
FConcertSessionInfo FConcertServer::CreateSessionInfo() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142730)

<a id="sym-142817"></a>

## FConcertServer::GetLiveSessionInfos

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 45 · prototype

```
TArray<FConcertSessionInfo> FConcertServer::GetLiveSessionInfos() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142745)

<a id="sym-142818"></a>

## FConcertServer::GetArchivedSessionInfos

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 46 · prototype

```
TArray<FConcertSessionInfo> FConcertServer::GetArchivedSessionInfos() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142746)

<a id="sym-142819"></a>

## FConcertServer::GetLiveSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 47 · prototype

```
TArray<TSharedPtr<IConcertServerSession>> FConcertServer::GetLiveSessions() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142747)

<a id="sym-142820"></a>

## FConcertServer::GetLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 48 · prototype

```
TSharedPtr<IConcertServerSession> FConcertServer::GetLiveSession(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142748)

<a id="sym-142821"></a>

## FConcertServer::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 49 · prototype

```
TOptional<FConcertSessionInfo> FConcertServer::GetArchivedSessionInfo(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142749)

<a id="sym-142822"></a>

## FConcertServer::CreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 50 · prototype

```
TSharedPtr<IConcertServerSession> FConcertServer::CreateSession(const FConcertSessionInfo & SessionInfo,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142731)

<a id="sym-142823"></a>

## FConcertServer::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 51 · prototype

```
TSharedPtr<IConcertServerSession> FConcertServer::RestoreSession(const FGuid & SessionId,const FConcertSessionInfo & SessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142732)

<a id="sym-142824"></a>

## FConcertServer::CopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 52 · prototype

```
TSharedPtr<IConcertServerSession> FConcertServer::CopySession(const FGuid & SrcSessionId,const FConcertSessionInfo & NewSessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142733)

<a id="sym-142825"></a>

## FConcertServer::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 53 · prototype

```
FGuid FConcertServer::ArchiveSession(const FGuid & SessionId,const FString & ArchiveNameOverride,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason,FGuid ArchiveSessionIdOverride=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0143.md#sym-142738)

<a id="sym-142826"></a>

## FConcertServer::ExportSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 54 · prototype

```
bool FConcertServer::ExportSession(const FGuid & SessionId,const FConcertSessionFilter & SessionFilter,const FString & DestDir,bool bAnonymizeData,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142739)

<a id="sym-142827"></a>

## FConcertServer::RenameSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 55 · prototype

```
bool FConcertServer::RenameSession(const FGuid & SessionId,const FString & NewName,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142740)

<a id="sym-142828"></a>

## FConcertServer::DestroySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 56 · prototype

```
bool FConcertServer::DestroySession(const FGuid & SessionId,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142741)

<a id="sym-142829"></a>

## FConcertServer::OnConcertServerSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 57 · prototype

```
FOnConcertServerSessionStartup & FConcertServer::OnConcertServerSessionStartup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142742)

<a id="sym-142830"></a>

## FConcertServer::OnConcertServerStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 58 · prototype

```
FOnConcertServerStartup & FConcertServer::OnConcertServerStartup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142743)

<a id="sym-142831"></a>

## FConcertServer::OnConcertParticipantCanJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 59 · prototype

```
FOnConcertParticipantCanJoinSession & FConcertServer::OnConcertParticipantCanJoinSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142744)

<a id="sym-142832"></a>

## FConcertServer::GetSessionRepositoriesRootDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 69 · prototype

```
const FString & FConcertServer::GetSessionRepositoriesRootDir() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142750)

Комментарий исходника

```
Returns the root dir where the servers keeps the its internally created repositories (When the caller doesn't provide the paths).
```

<a id="sym-142833"></a>

## FConcertServer::GetSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 71 · prototype

```
const FConcertServerSessionRepository & FConcertServer::GetSessionRepository(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142751)

<a id="sym-142834"></a>

## FConcertServer::GetSessionSavedDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 72 · prototype

```
FString FConcertServer::GetSessionSavedDir(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142753)

<a id="sym-142835"></a>

## FConcertServer::GetSessionWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 73 · prototype

```
FString FConcertServer::GetSessionWorkingDir(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142754)

<a id="sym-142836"></a>

## FConcertServer::MountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 75 · prototype

```
EConcertSessionRepositoryMountResponseCode FConcertServer::MountSessionRepository(FConcertServerSessionRepository Repository,bool bCreateIfNotExist,bool bCleanWorkingDir,bool bCleanExpiredSessions,bool bSearchByPaths,bool bAsDefault)
```

[Разбор связанной реализации](symbols-0143.md#sym-142755)

<a id="sym-142837"></a>

## FConcertServer::UnmountSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 76 · prototype

```
bool FConcertServer::UnmountSessionRepository(const FGuid & RepositoryId,bool bDropped)
```

[Разбор связанной реализации](symbols-0143.md#sym-142758)

<a id="sym-142838"></a>

## FConcertServer::MountDefaultSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 77 · prototype

```
bool FConcertServer::MountDefaultSessionRepository(const UConcertServerConfig * ServerConfig)
```

[Разбор связанной реализации](symbols-0143.md#sym-142762)

<a id="sym-142839"></a>

## FConcertServer::HandleDiscoverServersEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 80 · prototype

```
void FConcertServer::HandleDiscoverServersEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142763)

<a id="sym-142840"></a>

## FConcertServer::HandleMountSessionRepositoryRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 83 · prototype

```
TFuture<FConcertAdmin_MountSessionRepositoryResponse> FConcertServer::HandleMountSessionRepositoryRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142764)

<a id="sym-142841"></a>

## FConcertServer::HandleGetSessionRepositoriesRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 86 · prototype

```
TFuture<FConcertAdmin_GetSessionRepositoriesResponse> FConcertServer::HandleGetSessionRepositoriesRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142765)

<a id="sym-142842"></a>

## FConcertServer::HandleDropSessionRepositoriesRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 89 · prototype

```
TFuture<FConcertAdmin_DropSessionRepositoriesResponse> FConcertServer::HandleDropSessionRepositoriesRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142766)

<a id="sym-142843"></a>

## FConcertServer::HandleCreateSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 92 · prototype

```
TFuture<FConcertAdmin_SessionInfoResponse> FConcertServer::HandleCreateSessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142770)

<a id="sym-142844"></a>

## FConcertServer::HandleFindSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 95 · prototype

```
TFuture<FConcertAdmin_SessionInfoResponse> FConcertServer::HandleFindSessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142771)

<a id="sym-142845"></a>

## FConcertServer::HandleCopySessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 98 · prototype

```
TFuture<FConcertAdmin_SessionInfoResponse> FConcertServer::HandleCopySessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142772)

<a id="sym-142846"></a>

## FConcertServer::HandleArchiveSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 101 · prototype

```
TFuture<FConcertAdmin_ArchiveSessionResponse> FConcertServer::HandleArchiveSessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142773)

<a id="sym-142847"></a>

## FConcertServer::HandleRenameSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 104 · prototype

```
TFuture<FConcertAdmin_RenameSessionResponse> FConcertServer::HandleRenameSessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142774)

<a id="sym-142848"></a>

## FConcertServer::RenameSessionInternal

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 107 · prototype

```
FConcertAdmin_RenameSessionResponse FConcertServer::RenameSessionInternal(const FConcertAdmin_RenameSessionRequest & Request,bool bCheckPermission)
```

[Разбор связанной реализации](symbols-0143.md#sym-142775)

<a id="sym-142849"></a>

## FConcertServer::HandleBatchDeleteSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 110 · prototype

```
TFuture<FConcertAdmin_BatchDeleteSessionResponse> FConcertServer::HandleBatchDeleteSessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142776)

<a id="sym-142850"></a>

## FConcertServer::ValidateBatchDeletionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 113 · prototype

```
bool FConcertServer::ValidateBatchDeletionRequest(const FConcertAdmin_BatchDeleteSessionRequest & Request,FConcertAdmin_BatchDeleteSessionResponse & OutResponse,TMap<FGuid,FString> & OutPreparedSessionNames) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142778)

Комментарий исходника

```
Checks whether the request is valid to serve. Writes any skipped sessions (if any) and error reasons into OutResponse.
```

<a id="sym-142851"></a>

## FConcertServer::HandleDeleteSessionRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 116 · prototype

```
TFuture<FConcertAdmin_DeleteSessionResponse> FConcertServer::HandleDeleteSessionRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142779)

<a id="sym-142852"></a>

## FConcertServer::DeleteSessionInternal

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 119 · prototype

```
FConcertAdmin_DeleteSessionResponse FConcertServer::DeleteSessionInternal(const FConcertAdmin_DeleteSessionRequest & Request,bool bCheckPermission)
```

[Разбор связанной реализации](symbols-0143.md#sym-142780)

<a id="sym-142853"></a>

## FConcertServer::HandleGetAllSessionsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 122 · prototype

```
TFuture<FConcertAdmin_GetAllSessionsResponse> FConcertServer::HandleGetAllSessionsRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142781)

<a id="sym-142854"></a>

## FConcertServer::HandleGetLiveSessionsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 125 · prototype

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertServer::HandleGetLiveSessionsRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142782)

<a id="sym-142855"></a>

## FConcertServer::HandleGetArchivedSessionsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 128 · prototype

```
TFuture<FConcertAdmin_GetSessionsResponse> FConcertServer::HandleGetArchivedSessionsRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142783)

<a id="sym-142856"></a>

## FConcertServer::HandleGetSessionClientsRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 131 · prototype

```
TFuture<FConcertAdmin_GetSessionClientsResponse> FConcertServer::HandleGetSessionClientsRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142784)

<a id="sym-142857"></a>

## FConcertServer::HandleGetSessionActivitiesRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 134 · prototype

```
TFuture<FConcertAdmin_GetSessionActivitiesResponse> FConcertServer::HandleGetSessionActivitiesRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142785)

<a id="sym-142858"></a>

## FConcertServer::RecoverSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 137 · prototype

```
void FConcertServer::RecoverSessions(const FConcertServerSessionRepository & InRepository,bool bCleanupExpiredSessions)
```

[Разбор связанной реализации](symbols-0143.md#sym-142734)

Комментарий исходника

```
Recover the sessions found in the working directory into live session, build the list of archived sessions and rotate them, keeping only the N most recent.
```

<a id="sym-142859"></a>

## FConcertServer::UpdateLastModified

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 140 · prototype

```
void FConcertServer::UpdateLastModified(TArray<FConcertSessionInfo> & SessionInfos,const TArray<FDateTime> & SessionCreationTimes)
```

[Разбор связанной реализации](symbols-0143.md#sym-142736)

Комментарий исходника

```
Sets each FConcertSessionInfo::LastModified time to the corresponding index in SessionCreationTimes.
```

<a id="sym-142860"></a>

## FConcertServer::ArchiveOfflineSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 146 · prototype

```
void FConcertServer::ArchiveOfflineSessions(const FConcertServerSessionRepository & InRepository)
```

[Разбор связанной реализации](symbols-0143.md#sym-142737)

Комментарий исходника

```
Migrate the live sessions from the working directory (before sessions being recovered into live one) to the archived directory.
Expected to happen at start up, before RecoverSessions(), if UConcertServerConfig::bAutoArchiveOnReboot is true.
```

<a id="sym-142861"></a>

## FConcertServer::CanJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 149 · prototype

```
bool FConcertServer::CanJoinSession(const TSharedPtr<IConcertServerSession> & ServerSession,const FConcertSessionSettings & SessionSettings,const FConcertSessionVersionInfo & SessionVersionInfo,const FGuid & EndpointId,const FConcertClientInfo & ClientInfo,FText * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-0143.md#sym-142786)

Комментарий исходника

```
Check whether a connecting participant can join the session.
```

<a id="sym-142862"></a>

## FConcertServer::IsRequestFromSessionOwner

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 152 · prototype

```
bool FConcertServer::IsRequestFromSessionOwner(const TSharedPtr<IConcertServerSession> & Session,const FString & FromUserName,const FString & FromDeviceName) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142787)

Комментарий исходника

```
Validate that the request to delete or modify a session comes from the owner of that session.
```

<a id="sym-142863"></a>

## FConcertServer::IsRequestFromSessionOwner

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 154 · prototype

```
bool FConcertServer::IsRequestFromSessionOwner(const FConcertSessionInfo & SessionInfo,const FString & FromUserName,const FString & FromDeviceName) const
```

[Разбор связанной реализации](symbols-0143.md#sym-142788)

Комментарий исходника

```
Validate that the request to delete or modify a session comes from the owner of that session.
```

<a id="sym-142864"></a>

## FConcertServer::CreateLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 157 · prototype

```
TSharedPtr<IConcertServerSession> FConcertServer::CreateLiveSession(const FConcertSessionInfo & SessionInfo,const FConcertServerSessionRepository & InRepository)
```

[Разбор связанной реализации](symbols-0143.md#sym-142789)

<a id="sym-142865"></a>

## FConcertServer::DestroyLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 160 · prototype

```
bool FConcertServer::DestroyLiveSession(const FGuid & LiveSessionId,const bool bDeleteSessionData)
```

[Разбор связанной реализации](symbols-0143.md#sym-142793)

<a id="sym-142866"></a>

## FConcertServer::ArchiveLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 163 · prototype

```
FGuid FConcertServer::ArchiveLiveSession(const FGuid & LiveSessionId,const FString & ArchivedSessionNameOverride,const FConcertSessionFilter & SessionFilter,FGuid ArchiveSessionIdOverride=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0143.md#sym-142794)

<a id="sym-142867"></a>

## FConcertServer::CreateArchivedSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 166 · prototype

```
bool FConcertServer::CreateArchivedSession(const FConcertSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0143.md#sym-142795)

<a id="sym-142868"></a>

## FConcertServer::DestroyArchivedSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 169 · prototype

```
bool FConcertServer::DestroyArchivedSession(const FGuid & ArchivedSessionId,const bool bDeleteSessionData)
```

[Разбор связанной реализации](symbols-0143.md#sym-142796)

<a id="sym-142869"></a>

## FConcertServer::RestoreArchivedSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 172 · prototype

```
TSharedPtr<IConcertServerSession> FConcertServer::RestoreArchivedSession(const FGuid & ArchivedSessionId,const FConcertSessionInfo & NewSessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142797)

<a id="sym-142870"></a>

## FConcertServer::ValidateFileSharing

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 175 · prototype

```
EConcertResponseCode FConcertServer::ValidateFileSharing(const FConcertSessionFileShare & InRequest,FConcertSessionFileShare & OutFileShare,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0143.md#sym-142768)

Комментарий исходника

```
Validate a file a session join request for file sharing support.
```

<a id="sym-142871"></a>

## FConcertServer::FillSessionResponseInfoFromFileShareChallenge

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServer.h, строка 179 · prototype

```
bool FConcertServer::FillSessionResponseInfoFromFileShareChallenge(const TCreateOrJoinMessage * Message,FConcertAdmin_SessionInfoResponse & ResponseData,const FConcertSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0143.md#sym-142769)

Комментарий исходника

```
Helper template method that handles the two different message types that are used for joining a session (create / join existing).
```

<a id="sym-142872"></a>

## FConcertServerModule::StartupModule

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerModule.cpp, строка 15 · function

```
void FConcertServerModule::StartupModule()
```

AST · строки 15–18

```
17 Записывает в EndpointProvider значение IConcertTransportModule::Get().CreateEndpointProvider()
```

<a id="sym-142873"></a>

## FConcertServerModule::ShutdownModule

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerModule.cpp, строка 20 · function

```
void FConcertServerModule::ShutdownModule()
```

Передаёт управление EndpointProvider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает EndpointProvider.Reset()
```

<a id="sym-142874"></a>

## FConcertServerModule::CreateServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerModule.cpp, строка 25 · function

```
IConcertServerRef FConcertServerModule::CreateServer(const FString & InRole,const FConcertSessionFilter & InAutoArchiveSessionFilter,IConcertServerEventSink * InEventSink)
```

AST · строки 25–28

```
27 Возвращает MakeShared<FConcertServer, ESPMode::ThreadSafe>(InRole, InAutoArchiveSessionFilter, InEventSink, EndpointProvider)
```

<a id="sym-142875"></a>

## FConcertServerSession::FConcertServerSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 16 · function

```
FConcertServerSession::FConcertServerSession(const FConcertSessionInfo & InSessionInfo,const FConcertServerSettings & InSettings,TSharedPtr<IConcertLocalEndpoint> InServerSessionEndpoint,const FString & InSessionDirectory)
```

AST · строки 16–24

```
17 Инициализирует — : FConcertSessionCommonImpl(InSessionInfo) , ServerSessionEndpoint(MoveTemp(InServerSessionEndpoint)) , SessionTickFrequency(0, 0, InSettings.SessionTickFrequencySeconds) , SessionDirectory(InSessionDirectory)
23 Записывает в SessionInfo.ServerEndpointId значение ServerSessionEndpoint->GetEndpointContext().EndpointId
```

<a id="sym-142876"></a>

## FConcertServerSession::~FConcertServerSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 26 · function

```
FConcertServerSession::~FConcertServerSession()
```

AST · строки 26–30

```
29 Вызывает check(!SessionTick.IsValid())
```

<a id="sym-142877"></a>

## FConcertServerSession::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 32 · function

```
void FConcertServerSession::Startup()
```

AST · строки 32–60

```
34 Если (!SessionTick.IsValid())
36   Вызывает CommonStartup()
39   Вызывает ServerSessionEndpoint->OnRemoteEndpointConnectionChanged().AddRaw(this, &FConcertServerSession::HandleRemoteConnectionChanged)
42   Вызывает ServerSessionEndpoint->SubscribeEventHandler<FConcertSession_DiscoverAndJoinSessionEvent>(this, &FConcertServerSession::HandleDiscoverAndJoinSessionEvent)
43   Вызывает ServerSessionEndpoint->RegisterEventHandler<FConcertSession_LeaveSessionEvent>(this, &FConcertServerSession::HandleLeaveSessionEvent)
44   Вызывает ServerSessionEndpoint->RegisterEventHandler<FConcertSession_UpdateClientInfoEvent>(this, &FConcertServerSession::HandleUpdateClientInfoEvent)
47   Вызывает ServerSessionEndpoint->RegisterEventHandler<FConcertSession_CustomEvent>(this, &FConcertServerSession::HandleCustomEvent)
48   Вызывает ServerSessionEndpoint->RegisterRequestHandler<FConcertSession_CustomRequest, FConcertSession_CustomResponse>(this, &FConcertServerSession::HandleCustomRequest)
51   Записывает в SessionTick значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ServerSession"), 0, [this](float DeltaSeconds) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertServerSession_Tick); TickConnections(DeltaSeconds); return true; })
58   Вызывает UE_LOGF(LogConcert, Display, "Initialized Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
```

<a id="sym-142878"></a>

## FConcertServerSession::Startup::__anon88f923a20102

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 52 · function

```
FConcertServerSession::Startup::__anon88f923a20102(float DeltaSeconds)
```

Лямбда AST · строки 52–56

```
51 Захват лямбды — [this]
53 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FConcertServerSession_Tick)
54 Вызывает TickConnections(DeltaSeconds)
55 Возвращает true
```

<a id="sym-142879"></a>

## FConcertServerSession::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 62 · function

```
void FConcertServerSession::Shutdown()
```

AST · строки 62–86

```
64 Если (SessionTick.IsValid())
67   Вызывает ServerSessionEndpoint->OnRemoteEndpointConnectionChanged().RemoveAll(this)
70   Вызывает ServerSessionEndpoint->UnsubscribeEventHandler<FConcertSession_DiscoverAndJoinSessionEvent>()
71   Вызывает ServerSessionEndpoint->UnregisterEventHandler<FConcertSession_LeaveSessionEvent>()
72   Вызывает ServerSessionEndpoint->UnregisterEventHandler<FConcertSession_UpdateClientInfoEvent>()
75   Вызывает ServerSessionEndpoint->UnregisterEventHandler<FConcertSession_CustomEvent>()
76   Вызывает ServerSessionEndpoint->UnregisterRequestHandler<FConcertSession_CustomRequest>()
79   Вызывает FTSTicker::RemoveTicker(SessionTick)
80   Вызывает SessionTick.Reset()
82   Вызывает CommonShutdown()
84   Вызывает UE_LOGF(LogConcert, Display, "Shutdown Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
```

<a id="sym-142880"></a>

## FConcertServerSession::OnTick

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 88 · function

```
FOnConcertServerSessionTick & FConcertServerSession::OnTick()
```

Границы Ctags · строки 88–91

```
90 Возвращает OnTickDelegate
```

<a id="sym-142881"></a>

## FConcertServerSession::OnSessionClientChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 93 · function

```
FOnConcertServerSessionClientChanged & FConcertServerSession::OnSessionClientChanged()
```

Границы Ctags · строки 93–96

```
95 Возвращает OnSessionClientChangedDelegate
```

<a id="sym-142882"></a>

## FConcertServerSession::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 98 · function

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & FConcertServerSession::OnConcertMessageAcknowledgementReceived()
```

Возвращает результат ServerSessionEndpoint->OnConcertMessageAcknowledgementReceived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–101

```
100 Возвращает ServerSessionEndpoint->OnConcertMessageAcknowledgementReceived()
```

<a id="sym-142883"></a>

## FConcertServerSession::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 103 · function

```
FString FConcertServerSession::GetSessionWorkingDirectory() const
```

AST · строки 103–106

```
105 Возвращает SessionDirectory
```

<a id="sym-142884"></a>

## FConcertServerSession::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 108 · function

```
void FConcertServerSession::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InUnused)
```

AST · строки 108–132

```
110 Вызывает ensureMsgf(!InUnused, TEXT("Custom event sequencing is not supported on the Multi-user server. Events should arrive in sequence order."))
112 Если (DestinationEndpointIds.Num() == 0)
114   Завершает вызов без значения
118 Объявляет — FConcertSession_CustomEvent CustomEvent;
119 Вызывает CommonBuildCustomEvent(EventType, EventData, SessionInfo.ServerEndpointId, DestinationEndpointIds, CustomEvent)
122 Объявляет — TMap<FName, FString> Annotations;
123 Если (EnumHasAnyFlags(Flags, EConcertMessageFlags::UniqueId))
125   Вызывает Annotations.Add(ConcertServerMessageIdName, FGuid::NewGuid().ToString())
127 Перебор — for (const FGuid& DestinationEndpointId : DestinationEndpointIds)
130   Вызывает ServerSessionEndpoint->SendEvent(CustomEvent, DestinationEndpointId, Flags, Annotations)
```

<a id="sym-142885"></a>

## FConcertServerSession::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 134 · function

```
void FConcertServerSession::InternalSendCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & DestinationEndpointId,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

AST · строки 134–147

```
137 Объявляет — FConcertSession_CustomRequest CustomRequest;
138 Вызывает CommonBuildCustomRequest(RequestType, RequestData, SessionInfo.ServerEndpointId, DestinationEndpointId, CustomRequest)
141 Вызывает ServerSessionEndpoint->SendRequest<FConcertSession_CustomRequest, FConcertSession_CustomResponse>(CustomRequest, DestinationEndpointId) .Next([Handler](const FConcertSession_CustomResponse& Response) { // Handle the response CommonHandleCustomResponse(Response, Handler); })
```

<a id="sym-142886"></a>

## FConcertServerSession::InternalSendCustomRequest::__anon88f923a20202

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 143 · function

```
FConcertServerSession::InternalSendCustomRequest::__anon88f923a20202(const FConcertSession_CustomResponse& Response)
```

Лямбда AST · строки 143–146

```
142 Захват лямбды — [Handler]
145 Вызывает CommonHandleCustomResponse(Response, Handler)
```

<a id="sym-142887"></a>

## FConcertServerSession::HandleRemoteConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 149 · function

```
void FConcertServerSession::HandleRemoteConnectionChanged(const FConcertEndpointContext & RemoteEndpointContext,EConcertRemoteEndpointConnection Connection)
```

AST · строки 149–170

```
151 Если (Connection == EConcertRemoteEndpointConnection::TimedOut || Connection == EConcertRemoteEndpointConnection::ClosedRemotely)
154   Объявляет — FSessionClient SessionClient;
155   Если (SessionClients.RemoveAndCopyValue(RemoteEndpointContext.EndpointId, SessionClient))
157     Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Disconnected, SessionClient.ClientInfo)
159     Вызывает UE_LOGF(LogConcert, Display, "User '%ls' (Endpoint: %ls) left Concert session '%ls' (Id: %ls, Owner: %ls) due to %ls.", *SessionClient.ClientInfo.ClientInfo.UserName, *SessionClient.ClientInfo.ClientEndpointId.ToString(), *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName, (Connection == EConcertRemoteEndpointConnection::TimedOut ? TEXT("time-out") : TEXT("the remote peer closing the connection")) )
167     Вызывает SendClientListUpdatedEvent()
```

<a id="sym-142888"></a>

## FConcertServerSession::HandleDiscoverAndJoinSessionEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 172 · function

```
void FConcertServerSession::HandleDiscoverAndJoinSessionEvent(const FConcertMessageContext & Context)
```

AST · строки 172–221

```
174 Объявляет — const FConcertSession_DiscoverAndJoinSessionEvent* Message = Context.GetMessage<FConcertSession_DiscoverAndJoinSessionEvent>();
177 Если (Message->SessionServerEndpointId != SessionInfo.ServerEndpointId)
179   Завершает вызов без значения
183 Вызывает check(Message->ConcertProtocolVersion == EConcertMessageVersion::LatestVersion)
185 Объявляет — FConcertSession_JoinSessionResultEvent JoinReply;
186 Записывает в JoinReply.ConcertProtocolVersion значение EConcertMessageVersion::LatestVersion
187 Записывает в JoinReply.SessionServerEndpointId значение SessionInfo.ServerEndpointId
189 Объявляет — const FConcertSessionInfo& InSessionInfo = GetSessionInfo();
190 Если (SessionClients.Contains(Context.SenderConcertEndpointId))
192   Записывает в JoinReply.ConnectionResult значение EConcertConnectionResult::AlreadyConnected
193   Записывает в JoinReply.SessionClients значение GetSessionClients()
195 Иначе
195   Если (InSessionInfo.State == EConcertSessionState::Transient)
197     Записывает в JoinReply.ConnectionResult значение EConcertConnectionResult::ConnectionRefused
200   Иначе
203     Записывает в JoinReply.ConnectionResult значение EConcertConnectionResult::ConnectionAccepted
204     Записывает в JoinReply.SessionClients значение GetSessionClients()
208 Вызывает ServerSessionEndpoint->SendEvent(JoinReply, Context.SenderConcertEndpointId, EConcertMessageFlags::ReliableOrdered)
210 Если (JoinReply.ConnectionResult == EConcertConnectionResult::ConnectionAccepted)
213   Объявляет — const FSessionClient& SessionClient = SessionClients.Add(Context.SenderConcertEndpointId, FSessionClient{ FConcertSessionClientInfo{ Context.SenderConcertEndpointId, Message->ClientInfo }, MakeShared<FConcertScratchpad, ESPMode::ThreadSafe>() });
214   Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Connected, SessionClient.ClientInfo)
216   Вызывает UE_LOGF(LogConcert, Display, "User '%ls' (Endpoint: %ls) joined Concert session '%ls' (Id: %ls, Owner: %ls).", *SessionClient.ClientInfo.ClientInfo.UserName, *SessionClient.ClientInfo.ClientEndpointId.ToString(), *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
219   Вызывает SendClientListUpdatedEvent()
```

<a id="sym-142889"></a>

## FConcertServerSession::HandleLeaveSessionEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 223 · function

```
void FConcertServerSession::HandleLeaveSessionEvent(const FConcertMessageContext & Context)
```

AST · строки 223–244

```
225 Объявляет — const FConcertSession_LeaveSessionEvent* Message = Context.GetMessage<FConcertSession_LeaveSessionEvent>();
228 Если (Message->SessionServerEndpointId != SessionInfo.ServerEndpointId)
230   Завершает вызов без значения
234 Объявляет — FSessionClient SessionClient;
235 Если (SessionClients.RemoveAndCopyValue(Context.SenderConcertEndpointId, SessionClient))
237   Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Disconnected, SessionClient.ClientInfo)
239   Вызывает UE_LOGF(LogConcert, Display, "User '%ls' (Endpoint: %ls) left Concert session '%ls' (Id: %ls, Owner: %ls) by request.", *SessionClient.ClientInfo.ClientInfo.UserName, *SessionClient.ClientInfo.ClientEndpointId.ToString(), *SessionInfo.SessionName, *SessionInfo.SessionId.ToString(), *SessionInfo.OwnerUserName)
242   Вызывает SendClientListUpdatedEvent()
```

<a id="sym-142890"></a>

## FConcertServerSession::HandleUpdateClientInfoEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 246 · function

```
void FConcertServerSession::HandleUpdateClientInfoEvent(const FConcertMessageContext & Context)
```

AST · строки 246–267

```
248 Объявляет — const FConcertSession_UpdateClientInfoEvent* Message = Context.GetMessage<FConcertSession_UpdateClientInfoEvent>();
251 Вызывает check(Message->SessionClient.ClientEndpointId == Message->ConcertEndpointId)
252 Если (FSessionClient* SessionClient = SessionClients.Find(Message->ConcertEndpointId))
255   Записывает в SessionClient->ClientInfo.ClientInfo значение Message->SessionClient.ClientInfo
256   Вызывает OnSessionClientChangedDelegate.Broadcast(*this, EConcertClientStatus::Updated, SessionClient->ClientInfo)
259   Перебор — for (const FConcertSessionClientInfo& Client : GetSessionClients())
261     Если (Client.ClientEndpointId != Message->SessionClient.ClientEndpointId)
263       Вызывает ServerSessionEndpoint->SendEvent(*Message, Client.ClientEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-142891"></a>

## FConcertServerSession::HandleCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 269 · function

```
void FConcertServerSession::HandleCustomEvent(const FConcertMessageContext & Context)
```

AST · строки 269–287

```
271 Объявляет — const FConcertSession_CustomEvent* Message = Context.GetMessage<FConcertSession_CustomEvent>();
274 Перебор — for (const FGuid& DestinationEndpointId : Message->DestinationEndpointIds)
276   Если (DestinationEndpointId == SessionInfo.ServerEndpointId)
279     Вызывает CommonHandleCustomEvent(Context)
281   Иначе
281     Если (const FSessionClient* Client = SessionClients.Find(DestinationEndpointId))
284       Вызывает ServerSessionEndpoint->SendEvent(*Message, Client->ClientInfo.ClientEndpointId, Message->IsReliable() ? EConcertMessageFlags::ReliableOrdered : EConcertMessageFlags::None, Context.Annotations)
```

<a id="sym-142892"></a>

## FConcertServerSession::HandleCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 289 · function

```
TFuture<FConcertSession_CustomResponse> FConcertServerSession::HandleCustomRequest(const FConcertMessageContext & Context)
```

AST · строки 289–308

```
291 Объявляет — const FConcertSession_CustomRequest* Message = Context.GetMessage<FConcertSession_CustomRequest>();
293 Если (Message->DestinationEndpointId == SessionInfo.ServerEndpointId)
296   Возвращает CommonHandleCustomRequest(Context)
298 Иначе
298   Если (const FSessionClient* Client = SessionClients.Find(Message->DestinationEndpointId))
301     Возвращает ServerSessionEndpoint->SendRequest<FConcertSession_CustomRequest, FConcertSession_CustomResponse>(*Message, Client->ClientInfo.ClientEndpointId)
305 Объявляет — FConcertSession_CustomResponse ResponseData;
306 Записывает в ResponseData.ResponseCode значение EConcertResponseCode::UnknownRequest
307 Возвращает FConcertSession_CustomResponse::AsFuture(MoveTemp(ResponseData))
```

<a id="sym-142893"></a>

## FConcertServerSession::SendClientListUpdatedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 310 · function

```
void FConcertServerSession::SendClientListUpdatedEvent()
```

AST · строки 310–319

```
313 Объявляет — FConcertSession_ClientListUpdatedEvent ClientListUpdatedEvent;
314 Записывает в ClientListUpdatedEvent.SessionClients значение GetSessionClients()
315 Перебор — for (const auto& SessionClientPair : SessionClients)
317   Вызывает ServerSessionEndpoint->SendEvent(ClientListUpdatedEvent, SessionClientPair.Value.ClientInfo.ClientEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-142894"></a>

## FConcertServerSession::SendSessionNameChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 321 · function

```
void FConcertServerSession::SendSessionNameChanged()
```

AST · строки 321–330

```
324 Объявляет — FConcertSession_SessionRenamedEvent RenamedEvent;
325 Записывает в RenamedEvent.NewName значение GetName()
326 Перебор — for (const auto& SessionClientPair : SessionClients)
328   Вызывает ServerSessionEndpoint->SendEvent(RenamedEvent, SessionClientPair.Value.ClientInfo.ClientEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-142895"></a>

## FConcertServerSession::TickConnections

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.cpp, строка 332 · function

```
void FConcertServerSession::TickConnections(float DeltaSeconds)
```

Передаёт управление OnTickDelegate.Broadcast с аргументами *this, DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 332–336

```
335 Вызывает OnTickDelegate.Broadcast(*this, DeltaSeconds)
```

<a id="sym-142896"></a>

## FConcertServerSession::FConcertServerSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 20 · prototype

```
FConcertServerSession::FConcertServerSession(const FConcertSessionInfo & InSessionInfo,const FConcertServerSettings & InSettings,TSharedPtr<IConcertLocalEndpoint> InServerSessionEndpoint,const FString & InSessionDirectory)
```

[Разбор связанной реализации](symbols-0143.md#sym-142875)

<a id="sym-142897"></a>

## FConcertServerSession::~FConcertServerSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 21 · prototype

```
FConcertServerSession::~FConcertServerSession()
```

[Разбор связанной реализации](symbols-0143.md#sym-142876)

<a id="sym-142898"></a>

## FConcertServerSession::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 23 · prototype

```
void FConcertServerSession::Startup()
```

[Разбор связанной реализации](symbols-0143.md#sym-142877)

<a id="sym-142899"></a>

## FConcertServerSession::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 24 · prototype

```
void FConcertServerSession::Shutdown()
```

[Разбор связанной реализации](symbols-0143.md#sym-142879)

<a id="sym-142900"></a>

## FConcertServerSession::GetId

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 26 · function

```
const FGuid & FConcertServerSession::GetId() const
```

Возвращает результат CommonGetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–29

```
28 Возвращает CommonGetId()
```

<a id="sym-142901"></a>

## FConcertServerSession::GetName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 31 · function

```
const FString & FConcertServerSession::GetName() const
```

Возвращает результат CommonGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает CommonGetName()
```

<a id="sym-142902"></a>

## FConcertServerSession::SetName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 36 · function

```
void FConcertServerSession::SetName(const FString & NewName)
```

AST · строки 36–40

```
38 Вызывает CommonSetName(NewName)
39 Вызывает SendSessionNameChanged()
```

<a id="sym-142903"></a>

## FConcertServerSession::GetClientAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 42 · function

```
FMessageAddress FConcertServerSession::GetClientAddress(const FGuid & ClientEndpointId) const
```

Возвращает результат ServerSessionEndpoint->GetRemoteAddress с аргументами ClientEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает ServerSessionEndpoint->GetRemoteAddress(ClientEndpointId)
```

<a id="sym-142904"></a>

## FConcertServerSession::SetLastModifiedToNow

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 47 · function

```
void FConcertServerSession::SetLastModifiedToNow()
```

Передаёт управление SessionInfo.SetLastModifiedToNow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SessionInfo.SetLastModifiedToNow()
```

<a id="sym-142905"></a>

## FConcertServerSession::GetSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 52 · function

```
const FConcertSessionInfo & FConcertServerSession::GetSessionInfo() const
```

Возвращает результат CommonGetSessionInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает CommonGetSessionInfo()
```

<a id="sym-142906"></a>

## FConcertServerSession::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 57 · function

```
TArray<FGuid> FConcertServerSession::GetSessionClientEndpointIds() const
```

Возвращает результат CommonGetSessionClientEndpointIds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает CommonGetSessionClientEndpointIds()
```

<a id="sym-142907"></a>

## FConcertServerSession::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 62 · function

```
TArray<FConcertSessionClientInfo> FConcertServerSession::GetSessionClients() const
```

Возвращает результат CommonGetSessionClients без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает CommonGetSessionClients()
```

<a id="sym-142908"></a>

## FConcertServerSession::FindSessionClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 67 · function

```
bool FConcertServerSession::FindSessionClient(const FGuid & EndpointId,FConcertSessionClientInfo & OutSessionClientInfo) const
```

Возвращает результат CommonFindSessionClient с аргументами EndpointId, OutSessionClientInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает CommonFindSessionClient(EndpointId, OutSessionClientInfo)
```

<a id="sym-142909"></a>

## FConcertServerSession::GetScratchpad

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 72 · function

```
FConcertScratchpadRef FConcertServerSession::GetScratchpad() const
```

Возвращает результат CommonGetScratchpad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает CommonGetScratchpad()
```

<a id="sym-142910"></a>

## FConcertServerSession::GetClientScratchpad

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 77 · function

```
FConcertScratchpadPtr FConcertServerSession::GetClientScratchpad(const FGuid & ClientEndpointId) const
```

Возвращает результат CommonGetClientScratchpad с аргументами ClientEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает CommonGetClientScratchpad(ClientEndpointId)
```

<a id="sym-142911"></a>

## FConcertServerSession::OnTick

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 82 · prototype

```
FOnConcertServerSessionTick & FConcertServerSession::OnTick()
```

[Разбор связанной реализации](symbols-0143.md#sym-142880)

<a id="sym-142912"></a>

## FConcertServerSession::OnSessionClientChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 83 · prototype

```
FOnConcertServerSessionClientChanged & FConcertServerSession::OnSessionClientChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142881)

<a id="sym-142913"></a>

## FConcertServerSession::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 84 · prototype

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & FConcertServerSession::OnConcertMessageAcknowledgementReceived()
```

[Разбор связанной реализации](symbols-0143.md#sym-142882)

<a id="sym-142914"></a>

## FConcertServerSession::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 85 · prototype

```
FString FConcertServerSession::GetSessionWorkingDirectory() const
```

[Разбор связанной реализации](symbols-0143.md#sym-142883)

<a id="sym-142915"></a>

## FConcertServerSession::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 88 · function

```
FDelegateHandle FConcertServerSession::InternalRegisterCustomEventHandler(const FName & EventMessageType,const TSharedRef<IConcertSessionCustomEventHandler> & Handler)
```

Возвращает результат CommonRegisterCustomEventHandler с аргументами EventMessageType, Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает CommonRegisterCustomEventHandler(EventMessageType, Handler)
```

<a id="sym-142916"></a>

## FConcertServerSession::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 93 · function

```
void FConcertServerSession::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

Передаёт управление CommonUnregisterCustomEventHandler с аргументами EventMessageType, EventHandle. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает CommonUnregisterCustomEventHandler(EventMessageType, EventHandle)
```

<a id="sym-142917"></a>

## FConcertServerSession::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 98 · function

```
void FConcertServerSession::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

Передаёт управление CommonUnregisterCustomEventHandler с аргументами EventMessageType, EventHandler. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает CommonUnregisterCustomEventHandler(EventMessageType, EventHandler)
```

<a id="sym-142918"></a>

## FConcertServerSession::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 103 · function

```
void FConcertServerSession::InternalClearCustomEventHandler(const FName & EventMessageType)
```

Передаёт управление CommonClearCustomEventHandler с аргументами EventMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает CommonClearCustomEventHandler(EventMessageType)
```

<a id="sym-142919"></a>

## FConcertServerSession::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 108 · prototype

```
void FConcertServerSession::InternalSendCustomEvent(const UScriptStruct * EventType,const void * EventData,const TArray<FGuid> & DestinationEndpointIds,EConcertMessageFlags Flags,TOptional<FConcertSequencedCustomEvent> InSequencedId={})
```

[Разбор связанной реализации](symbols-0143.md#sym-142884)

<a id="sym-142920"></a>

## FConcertServerSession::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 110 · function

```
void FConcertServerSession::InternalRegisterCustomRequestHandler(const FName & RequestMessageType,const TSharedRef<IConcertSessionCustomRequestHandler> & Handler)
```

Передаёт управление CommonRegisterCustomRequestHandler с аргументами RequestMessageType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает CommonRegisterCustomRequestHandler(RequestMessageType, Handler)
```

<a id="sym-142921"></a>

## FConcertServerSession::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 115 · function

```
void FConcertServerSession::InternalUnregisterCustomRequestHandler(const FName & RequestMessageType)
```

Передаёт управление CommonUnregisterCustomRequestHandler с аргументами RequestMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает CommonUnregisterCustomRequestHandler(RequestMessageType)
```

<a id="sym-142922"></a>

## FConcertServerSession::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 120 · prototype

```
void FConcertServerSession::InternalSendCustomRequest(const UScriptStruct * RequestType,const void * RequestData,const FGuid & DestinationEndpointId,const TSharedRef<IConcertSessionCustomResponseHandler> & Handler)
```

[Разбор связанной реализации](symbols-0143.md#sym-142885)

<a id="sym-142923"></a>

## FConcertServerSession::HandleRemoteConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 124 · prototype

```
void FConcertServerSession::HandleRemoteConnectionChanged(const FConcertEndpointContext & RemoteEndpointContext,EConcertRemoteEndpointConnection Connection)
```

[Разбор связанной реализации](symbols-0143.md#sym-142887)

<a id="sym-142924"></a>

## FConcertServerSession::HandleDiscoverAndJoinSessionEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 127 · prototype

```
void FConcertServerSession::HandleDiscoverAndJoinSessionEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142888)

<a id="sym-142925"></a>

## FConcertServerSession::HandleLeaveSessionEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 130 · prototype

```
void FConcertServerSession::HandleLeaveSessionEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142889)

<a id="sym-142926"></a>

## FConcertServerSession::HandleUpdateClientInfoEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 133 · prototype

```
void FConcertServerSession::HandleUpdateClientInfoEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142890)

<a id="sym-142927"></a>

## FConcertServerSession::HandleCustomEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 136 · prototype

```
void FConcertServerSession::HandleCustomEvent(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142891)

<a id="sym-142928"></a>

## FConcertServerSession::HandleCustomRequest

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 139 · prototype

```
TFuture<FConcertSession_CustomResponse> FConcertServerSession::HandleCustomRequest(const FConcertMessageContext & Context)
```

[Разбор связанной реализации](symbols-0143.md#sym-142892)

<a id="sym-142929"></a>

## FConcertServerSession::SendClientListUpdatedEvent

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 142 · prototype

```
void FConcertServerSession::SendClientListUpdatedEvent()
```

[Разбор связанной реализации](symbols-0143.md#sym-142893)

<a id="sym-142930"></a>

## FConcertServerSession::SendSessionNameChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 145 · prototype

```
void FConcertServerSession::SendSessionNameChanged()
```

[Разбор связанной реализации](symbols-0143.md#sym-142894)

<a id="sym-142931"></a>

## FConcertServerSession::TickConnections

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSession.h, строка 148 · prototype

```
void FConcertServerSession::TickConnections(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0143.md#sym-142895)

<a id="sym-142932"></a>

## FConcertServerSessionRepository::FConcertServerSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSessionRepositories.h, строка 15 · prototype

```
FConcertServerSessionRepository::FConcertServerSessionRepository()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142933"></a>

## FConcertServerSessionRepository::FConcertServerSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSessionRepositories.h, строка 17 · function

```
FConcertServerSessionRepository::FConcertServerSessionRepository(const FString & InRole,FGuid InRepositoryId,const FString & InWorkingDir,const FString & InSavedDir)
```

AST · строки 17–22

```
18 Инициализирует — : RepositoryId(InRepositoryId) , WorkingDir(InWorkingDir.Len() ? InWorkingDir : FPaths::ProjectIntermediateDir() / InRole) , SavedDir(InSavedDir.Len() ? InSavedDir : FPaths::ProjectSavedDir() / InRole)
21 Пустое тело функции.
```

<a id="sym-142934"></a>

## FConcertServerSessionRepository::FConcertServerSessionRepository

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSessionRepositories.h, строка 24 · function

```
FConcertServerSessionRepository::FConcertServerSessionRepository(const FString & RootPathname,FGuid InRepositoryId)
```

AST · строки 24–30

```
25 Инициализирует — : RepositoryId(InRepositoryId) , RepositoryRootDir(RootPathname) , WorkingDir(RootPathname / InRepositoryId.ToString() / TEXT("Live")) , SavedDir(RootPathname / InRepositoryId.ToString() / TEXT("Archive"))
29 Пустое тело функции.
```

<a id="sym-142935"></a>

## FConcertServerSessionRepository::GetSessionWorkingDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSessionRepositories.h, строка 33 · function

```
FString FConcertServerSessionRepository::GetSessionWorkingDir(const FGuid & InSessionId) const
```

AST · строки 33–36

```
35 Возвращает WorkingDir / InSessionId.ToString()
```

<a id="sym-142936"></a>

## FConcertServerSessionRepository::GetSessionSavedDir

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSessionRepositories.h, строка 39 · function

```
FString FConcertServerSessionRepository::GetSessionSavedDir(const FGuid & InSessionId) const
```

AST · строки 39–42

```
41 Возвращает SavedDir / InSessionId.ToString()
```

<a id="sym-142937"></a>

## UConcertServerConfig::UConcertServerConfig

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerSettings.cpp, строка 7 · function

```
UConcertServerConfig::UConcertServerConfig()
```

AST · строки 7–12

```
8 Инициализирует — : bCleanWorkingDir(false) , NumSessionsToKeep(-1)
11 Вызывает DefaultVersionInfo.Initialize(false /* bSupportMixedBuildTypes */)
```

<a id="sym-142938"></a>

## ConcertUtil::Private::FindByClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerUtil.cpp, строка 10 · function

```
TOptional<TPair<FConcertSessionClientInfo,TSharedPtr<IConcertServerSession>>> ConcertUtil::Private::FindByClient(IConcertServer & Server,const FGuid & ClientEndpointId)
```

AST · строки 10–24

```
12 Перебор — for (const TSharedPtr<IConcertServerSession>& ServerSession : Server.GetLiveSessions())
14   Перебор — for (const FConcertSessionClientInfo& ClientInfo : ServerSession->GetSessionClients())
16     Если (ClientEndpointId == ClientInfo.ClientEndpointId)
18       Возвращает {{ ClientInfo, ServerSession }}
23 Возвращает {}
```

<a id="sym-142939"></a>

## ConcertUtil::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerUtil.cpp, строка 36 · function

```
TArray<FConcertSessionClientInfo> ConcertUtil::GetSessionClients(IConcertServer & Server,const FGuid & SessionId)
```

AST · строки 36–44

```
38 Объявляет — TSharedPtr<IConcertServerSession> ServerSession = Server.GetLiveSession(SessionId);
39 Если (ServerSession)
41   Возвращает ServerSession->GetSessionClients()
43 Возвращает TArray<FConcertSessionClientInfo>()
```

<a id="sym-142940"></a>

## ConcertUtil::GetLiveSessionClientConnectedTo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Private/ConcertServerUtil.cpp, строка 47 · function

```
TSharedPtr<IConcertServerSession> ConcertUtil::GetLiveSessionClientConnectedTo(IConcertServer & Server,const FGuid & ClientEndpointId)
```

AST · строки 47–53

```
49 Объявляет — const TOptional<TPair<FConcertSessionClientInfo, TSharedPtr<IConcertServerSession>>> Result = Private::FindByClient(Server, ClientEndpointId);
50 Возвращает Result ? Result->Value : TSharedPtr<IConcertServerSession>()
```

<a id="sym-142941"></a>

## UConcertServerConfig::UConcertServerConfig

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/ConcertServerSettings.h, строка 36 · prototype

```
UE_API UConcertServerConfig::UConcertServerConfig()
```

[Разбор связанной реализации](symbols-0143.md#sym-142937)

<a id="sym-142942"></a>

## ConcertUtil::GetSessionClients

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/ConcertServerUtil.h, строка 21 · prototype

```
TArray<FConcertSessionClientInfo> ConcertUtil::GetSessionClients(IConcertServer & Server,const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0143.md#sym-142939)

Комментарий исходника

```
Get the list of clients for a session
@param Server The server to look on
@param SessionId The session ID
@return A list of clients connected to the session
```

<a id="sym-142943"></a>

## ConcertUtil::GetLiveSessionClientConnectedTo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/ConcertServerUtil.h, строка 29 · prototype

```
TSharedPtr<IConcertServerSession> ConcertUtil::GetLiveSessionClientConnectedTo(IConcertServer & Server,const FGuid & ClientEndpointId)
```

[Разбор связанной реализации](symbols-0143.md#sym-142940)

Комментарий исходника

```
Retrieves the server session object from the given connected client.
@param Server The server to look on
@param ClientEndpointId The client's endpoint ID
@return The session the client is connected to if any
```

<a id="sym-142944"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertServerSessionStartup,TWeakPtr<IConcertServerSession>)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertServerSessionStartup,TWeakPtr<IConcertServerSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-142945"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnConcertServerStartup)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertServerStartup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-142946"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FOnConcertParticipantCanJoinSession,const FGuid &,const FGuid &,const FConcertClientInfo &,FText *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnConcertParticipantCanJoinSession,const FGuid &,const FGuid &,const FConcertClientInfo &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-142947"></a>

## IConcertServer::~IConcertServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 21 · prototype

```
IConcertServer::~IConcertServer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-142948"></a>

## IConcertServer::GetRole

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 26 · prototype

```
const FString & IConcertServer::GetRole() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142949"></a>

## IConcertServer::Configure

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 31 · prototype

```
void IConcertServer::Configure(const UConcertServerConfig * ServerConfig)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142950"></a>

## IConcertServer::IsConfigured

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 36 · prototype

```
bool IConcertServer::IsConfigured() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142951"></a>

## IConcertServer::GetConfiguration

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 41 · prototype

```
const UConcertServerConfig * IConcertServer::GetConfiguration() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142952"></a>

## IConcertServer::GetServerInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 46 · prototype

```
const FConcertServerInfo & IConcertServer::GetServerInfo() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142953"></a>

## IConcertServer::SetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 52 · prototype

```
void IConcertServer::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142954"></a>

## IConcertServer::GetFileSharingService

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 57 · prototype

```
TSharedPtr<IConcertFileSharingService> IConcertServer::GetFileSharingService() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142955"></a>

## IConcertServer::GetRemoteAdminEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 63 · prototype

```
TArray<FConcertEndpointContext> IConcertServer::GetRemoteAdminEndpoints() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142956"></a>

## IConcertServer::OnRemoteEndpointConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 66 · prototype

```
FOnConcertRemoteEndpointConnectionChanged & IConcertServer::OnRemoteEndpointConnectionChanged()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142957"></a>

## IConcertServer::OnConcertParticipantCanJoinSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 69 · prototype

```
FOnConcertParticipantCanJoinSession & IConcertServer::OnConcertParticipantCanJoinSession()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142958"></a>

## IConcertServer::GetRemoteAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 74 · prototype

```
FMessageAddress IConcertServer::GetRemoteAddress(const FGuid & AdminEndpointId) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142959"></a>

## IConcertServer::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 77 · prototype

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & IConcertServer::OnConcertMessageAcknowledgementReceived()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142960"></a>

## IConcertServer::IsStarted

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 82 · prototype

```
bool IConcertServer::IsStarted() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142961"></a>

## IConcertServer::Startup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 89 · prototype

```
void IConcertServer::Startup()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142962"></a>

## IConcertServer::Shutdown

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 95 · prototype

```
void IConcertServer::Shutdown()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142963"></a>

## IConcertServer::GetLiveSessionIdByName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 101 · prototype

```
FGuid IConcertServer::GetLiveSessionIdByName(const FString & InName) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142964"></a>

## IConcertServer::GetArchivedSessionIdByName

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 107 · prototype

```
FGuid IConcertServer::GetArchivedSessionIdByName(const FString & InName) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142965"></a>

## IConcertServer::CreateSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 112 · prototype

```
FConcertSessionInfo IConcertServer::CreateSessionInfo() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142966"></a>

## IConcertServer::GetLiveSessionInfos

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 117 · prototype

```
TArray<FConcertSessionInfo> IConcertServer::GetLiveSessionInfos() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142967"></a>

## IConcertServer::GetArchivedSessionInfos

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 122 · prototype

```
TArray<FConcertSessionInfo> IConcertServer::GetArchivedSessionInfos() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142968"></a>

## IConcertServer::GetLiveSessions

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 128 · prototype

```
TArray<TSharedPtr<IConcertServerSession>> IConcertServer::GetLiveSessions() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142969"></a>

## IConcertServer::GetLiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 135 · prototype

```
TSharedPtr<IConcertServerSession> IConcertServer::GetLiveSession(const FGuid & SessionId) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142970"></a>

## IConcertServer::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 142 · prototype

```
TOptional<FConcertSessionInfo> IConcertServer::GetArchivedSessionInfo(const FGuid & SessionId) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142971"></a>

## IConcertServer::CreateSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 150 · prototype

```
TSharedPtr<IConcertServerSession> IConcertServer::CreateSession(const FConcertSessionInfo & SessionInfo,FText & OutFailureReason)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142972"></a>

## IConcertServer::CopySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 161 · prototype

```
TSharedPtr<IConcertServerSession> IConcertServer::CopySession(const FGuid & SrcSessionId,const FConcertSessionInfo & NewSessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142973"></a>

## IConcertServer::RestoreSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 171 · prototype

```
TSharedPtr<IConcertServerSession> IConcertServer::RestoreSession(const FGuid & SessionId,const FConcertSessionInfo & SessionInfo,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142974"></a>

## IConcertServer::ArchiveSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 182 · prototype

```
FGuid IConcertServer::ArchiveSession(const FGuid & SessionId,const FString & ArchiveNameOverride,const FConcertSessionFilter & SessionFilter,FText & OutFailureReason,FGuid ArchiveSessionIdOverride=FGuid::NewGuid ())
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142975"></a>

## IConcertServer::ExportSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 193 · prototype

```
bool IConcertServer::ExportSession(const FGuid & SessionId,const FConcertSessionFilter & SessionFilter,const FString & DestDir,bool bAnonymizeData,FText & OutFailureReason)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142976"></a>

## IConcertServer::RenameSession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 203 · prototype

```
bool IConcertServer::RenameSession(const FGuid & SessionId,const FString & NewName,FText & OutFailureReason)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142977"></a>

## IConcertServer::DestroySession

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 212 · prototype

```
bool IConcertServer::DestroySession(const FGuid & SessionId,FText & OutFailureReason)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142978"></a>

## IConcertServer::OnConcertServerSessionStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 217 · prototype

```
FOnConcertServerSessionStartup & IConcertServer::OnConcertServerSessionStartup()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142979"></a>

## IConcertServer::OnConcertServerStartup

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServer.h, строка 222 · prototype

```
FOnConcertServerStartup & IConcertServer::OnConcertServerStartup()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142980"></a>

## IConcertServerModule::Get

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServerModule.h, строка 28 · function

```
IConcertServerModule & IConcertServerModule::Get()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FName ModuleName = "ConcertServer";
31 Возвращает FModuleManager::LoadModuleChecked<IConcertServerModule>(ModuleName)
```

<a id="sym-142981"></a>

## IConcertServerModule::IsAvailable

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServerModule.h, строка 39 · function

```
bool IConcertServerModule::IsAvailable()
```

AST · строки 39–43

```
41 Объявляет — static const FName ModuleName = "ConcertServer";
42 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-142982"></a>

## IConcertServerModule::CreateServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/Public/IConcertServerModule.h, строка 52 · prototype

```
IConcertServerRef IConcertServerModule::CreateServer(const FString & InRole,const FConcertSessionFilter & InAutoArchiveSessionFilter,IConcertServerEventSink * InEventSink)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-142983"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 17 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertLocalEndpoint)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-142984"></a>

## FConcertLocalEndpointKeepAliveRunnable::FConcertLocalEndpointKeepAliveRunnable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 22 · function

```
FConcertLocalEndpointKeepAliveRunnable::FConcertLocalEndpointKeepAliveRunnable(FConcertLocalEndpoint * InLocalEndpoint,const TCHAR * InMessageEndpointName)
```

AST · строки 22–29

```
23 Инициализирует — : bIsRunning(false) , bStopRequested(false) , LocalEndpoint(InLocalEndpoint) , Thread(FRunnableThread::Create(this, InMessageEndpointName))
28 Вызывает check(LocalEndpoint)
```

<a id="sym-142985"></a>

## FConcertLocalEndpointKeepAliveRunnable::~FConcertLocalEndpointKeepAliveRunnable

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 31 · function

```
FConcertLocalEndpointKeepAliveRunnable::~FConcertLocalEndpointKeepAliveRunnable()
```

AST · строки 31–39

```
33 Если (Thread)
35   Вызывает Thread->Kill(true)
36   Операция — delete Thread
37   Записывает в Thread значение nullptr
```

<a id="sym-142986"></a>

## FConcertLocalEndpointKeepAliveRunnable::IsRunning

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 41 · function

```
bool FConcertLocalEndpointKeepAliveRunnable::IsRunning() const
```

AST · строки 41–44

```
43 Возвращает Thread && bIsRunning
```

<a id="sym-142987"></a>

## FConcertLocalEndpointKeepAliveRunnable::Init

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 47 · function

```
bool FConcertLocalEndpointKeepAliveRunnable::Init()
```

AST · строки 47–51

```
49 Записывает в bIsRunning значение true
50 Возвращает true
```

<a id="sym-142988"></a>

## FConcertLocalEndpointKeepAliveRunnable::Run

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 53 · function

```
uint32 FConcertLocalEndpointKeepAliveRunnable::Run()
```

AST · строки 53–62

```
55 Цикл с условием — while (!bStopRequested)
57   Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
58   Вызывает LocalEndpoint->SendKeepAlives(UtcNow)
59   Вызывает FPlatformProcess::SleepNoStats(1.0f)
61 Возвращает 0
```

<a id="sym-142989"></a>

## FConcertLocalEndpointKeepAliveRunnable::Stop

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 64 · function

```
void FConcertLocalEndpointKeepAliveRunnable::Stop()
```

Выполняет присваивание bStopRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в bStopRequested значение true
```

<a id="sym-142990"></a>

## FConcertLocalEndpointKeepAliveRunnable::Exit

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 69 · function

```
void FConcertLocalEndpointKeepAliveRunnable::Exit()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в bIsRunning значение false
```

<a id="sym-142991"></a>

## FConcertLocalEndpoint::FConcertLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 81 · function

```
FConcertLocalEndpoint::FConcertLocalEndpoint(const FString & InEndpointFriendlyName,const FConcertEndpointSettings & InEndpointSettings,const FConcertTransportLoggerFactory & InLogFactory)
```

AST · строки 81–103

```
82 Инициализирует — : EndpointContext(FConcertEndpointContext{ FGuid::NewGuid(), InEndpointFriendlyName }) , NextReliableChannelId(FConcertMessageData::UnreliableChannelId + 1) , bIsHandlingMessage(false) , Settings(InEndpointSettings) , Logger(InLogFactory ? InLogFactory(EndpointContext) : IConcertTransportLoggerPtr())
88 Если (Settings.bEnableLogging)
90   Вызывает Logger.StartLogging()
93 Объявляет — const FString MessageEndpointName = FString::Printf(TEXT("Concert%sEndpoint"), *InEndpointFriendlyName);
94 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(*MessageEndpointName) .ReceivingOnAnyThread() .WithCatchall(this, &FConcertLocalEndpoint::InternalHandleMessage) .NotificationHandling(FOnBusNotification::CreateRaw(this, &FConcertLocalEndpoint::InternalHandleBusNotification))
98 Вызывает check(MessageEndpoint.IsValid())
100 Записывает в KeepAliveRunnable значение MakeUnique<FConcertLocalEndpointKeepAliveRunnable>(this, *MessageEndpointName)
102 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FConcertLocalEndpoint::HandleTick), 0.0f)
```

<a id="sym-142992"></a>

## FConcertLocalEndpoint::~FConcertLocalEndpoint

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 105 · function

```
FConcertLocalEndpoint::~FConcertLocalEndpoint()
```

AST · строки 105–136

```
107 Если (TickerHandle.IsValid())
109   Вызывает FTSTicker::RemoveTicker(TickerHandle)
112 Вызывает KeepAliveRunnable.Reset()
114 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
115 Цикл — for (auto It = RemoteEndpoints.CreateIterator(); It; ++It)
117   Объявляет — const FGuid EndpointId = It->Key;
118   Объявляет — FConcertRemoteEndpointPtr RemoteEndpoint = It->Value;
120   Вызывает check(RemoteEndpoint.IsValid())
123   Вызывает Logger.LogRemoteEndpointTimeOut(EndpointId, UtcNow)
124   Вызывает SendEndpointClosed(RemoteEndpoint.ToSharedRef(), UtcNow)
125   Вызывает It.RemoveCurrent()
129 Если (MessageEndpoint)
131   Вызывает MessageEndpoint->Disable()
132   Вызывает MessageEndpoint.Reset()
135 Вызывает Logger.StopLogging()
```

<a id="sym-142993"></a>

## FConcertLocalEndpoint::GetEndpointContext

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 138 · function

```
const FConcertEndpointContext & FConcertLocalEndpoint::GetEndpointContext() const
```

Границы Ctags · строки 138–141

```
140 Возвращает EndpointContext
```

<a id="sym-142994"></a>

## FConcertLocalEndpoint::GetRemoteEndpoints

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 143 · function

```
TArray<FConcertEndpointContext> FConcertLocalEndpoint::GetRemoteEndpoints() const
```

AST · строки 143–152

```
145 Объявляет — FScopeLock RemoteEndpointsLock(&RemoteEndpointsCS);
146 Объявляет — TArray<FConcertEndpointContext> Result;
147 Вызывает Algo::Transform(RemoteEndpoints, Result, [](const TPair<FGuid, FConcertRemoteEndpointPtr>& RemoteEndpoint) { return RemoteEndpoint.Value->GetEndpointContext(); })
151 Возвращает Result
```

<a id="sym-142995"></a>

## FConcertLocalEndpoint::GetRemoteEndpoints::__anon3a281d890102

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 148 · function

```
FConcertLocalEndpoint::GetRemoteEndpoints::__anon3a281d890102(const TPair<FGuid, FConcertRemoteEndpointPtr>& RemoteEndpoint)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает RemoteEndpoint.Value->GetEndpointContext()
```

<a id="sym-142996"></a>

## FConcertLocalEndpoint::GetRemoteAddress

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 154 · function

```
FMessageAddress FConcertLocalEndpoint::GetRemoteAddress(const FGuid & ConcertEndpointId) const
```

AST · строки 154–160

```
156 Объявляет — const FConcertRemoteEndpointPtr RemoteEndpoint = FindRemoteEndpoint(ConcertEndpointId);
157 Возвращает RemoteEndpoint ? RemoteEndpoint->GetAddress() : FMessageAddress()
```

<a id="sym-142997"></a>

## FConcertLocalEndpoint::OnRemoteEndpointConnectionChanged

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 162 · function

```
FOnConcertRemoteEndpointConnectionChanged & FConcertLocalEndpoint::OnRemoteEndpointConnectionChanged()
```

Границы Ctags · строки 162–165

```
164 Возвращает OnRemoteEndpointConnectionChangedDelegate
```

<a id="sym-142998"></a>

## FConcertLocalEndpoint::OnConcertMessageAcknowledgementReceived

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 167 · function

```
FOnConcertMessageAcknowledgementReceivedFromLocalEndpoint & FConcertLocalEndpoint::OnConcertMessageAcknowledgementReceived()
```

Границы Ctags · строки 167–170

```
169 Возвращает OnConcertMessageAcknowledgementReceivedDelegate
```

<a id="sym-142999"></a>

## FConcertLocalEndpoint::InternalAddRequestHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 172 · function

```
void FConcertLocalEndpoint::InternalAddRequestHandler(const FTopLevelAssetPath & RequestMessageType,const TSharedRef<IConcertRequestHandler> & Handler)
```

Передаёт управление RequestHandlers.Add с аргументами RequestMessageType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает RequestHandlers.Add(RequestMessageType, Handler)
```

<a id="sym-143000"></a>

## FConcertLocalEndpoint::InternalAddEventHandler

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/Private/ConcertLocalEndpoint.cpp, строка 177 · function

```
void FConcertLocalEndpoint::InternalAddEventHandler(const FTopLevelAssetPath & EventMessageType,const TSharedRef<IConcertEventHandler> & Handler)
```

Передаёт управление EventHandlers.Add с аргументами EventMessageType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает EventHandlers.Add(EventMessageType, Handler)
```

