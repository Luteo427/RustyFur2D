# Записи 858001–859000

[По модулям](README.md) · [Предыдущий том](symbols-0858.md) · [Следующий том](symbols-0860.md)

<a id="sym-858001"></a>

## UE::CaptureManager::FTcpClientHandler::HasPendingData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 45 · prototype

```
UE_API TProtocolResult<uint32> UE::CaptureManager::FTcpClientHandler::HasPendingData() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857817)

<a id="sym-858002"></a>

## UE::CaptureManager::FTcpClientHandler::GetEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 47 · prototype

```
UE_API const FString & UE::CaptureManager::FTcpClientHandler::GetEndpoint() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857818)

<a id="sym-858003"></a>

## UE::CaptureManager::FTcpClientHandler::operator ==

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 49 · prototype

```
UE_API bool UE::CaptureManager::FTcpClientHandler::operator ==(const FTcpClientHandler & InOther)
```

[Разбор связанной реализации](symbols-0858.md#sym-857819)

<a id="sym-858004"></a>

## UE::CaptureManager::FTcpServer::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 64 · prototype

```
UE::CaptureManager::FTcpServer::DECLARE_DELEGATE_TwoParams(FConnectionHandler,TWeakPtr<FTcpClientHandler> InClient,bool bConnected)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FConnectionHandler,TWeakPtr<FTcpClientHandler> InClient,bool bConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-858005"></a>

## UE::CaptureManager::FTcpServer::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 68 · prototype

```
UE_API TProtocolResult<uint16> UE::CaptureManager::FTcpServer::Start(const uint16 InListenPort=AnyPort)
```

[Разбор связанной реализации](symbols-0858.md#sym-857821)

<a id="sym-858006"></a>

## UE::CaptureManager::FTcpServer::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 69 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpServer::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857823)

<a id="sym-858007"></a>

## UE::CaptureManager::FTcpServer::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 71 · prototype

```
UE_API bool UE::CaptureManager::FTcpServer::IsRunning() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857824)

<a id="sym-858008"></a>

## UE::CaptureManager::FTcpServer::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 73 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpServer::SendMessage(const TArray<uint8> & InMessage,const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0858.md#sym-857825)

<a id="sym-858009"></a>

## UE::CaptureManager::FTcpServer::DisconnectClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 75 · prototype

```
UE_API void UE::CaptureManager::FTcpServer::DisconnectClient(const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0858.md#sym-857826)

<a id="sym-858010"></a>

## UE::CaptureManager::FTcpServer::SetConnectionHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 76 · prototype

```
UE_API void UE::CaptureManager::FTcpServer::SetConnectionHandler(FConnectionHandler InOnConnectionHandler)
```

[Разбор связанной реализации](symbols-0858.md#sym-857827)

<a id="sym-858011"></a>

## UE::CaptureManager::FTcpServer::GetPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 78 · prototype

```
UE_API int32 UE::CaptureManager::FTcpServer::GetPort() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857828)

<a id="sym-858012"></a>

## UE::CaptureManager::FTcpConnectionReader::FTcpConnectionReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 97 · prototype

```
UE_API UE::CaptureManager::FTcpConnectionReader::FTcpConnectionReader(FTcpClientHandler & InClient)
```

[Разбор связанной реализации](symbols-0858.md#sym-857829)

<a id="sym-858013"></a>

## UE::CaptureManager::FTcpConnectionReader::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 99 · prototype

```
UE_API TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpConnectionReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0858.md#sym-857830)

<a id="sym-858014"></a>

## UE::CaptureManager::FTcpConnectionWriter::FTcpConnectionWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 108 · prototype

```
UE_API UE::CaptureManager::FTcpConnectionWriter::FTcpConnectionWriter(FTcpClientHandler & InClient)
```

[Разбор связанной реализации](symbols-0858.md#sym-857831)

<a id="sym-858015"></a>

## UE::CaptureManager::FTcpConnectionWriter::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 110 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpConnectionWriter::SendMessage(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0858.md#sym-857832)

<a id="sym-858016"></a>

## UE::CaptureManager::FUdpClient::FUdpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/UdpClient.h, строка 38 · prototype

```
UE_API UE::CaptureManager::FUdpClient::FUdpClient()
```

[Разбор связанной реализации](symbols-0858.md#sym-857836)

<a id="sym-858017"></a>

## UE::CaptureManager::FUdpClient::~FUdpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/UdpClient.h, строка 39 · prototype

```
UE_API UE::CaptureManager::FUdpClient::~FUdpClient()
```

[Разбор связанной реализации](symbols-0858.md#sym-857837)

<a id="sym-858018"></a>

## UE::CaptureManager::FUdpClient::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/UdpClient.h, строка 41 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FUdpClient::Init(FUdpClientConfigure InConfig,FOnSocketDataReceived InReceiveHandler)
```

[Разбор связанной реализации](symbols-0858.md#sym-857838)

<a id="sym-858019"></a>

## UE::CaptureManager::FUdpClient::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/UdpClient.h, строка 42 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FUdpClient::Start()
```

[Разбор связанной реализации](symbols-0858.md#sym-857840)

<a id="sym-858020"></a>

## UE::CaptureManager::FUdpClient::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/UdpClient.h, строка 43 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FUdpClient::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857841)

<a id="sym-858021"></a>

## UE::CaptureManager::FUdpClient::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/UdpClient.h, строка 45 · prototype

```
UE_API TProtocolResult<int32> UE::CaptureManager::FUdpClient::SendMessage(const TArray<uint8> & InPayload,const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0858.md#sym-857842)

<a id="sym-858022"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIngestCaptureData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858023"></a>

## UE::CaptureManager::IngestCaptureData::DoesSupportVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 30 · function

```
bool UE::CaptureManager::IngestCaptureData::DoesSupportVersion(uint32 InVersion)
```

AST · строки 30–33

```
32 Возвращает InVersion >= INGEST_CAPTURE_DATA_SUPPORTED_VERSION_MIN && InVersion <= INGEST_CAPTURE_DATA_SUPPORTED_VERSION_MAX
```

<a id="sym-858024"></a>

## UE::CaptureManager::IngestCaptureData::ParseVideoObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 35 · function

```
TValueOrError<FIngestCaptureData::FVideo,FText> UE::CaptureManager::IngestCaptureData::ParseVideoObject(const TSharedPtr<FJsonValue> & InVideo)
```

AST · строки 35–87

```
37 Объявляет — FIngestCaptureData::FVideo Video;
39 Объявляет — const TSharedPtr<FJsonObject>* Object = nullptr;
40 Вызывает InVideo->TryGetObject(Object)
42 Объявляет — const TSharedPtr<FJsonObject>& ObjectRef = *Object;
44 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(ObjectRef->TryGetStringField(TEXT("Name"), Video.Name), LOCTEXT("Parse_MissingVideoName", "Video object doesn't contain Name field"))
47 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(ObjectRef->TryGetStringField(TEXT("Path"), Video.Path), LOCTEXT("Parse_MissingVideoPath", "Video object doesn't contain Path field"))
50 Объявляет — float FrameRate = 0.0f;
51 Если (ObjectRef->TryGetNumberField(TEXT("FrameRate"), FrameRate))
53   Записывает в Video.FrameRate значение FrameRate
56 Объявляет — uint32 FrameWidth = 0;
57 Если (ObjectRef->TryGetNumberField(TEXT("FrameWidth"), FrameWidth))
59   Записывает в Video.FrameWidth значение FrameWidth
62 Объявляет — uint32 FrameHeight = 0;
63 Если (ObjectRef->TryGetNumberField(TEXT("FrameHeight"), FrameHeight))
65   Записывает в Video.FrameHeight значение FrameHeight
68 Объявляет — FString TimecodeStart;
69 Если (ObjectRef->TryGetStringField(TEXT("TimecodeStart"), TimecodeStart))
71   Записывает в Video.TimecodeStart значение MoveTemp(TimecodeStart)
74 Объявляет — const TArray<TSharedPtr<FJsonValue>>* DroppedFrames;
75 Если (ObjectRef->TryGetArrayField(TEXT("DroppedFrames"), DroppedFrames))
77   Перебор — for (const TSharedPtr<FJsonValue>& DroppedFrame : *DroppedFrames)
79     Объявляет — uint32 DroppedFrameNumber = 0;
80     Вызывает DroppedFrame->TryGetNumber(DroppedFrameNumber)
82     Вызывает Video.DroppedFrames.Add(DroppedFrameNumber)
86 Возвращает MakeValue(MoveTemp(Video))
```

<a id="sym-858025"></a>

## UE::CaptureManager::IngestCaptureData::ParseAudioObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 89 · function

```
TValueOrError<FIngestCaptureData::FAudio,FText> UE::CaptureManager::IngestCaptureData::ParseAudioObject(const TSharedPtr<FJsonValue> & InAudio)
```

AST · строки 89–117

```
91 Объявляет — FIngestCaptureData::FAudio Audio;
93 Объявляет — const TSharedPtr<FJsonObject>* Object = nullptr;
94 Вызывает InAudio->TryGetObject(Object)
96 Объявляет — const TSharedPtr<FJsonObject>& ObjectRef = *Object;
98 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(ObjectRef->TryGetStringField(TEXT("Name"), Audio.Name), LOCTEXT("Parse_MissingAudioName", "Audio object doesn't contain Name field"))
101 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(ObjectRef->TryGetStringField(TEXT("Path"), Audio.Path), LOCTEXT("Parse_MissingAudioPath", "Audio object doesn't contain Path field"))
104 Объявляет — FString TimecodeStart;
105 Если (ObjectRef->TryGetStringField(TEXT("TimecodeStart"), TimecodeStart))
107   Записывает в Audio.TimecodeStart значение MoveTemp(TimecodeStart)
110 Объявляет — float TimecodeRate = 0.0f;
111 Если (ObjectRef->TryGetNumberField(TEXT("TimecodeRate"), TimecodeRate))
113   Записывает в Audio.TimecodeRate значение TimecodeRate
116 Возвращает MakeValue(MoveTemp(Audio))
```

<a id="sym-858026"></a>

## UE::CaptureManager::IngestCaptureData::ParseCalibrationObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 119 · function

```
TValueOrError<FIngestCaptureData::FCalibration,FText> UE::CaptureManager::IngestCaptureData::ParseCalibrationObject(const TSharedPtr<FJsonValue> & InCalibration)
```

AST · строки 119–135

```
121 Объявляет — FIngestCaptureData::FCalibration Calibration;
123 Объявляет — const TSharedPtr<FJsonObject>* Object = nullptr;
124 Вызывает InCalibration->TryGetObject(Object)
126 Объявляет — const TSharedPtr<FJsonObject>& ObjectRef = *Object;
128 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(ObjectRef->TryGetStringField(TEXT("Name"), Calibration.Name), LOCTEXT("Parse_MissingCalibrationName", "Calibration object doesn't contain Name field"))
131 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(ObjectRef->TryGetStringField(TEXT("Path"), Calibration.Path), LOCTEXT("Parse_MissingCalibrationPath", "Calibration object doesn't contain Path field"))
134 Возвращает MakeValue(MoveTemp(Calibration))
```

<a id="sym-858027"></a>

## UE::CaptureManager::IngestCaptureData::ParseFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 137 · function

```
FParseResult UE::CaptureManager::IngestCaptureData::ParseFile(const FString & InFilePath)
```

AST · строки 137–234

```
139 Объявляет — FString Extension = FPaths::GetExtension(InFilePath, false);
141 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(Extension == FIngestCaptureData::Extension, FText::Format(LOCTEXT("Parse_InvalidExtension", "Provided file has invalid extension (found '{0}', expected '{1}'"), FText::FromString(Extension), FText::FromString(FIngestCaptureData::Extension)))
145 Объявляет — FString Content;
146 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(FFileHelper::LoadFileToString(Content, *InFilePath), FText::Format(LOCTEXT("Parse_FailedToOpenFile", "Provided file doesn't exist {0}"), FText::FromString(InFilePath)))
150 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<>::Create(Content);
152 Объявляет — TSharedPtr<FJsonObject> FormatObject;
153 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(FJsonSerializer::Deserialize(Reader, FormatObject), FText::Format(LOCTEXT("Parse_NotJson", "Invalid json file {0}"), FText::FromString(InFilePath)))
157 Объявляет — uint32 Version = 0;
158 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(FormatObject->TryGetNumberField(TEXT("Version"), Version), LOCTEXT("Parse_InvalidFormatVersion", "Json file doesn't contain version number"))
161 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(DoesSupportVersion(Version), LOCTEXT("Parse_UnsupportedFormatVersion", "Parser doesn't support specified version"))
164 Объявляет — FIngestCaptureData IngestCaptureData;
165 Записывает в IngestCaptureData.Version значение Version
167 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(FormatObject->TryGetStringField(TEXT("DeviceModel"), IngestCaptureData.DeviceModel), LOCTEXT("Parse_MissingDeviceModel", "Json doesn't contain Device Model field"))
169 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(FormatObject->TryGetStringField(TEXT("Slate"), IngestCaptureData.Slate), LOCTEXT("Parse_MissingTakeSlate", "Json doesn't contain Slate field"))
171 Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(FormatObject->TryGetNumberField(TEXT("TakeNumber"), IngestCaptureData.TakeNumber), LOCTEXT("Parse_MissingTakeNumber", "Json doesn't contain Take Number field"))
175 Объявляет — const TArray<TSharedPtr<FJsonValue>>* VideoArray;
176 Если (FormatObject->TryGetArrayField(TEXT("Video"), VideoArray))
178   Перебор — for (const TSharedPtr<FJsonValue>& Video : *VideoArray)
180     Объявляет — TValueOrError<FIngestCaptureData::FVideo, FText> Result = ParseVideoObject(Video);
182     Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(Result.HasValue(), Result.StealError())
184     Объявляет — FIngestCaptureData::FVideo ParsedVideo = Result.StealValue();
185     Вызывает IngestCaptureData.Video.Emplace(MoveTemp(ParsedVideo))
190 Объявляет — const TArray<TSharedPtr<FJsonValue>>* DepthArray;
191 Если (FormatObject->TryGetArrayField(TEXT("Depth"), DepthArray))
193   Перебор — for (const TSharedPtr<FJsonValue>& Depth : *DepthArray)
195     Объявляет — TValueOrError<FIngestCaptureData::FVideo, FText> Result = ParseVideoObject(Depth);
197     Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(Result.HasValue(), Result.StealError())
199     Объявляет — FIngestCaptureData::FVideo ParsedDepth = Result.StealValue();
200     Вызывает IngestCaptureData.Depth.Emplace(MoveTemp(ParsedDepth))
205 Объявляет — const TArray<TSharedPtr<FJsonValue>>* AudioArray;
206 Если (FormatObject->TryGetArrayField(TEXT("Audio"), AudioArray))
208   Перебор — for (const TSharedPtr<FJsonValue>& Audio : *AudioArray)
210     Объявляет — TValueOrError<FIngestCaptureData::FAudio, FText> Result = ParseAudioObject(Audio);
212     Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(Result.HasValue(), Result.StealError())
214     Объявляет — FIngestCaptureData::FAudio ParsedAudio = Result.StealValue();
215     Вызывает IngestCaptureData.Audio.Emplace(MoveTemp(ParsedAudio))
219 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CalibrationArray;
220 Если (FormatObject->TryGetArrayField(TEXT("Calibration"), CalibrationArray))
222   Перебор — for (const TSharedPtr<FJsonValue>& Calibration : *CalibrationArray)
224     Объявляет — TValueOrError<FIngestCaptureData::FCalibration, FText> Result = ParseCalibrationObject(Calibration);
226     Вызывает INGEST_CAPTURE_DATA_CHECK_AND_RETURN(Result.HasValue(), Result.StealError())
228     Объявляет — FIngestCaptureData::FCalibration ParsedCalibration = Result.StealValue();
229     Вызывает IngestCaptureData.Calibration.Emplace(MoveTemp(ParsedCalibration))
233 Возвращает MakeValue(MoveTemp(IngestCaptureData))
```

<a id="sym-858028"></a>

## UE::CaptureManager::IngestCaptureData::SerializeVideo

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 236 · function

```
void UE::CaptureManager::IngestCaptureData::SerializeVideo(TSharedPtr<TJsonWriter<TCHAR>> InJsonWriter,const FIngestCaptureData::FVideo & InVideo)
```

AST · строки 236–276

```
238 Вызывает InJsonWriter->WriteObjectStart()
240 Вызывает InJsonWriter->WriteValue(TEXT("Name"), InVideo.Name)
241 Вызывает InJsonWriter->WriteValue(TEXT("Path"), InVideo.Path)
243 Если (InVideo.FrameRate.IsSet())
245   Вызывает InJsonWriter->WriteValue(TEXT("FrameRate"), InVideo.FrameRate.GetValue())
248 Если (InVideo.FrameWidth.IsSet())
250   Вызывает InJsonWriter->WriteValue(TEXT("FrameWidth"), InVideo.FrameWidth.GetValue())
253 Если (InVideo.FrameHeight.IsSet())
255   Вызывает InJsonWriter->WriteValue(TEXT("FrameHeight"), InVideo.FrameHeight.GetValue())
258 Если (InVideo.TimecodeStart.IsSet())
260   Вызывает InJsonWriter->WriteValue(TEXT("TimecodeStart"), InVideo.TimecodeStart.GetValue())
263 Если (!InVideo.DroppedFrames.IsEmpty())
265   Вызывает InJsonWriter->WriteArrayStart(TEXT("DroppedFrames"))
267   Перебор — for (uint32 DroppedFrame : InVideo.DroppedFrames)
269     Вызывает InJsonWriter->WriteValue(DroppedFrame)
272   Вызывает InJsonWriter->WriteArrayEnd()
275 Вызывает InJsonWriter->WriteObjectEnd()
```

<a id="sym-858029"></a>

## UE::CaptureManager::IngestCaptureData::SerializeAudio

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 278 · function

```
void UE::CaptureManager::IngestCaptureData::SerializeAudio(TSharedPtr<TJsonWriter<TCHAR>> InJsonWriter,const FIngestCaptureData::FAudio & InAudio)
```

AST · строки 278–296

```
280 Вызывает InJsonWriter->WriteObjectStart()
282 Вызывает InJsonWriter->WriteValue(TEXT("Name"), InAudio.Name)
283 Вызывает InJsonWriter->WriteValue(TEXT("Path"), InAudio.Path)
285 Если (InAudio.TimecodeStart.IsSet())
287   Вызывает InJsonWriter->WriteValue(TEXT("TimecodeStart"), InAudio.TimecodeStart.GetValue())
290 Если (InAudio.TimecodeRate.IsSet())
292   Вызывает InJsonWriter->WriteValue(TEXT("TimecodeRate"), InAudio.TimecodeRate.GetValue())
295 Вызывает InJsonWriter->WriteObjectEnd()
```

<a id="sym-858030"></a>

## UE::CaptureManager::IngestCaptureData::SerializeCalibration

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 298 · function

```
void UE::CaptureManager::IngestCaptureData::SerializeCalibration(TSharedPtr<TJsonWriter<TCHAR>> InJsonWriter,const FIngestCaptureData::FCalibration & InCalibration)
```

AST · строки 298–306

```
300 Вызывает InJsonWriter->WriteObjectStart()
302 Вызывает InJsonWriter->WriteValue(TEXT("Name"), InCalibration.Name)
303 Вызывает InJsonWriter->WriteValue(TEXT("Path"), InCalibration.Path)
305 Вызывает InJsonWriter->WriteObjectEnd()
```

<a id="sym-858031"></a>

## UE::CaptureManager::IngestCaptureData::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 308 · function

```
TOptional<FText> UE::CaptureManager::IngestCaptureData::Serialize(const FString & InFilePath,const FString & InFileName,const FIngestCaptureData & InIngestCaptureData)
```

AST · строки 308–380

```
310 Объявляет — FString FileName = FPaths::SetExtension(InFileName, FIngestCaptureData::Extension);
312 Объявляет — FString Content;
313 Объявляет — TSharedPtr<TJsonWriter<TCHAR>> JsonWriter = TJsonWriterFactory<TCHAR>::Create(&Content);
315 Вызывает JsonWriter->WriteObjectStart()
317 Вызывает JsonWriter->WriteValue(TEXT("Version"), InIngestCaptureData.Version)
318 Вызывает JsonWriter->WriteValue(TEXT("DeviceModel"), InIngestCaptureData.DeviceModel)
319 Вызывает JsonWriter->WriteValue(TEXT("Slate"), InIngestCaptureData.Slate)
320 Вызывает JsonWriter->WriteValue(TEXT("TakeNumber"), InIngestCaptureData.TakeNumber)
322 Если (!InIngestCaptureData.Video.IsEmpty())
324   Вызывает JsonWriter->WriteArrayStart(TEXT("Video"))
326   Перебор — for (const FIngestCaptureData::FVideo& Video : InIngestCaptureData.Video)
328     Вызывает SerializeVideo(JsonWriter, Video)
331   Вызывает JsonWriter->WriteArrayEnd()
334 Если (!InIngestCaptureData.Depth.IsEmpty())
336   Вызывает JsonWriter->WriteArrayStart(TEXT("Depth"))
338   Перебор — for (const FIngestCaptureData::FVideo& Depth : InIngestCaptureData.Depth)
340     Вызывает SerializeVideo(JsonWriter, Depth)
343   Вызывает JsonWriter->WriteArrayEnd()
346 Если (!InIngestCaptureData.Audio.IsEmpty())
348   Вызывает JsonWriter->WriteArrayStart(TEXT("Audio"))
350   Перебор — for (const FIngestCaptureData::FAudio& Audio : InIngestCaptureData.Audio)
352     Вызывает SerializeAudio(JsonWriter, Audio)
355   Вызывает JsonWriter->WriteArrayEnd()
358 Если (!InIngestCaptureData.Calibration.IsEmpty())
360   Вызывает JsonWriter->WriteArrayStart(TEXT("Calibration"))
362   Перебор — for (const FIngestCaptureData::FCalibration& Calibration : InIngestCaptureData.Calibration)
364     Вызывает SerializeCalibration(JsonWriter, Calibration)
367   Вызывает JsonWriter->WriteArrayEnd()
370 Вызывает JsonWriter->WriteObjectEnd()
371 Вызывает JsonWriter->Close()
373 Объявляет — FString FullFilePath = InFilePath / FileName;
374 Если (!FFileHelper::SaveStringToFile(Content, *FullFilePath))
376   Возвращает FText::Format(LOCTEXT("Serialize_FailedToWrite", "Failed to serialize json file {0}"), FText::FromString(FullFilePath))
379 Возвращает {}
```

<a id="sym-858032"></a>

## FIngestCaptureData::MakePathsAbsolute

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/IngestCaptureData.cpp, строка 384 · function

```
void FIngestCaptureData::MakePathsAbsolute(const FString & InBasePath)
```

AST · строки 384–405

```
386 Перебор — for (FVideo& VideoEntry : Video)
388   Записывает в VideoEntry.Path значение FPaths::ConvertRelativePathToFull(InBasePath, VideoEntry.Path)
391 Перебор — for (FVideo& DepthEntry : Depth)
393   Записывает в DepthEntry.Path значение FPaths::ConvertRelativePathToFull(InBasePath, DepthEntry.Path)
396 Перебор — for (FAudio& AudioEntry : Audio)
398   Записывает в AudioEntry.Path значение FPaths::ConvertRelativePathToFull(InBasePath, AudioEntry.Path)
401 Перебор — for (FCalibration& CalibrationEntry : Calibration)
403   Записывает в CalibrationEntry.Path значение FPaths::ConvertRelativePathToFull(InBasePath, CalibrationEntry.Path)
```

<a id="sym-858033"></a>

## UE::CaptureManager::ParseTimecode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/Utils/ParseTakeUtils.cpp, строка 11 · function

```
FTimecode UE::CaptureManager::ParseTimecode(const FString & InTimecodeString)
```

AST · строки 11–48

```
13 Объявляет — TArray<FString> ParsedStringArray;
14 Вызывает InTimecodeString.ParseIntoArray(ParsedStringArray, TEXT(":"))
16 Если (ParsedStringArray.Num() != 4 && ParsedStringArray.Num() != 3)
18   Возвращает FTimecode(0, 0, 0, 0, false)
21 Объявляет — int32 Hours = FCString::Atoi(*ParsedStringArray[0]);
22 Объявляет — int32 Minutes = FCString::Atoi(*ParsedStringArray[1]);
24 Объявляет — int32 Seconds = 0;
25 Объявляет — int32 Frames = 0;
26 Объявляет — bool bIsFrameDrop = ParsedStringArray[2].Contains(TEXT(";"));
27 Если (bIsFrameDrop)
30   Объявляет — TArray<FString> SecondsAndFrames;
31   Вызывает ParsedStringArray[2].ParseIntoArray(SecondsAndFrames, TEXT(";"))
33   Если (SecondsAndFrames.Num() != 2)
35     Возвращает FTimecode(0, 0, 0, 0, false)
38   Записывает в Seconds значение FCString::Atoi(*SecondsAndFrames[0])
39   Записывает в Frames значение FCString::Atoi(*SecondsAndFrames[1])
41 Иначе
43   Записывает в Seconds значение FCString::Atoi(*ParsedStringArray[2])
44   Записывает в Frames значение FCString::Atoi(*ParsedStringArray[3])
47 Возвращает FTimecode(Hours, Minutes, Seconds, Frames, bIsFrameDrop)
```

<a id="sym-858034"></a>

## UE::CaptureManager::ParseFrameRate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/Utils/ParseTakeUtils.cpp, строка 50 · function

```
FFrameRate UE::CaptureManager::ParseFrameRate(double InFrameRate)
```

AST · строки 50–54

```
52 Возвращает FFrameRate(FMath::CeilToInt(InFrameRate) * 1000, FMath::IsNearlyZero(FMath::Fractional(InFrameRate)) ? 1000 : 1001)
```

<a id="sym-858035"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/Utils/UnrealCalibrationParser.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnrealCalibrationParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858036"></a>

## DoesSupportVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/Utils/UnrealCalibrationParser.cpp, строка 24 · function

```
bool DoesSupportVersion(uint32 InVersion)
```

AST · строки 24–27

```
26 Возвращает InVersion >= UNREAL_FORMAT_SUPPORTED_VERSION_MIN && InVersion <= UNREAL_FORMAT_SUPPORTED_VERSION_MAX
```

<a id="sym-858037"></a>

## FUnrealCalibrationParser::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Private/Utils/UnrealCalibrationParser.cpp, строка 29 · function

```
FUnrealCalibrationParser::FParseResult FUnrealCalibrationParser::Parse(const FString & InFile)
```

AST · строки 29–160

```
31 Вызывает UE_LOGF(LogUnrealCalibrationParser, Display, "Parsing the calibration file: %ls", *InFile)
33 Объявляет — FString Content;
35 Вызывает CALIB_CHECK_AND_RETURN(FFileHelper::LoadFileToString(Content, *InFile), LOCTEXT("Parse_FailedToOpenFile", "Provided file doesn't exist"))
37 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<>::Create(Content);
39 Объявляет — TArray<FCameraCalibration> Result;
41 Объявляет — TSharedPtr<FJsonObject> FormatObject;
42 Вызывает CALIB_CHECK_AND_RETURN(FJsonSerializer::Deserialize(Reader, FormatObject), LOCTEXT("Parse_NotJson", "Invalid json file"))
44 Объявляет — uint32 Version = 0;
45 Вызывает CALIB_CHECK_AND_RETURN(FormatObject->TryGetNumberField(TEXT("Version"), Version), LOCTEXT("Parse_InvalidFormatVersion", "Json file doesn't contain version number"))
48 Вызывает CALIB_CHECK_AND_RETURN(DoesSupportVersion(Version), LOCTEXT("Parse_UnsupportedFormatVersion", "Parser doesn't support specified version"))
51 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CameraArray;
52 Вызывает FormatObject->TryGetArrayField(TEXT("Calibrations"), CameraArray)
54 Вызывает CALIB_CHECK_AND_RETURN(!CameraArray->IsEmpty(), LOCTEXT("Parse_InvalidArrayFormat", "Json doesn't contain camera array"))
56 Перебор — for (const TSharedPtr<FJsonValue>& Camera : *CameraArray)
58   Объявляет — FCameraCalibration CameraCalibration;
60   Объявляет — const TSharedPtr<FJsonObject>* CameraObjectPtr = nullptr;
61   Вызывает CALIB_CHECK_AND_RETURN(Camera->TryGetObject(CameraObjectPtr), LOCTEXT("Parse_InvalidObjectFormat", "Json file doesn't contain camera objects within the array"))
64   Объявляет — const TSharedPtr<FJsonObject>& CameraObject = *CameraObjectPtr;
65   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetStringField(TEXT("CameraId"), CameraCalibration.CameraId), LOCTEXT("Parse_MissingCameraId", "Json doesn't contain Camera Id field"))
68   Объявляет — std::underlying_type_t<FCameraCalibration::EType> CameraType;
69   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetNumberField(TEXT("CameraType"), CameraType), LOCTEXT("Parse_MissingCameraType", "Json doesn't contain Camera Type field"))
72   Записывает в CameraCalibration.CameraType значение static_cast<FCameraCalibration::EType>(CameraType)
74   Объявляет — const TSharedPtr<FJsonObject>* DimensionsObjectPtr = nullptr;
75   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetObjectField(TEXT("Dimensions"), DimensionsObjectPtr), LOCTEXT("Parse_MissingDimensions", "Json doesn't contain Dimensions field"))
78   Объявляет — const TSharedPtr<FJsonObject>& DimensionsObject = *DimensionsObjectPtr;
79   Вызывает CALIB_CHECK_AND_RETURN(DimensionsObject->TryGetNumberField(TEXT("Width"), CameraCalibration.ImageSize.X), LOCTEXT("Parse_MissingWidth", "Json doesn't contain Width field"))
81   Вызывает CALIB_CHECK_AND_RETURN(DimensionsObject->TryGetNumberField(TEXT("Height"), CameraCalibration.ImageSize.Y), LOCTEXT("Parse_MissingHeight", "Json doesn't contain Height field"))
84   Объявляет — std::underlying_type_t<EMediaOrientation> Orientation;
85   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetNumberField(TEXT("Orientation"), Orientation), LOCTEXT("Parse_MissingOrientation", "Json doesn't contain Orientation field"))
88   Записывает в CameraCalibration.Orientation значение static_cast<EMediaOrientation>(Orientation)
90   Объявляет — const TSharedPtr<FJsonObject>* DistortionModelPtr = nullptr;
91   Объявляет — bool bResult = CameraObject->TryGetObjectField(TEXT("DistortionModel"), DistortionModelPtr);
92   Если (bResult)
94     Объявляет — const TSharedPtr<FJsonObject>& DistortionModel = *DistortionModelPtr;
96     Объявляет — FString Name;
97     Вызывает CALIB_CHECK_AND_RETURN(DistortionModel->TryGetStringField(TEXT("Name"), Name), LOCTEXT("Parse_MissingModelName", "Json doesn't contain Name field within Distortion Model object"))
100     Если (Name == TEXT("opencv"))
102       Объявляет — const TSharedPtr<FJsonObject>* RadialDistortionPtr = nullptr;
103       Вызывает CALIB_CHECK_AND_RETURN(DistortionModel->TryGetObjectField(TEXT("Radial"), RadialDistortionPtr), LOCTEXT("Parse_MissingRadialDistortion", "Json doesn't contain Radial field within Distortion Model object"))
105       Объявляет — const TSharedPtr<FJsonObject>& RadialDistortion = *RadialDistortionPtr;
107       Вызывает CALIB_CHECK_AND_RETURN(RadialDistortion->TryGetNumberField(TEXT("K1"), CameraCalibration.K1), LOCTEXT("Parse_MissingRadialDistortionK1", "Json doesn't contain K1 field within Radial distortion object"))
109       Вызывает CALIB_CHECK_AND_RETURN(RadialDistortion->TryGetNumberField(TEXT("K2"), CameraCalibration.K2), LOCTEXT("Parse_MissingRadialDistortionK2", "Json doesn't contain K2 field within Radial distortion object"))
111       Вызывает CALIB_CHECK_AND_RETURN(RadialDistortion->TryGetNumberField(TEXT("K3"), CameraCalibration.K3), LOCTEXT("Parse_MissingRadialDistortionK3", "Json doesn't contain K3 field within Radial distortion object"))
114       Объявляет — const TSharedPtr<FJsonObject>* TangentialDistortionPtr = nullptr;
115       Вызывает CALIB_CHECK_AND_RETURN(DistortionModel->TryGetObjectField(TEXT("Tangential"), TangentialDistortionPtr), LOCTEXT("Parse_MissingTangentialDistortion", "Json doesn't contain Tangential field within Distortion Model object"))
117       Объявляет — const TSharedPtr<FJsonObject>& TangentialDistortion = *TangentialDistortionPtr;
119       Вызывает CALIB_CHECK_AND_RETURN(TangentialDistortion->TryGetNumberField(TEXT("P1"), CameraCalibration.P1), LOCTEXT("Parse_MissingTangentialDistortionP1", "Json doesn't contain P1 field within Tangential distortion object"))
121       Вызывает CALIB_CHECK_AND_RETURN(TangentialDistortion->TryGetNumberField(TEXT("P2"), CameraCalibration.P2), LOCTEXT("Parse_MissingTangentialDistortionP2", "Json doesn't contain P2 field within Tangential distortion object"))
126   Объявляет — const TArray<TSharedPtr<FJsonValue>>* FocalLengthPtr;
127   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetArrayField(TEXT("FocalLength"), FocalLengthPtr), LOCTEXT("Parse_MissingFocalLength", "Json doesn't contain Focal Length field"))
130   Объявляет — const TArray<TSharedPtr<FJsonValue>>& FocalLength = *FocalLengthPtr;
131   Вызывает FocalLength[0]->TryGetNumber(CameraCalibration.FocalLengthNormalized.X)
132   Вызывает FocalLength[1]->TryGetNumber(CameraCalibration.FocalLengthNormalized.Y)
134   Объявляет — const TArray<TSharedPtr<FJsonValue>>* PrincipalPointPtr;
135   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetArrayField(TEXT("PrincipalPoint"), PrincipalPointPtr), LOCTEXT("Parse_MissingPrincipalPoint", "Json doesn't contain Principal Point field"))
138   Объявляет — const TArray<TSharedPtr<FJsonValue>>& PrincipalPoint = *PrincipalPointPtr;
139   Вызывает PrincipalPoint[0]->TryGetNumber(CameraCalibration.PrincipalPointNormalized.X)
140   Вызывает PrincipalPoint[1]->TryGetNumber(CameraCalibration.PrincipalPointNormalized.Y)
142   Объявляет — const TArray<TSharedPtr<FJsonValue>>* TransformPtr;
143   Вызывает CALIB_CHECK_AND_RETURN(CameraObject->TryGetArrayField(TEXT("Transform"), TransformPtr), LOCTEXT("Parse_MissingTransform", "Json doesn't contain Transform field"))
146   Объявляет — const TArray<TSharedPtr<FJsonValue>>& TransformArray = *TransformPtr;
148   Цикл — for (int32 Row = 0; Row < 4; ++Row)
150     Цикл — for (int32 Column = 0; Column < 4; ++Column)
152       Вызывает TransformArray[Row * 4 + Column]->TryGetNumber(CameraCalibration.Transform.M[Row][Column])
156   Вызывает Result.Add(MoveTemp(CameraCalibration))
159 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-858038"></a>

## FIngestCaptureData::MakePathsAbsolute

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Public/IngestCaptureData.h, строка 60 · prototype

```
UE_API void FIngestCaptureData::MakePathsAbsolute(const FString & InBasePath)
```

[Разбор связанной реализации](symbols-0859.md#sym-858032)

Комментарий исходника

```
Converts all relative paths to absolute using InBasePath.
```

<a id="sym-858039"></a>

## UE::CaptureManager::IngestCaptureData::ParseFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Public/IngestCaptureData.h, строка 68 · prototype

```
FParseResult UE::CaptureManager::IngestCaptureData::ParseFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0859.md#sym-858027)

<a id="sym-858040"></a>

## UE::CaptureManager::IngestCaptureData::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Public/IngestCaptureData.h, строка 71 · prototype

```
TOptional<FText> UE::CaptureManager::IngestCaptureData::Serialize(const FString & InFilePath,const FString & InFileName,const FIngestCaptureData & InIngestCaptureData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858031)

Комментарий исходника

```
Serialise capture archive data object to file.
```

<a id="sym-858041"></a>

## UE::CaptureManager::ParseTimecode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Public/Utils/ParseTakeUtils.h, строка 14 · prototype

```
FTimecode UE::CaptureManager::ParseTimecode(const FString & InTimecodeString)
```

[Разбор связанной реализации](symbols-0859.md#sym-858033)

Комментарий исходника

```
Parse timecode from string.
```

<a id="sym-858042"></a>

## UE::CaptureManager::ParseFrameRate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Public/Utils/ParseTakeUtils.h, строка 17 · prototype

```
FFrameRate UE::CaptureManager::ParseFrameRate(double InFrameRate)
```

[Разбор связанной реализации](symbols-0859.md#sym-858034)

Комментарий исходника

```
Parse frame rate from double.
```

<a id="sym-858043"></a>

## FUnrealCalibrationParser::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/Public/Utils/UnrealCalibrationParser.h, строка 15 · prototype

```
UE_API FParseResult FUnrealCalibrationParser::Parse(const FString & InFile)
```

[Разбор связанной реализации](symbols-0859.md#sym-858037)

Комментарий исходника

```
Parse input file into unreal calibration format.
```

<a id="sym-858044"></a>

## UE::CaptureManager::ConnectAcceptor::GetTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 10 · function

```
TSharedRef<FCaptureTimerManager> UE::CaptureManager::ConnectAcceptor::GetTimerManager()
```

AST · строки 10–15

```
12 Объявляет — FCaptureUtilsModule& CaptureUtilsModule = FModuleManager::LoadModuleChecked<FCaptureUtilsModule>("CaptureUtils");
14 Возвращает CaptureUtilsModule.GetTimerManager()
```

<a id="sym-858045"></a>

## FConnectAcceptor::FConnectAcceptor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 19 · function

```
FConnectAcceptor::FConnectAcceptor()
```

AST · строки 19–22

```
20 Инициализирует — : TimerManager(UE::CaptureManager::ConnectAcceptor::GetTimerManager())
21 Пустое тело функции.
```

<a id="sym-858046"></a>

## FConnectAcceptor::~FConnectAcceptor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 24 · function

```
FConnectAcceptor::~FConnectAcceptor()
```

Передаёт управление TimerManager->RemoveTimer с аргументами ClientActivity. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает TimerManager->RemoveTimer(ClientActivity)
```

<a id="sym-858047"></a>

## FConnectAcceptor::SetConnectionHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 29 · function

```
void FConnectAcceptor::SetConnectionHandler(FConnectAccepted InConnectHandler,FConnectionLostHandler InConnectionLostHandler)
```

AST · строки 29–33

```
31 Записывает в ConnectHandler значение InConnectHandler
32 Записывает в ConnectionLostHandler значение InConnectionLostHandler
```

<a id="sym-858048"></a>

## FConnectAcceptor::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 35 · function

```
void FConnectAcceptor::Disconnect()
```

AST · строки 35–46

```
37 Если (bConnected)
39   Записывает в bConnected значение false
40   Вызывает TimerManager->RemoveTimer(ClientActivity)
42   Записывает в LastPingRequest значение 0.0f
44   Вызывает ConnectionLostHandler.ExecuteIfBound(GetAddress())
```

<a id="sym-858049"></a>

## FConnectAcceptor::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 48 · function

```
bool FConnectAcceptor::IsConnected() const
```

AST · строки 48–51

```
50 Возвращает bConnected
```

<a id="sym-858050"></a>

## FConnectAcceptor::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 53 · function

```
void FConnectAcceptor::Initialize(FMessageEndpointBuilder & InBuilder)
```

AST · строки 53–59

```
55 Вызывает InBuilder .Handling<FConnectRequest>(this, &FConnectAcceptor::ConnectRequestHandler) .Handling<FCaptureManagerHangUp>(this, &FConnectAcceptor::OnHangUpReceived) .Handling<FPingMessage>(this, &FConnectAcceptor::HandleKeepAlive)
```

<a id="sym-858051"></a>

## FConnectAcceptor::ConnectRequestHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 61 · function

```
void FConnectAcceptor::ConnectRequestHandler(const FConnectRequest & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 61–96

```
63 Объявляет — using namespace UE::CaptureManager;
65 Объявляет — FConnectResponse* Response = nullptr;
67 Если (!bConnected)
69   Записывает в Response значение ConnectHandler.Execute(InRequest, InContext->GetSender())
71   Если (Response->Status == EStatus::Ok)
73     Записывает в LastPingRequest значение FPlatformTime::Seconds()
75     Объявляет — static const float CheckConnectionActivityInterval = 5.0f;
76     Записывает в ClientActivity значение TimerManager->AddTimer(FTimerDelegate::CreateRaw(this, &FConnectAcceptor::CheckConnectionActivity), CheckConnectionActivityInterval, true)
79 Иначе
81   Записывает в LastPingRequest значение FPlatformTime::Seconds()
84   Записывает в Response значение FMessageEndpoint::MakeMessage<FConnectResponse>()
87 Записывает в Response->Guid значение FGuid::NewGuid()
88 Записывает в Response->RequestGuid значение InRequest.Guid
90 Вызывает SendMessage(Response)
92 Если (Response->Status == EStatus::Ok)
94   Записывает в bConnected значение true
```

<a id="sym-858052"></a>

## FConnectAcceptor::OnHangUpReceived

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 98 · function

```
void FConnectAcceptor::OnHangUpReceived(const FCaptureManagerHangUp & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–106

```
105 Вызывает Disconnect()
```

<a id="sym-858053"></a>

## FConnectAcceptor::HandleKeepAlive

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 108 · function

```
void FConnectAcceptor::HandleKeepAlive(const FPingMessage & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 108–123

```
110 Если (!bConnected)
112   Завершает вызов без значения
115 Объявляет — FPongMessage* Response = FMessageEndpoint::MakeMessage<FPongMessage>();
117 Записывает в Response->Guid значение FGuid::NewGuid()
118 Записывает в Response->RequestGuid значение InRequest.Guid
120 Вызывает SendMessage(Response)
122 Записывает в LastPingRequest значение FPlatformTime::Seconds()
```

<a id="sym-858054"></a>

## FConnectAcceptor::CheckConnectionActivity

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectAcceptor.cpp, строка 125 · function

```
void FConnectAcceptor::CheckConnectionActivity()
```

AST · строки 125–132

```
127 Объявляет — double CurrentTime = FPlatformTime::Seconds();
128 Если (CurrentTime - LastPingRequest >= InactivityTimeout)
130   Вызывает Disconnect()
```

<a id="sym-858055"></a>

## UE::CaptureManager::ConnectStarter::GetTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 12 · function

```
TSharedRef<FCaptureTimerManager> UE::CaptureManager::ConnectStarter::GetTimerManager()
```

AST · строки 12–17

```
14 Объявляет — FCaptureUtilsModule& CaptureUtilsModule = FModuleManager::LoadModuleChecked<FCaptureUtilsModule>("CaptureUtils");
16 Возвращает CaptureUtilsModule.GetTimerManager()
```

<a id="sym-858056"></a>

## FConnectStarter::FConnectStarter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 24 · function

```
FConnectStarter::FConnectStarter()
```

AST · строки 24–27

```
25 Инициализирует — : TimerManager(UE::CaptureManager::ConnectStarter::GetTimerManager())
26 Пустое тело функции.
```

<a id="sym-858057"></a>

## FConnectStarter::~FConnectStarter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 29 · function

```
FConnectStarter::~FConnectStarter()
```

AST · строки 29–42

```
31 Вызывает TimerManager->RemoveTimer(KeepAlive)
34 Объявляет — FScopeLock Lock(&PingMutex);
35 Вызывает PingContexts.Empty()
39 Объявляет — FScopeLock Lock(&Mutex);
40 Вызывает Contexts.Empty()
```

<a id="sym-858058"></a>

## FConnectStarter::Connect

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 44 · function

```
void FConnectStarter::Connect(FConnectHandler InConnectHandler)
```

AST · строки 44–57

```
46 Если (bConnected)
48   Завершает вызов без значения
51 Объявляет — FConnectRequest* Request = FMessageEndpoint::MakeMessage<FConnectRequest>();
52 Записывает в Request->Guid значение FGuid::NewGuid()
54 Вызывает AddContext(Request->Guid, MoveTemp(InConnectHandler))
56 Вызывает SendMessage(Request)
```

<a id="sym-858059"></a>

## FConnectStarter::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 59 · function

```
void FConnectStarter::Disconnect()
```

AST · строки 59–78

```
61 Объявляет — using namespace UE::CaptureManager;
63 Записывает в bConnected значение false
65 Объявляет — FScopeLock Lock(&Mutex);
68 Объявляет — FDisconnectHandler LocalDisconnectHandler = Handler;
69 Вызывает Contexts.Empty()
70 Вызывает Lock.Unlock()
73 Объявляет — FCaptureManagerHangUp* HangUp = FMessageEndpoint::MakeMessage<FCaptureManagerHangUp>();
74 Вызывает SendMessage(HangUp)
76 Вызывает TimerManager->RemoveTimer(KeepAlive)
77 Вызывает LocalDisconnectHandler.ExecuteIfBound()
```

<a id="sym-858060"></a>

## FConnectStarter::SetDisconnectHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 80 · function

```
void FConnectStarter::SetDisconnectHandler(FDisconnectHandler InHandler)
```

AST · строки 80–84

```
82 Объявляет — FScopeLock ScopeLock(&Mutex);
83 Записывает в Handler значение MoveTemp(InHandler)
```

<a id="sym-858061"></a>

## FConnectStarter::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 86 · function

```
bool FConnectStarter::IsConnected() const
```

AST · строки 86–89

```
88 Возвращает bConnected
```

<a id="sym-858062"></a>

## FConnectStarter::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 91 · function

```
void FConnectStarter::Initialize(FMessageEndpointBuilder & InBuilder)
```

AST · строки 91–95

```
93 Вызывает InBuilder.Handling<FConnectResponse>(this, &FConnectStarter::HandleConnectResponse) .Handling<FPongMessage>(this, &FConnectStarter::HandlePingResponse)
```

<a id="sym-858063"></a>

## FConnectStarter::SendPingRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 97 · function

```
FGuid FConnectStarter::SendPingRequest(FPingCallback InResponseCb)
```

AST · строки 97–117

```
99 Если (!bConnected)
101   Возвращает FGuid()
104 Объявляет — FPingMessage* Request = FMessageEndpoint::MakeMessage<FPingMessage>();
105 Записывает в Request->Guid значение FGuid::NewGuid()
107 Объявляет — FGuid RequestGuid = Request->Guid;
110 Объявляет — FScopeLock Lock(&PingMutex);
111 Вызывает PingContexts.Add(MoveTemp(RequestGuid), MoveTemp(InResponseCb))
114 Вызывает SendMessage(Request)
116 Возвращает RequestGuid
```

<a id="sym-858064"></a>

## FConnectStarter::HandleConnectResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 119 · function

```
void FConnectStarter::HandleConnectResponse(const FConnectResponse & InResponse,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 119–141

```
121 Объявляет — FScopeLock Lock(&Mutex);
122 Если (Contexts.Contains(InResponse.RequestGuid))
124   Объявляет — FConnectHandler Callback;
125   Вызывает Contexts.RemoveAndCopyValue(InResponse.RequestGuid, Callback)
127   Вызывает Callback.ExecuteIfBound(InResponse)
130 Если (InResponse.Status == EStatus::Ok)
133   Вызывает TimerManager->RemoveTimer(KeepAlive)
135   Записывает в KeepAlive значение TimerManager->AddTimer( FTimerDelegate::CreateSP(this, &FConnectStarter::OnKeepAliveInterval), KeepAliveInterval, false, KeepAliveInterval)
139   Записывает в bConnected значение true
```

<a id="sym-858065"></a>

## FConnectStarter::HandlePingResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 143 · function

```
void FConnectStarter::HandlePingResponse(const FPongMessage & InResponse,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 143–153

```
145 Объявляет — FScopeLock Lock(&Mutex);
146 Если (PingContexts.Contains(InResponse.RequestGuid))
148   Объявляет — FPingCallback Callback;
149   Вызывает PingContexts.RemoveAndCopyValue(InResponse.RequestGuid, Callback)
151   Вызывает Callback.ExecuteIfBound(InResponse)
```

<a id="sym-858066"></a>

## FConnectStarter::AddContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 155 · function

```
void FConnectStarter::AddContext(FGuid InGuid,FConnectHandler InHandler)
```

AST · строки 155–159

```
157 Объявляет — FScopeLock Lock(&Mutex);
158 Вызывает Contexts.Add(MoveTemp(InGuid), MoveTemp(InHandler))
```

<a id="sym-858067"></a>

## FConnectStarter::OnKeepAliveInterval

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 161 · function

```
void FConnectStarter::OnKeepAliveInterval()
```

AST · строки 161–201

```
163 Вызывает AsyncTask(ENamedThreads::Type::AnyThread, [This = AsShared()]() { FSharedEventRef PongEvent; FGuid RequestGuid = This->SendPingRequest(FPingCallback::CreateLambda([PongEvent](const FPongMessage& InResponse) mutable { PongEvent->Trigger(); })); if (!RequestGuid.IsValid()) { // We already disconnected return; } bool bResult = PongEvent->Wait(FTimespan::FromSeconds(KeepAliveTimeout)); if (!bResult) { This->bConnected = false; FScopeLock Lock(&This->Mutex); This->Contexts.Remove(RequestGuid); FDisconnectHandler LocalDisconnectHandler = This->Handler; Lock.Unlock(); LocalDisconnectHandler.ExecuteIfBound(); } This->TimerManager->RemoveTimer(This->KeepAlive); if (bResult) { This->KeepAlive = This->TimerManager->AddTimer( FTimerDelegate::CreateSP(This, &FConnectStarter::OnKeepAliveInterval), KeepAliveInterval, false, KeepAliveInterval); } })
```

<a id="sym-858068"></a>

## FConnectStarter::OnKeepAliveInterval::__anon04bfd7ae0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 164 · function

```
FConnectStarter::OnKeepAliveInterval::__anon04bfd7ae0102()
```

Лямбда AST · строки 164–200

```
163 Захват лямбды — [This = AsShared()]
165 Объявляет — FSharedEventRef PongEvent;
167 Объявляет — FGuid RequestGuid = This->SendPingRequest(FPingCallback::CreateLambda([PongEvent](const FPongMessage& InResponse) mutable { PongEvent->Trigger(); }));
172 Если (!RequestGuid.IsValid())
175   Завершает вызов без значения
178 Объявляет — bool bResult = PongEvent->Wait(FTimespan::FromSeconds(KeepAliveTimeout));
180 Если (!bResult)
182   Записывает в This->bConnected значение false
184   Объявляет — FScopeLock Lock(&This->Mutex);
185   Вызывает This->Contexts.Remove(RequestGuid)
186   Объявляет — FDisconnectHandler LocalDisconnectHandler = This->Handler;
187   Вызывает Lock.Unlock()
189   Вызывает LocalDisconnectHandler.ExecuteIfBound()
192 Вызывает This->TimerManager->RemoveTimer(This->KeepAlive)
194 Если (bResult)
196   Записывает в This->KeepAlive значение This->TimerManager->AddTimer( FTimerDelegate::CreateSP(This, &FConnectStarter::OnKeepAliveInterval), KeepAliveInterval, false, KeepAliveInterval)
```

<a id="sym-858069"></a>

## FConnectStarter::OnKeepAliveInterval::__anon04bfd7ae0102::__anon04bfd7ae0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/ConnectStarter.cpp, строка 168 · function

```
FConnectStarter::OnKeepAliveInterval::__anon04bfd7ae0102::__anon04bfd7ae0202(const FPongMessage& InResponse)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [PongEvent]
169 Вызывает PongEvent->Trigger()
```

<a id="sym-858070"></a>

## FUploadStateHandler::FUploadStateHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateHandler.cpp, строка 5 · prototype

```
FUploadStateHandler::FUploadStateHandler()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858071"></a>

## FUploadStateHandler::SetUploadCallbacks

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateHandler.cpp, строка 7 · function

```
void FUploadStateHandler::SetUploadCallbacks(FUploadStateCallback InStateCallback,FUploadFinishedCallback InFinishedCallback)
```

AST · строки 7–13

```
10 Объявляет — FScopeLock ScopeLock(&CriticalSection);
11 Записывает в StateCallback значение MoveTemp(InStateCallback)
12 Записывает в FinishedCallback значение MoveTemp(InFinishedCallback)
```

<a id="sym-858072"></a>

## FUploadStateHandler::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateHandler.cpp, строка 15 · function

```
void FUploadStateHandler::Initialize(FMessageEndpointBuilder & InBuilder)
```

AST · строки 15–20

```
17 Вызывает InBuilder .Handling<FUploadState>(this, &FUploadStateHandler::HandleUploadStateMessage) .Handling<FUploadFinished>(this, &FUploadStateHandler::HandleUploadFinishedMessage)
```

<a id="sym-858073"></a>

## FUploadStateHandler::HandleUploadStateMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateHandler.cpp, строка 22 · function

```
void FUploadStateHandler::HandleUploadStateMessage(const FUploadState & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 22–30

```
24 Объявляет — FScopeLock ScopeLock(&CriticalSection);
26 Объявляет — FUploadStateCallback LocalCallback = StateCallback;
27 Вызывает ScopeLock.Unlock()
29 Вызывает LocalCallback.ExecuteIfBound(InMessage.CaptureSourceId, InMessage.TakeUploadId, InMessage.Progress)
```

<a id="sym-858074"></a>

## FUploadStateHandler::HandleUploadFinishedMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateHandler.cpp, строка 32 · function

```
void FUploadStateHandler::HandleUploadFinishedMessage(const FUploadFinished & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 32–40

```
34 Объявляет — FScopeLock ScopeLock(&CriticalSection);
36 Объявляет — FUploadFinishedCallback LocalCallback = FinishedCallback;
37 Вызывает ScopeLock.Unlock()
39 Вызывает LocalCallback.ExecuteIfBound(InMessage.CaptureSourceId, InMessage.TakeUploadId, InMessage.Message, static_cast<int32>(InMessage.Status))
```

<a id="sym-858075"></a>

## FUploadStateSender::FUploadStateSender

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateSender.cpp, строка 5 · prototype

```
FUploadStateSender::FUploadStateSender()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858076"></a>

## FUploadStateSender::SendUploadStateMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateSender.cpp, строка 7 · function

```
void FUploadStateSender::SendUploadStateMessage(const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,double InProgress)
```

AST · строки 7–16

```
9 Объявляет — FUploadState* Message = FMessageEndpoint::MakeMessage<FUploadState>();
11 Записывает в Message->CaptureSourceId значение InCaptureSourceId
12 Записывает в Message->TakeUploadId значение InTakeUploadId
13 Записывает в Message->Progress значение InProgress
15 Вызывает SendMessage(Message)
```

<a id="sym-858077"></a>

## FUploadStateSender::SendUploadDoneMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateSender.cpp, строка 18 · function

```
void FUploadStateSender::SendUploadDoneMessage(const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,FString InMessage,int32 InCode)
```

AST · строки 18–28

```
20 Объявляет — FUploadFinished* Message = FMessageEndpoint::MakeMessage<FUploadFinished>();
22 Записывает в Message->CaptureSourceId значение InCaptureSourceId
23 Записывает в Message->TakeUploadId значение InTakeUploadId
24 Записывает в Message->Message значение MoveTemp(InMessage)
25 Записывает в Message->Status значение ConvertStatus(InCode)
27 Вызывает SendMessage(Message)
```

<a id="sym-858078"></a>

## FUploadStateSender::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateSender.cpp, строка 30 · function

```
void FUploadStateSender::Initialize(FMessageEndpointBuilder & InBuilder)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-858079"></a>

## FUploadStateSender::ConvertStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Features/UploadStateSender.cpp, строка 34 · function

```
EStatus FUploadStateSender::ConvertStatus(const int32 InCode)
```

AST · строки 34–43

```
36 Выбор ветви — switch (InCode)
38   Ветка 0
39     Возвращает EStatus::Ok
40   Ветка default
41     Возвращает EStatus::InternalError
```

<a id="sym-858080"></a>

## FFeatureBase::SetEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Messenger.cpp, строка 5 · function

```
void FFeatureBase::SetEndpoint(TSharedPtr<FMessageEndpoint> InEndpoint)
```

AST с фрагментами · строки 5–11

```
7 Объявляет — FScopeLock ScopeLock(&CriticalSection);
8 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Endpoint = InEndpoint;
10 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-858081"></a>

## FFeatureBase::SetAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Messenger.cpp, строка 13 · function

```
void FFeatureBase::SetAddress(const FMessageAddress & InAddress)
```

AST с фрагментами · строки 13–19

```
15 Объявляет — FScopeLock ScopeLock(&CriticalSection);
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Address = InAddress;
18 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-858082"></a>

## FFeatureBase::GetAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/Messenger.cpp, строка 21 · function

```
FMessageAddress FFeatureBase::GetAddress() const
```

AST с фрагментами · строки 21–27

```
23 Объявляет — FScopeLock ScopeLock(&CriticalSection);
24 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Address;
26 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-858083"></a>

## FUploadError::FUploadError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 29 · function

```
FUploadError::FUploadError(FText InMessage,int32 InCode)
```

AST · строки 29–33

```
30 Инициализирует — : Message(MoveTemp(InMessage)) , Code(InCode)
32 Пустое тело функции.
```

<a id="sym-858084"></a>

## FUploadError::GetText

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 35 · function

```
const FText & FUploadError::GetText() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Message
```

<a id="sym-858085"></a>

## FUploadError::GetCode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 40 · function

```
int32 FUploadError::GetCode() const
```

AST · строки 40–43

```
42 Возвращает Code
```

<a id="sym-858086"></a>

## FUploadDataMessage::SerializeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 47 · function

```
FUploadVoidResult FUploadDataMessage::SerializeHeader(const FUploadDataHeader InHeader,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

AST · строки 47–90

```
49 Объявляет — using namespace UE::CaptureManager;
51 Объявляет — const FString ClientId = InHeader.ClientId.ToString(EGuidFormats::Digits);
52 Объявляет — const FString CaptureSourceId = InHeader.CaptureSourceId.ToString(EGuidFormats::Digits);
52 Операция — ;
53 Объявляет — const FString TakeUploadId = InHeader.TakeUploadId.ToString(EGuidFormats::Digits);
53 Операция — ;
54 Объявляет — const FString& CaptureSourceName = InHeader.CaptureSourceName;
55 Объявляет — const FString& Slate = InHeader.Slate;
56 Объявляет — const uint32 TakeNumber = InHeader.TakeNumber;
58 Объявляет — TArray<uint8> Data;
60 Объявляет — auto ClientIdUTF8 = StringCast<UTF8CHAR>(*ClientId);
61 Объявляет — auto CaptureSourceIdUTF8 = StringCast<UTF8CHAR>(*CaptureSourceId);
62 Объявляет — auto TakeUploadIdUTF8 = StringCast<UTF8CHAR>(*TakeUploadId);
63 Объявляет — auto CaptureSourceNameUTF8 = StringCast<UTF8CHAR>(*CaptureSourceName);
64 Объявляет — auto SlateUTF8 = StringCast<UTF8CHAR>(*Slate);
66 Объявляет — const uint16 ClientIdLen = ClientIdUTF8.Length();
67 Объявляет — const uint16 CaptureSourceIdLen = CaptureSourceIdUTF8.Length();
68 Объявляет — const uint16 TakeUploadIdLen = TakeUploadIdUTF8.Length();
69 Объявляет — const uint16 CaptureSourceNameLen = CaptureSourceNameUTF8.Length();
70 Объявляет — const uint16 SlateLen = SlateUTF8.Length();
72 Вызывает Data.Append(FUploadDataHeader::Header.GetData(), FUploadDataHeader::Header.Num())
73 Вызывает Data.Append(reinterpret_cast<const uint8*>(&ClientIdLen), sizeof(ClientIdLen))
74 Вызывает Data.Append(reinterpret_cast<const uint8*>(ClientIdUTF8.Get()), ClientIdLen)
75 Вызывает Data.Append(reinterpret_cast<const uint8*>(&CaptureSourceIdLen), sizeof(CaptureSourceIdLen))
76 Вызывает Data.Append(reinterpret_cast<const uint8*>(CaptureSourceIdUTF8.Get()), CaptureSourceIdLen)
77 Вызывает Data.Append(reinterpret_cast<const uint8*>(&CaptureSourceNameLen), sizeof(CaptureSourceNameLen))
78 Вызывает Data.Append(reinterpret_cast<const uint8*>(CaptureSourceNameUTF8.Get()), CaptureSourceNameLen)
79 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TakeUploadIdLen), sizeof(TakeUploadIdLen))
80 Вызывает Data.Append(reinterpret_cast<const uint8*>(TakeUploadIdUTF8.Get()), TakeUploadIdLen)
81 Вызывает Data.Append(reinterpret_cast<const uint8*>(&SlateLen), sizeof(SlateLen))
82 Вызывает Data.Append(reinterpret_cast<const uint8*>(SlateUTF8.Get()), SlateLen)
83 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TakeNumber), sizeof(TakeNumber))
84 Вызывает Data.Append(reinterpret_cast<const uint8*>(&(InHeader.TotalLength)), sizeof(InHeader.TotalLength))
86 Объявляет — TProtocolResult<void> Result = InWriter.SendMessage(Data);
87 Вызывает CHECK_AND_CONVERT_ERROR(Result, LOCTEXT("SerializeHeader_Error", "Error while writing the Upload Data header"))
89 Возвращает MakeValue()
```

<a id="sym-858087"></a>

## FUploadDataMessage::SerializeFileHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 92 · function

```
FUploadVoidResult FUploadDataMessage::SerializeFileHeader(FUploadFileDataHeader InFileHeader,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

AST · строки 92–112

```
94 Объявляет — using namespace UE::CaptureManager;
96 Объявляет — const FString& FileName = InFileHeader.FileName;
98 Объявляет — TArray<uint8> Data;
100 Объявляет — auto FileNameUTF8 = StringCast<UTF8CHAR>(*FileName);
102 Объявляет — const uint16 FileNameLen = FileNameUTF8.Length();
104 Вызывает Data.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
105 Вызывает Data.Append(reinterpret_cast<const uint8*>(FileNameUTF8.Get()), FileNameLen)
106 Вызывает Data.Append(reinterpret_cast<const uint8*>(&(InFileHeader.Length)), sizeof(InFileHeader.Length))
108 Объявляет — TProtocolResult<void> Result = InWriter.SendMessage(Data);
109 Вызывает CHECK_AND_CONVERT_ERROR(Result, LOCTEXT("SerializeFileHeader_Error", "Error while writing a file header"))
111 Возвращает MakeValue()
```

<a id="sym-858088"></a>

## FUploadDataMessage::SerializeData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 114 · function

```
FUploadVoidResult FUploadDataMessage::SerializeData(TArray<uint8> InData,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

AST · строки 114–122

```
116 Объявляет — using namespace UE::CaptureManager;
118 Объявляет — TProtocolResult<void> Result = InWriter.SendMessage(InData);
119 Вызывает CHECK_AND_CONVERT_ERROR(Result, LOCTEXT("SerializeData_Error", "Error while writing the data"))
121 Возвращает MakeValue()
```

<a id="sym-858089"></a>

## FUploadDataMessage::SerializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 124 · function

```
FUploadVoidResult FUploadDataMessage::SerializeHash(const TStaticArray<uint8,16> InHash,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

AST · строки 124–134

```
126 Объявляет — using namespace UE::CaptureManager;
128 Объявляет — TArray<uint8> Data;
129 Вызывает Data.Append(InHash.GetData(), InHash.Num())
131 Объявляет — TProtocolResult<void> Result = InWriter.SendMessage(Data);
132 Вызывает CHECK_AND_CONVERT_ERROR(Result, LOCTEXT("SerializeHash_Error", "Error while writing the hash"))
133 Возвращает MakeValue()
```

<a id="sym-858090"></a>

## FUploadDataMessage::DeserializeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 136 · function

```
FUploadResult<FUploadDataHeader> FUploadDataMessage::DeserializeHeader(UE::CaptureManager::ITcpSocketReader & InReader)
```

AST · строки 136–181

```
138 Объявляет — FUploadDataHeader Header;
141 Объявляет — FUploadVoidResult Result = DeserializeStartHeader(InReader);
142 Вызывает CHECK_AND_RET_ERROR(Result)
146 Объявляет — FUploadVoidResult Result = DeserializeGuid(InReader, Header.ClientId);
147 Вызывает CHECK_AND_RET_ERROR(Result)
151 Объявляет — FUploadVoidResult Result = DeserializeGuid(InReader, Header.CaptureSourceId);
152 Вызывает CHECK_AND_RET_ERROR(Result)
156 Объявляет — FUploadVoidResult Result = DeserializeString(InReader, Header.CaptureSourceName);
157 Вызывает CHECK_AND_RET_ERROR(Result)
161 Объявляет — FUploadVoidResult Result = DeserializeGuid(InReader, Header.TakeUploadId);
162 Вызывает CHECK_AND_RET_ERROR(Result)
166 Объявляет — FUploadVoidResult Result = DeserializeString(InReader, Header.Slate);
167 Вызывает CHECK_AND_RET_ERROR(Result)
171 Объявляет — FUploadVoidResult Result = DeserializeTakeNumber(InReader, Header.TakeNumber);
172 Вызывает CHECK_AND_RET_ERROR(Result)
176 Объявляет — FUploadVoidResult Result = DeserializeTotalLength(InReader, Header.TotalLength);
177 Вызывает CHECK_AND_RET_ERROR(Result)
180 Возвращает MakeValue(MoveTemp(Header))
```

<a id="sym-858091"></a>

## FUploadDataMessage::DeserializeFileHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 183 · function

```
FUploadResult<FUploadFileDataHeader> FUploadDataMessage::DeserializeFileHeader(UE::CaptureManager::ITcpSocketReader & InReader)
```

AST · строки 183–198

```
185 Объявляет — FUploadFileDataHeader FileHeader;
188 Объявляет — FUploadVoidResult Result = DeserializeFileName(InReader, FileHeader.FileName);
189 Вызывает CHECK_AND_RET_ERROR(Result)
193 Объявляет — FUploadVoidResult Result = DeserializeLength(InReader, FileHeader.Length);
194 Вызывает CHECK_AND_RET_ERROR(Result)
197 Возвращает MakeValue(MoveTemp(FileHeader))
```

<a id="sym-858092"></a>

## FUploadDataMessage::DeserializeStartHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 200 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeStartHeader(UE::CaptureManager::ITcpSocketReader & InReader)
```

AST · строки 200–214

```
202 Объявляет — using namespace UE::CaptureManager;
204 Объявляет — TProtocolResult<TArray<uint8>> HeaderResult = InReader.ReceiveMessage(FUploadDataHeader::Header.Num(), InactivityTimeout);
205 Вызывает CHECK_AND_CONVERT_ERROR(HeaderResult, LOCTEXT("DeserializeHeader_HeaderError", "Failed to read the header"))
207 Объявляет — TArray<uint8> ReadHeader = HeaderResult.StealValue();
208 Если (FUploadDataHeader::Header != ReadHeader)
210   Возвращает MakeError(LOCTEXT("DeserializeHeader_InvalidHeaderError", "Invalid header read"))
213 Возвращает MakeValue()
```

<a id="sym-858093"></a>

## FUploadDataMessage::DeserializeGuid

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 216 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeGuid(UE::CaptureManager::ITcpSocketReader & InReader,FGuid & OutFGuid)
```

AST · строки 216–240

```
218 Объявляет — using namespace UE::CaptureManager;
220 Объявляет — uint16 Length;
222 Объявляет — TProtocolResult<TArray<uint8>> GuidLengthResult = InReader.ReceiveMessage(sizeof(Length), InactivityTimeout);
223 Вызывает CHECK_AND_CONVERT_ERROR(GuidLengthResult, LOCTEXT("DeserializeHeader_GuidLengthError", "Failed to read client id length"))
225 Записывает в Length значение *reinterpret_cast<uint16*>(GuidLengthResult.StealValue().GetData())
227 Объявляет — TProtocolResult<TArray<uint8>> GuidResult = InReader.ReceiveMessage(Length);
228 Вызывает CHECK_AND_CONVERT_ERROR(GuidResult, LOCTEXT("DeserializeHeader_GuidError", "Failed to read the client id"))
230 Объявляет — TArray<uint8> GuidData = GuidResult.StealValue();
231 Объявляет — FString GuidString = FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(GuidData.GetData()), Length);
233 Объявляет — bool ParseSucceded = FGuid::ParseExact(GuidString, EGuidFormats::Digits, OutFGuid);
234 Если (!ParseSucceded)
236   Возвращает MakeError(LOCTEXT("DeserializeHeader_InvalidGuidError", "Invalid client id format"))
239 Возвращает MakeValue()
```

<a id="sym-858094"></a>

## FUploadDataMessage::DeserializeTakeNumber

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 242 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeTakeNumber(UE::CaptureManager::ITcpSocketReader & InReader,uint32 & OutTakeNumber)
```

AST · строки 242–256

```
244 Объявляет — using namespace UE::CaptureManager;
246 Объявляет — uint32 TakeNumber;
248 Объявляет — TProtocolResult<TArray<uint8>> TakeNumberResult = InReader.ReceiveMessage(sizeof(TakeNumber), InactivityTimeout);
249 Вызывает CHECK_AND_CONVERT_ERROR(TakeNumberResult, LOCTEXT("DeserializeHeader_TakeNumberError", "Failed to read take number"))
251 Объявляет — TArray<uint8> TakeNumberData = TakeNumberResult.StealValue();
253 Записывает в OutTakeNumber значение *reinterpret_cast<const uint32*>(TakeNumberData.GetData())
255 Возвращает MakeValue()
```

<a id="sym-858095"></a>

## FUploadDataMessage::DeserializeString

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 258 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeString(UE::CaptureManager::ITcpSocketReader & InReader,FString & OutTakeName)
```

AST · строки 258–276

```
260 Объявляет — using namespace UE::CaptureManager;
262 Объявляет — uint16 Length;
264 Объявляет — TProtocolResult<TArray<uint8>> TakeNameLengthResult = InReader.ReceiveMessage(sizeof(Length), InactivityTimeout);
265 Вызывает CHECK_AND_CONVERT_ERROR(TakeNameLengthResult, LOCTEXT("DeserializeHeader_TakeNameLengthError", "Failed to read take name length"))
267 Записывает в Length значение *reinterpret_cast<uint16*>(TakeNameLengthResult.StealValue().GetData())
269 Объявляет — TProtocolResult<TArray<uint8>> TakeNameResult = InReader.ReceiveMessage(Length);
270 Вызывает CHECK_AND_CONVERT_ERROR(TakeNameResult, LOCTEXT("DeserializeHeader_TakeNameError", "Failed to read take name"))
272 Объявляет — TArray<uint8> TakeNameData = TakeNameResult.StealValue();
273 Записывает в OutTakeName значение FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(TakeNameData.GetData()), Length)
275 Возвращает MakeValue()
```

<a id="sym-858096"></a>

## FUploadDataMessage::DeserializeTotalLength

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 278 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeTotalLength(UE::CaptureManager::ITcpSocketReader & InReader,uint64 & OutTotalLength)
```

AST · строки 278–292

```
280 Объявляет — using namespace UE::CaptureManager;
282 Объявляет — uint64 TotalLength;
284 Объявляет — TProtocolResult<TArray<uint8>> TotalLengthResult = InReader.ReceiveMessage(sizeof(TotalLength), InactivityTimeout);
285 Вызывает CHECK_AND_CONVERT_ERROR(TotalLengthResult, LOCTEXT("DeserializeHeader_TotalLengthError", "Failed to read total file length"))
287 Объявляет — TArray<uint8> TotalLengthData = TotalLengthResult.StealValue();
289 Записывает в OutTotalLength значение *reinterpret_cast<const uint64*>(TotalLengthData.GetData())
291 Возвращает MakeValue()
```

<a id="sym-858097"></a>

## FUploadDataMessage::DeserializeFileName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 294 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeFileName(UE::CaptureManager::ITcpSocketReader & InReader,FString & OutFileName)
```

AST · строки 294–312

```
296 Объявляет — using namespace UE::CaptureManager;
298 Объявляет — uint16 Length;
300 Объявляет — TProtocolResult<TArray<uint8>> FileNameLengthResult = InReader.ReceiveMessage(sizeof(Length));
301 Вызывает CHECK_AND_CONVERT_ERROR(FileNameLengthResult, LOCTEXT("DeserializeHeader_FileNameLengthError", "Failed to read file name length"))
303 Записывает в Length значение *reinterpret_cast<uint16*>(FileNameLengthResult.StealValue().GetData())
305 Объявляет — TProtocolResult<TArray<uint8>> FileNameResult = InReader.ReceiveMessage(Length);
306 Вызывает CHECK_AND_CONVERT_ERROR(FileNameResult, LOCTEXT("DeserializeHeader_FileNameError", "Failed to read file name"))
308 Объявляет — TArray<uint8> FileNameData = FileNameResult.StealValue();
309 Записывает в OutFileName значение FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(FileNameData.GetData()), Length)
311 Возвращает MakeValue()
```

<a id="sym-858098"></a>

## FUploadDataMessage::DeserializeLength

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 314 · function

```
FUploadVoidResult FUploadDataMessage::DeserializeLength(UE::CaptureManager::ITcpSocketReader & InReader,uint64 & OutLength)
```

AST · строки 314–328

```
316 Объявляет — using namespace UE::CaptureManager;
318 Объявляет — uint64 Length;
320 Объявляет — TProtocolResult<TArray<uint8>> LengthResult = InReader.ReceiveMessage(sizeof(Length), InactivityTimeout);
321 Вызывает CHECK_AND_CONVERT_ERROR(LengthResult, LOCTEXT("DeserializeHeader_LengthError", "Failed to read file length"))
323 Объявляет — TArray<uint8> LengthData = LengthResult.StealValue();
325 Записывает в OutLength значение *reinterpret_cast<const uint64*>(LengthData.GetData())
327 Возвращает MakeValue()
```

<a id="sym-858099"></a>

## FUploadDataMessage::DeserializeData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 330 · function

```
FUploadResult<TArray<uint8>> FUploadDataMessage::DeserializeData(uint32 InSize,UE::CaptureManager::ITcpSocketReader & InReader)
```

AST · строки 330–338

```
332 Объявляет — using namespace UE::CaptureManager;
334 Объявляет — TProtocolResult<TArray<uint8>> DataResult = InReader.ReceiveMessage(InSize, InactivityTimeout);
335 Вызывает CHECK_AND_CONVERT_ERROR(DataResult, LOCTEXT("DeserializeData_DataError", "Failed to read the data"))
337 Возвращает MakeValue(DataResult.StealValue())
```

<a id="sym-858100"></a>

## FUploadDataMessage::DeserializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Private/UploadDataMessage.cpp, строка 340 · function

```
FUploadResult<TStaticArray<uint8,FUploadDataMessage::HashSize>> FUploadDataMessage::DeserializeHash(UE::CaptureManager::ITcpSocketReader & InReader)
```

AST · строки 340–354

```
342 Объявляет — using namespace UE::CaptureManager;
344 Объявляет — TProtocolResult<TArray<uint8>> HashResult = InReader.ReceiveMessage(HashSize, InactivityTimeout);
345 Вызывает CHECK_AND_CONVERT_ERROR(HashResult, LOCTEXT("DeserializeHash_HashError", "Failed to read the hash"))
347 Объявляет — TArray<uint8> HashData = HashResult.StealValue();
349 Объявляет — TStaticArray<uint8, HashSize> Hash;
351 Вызывает FMemory::Memcpy(Hash.GetData(), HashData.GetData(), Hash.Num())
353 Возвращает MakeValue(MoveTemp(Hash))
```

<a id="sym-858101"></a>

## FConnectAcceptor::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 20 · prototype

```
FConnectAcceptor::DECLARE_DELEGATE_RetVal_TwoParams(FConnectResponse *,FConnectAccepted,const FConnectRequest & InRequest,const FMessageAddress & InAddress)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FConnectResponse *,FConnectAccepted,const FConnectRequest & InRequest,const FMessageAddress & InAddress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-858102"></a>

## FConnectAcceptor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 21 · prototype

```
FConnectAcceptor::DECLARE_DELEGATE_OneParam(FConnectionLostHandler,const FMessageAddress & InAddress)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FConnectionLostHandler,const FMessageAddress & InAddress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-858103"></a>

## FConnectAcceptor::FConnectAcceptor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 23 · prototype

```
UE_API FConnectAcceptor::FConnectAcceptor()
```

[Разбор связанной реализации](symbols-0859.md#sym-858045)

<a id="sym-858104"></a>

## FConnectAcceptor::~FConnectAcceptor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 24 · prototype

```
UE_API FConnectAcceptor::~FConnectAcceptor()
```

[Разбор связанной реализации](symbols-0859.md#sym-858046)

<a id="sym-858105"></a>

## FConnectAcceptor::SetConnectionHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 26 · prototype

```
UE_API void FConnectAcceptor::SetConnectionHandler(FConnectAccepted InConnectHandler,FConnectionLostHandler InConnectionLostHandler)
```

[Разбор связанной реализации](symbols-0859.md#sym-858047)

<a id="sym-858106"></a>

## FConnectAcceptor::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 28 · prototype

```
UE_API void FConnectAcceptor::Disconnect()
```

[Разбор связанной реализации](symbols-0859.md#sym-858048)

<a id="sym-858107"></a>

## FConnectAcceptor::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 29 · prototype

```
UE_API bool FConnectAcceptor::IsConnected() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858049)

<a id="sym-858108"></a>

## FConnectAcceptor::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 33 · prototype

```
UE_API void FConnectAcceptor::Initialize(FMessageEndpointBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0859.md#sym-858050)

<a id="sym-858109"></a>

## FConnectAcceptor::ConnectRequestHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 37 · prototype

```
UE_API void FConnectAcceptor::ConnectRequestHandler(const FConnectRequest & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858051)

<a id="sym-858110"></a>

## FConnectAcceptor::OnHangUpReceived

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 38 · prototype

```
UE_API void FConnectAcceptor::OnHangUpReceived(const FCaptureManagerHangUp & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858052)

<a id="sym-858111"></a>

## FConnectAcceptor::HandleKeepAlive

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 39 · prototype

```
UE_API void FConnectAcceptor::HandleKeepAlive(const FPingMessage & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858053)

<a id="sym-858112"></a>

## FConnectAcceptor::CheckConnectionActivity

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectAcceptor.h, строка 41 · prototype

```
UE_API void FConnectAcceptor::CheckConnectionActivity()
```

[Разбор связанной реализации](symbols-0859.md#sym-858054)

<a id="sym-858113"></a>

## FConnectStarter::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 22 · prototype

```
FConnectStarter::DECLARE_DELEGATE_OneParam(FConnectHandler,const FConnectResponse & InResponse)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FConnectHandler,const FConnectResponse & InResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-858114"></a>

## FConnectStarter::DECLARE_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 23 · prototype

```
FConnectStarter::DECLARE_DELEGATE(FDisconnectHandler)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FDisconnectHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-858115"></a>

## FConnectStarter::FConnectStarter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 25 · prototype

```
UE_API FConnectStarter::FConnectStarter()
```

[Разбор связанной реализации](symbols-0859.md#sym-858056)

<a id="sym-858116"></a>

## FConnectStarter::~FConnectStarter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 26 · prototype

```
UE_API FConnectStarter::~FConnectStarter()
```

[Разбор связанной реализации](symbols-0859.md#sym-858057)

<a id="sym-858117"></a>

## FConnectStarter::Connect

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 28 · prototype

```
UE_API void FConnectStarter::Connect(FConnectHandler InConnectHandler)
```

[Разбор связанной реализации](symbols-0859.md#sym-858058)

<a id="sym-858118"></a>

## FConnectStarter::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 29 · prototype

```
UE_API void FConnectStarter::Disconnect()
```

[Разбор связанной реализации](symbols-0859.md#sym-858059)

<a id="sym-858119"></a>

## FConnectStarter::SetDisconnectHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 30 · prototype

```
UE_API void FConnectStarter::SetDisconnectHandler(FDisconnectHandler InHandler)
```

[Разбор связанной реализации](symbols-0859.md#sym-858060)

<a id="sym-858120"></a>

## FConnectStarter::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 32 · prototype

```
UE_API bool FConnectStarter::IsConnected() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858061)

<a id="sym-858121"></a>

## FConnectStarter::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 36 · prototype

```
UE_API void FConnectStarter::Initialize(FMessageEndpointBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0859.md#sym-858062)

<a id="sym-858122"></a>

## FConnectStarter::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 43 · prototype

```
FConnectStarter::DECLARE_DELEGATE_OneParam(FPingCallback,const FPongMessage & InResponse)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FPingCallback,const FPongMessage & InResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-858123"></a>

## FConnectStarter::SendPingRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 44 · prototype

```
UE_API FGuid FConnectStarter::SendPingRequest(FPingCallback InCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858063)

<a id="sym-858124"></a>

## FConnectStarter::HandleConnectResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 46 · prototype

```
UE_API void FConnectStarter::HandleConnectResponse(const FConnectResponse & InResponse,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858064)

<a id="sym-858125"></a>

## FConnectStarter::HandlePingResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 47 · prototype

```
UE_API void FConnectStarter::HandlePingResponse(const FPongMessage & InResponse,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858065)

<a id="sym-858126"></a>

## FConnectStarter::AddContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 48 · prototype

```
UE_API void FConnectStarter::AddContext(FGuid InGuid,FConnectHandler InHandler)
```

[Разбор связанной реализации](symbols-0859.md#sym-858066)

<a id="sym-858127"></a>

## FConnectStarter::OnKeepAliveInterval

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/ConnectStarter.h, строка 50 · prototype

```
UE_API void FConnectStarter::OnKeepAliveInterval()
```

[Разбор связанной реализации](symbols-0859.md#sym-858067)

<a id="sym-858128"></a>

## FUploadStateHandler::DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 18 · prototype

```
FUploadStateHandler::DECLARE_DELEGATE_ThreeParams(FUploadStateCallback,const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,double InProgress)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FUploadStateCallback,const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,double InProgress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-858129"></a>

## FUploadStateHandler::DECLARE_DELEGATE_FourParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 19 · prototype

```
FUploadStateHandler::DECLARE_DELEGATE_FourParams(FUploadFinishedCallback,const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,FString InMessage,int32 InCode)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FUploadFinishedCallback,const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,FString InMessage,int32 InCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-858130"></a>

## FUploadStateHandler::FUploadStateHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 21 · prototype

```
UE_API FUploadStateHandler::FUploadStateHandler()
```

[Разбор связанной реализации](symbols-0859.md#sym-858070)

<a id="sym-858131"></a>

## FUploadStateHandler::SetUploadCallbacks

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 23 · prototype

```
UE_API void FUploadStateHandler::SetUploadCallbacks(FUploadStateCallback InStateCallback,FUploadFinishedCallback InFinishedCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858071)

<a id="sym-858132"></a>

## FUploadStateHandler::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 28 · prototype

```
UE_API void FUploadStateHandler::Initialize(FMessageEndpointBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0859.md#sym-858072)

<a id="sym-858133"></a>

## FUploadStateHandler::HandleUploadStateMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 31 · prototype

```
UE_API void FUploadStateHandler::HandleUploadStateMessage(const FUploadState & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858073)

<a id="sym-858134"></a>

## FUploadStateHandler::HandleUploadFinishedMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateHandler.h, строка 32 · prototype

```
UE_API void FUploadStateHandler::HandleUploadFinishedMessage(const FUploadFinished & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858074)

<a id="sym-858135"></a>

## FUploadStateSender::FUploadStateSender

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateSender.h, строка 18 · prototype

```
UE_API FUploadStateSender::FUploadStateSender()
```

[Разбор связанной реализации](symbols-0859.md#sym-858075)

<a id="sym-858136"></a>

## FUploadStateSender::SendUploadStateMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateSender.h, строка 20 · prototype

```
UE_API void FUploadStateSender::SendUploadStateMessage(const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,double InProgress)
```

[Разбор связанной реализации](symbols-0859.md#sym-858076)

<a id="sym-858137"></a>

## FUploadStateSender::SendUploadDoneMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateSender.h, строка 21 · prototype

```
UE_API void FUploadStateSender::SendUploadDoneMessage(const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,FString InMessage,int32 InCode)
```

[Разбор связанной реализации](symbols-0859.md#sym-858077)

<a id="sym-858138"></a>

## FUploadStateSender::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateSender.h, строка 25 · prototype

```
UE_API void FUploadStateSender::Initialize(FMessageEndpointBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0859.md#sym-858078)

<a id="sym-858139"></a>

## FUploadStateSender::ConvertStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Features/UploadStateSender.h, строка 29 · prototype

```
UE_API EStatus FUploadStateSender::ConvertStatus(int32 InCode)
```

[Разбор связанной реализации](symbols-0859.md#sym-858079)

<a id="sym-858140"></a>

## FFeatureBase::~FFeatureBase

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 22 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FFeatureBase::~FFeatureBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858141"></a>

## FFeatureBase::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 25 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FFeatureBase::Initialize(FMessageEndpointBuilder & InBuilder)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-858142"></a>

## FFeatureBase::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 28 · prototype

```
void FFeatureBase::SendMessage(MessageType * InMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858146)

<a id="sym-858143"></a>

## FFeatureBase::SetEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 30 · prototype

```
UE_API void FFeatureBase::SetEndpoint(TSharedPtr<FMessageEndpoint> InEndpoint)
```

[Разбор связанной реализации](symbols-0859.md#sym-858080)

<a id="sym-858144"></a>

## FFeatureBase::SetAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 31 · prototype

```
UE_API void FFeatureBase::SetAddress(const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0859.md#sym-858081)

<a id="sym-858145"></a>

## FFeatureBase::GetAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 32 · prototype

```
UE_API FMessageAddress FFeatureBase::GetAddress() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858082)

<a id="sym-858146"></a>

## FFeatureBase::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 47 · function

```
void FFeatureBase::SendMessage(MessageType * InMessage)
```

AST с фрагментами · строки 47–73

```
49 Если (!ensureMsgf(InMessage, TEXT("SendMessage() requires a valid message (it was nullptr)")))
51   Завершает вызов без значения
54 Объявляет — FScopeLock ScopeLock(&CriticalSection);
55 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FMessageEndpoint> MessageEndpoint = Endpoint;
57 Объявляет — FMessageAddress MessageAddress = Address;
58 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // We don't hold the lock during Send(), just in case the caller has bound a message handler which calls back into // the public API of this class. ScopeLock.Unlock();
64 Если (ensureMsgf(MessageEndpoint, TEXT("A valid endpoint must be set before calling SendMessage")))
66   Вызывает MessageEndpoint->Send(InMessage, MessageAddress)
68 Иначе
71   Вызывает FMemory::Free(InMessage)
```

<a id="sym-858147"></a>

## FMessenger::FMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 83 · function

```
FMessenger::FMessenger()
```

AST · строки 83–93

```
84 Инициализирует — : Builder(*Name)
86 Вызывает Builder.ReceivingOnAnyThread()
88 Операция — (Features::Initialize(Builder), ...)
90 Записывает в Endpoint значение Builder.Build()
92 Операция — (Features::SetEndpoint(Endpoint), ...)
```

<a id="sym-858148"></a>

## FMessenger::~FMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 95 · function

```
FMessenger::~FMessenger()
```

Передаёт управление FMessageEndpoint::SafeRelease с аргументами Endpoint. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает FMessageEndpoint::SafeRelease(Endpoint)
```

<a id="sym-858149"></a>

## FMessenger::SetAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 100 · function

```
void FMessenger::SetAddress(FMessageAddress InAddress)
```

AST · строки 100–105

```
102 Записывает в Address значение MoveTemp(InAddress)
104 Операция — (Features::SetAddress(Address), ...)
```

<a id="sym-858150"></a>

## FMessenger::GetAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 107 · function

```
FMessageAddress FMessenger::GetAddress() const
```

AST · строки 107–110

```
109 Возвращает Address
```

<a id="sym-858151"></a>

## FMessenger::GetOwnAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 112 · function

```
FMessageAddress FMessenger::GetOwnAddress() const
```

Возвращает результат Endpoint->GetAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Endpoint->GetAddress()
```

<a id="sym-858152"></a>

## FMessenger::SendDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/Messenger.h, строка 117 · function

```
void FMessenger::SendDiscoveryResponse(FDiscoveryResponse * InResponse,FMessageAddress InReceiver)
```

Передаёт управление Endpoint->Send с аргументами InResponse, InReceiver. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Endpoint->Send(InResponse, InReceiver)
```

<a id="sym-858153"></a>

## FUploadError::FUploadError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 22 · prototype

```
UE_API FUploadError::FUploadError(FText InMessage,int32 InCode=0)
```

[Разбор связанной реализации](symbols-0859.md#sym-858083)

<a id="sym-858154"></a>

## FUploadError::GetText

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 24 · prototype

```
UE_API const FText & FUploadError::GetText() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858084)

<a id="sym-858155"></a>

## FUploadError::GetCode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 25 · prototype

```
UE_API int32 FUploadError::GetCode() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858085)

<a id="sym-858156"></a>

## FUploadDataMessage::SerializeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 64 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::SerializeHeader(FUploadDataHeader InHeader,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0859.md#sym-858086)

<a id="sym-858157"></a>

## FUploadDataMessage::SerializeFileHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 65 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::SerializeFileHeader(FUploadFileDataHeader InFileHeader,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0859.md#sym-858087)

<a id="sym-858158"></a>

## FUploadDataMessage::SerializeData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 66 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::SerializeData(TArray<uint8> InData,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0859.md#sym-858088)

<a id="sym-858159"></a>

## FUploadDataMessage::SerializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 67 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::SerializeHash(TStaticArray<uint8,HashSize> InHash,UE::CaptureManager::ITcpSocketWriter & InWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-858160"></a>

## FUploadDataMessage::DeserializeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 69 · prototype

```
UE_API FUploadResult<FUploadDataHeader> FUploadDataMessage::DeserializeHeader(UE::CaptureManager::ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0859.md#sym-858090)

<a id="sym-858161"></a>

## FUploadDataMessage::DeserializeFileHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 70 · prototype

```
UE_API FUploadResult<FUploadFileDataHeader> FUploadDataMessage::DeserializeFileHeader(UE::CaptureManager::ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0859.md#sym-858091)

<a id="sym-858162"></a>

## FUploadDataMessage::DeserializeData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 71 · prototype

```
UE_API FUploadResult<TArray<uint8>> FUploadDataMessage::DeserializeData(uint32 InSize,UE::CaptureManager::ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0859.md#sym-858099)

<a id="sym-858163"></a>

## FUploadDataMessage::DeserializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 72 · prototype

```
UE_API FUploadResult<TStaticArray<uint8,HashSize>> FUploadDataMessage::DeserializeHash(UE::CaptureManager::ITcpSocketReader & InReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-858164"></a>

## FUploadDataMessage::DeserializeStartHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 76 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeStartHeader(UE::CaptureManager::ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0859.md#sym-858092)

<a id="sym-858165"></a>

## FUploadDataMessage::DeserializeGuid

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 77 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeGuid(UE::CaptureManager::ITcpSocketReader & InReader,FGuid & OutFGuid)
```

[Разбор связанной реализации](symbols-0859.md#sym-858093)

<a id="sym-858166"></a>

## FUploadDataMessage::DeserializeTakeNumber

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 78 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeTakeNumber(UE::CaptureManager::ITcpSocketReader & InReader,uint32 & OutTakeNumber)
```

[Разбор связанной реализации](symbols-0859.md#sym-858094)

<a id="sym-858167"></a>

## FUploadDataMessage::DeserializeString

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 79 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeString(UE::CaptureManager::ITcpSocketReader & InReader,FString & OutTakeName)
```

[Разбор связанной реализации](symbols-0859.md#sym-858095)

<a id="sym-858168"></a>

## FUploadDataMessage::DeserializeTotalLength

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 80 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeTotalLength(UE::CaptureManager::ITcpSocketReader & InReader,uint64 & OutTotalLength)
```

[Разбор связанной реализации](symbols-0859.md#sym-858096)

<a id="sym-858169"></a>

## FUploadDataMessage::DeserializeFileName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 81 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeFileName(UE::CaptureManager::ITcpSocketReader & InReader,FString & OutFileName)
```

[Разбор связанной реализации](symbols-0859.md#sym-858097)

<a id="sym-858170"></a>

## FUploadDataMessage::DeserializeLength

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/Public/UploadDataMessage.h, строка 82 · prototype

```
UE_API FUploadVoidResult FUploadDataMessage::DeserializeLength(UE::CaptureManager::ITcpSocketReader & InReader,uint64 & OutLength)
```

[Разбор связанной реализации](symbols-0859.md#sym-858098)

<a id="sym-858171"></a>

## FDeviceIpAddressCustomization::FDeviceIpAddressCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 9 · function

```
FDeviceIpAddressCustomization::FDeviceIpAddressCustomization()
```

AST · строки 9–12

```
10 Инициализирует — : IpAddressRange(TRange<int32>::Inclusive(0, 255))
11 Пустое тело функции.
```

<a id="sym-858172"></a>

## FDeviceIpAddressCustomization::CustomizeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 14 · function

```
void FDeviceIpAddressCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-858173"></a>

## FDeviceIpAddressCustomization::CustomizeChildren

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 18 · function

```
void FDeviceIpAddressCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–39

```
20 Записывает в DeviceIpAddressProperty значение PropertyHandle
22 Операция — ChildBuilder.AddProperty(PropertyHandle) .CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FDeviceIpAddressCustomization::OnGetDeviceIpAddress) .OnVerifyTextChanged(this, &FDeviceIpAddressCustomization::OnDeviceIpAddressVerify) .OnTextCommitted(this, &FDeviceIpAddressCustomization::OnDeviceIpAddressCommited) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsReadOnly(this, &FDeviceIpAddressCustomization::IsReadOnly) ]
```

<a id="sym-858174"></a>

## FDeviceIpAddressCustomization::VerifyIpAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 41 · function

```
TOptional<FText> FDeviceIpAddressCustomization::VerifyIpAddress(const FString & InIpAddress,TRange<int32> InIpAddressRange)
```

AST · строки 41–77

```
43 Если (InIpAddress.IsEmpty())
45   Возвращает LOCTEXT("DeviceIpAddress_Empty", "Device Ip Address must not be empty")
48 Объявляет — constexpr uint16 IPv4AddressMaxSize = 15;
49 Если (InIpAddress.Len() > IPv4AddressMaxSize)
51   Возвращает LOCTEXT("DeviceIpAddress_InvalidSize", "Device Ip Address contains too many characters")
54 Объявляет — TArray<FString> Components;
55 Вызывает InIpAddress.ParseIntoArray(Components, TEXT("."), false)
57 Если (Components.Num() != 4)
59   Возвращает LOCTEXT("DeviceIpAddress_InvalidFormat", "Invalid format for Device Ip Address")
62 Перебор — for (const FString& Component : Components)
64   Если (!Component.IsNumeric())
66     Возвращает LOCTEXT("DeviceIpAddress_Numeric", "Device Ip Address must only contain numbers")
69   Объявляет — const int32 ComponentNum = FCString::Atoi(*Component);
70   Если (!InIpAddressRange.Contains(ComponentNum))
72     Возвращает LOCTEXT("DeviceIpAddress_Numeric_NumbersInRange", "Device Ip Address must only contain numbers in range [0-255]")
76 Возвращает {}
```

<a id="sym-858175"></a>

## FDeviceIpAddressCustomization::OnGetDeviceIpAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 79 · function

```
FText FDeviceIpAddressCustomization::OnGetDeviceIpAddress() const
```

AST · строки 79–91

```
81 Объявляет — TArray<void*> RawValue;
82 Вызывает DeviceIpAddressProperty->AccessRawData(RawValue)
84 Если (RawValue.Num())
86   Объявляет — const FDeviceIpAddress* DeviceAddress = static_cast<const FDeviceIpAddress*>(RawValue[0]);
87   Возвращает FText::FromString(DeviceAddress->IpAddressString)
90 Возвращает FText::GetEmpty()
```

<a id="sym-858176"></a>

## FDeviceIpAddressCustomization::OnDeviceIpAddressVerify

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 93 · function

```
bool FDeviceIpAddressCustomization::OnDeviceIpAddressVerify(const FText & InText,FText & OutErrorText)
```

AST · строки 93–106

```
95 Объявляет — FString Value = InText.ToString();
97 Объявляет — TOptional<FText> MaybeError = VerifyIpAddress(InText.ToString(), IpAddressRange);
99 Если (MaybeError.IsSet())
101   Записывает в OutErrorText значение MaybeError.GetValue()
102   Возвращает false
105 Возвращает true
```

<a id="sym-858177"></a>

## FDeviceIpAddressCustomization::OnDeviceIpAddressCommited

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 108 · function

```
void FDeviceIpAddressCustomization::OnDeviceIpAddressCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 108–129

```
110 Объявляет — TArray<void*> RawValue;
111 Вызывает DeviceIpAddressProperty->AccessRawData(RawValue)
113 Объявляет — FString Value = InText.ToString();
115 Если (RawValue.Num())
117   Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("DeviceIpAddress_SetProperty", "Edit {0}"), DeviceIpAddressProperty->GetPropertyDisplayName()))
119   Вызывает DeviceIpAddressProperty->NotifyPreChange()
121   Объявляет — FDeviceIpAddress* DeviceIpAddress = static_cast<FDeviceIpAddress*>(RawValue[0]);
122   Записывает в DeviceIpAddress->IpAddressString значение MoveTemp(Value)
124   Вызывает DeviceIpAddressProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
125   Вызывает DeviceIpAddressProperty->NotifyFinishedChangingProperties()
127   Вызывает GEditor->EndTransaction()
```

<a id="sym-858178"></a>

## FDeviceIpAddressCustomization::IsReadOnly

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/DeviceIpAddressCustomization.cpp, строка 131 · function

```
bool FDeviceIpAddressCustomization::IsReadOnly() const
```

AST · строки 131–134

```
133 Возвращает !DeviceIpAddressProperty->IsEditable()
```

<a id="sym-858179"></a>

## FToggleConnectActionCustomization::CustomizeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 20 · function

```
void FToggleConnectActionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 20–67

```
24 Записывает в PropertyHandle значение InPropertyHandle
26 Записывает в Device значение GetDevice()
28 Если (ensure(Device))
30   Объявляет — UConnectionDelegate* ConnectionDelegate = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionDelegate(Device);
31   Вызывает ConnectionDelegate->ConnectionChanged.AddSP(this, &FToggleConnectActionCustomization::OnConnectionStatusChanged)
34 Вызывает PropertyHandle->MarkResetToDefaultCustomized()
35 Вызывает PropertyHandle->MarkHiddenByCustomization()
37 Операция — InHeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget(LOCTEXT("ConnectToggleActionName", "Connect/Disconnect")) ] .ValueContent() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(this, &FToggleConnectActionCustomization::GetButtonName) .OnClicked(this, &FToggleConnectActionCustomization::OnConnectButtonToggled) .IsEnabled(this, &FToggleConnectActionCustomization::IsConnectButtonEnabled) ] .ResetToDefaultContent() [ SNew(SButton) .IsFocusable(false) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .Visibility(this, &FToggleConnectActionCustomization::GetStopActionVisibility) .OnClicked(this, &FToggleConnectActionCustomization::OnStopActionClicked) .ToolTipText(this, &FToggleConnectActionCustomization::GetStopActionTooltip) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericStop")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-858180"></a>

## FToggleConnectActionCustomization::CustomizeChildren

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 69 · function

```
void FToggleConnectActionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 69–73

```
72 Пустое тело функции.
```

<a id="sym-858181"></a>

## FToggleConnectActionCustomization::OnConnectionStatusChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 75 · function

```
void FToggleConnectActionCustomization::OnConnectionStatusChanged(ELiveLinkDeviceConnectionStatus InStatus)
```

AST · строки 75–81

```
77 Если (InStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
79   Записывает в bIsDisconnecting значение false
```

<a id="sym-858182"></a>

## FToggleConnectActionCustomization::GetButtonName

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 83 · function

```
FText FToggleConnectActionCustomization::GetButtonName() const
```

AST · строки 83–107

```
85 Объявляет — ELiveLinkDeviceConnectionStatus Status = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionStatus(Device);
87 Если (Status == ELiveLinkDeviceConnectionStatus::Connecting)
89   Возвращает LOCTEXT("ConnectingState", "Connecting")
91 Иначе
91   Если (bIsDisconnecting || Status == ELiveLinkDeviceConnectionStatus::Disconnecting)
93     Возвращает LOCTEXT("DisconnectingState", "Disconnecting")
95   Иначе
95     Если (Status == ELiveLinkDeviceConnectionStatus::Connected)
97       Возвращает LOCTEXT("ConnectedState", "Disconnect")
99     Иначе
99       Если (Status == ELiveLinkDeviceConnectionStatus::Disconnected)
101         Возвращает LOCTEXT("DisconnectedState", "Connect")
103       Иначе
105         Возвращает FText()
```

<a id="sym-858183"></a>

## FToggleConnectActionCustomization::OnConnectButtonToggled

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 109 · function

```
FReply FToggleConnectActionCustomization::OnConnectButtonToggled()
```

AST · строки 109–127

```
111 Объявляет — ELiveLinkDeviceConnectionStatus Status = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionStatus(Device);
112 Если (Status == ELiveLinkDeviceConnectionStatus::Disconnected)
114   Вызывает ILiveLinkDeviceCapability_Connection::Execute_Connect(Device)
116 Иначе
116   Если (Status == ELiveLinkDeviceConnectionStatus::Connected)
118     Записывает в bIsDisconnecting значение true
119     Вызывает ILiveLinkDeviceCapability_Connection::Execute_Disconnect(Device)
121   Иначе
123     Возвращает FReply::Unhandled()
126 Возвращает FReply::Handled()
```

<a id="sym-858184"></a>

## FToggleConnectActionCustomization::IsConnectButtonEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 129 · function

```
bool FToggleConnectActionCustomization::IsConnectButtonEnabled() const
```

AST · строки 129–145

```
131 Объявляет — ELiveLinkDeviceConnectionStatus Status = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionStatus(Device);
133 Если (Status == ELiveLinkDeviceConnectionStatus::Connecting || bIsDisconnecting || Status == ELiveLinkDeviceConnectionStatus::Disconnecting)
136   Возвращает false
139 Если (CastChecked<ULiveLinkFaceDevice>(Device)->GetSettings()->IpAddress.IpAddressString.IsEmpty())
141   Возвращает false
144 Возвращает true
```

<a id="sym-858185"></a>

## FToggleConnectActionCustomization::GetStopActionVisibility

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 147 · function

```
EVisibility FToggleConnectActionCustomization::GetStopActionVisibility() const
```

AST · строки 147–157

```
149 Объявляет — ELiveLinkDeviceConnectionStatus Status = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionStatus(Device);
151 Если (Status == ELiveLinkDeviceConnectionStatus::Connecting)
153   Возвращает EVisibility::Visible
156 Возвращает EVisibility::Hidden
```

<a id="sym-858186"></a>

## FToggleConnectActionCustomization::OnStopActionClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 159 · function

```
FReply FToggleConnectActionCustomization::OnStopActionClicked()
```

AST · строки 159–175

```
161 Объявляет — ELiveLinkDeviceConnectionStatus Status = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionStatus(Device);
163 Если (Status == ELiveLinkDeviceConnectionStatus::Connecting)
165   Записывает в bIsDisconnecting значение true
167   Вызывает ILiveLinkDeviceCapability_Connection::Execute_Disconnect(Device)
169   Записывает в bIsDisconnecting значение false
171   Возвращает FReply::Handled()
174 Возвращает FReply::Unhandled()
```

<a id="sym-858187"></a>

## FToggleConnectActionCustomization::GetStopActionTooltip

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 177 · function

```
FText FToggleConnectActionCustomization::GetStopActionTooltip() const
```

Возвращает результат LOCTEXT с аргументами "StopConnectActionTooltip", "Stop the connect procedure". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает LOCTEXT("StopConnectActionTooltip", "Stop the connect procedure")
```

<a id="sym-858188"></a>

## FToggleConnectActionCustomization::GetDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/Customizations/ToggleConnectActionCustomization.cpp, строка 182 · function

```
TObjectPtr<ULiveLinkDevice> FToggleConnectActionCustomization::GetDevice() const
```

AST · строки 182–208

```
184 Объявляет — TArray<void*> RawValue;
185 Вызывает PropertyHandle->AccessRawData(RawValue)
187 Если (RawValue.IsEmpty())
189   Возвращает nullptr
192 Объявляет — const FToggleConnectAction* ConnectAction = static_cast<const FToggleConnectAction*>(RawValue[0]);
194 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
195 Объявляет — const TObjectPtr<ULiveLinkDevice>* MaybeDevice = Subsystem->GetDeviceMap().Find(ConnectAction->DeviceGuid);
197 Если (!MaybeDevice)
199   Возвращает nullptr
202 Если (!(*MaybeDevice)->Implements<ULiveLinkDeviceCapability_Connection>())
204   Возвращает nullptr
207 Возвращает *MaybeDevice
```

<a id="sym-858189"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkFaceDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858190"></a>

## ULiveLinkFaceDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 23 · function

```
const ULiveLinkFaceDeviceSettings * ULiveLinkFaceDevice::GetSettings() const
```

AST · строки 23–26

```
25 Возвращает GetDeviceSettings<ULiveLinkFaceDeviceSettings>()
```

<a id="sym-858191"></a>

## ULiveLinkFaceDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 28 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkFaceDevice::GetSettingsClass() const
```

Возвращает результат ULiveLinkFaceDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает ULiveLinkFaceDeviceSettings::StaticClass()
```

<a id="sym-858192"></a>

## ULiveLinkFaceDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 33 · function

```
EDeviceHealth ULiveLinkFaceDevice::GetDeviceHealth() const
```

AST · строки 33–47

```
35 Объявляет — const ULiveLinkFaceDeviceSettings* DeviceSettings = GetSettings();
36 Если (DeviceSettings->IpAddress.IpAddressString.IsEmpty())
38   Возвращает EDeviceHealth::Info
41 Если (!Device || !Device->IsConnected())
43   Возвращает EDeviceHealth::Warning
46 Возвращает EDeviceHealth::Good
```

<a id="sym-858193"></a>

## ULiveLinkFaceDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 49 · function

```
FText ULiveLinkFaceDevice::GetHealthText() const
```

AST · строки 49–63

```
51 Объявляет — const ULiveLinkFaceDeviceSettings* DeviceSettings = GetSettings();
52 Если (DeviceSettings->IpAddress.IpAddressString.IsEmpty())
54   Возвращает NSLOCTEXT("LiveLinkFaceDevice", "HealthText_NoAddress", "IP address not set")
57 Если (!Device || !Device->IsConnected())
59   Возвращает NSLOCTEXT("LiveLinkFaceDevice", "HealthText_NotConnected", "Not connected")
62 Возвращает FText::GetEmpty()
```

<a id="sym-858194"></a>

## ULiveLinkFaceDevice::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 65 · function

```
void ULiveLinkFaceDevice::OnDeviceAdded()
```

AST · строки 65–70

```
67 Записывает в GetDeviceSettings<ULiveLinkFaceDeviceSettings>()->ConnectAction.DeviceGuid значение GetDeviceId()
69 Вызывает Super::OnDeviceAdded()
```

<a id="sym-858195"></a>

## ULiveLinkFaceDevice::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 72 · function

```
void ULiveLinkFaceDevice::OnDeviceRemoved()
```

AST · строки 72–82

```
74 Если (Device)
76   Вызывает Device->CancelAllExports()
79 Вызывает ILiveLinkDeviceCapability_Connection::Execute_Disconnect(this)
81 Вызывает Super::OnDeviceRemoved()
```

<a id="sym-858196"></a>

## ULiveLinkFaceDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 84 · function

```
void ULiveLinkFaceDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 84–92

```
86 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDeviceSettings, DisplayName))
88   Вызывает SetMediaSourceName(GetDisplayName().ToString())
91 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
```

<a id="sym-858197"></a>

## ULiveLinkFaceDevice::OnSaveDeviceCapabilityData

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 94 · function

```
TMap<TSubclassOf<ULiveLinkDeviceCapability>,TObjectPtr<UObject>> ULiveLinkFaceDevice::OnSaveDeviceCapabilityData() const
```

AST · строки 94–104

```
96 Объявляет — TMap<TSubclassOf<ULiveLinkDeviceCapability>, TObjectPtr<UObject>> CapabilityData;
98 Если (TObjectPtr<URtspMediaSource> MediaSource = Cast<URtspMediaSource>(GetMediaSource_Implementation()))
100   Вызывает CapabilityData.Add(ULiveLinkDeviceCapability_Streaming::StaticClass(), MediaSource)
103 Возвращает CapabilityData
```

<a id="sym-858198"></a>

## ULiveLinkFaceDevice::OnLoadDeviceCapabilityData

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 106 · function

```
void ULiveLinkFaceDevice::OnLoadDeviceCapabilityData(TMap<TSubclassOf<ULiveLinkDeviceCapability>,TObjectPtr<UObject>> InCapabilityDataMap)
```

AST · строки 106–120

```
108 Перебор — for (const TPair<TSubclassOf<ULiveLinkDeviceCapability>, TObjectPtr<UObject>>& CapabilityData : InCapabilityDataMap)
110   Если (CapabilityData.Key == ULiveLinkDeviceCapability_Streaming::StaticClass())
112     Если (TObjectPtr<URtspMediaSource> MediaSource = Cast<URtspMediaSource>(CapabilityData.Value))
114       Вызывает SetMediaSource(MediaSource)
115       Вызывает SetMediaSourceName(GetDisplayName().ToString())
116       Вызывает StartStreaming_Implementation()
```

<a id="sym-858199"></a>

## ULiveLinkFaceDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 122 · function

```
FString ULiveLinkFaceDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

AST · строки 122–131

```
124 Объявляет — FScopeLock Lock(&DownloadedTakesMutex);
125 Если (const FString* DownloadedTake = DownloadedTakes.Find(InTakeId))
127   Возвращает *DownloadedTake
130 Возвращает FString()
```

<a id="sym-858200"></a>

## ULiveLinkFaceDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 133 · function

```
void ULiveLinkFaceDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 133–163

```
135 Объявляет — using namespace UE::CaptureManager;
137 Вызывает RemoveAllTakes()
139 Если (!Device)
141   Завершает вызов без значения
144 Объявляет — TProtocolResult<TArray<FGetTakeMetadataResponse::FTakeObject>> TakesResult = Device->FetchTakeList();
146 Если (TakesResult.HasError())
148   Завершает вызов без значения
151 Объявляет — TMap<FString, FTakeId> NameToIdMap;
153 Перебор — for (const FGetTakeMetadataResponse::FTakeObject& Take : TakesResult.StealValue())
155   Объявляет — FTakeId TakeId = AddTake(ParseTakeMetadata(Take));
156   Вызывает Device->AddTakeMetadata(TakeId, Take)
157   Вызывает NameToIdMap.Add(Take.Name, TakeId)
160 Вызывает FetchPreIngestFiles(MoveTemp(NameToIdMap))
162 Вызывает ExecuteUpdateTakeListCallback(InCallback, Execute_GetTakeIdentifiers(this))
```

<a id="sym-858201"></a>

## ULiveLinkFaceDevice::RunDownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 165 · function

```
void ULiveLinkFaceDevice::RunDownloadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 165–189

```
167 Объявляет — using namespace UE::CaptureManager;
169 Объявляет — FTakeId TakeId = InProcessHandle->GetTakeId();
171 Объявляет — const FGetTakeMetadataResponse::FTakeObject& Take = Device->GetTake(TakeId);
173 Объявляет — uint64 TotalSize = 0;
174 Перебор — for (const FGetTakeMetadataResponse::FFileObject& File : Take.Files)
176   Обновляет TotalSize операцией += с File.Length
179 Объявляет — FString DownloadedStorage = InIngestOptions->DownloadDirectory;
181 Объявляет — TStrongObjectPtr<const UIngestCapability_Options> IngestOptions(InIngestOptions);
182 Объявляет — TStrongObjectPtr<const UIngestCapability_ProcessHandle> ProcessHandle(InProcessHandle);
184 Объявляет — TUniquePtr<FCPSFileStream> CPSStream = MakeUnique<FCPSFileStream>(MoveTemp(DownloadedStorage), TotalSize);
185 Вызывает CPSStream->SetExportFinished(FCPSFileStream::FExportFinished::CreateUObject(this, &ULiveLinkFaceDevice::OnExportFinished, Take.Name, ProcessHandle, IngestOptions))
186 Вызывает CPSStream->SetProgressHandler(FCPSFileStream::FReportProgress::CreateUObject(this, &ULiveLinkFaceDevice::OnExportProgressReport, ProcessHandle))
188 Вызывает Device->StartExport(TakeId, MoveTemp(CPSStream))
```

<a id="sym-858202"></a>

## ULiveLinkFaceDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 191 · function

```
void ULiveLinkFaceDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 191–230

```
193 Объявляет — using namespace UE::CaptureManager;
195 Объявляет — static constexpr uint32 NumberOfTasks = 2;
197 Объявляет — TStrongObjectPtr<const UIngestCapability_ProcessHandle> ProcessHandle(InProcessHandle);
198 Объявляет — TStrongObjectPtr<const UIngestCapability_Options> IngestOptions(InIngestOptions);
200 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress> (NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = TWeakObjectPtr<ULiveLinkFaceDevice>(this), ProcessHandle](double InProgress) { TStrongObjectPtr<ULiveLinkFaceDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); }));
215 Объявляет — auto Task = [WeakThis = TWeakObjectPtr<ULiveLinkFaceDevice>(this), ProcessHandle, IngestOptions, TaskProgress = MoveTemp(TaskProgress)]() { TStrongObjectPtr<ULiveLinkFaceDevice> This = WeakThis.Pin(); if (!This.IsValid()) { UE_LOGF(LogLiveLinkFaceDevice, Warning, "Failed to ingest take, the device has been destroyed"); return; } This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), TaskProgress); This->RemoveDownloadedTakeData(ProcessHandle->GetTakeId()); };
229 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-858203"></a>

## ULiveLinkFaceDevice::RunConvertAndUploadTake::__anond439d1cd0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 202 · function

```
ULiveLinkFaceDevice::RunConvertAndUploadTake::__anond439d1cd0102(double InProgress)
```

Лямбда AST · строки 202–212

```
201 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkFaceDevice>(this), ProcessHandle]
203 Объявляет — TStrongObjectPtr<ULiveLinkFaceDevice> This = WeakThis.Pin();
205 Если (!This.IsValid())
208   Завершает вызов без значения
211 Вызывает This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress)
```

<a id="sym-858204"></a>

## ULiveLinkFaceDevice::RunConvertAndUploadTake::__anond439d1cd0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 216 · function

```
ULiveLinkFaceDevice::RunConvertAndUploadTake::__anond439d1cd0202()
```

Лямбда AST · строки 216–227

```
215 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkFaceDevice>(this), ProcessHandle, IngestOptions, TaskProgress = MoveTemp(TaskProgress)]
217 Объявляет — TStrongObjectPtr<ULiveLinkFaceDevice> This = WeakThis.Pin();
219 Если (!This.IsValid())
221   Вызывает UE_LOGF(LogLiveLinkFaceDevice, Warning, "Failed to ingest take, the device has been destroyed")
222   Завершает вызов без значения
225 Вызывает This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), TaskProgress)
226 Вызывает This->RemoveDownloadedTakeData(ProcessHandle->GetTakeId())
```

<a id="sym-858205"></a>

## ULiveLinkFaceDevice::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 232 · function

```
void ULiveLinkFaceDevice::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

AST · строки 232–244

```
234 Если (!Device)
236   Завершает вызов без значения
239 Объявляет — UE::CaptureManager::FTakeId TakeId = InProcessHandle->GetTakeId();
241 Вызывает Device->CancelExport(TakeId)
243 Вызывает Super::CancelIngest(TakeId)
```

<a id="sym-858206"></a>

## ULiveLinkFaceDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 246 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkFaceDevice::GetConnectionStatus_Implementation() const
```

AST · строки 246–263

```
248 Если (!Device)
250   Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
253 Если (bIsConnecting)
255   Возвращает ELiveLinkDeviceConnectionStatus::Connecting
257 Иначе
257   Если (Device->IsConnected())
259     Возвращает ELiveLinkDeviceConnectionStatus::Connected
262 Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-858207"></a>

## ULiveLinkFaceDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 265 · function

```
FString ULiveLinkFaceDevice::GetHardwareId_Implementation() const
```

AST · строки 265–268

```
267 Возвращает GetSettings()->IpAddress.IpAddressString
```

<a id="sym-858208"></a>

## ULiveLinkFaceDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 270 · function

```
bool ULiveLinkFaceDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–273

```
272 Возвращает false
```

<a id="sym-858209"></a>

## ULiveLinkFaceDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 275 · function

```
bool ULiveLinkFaceDevice::Connect_Implementation()
```

AST · строки 275–303

```
277 Объявляет — const ULiveLinkFaceDeviceSettings* DeviceSettings = GetSettings();
279 Объявляет — using namespace UE::CaptureManager;
281 Если (DeviceSettings->IpAddress.IpAddressString.IsEmpty())
283   Возвращает false
286 Записывает в Device значение FCPSDevice::MakeCPSDevice(DeviceSettings->IpAddress.IpAddressString, static_cast<uint16>(DeviceSettings->Port))
288 Вызывает Device->SubscribeToEvent(FConnectionStateChangedEvent::Name, FCaptureEventHandler( FCaptureEventHandler::Type::CreateUObject(this, &ULiveLinkFaceDevice::HandleConnectionChanged), EDelegateExecutionThread::AnyThread))
292 Вызывает Device->SubscribeToEvent(FCPSStateEvent::Name, FCaptureEventHandler( FCaptureEventHandler::Type::CreateUObject(this, &ULiveLinkFaceDevice::HandleCPSStateUpdate), EDelegateExecutionThread::AnyThread))
296 Вызывает Device->SubscribeToEvent(FCPSEvent::Name, FCaptureEventHandler( FCaptureEventHandler::Type::CreateUObject(this, &ULiveLinkFaceDevice::HandleCPSEvent), EDelegateExecutionThread::AnyThread))
300 Вызывает Device->InitiateConnect()
302 Возвращает true
```

<a id="sym-858210"></a>

## ULiveLinkFaceDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 305 · function

```
bool ULiveLinkFaceDevice::Disconnect_Implementation()
```

AST · строки 305–329

```
307 Объявляет — auto Task = [WeakThis = TWeakObjectPtr<ULiveLinkFaceDevice>(this)]() { TStrongObjectPtr<ULiveLinkFaceDevice> This = WeakThis.Pin(); if (!This.IsValid()) { UE_LOGF(LogLiveLinkFaceDevice, Warning, "Failed to disconnect, the device has been destroyed"); return; } if (This->Device) { This->Device->Stop(); This->Device->UnsubscribeAll(); This->bIsConnecting = false; This->Device = nullptr; } };
326 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal)
328 Возвращает true
```

<a id="sym-858211"></a>

## ULiveLinkFaceDevice::Disconnect_Implementation::__anond439d1cd0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 308 · function

```
ULiveLinkFaceDevice::Disconnect_Implementation::__anond439d1cd0302()
```

Лямбда AST · строки 308–324

```
307 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkFaceDevice>(this)]
309 Объявляет — TStrongObjectPtr<ULiveLinkFaceDevice> This = WeakThis.Pin();
311 Если (!This.IsValid())
313   Вызывает UE_LOGF(LogLiveLinkFaceDevice, Warning, "Failed to disconnect, the device has been destroyed")
314   Завершает вызов без значения
317 Если (This->Device)
319   Вызывает This->Device->Stop()
320   Вызывает This->Device->UnsubscribeAll()
321   Записывает в This->bIsConnecting значение false
322   Записывает в This->Device значение nullptr
```

<a id="sym-858212"></a>

## ULiveLinkFaceDevice::StartRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 331 · function

```
bool ULiveLinkFaceDevice::StartRecording_Implementation()
```

AST · строки 331–350

```
333 Если (!Device)
335   Возвращает false
338 Объявляет — using namespace UE::CaptureManager;
340 Объявляет — ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
341 Если (SessionInfo.GetSlateName().IsEmpty() || SessionInfo.GetTakeNumber() == -1)
343   Возвращает false
346 Объявляет — uint16 TakeNumber = static_cast<uint16>(SessionInfo.GetTakeNumber());
347 Объявляет — TProtocolResult<void> Result = Device->StartRecording(SessionInfo.GetSlateName(), TakeNumber);
349 Возвращает Result.HasValue()
```

<a id="sym-858213"></a>

## ULiveLinkFaceDevice::StopRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 352 · function

```
bool ULiveLinkFaceDevice::StopRecording_Implementation()
```

AST · строки 352–364

```
354 Если (!Device)
356   Возвращает false
359 Объявляет — using namespace UE::CaptureManager;
361 Объявляет — TProtocolResult<void> Result = Device->StopRecording();
363 Возвращает Result.HasValue()
```

<a id="sym-858214"></a>

## ULiveLinkFaceDevice::IsRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 366 · function

```
bool ULiveLinkFaceDevice::IsRecording_Implementation() const
```

AST · строки 366–369

```
368 Возвращает bIsRecording
```

<a id="sym-858215"></a>

## ULiveLinkFaceDevice::HandleConnectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 371 · function

```
void ULiveLinkFaceDevice::HandleConnectionChanged(TSharedPtr<const UE::CaptureManager::FCaptureEvent> InEvent)
```

AST · строки 371–425

```
373 Объявляет — using namespace UE::CaptureManager;
375 Объявляет — TSharedPtr<const FConnectionStateChangedEvent> Event = StaticCastSharedPtr<const FConnectionStateChangedEvent>(InEvent);
377 Если (Event->ConnectionState == FConnectionStateChangedEvent::EState::Connecting)
379   Записывает в bIsConnecting значение true
381 Иначе
381   Если (Event->ConnectionState == FConnectionStateChangedEvent::EState::Connected)
384     Если (!GetMediaSource_Implementation())
386       Объявляет — TObjectPtr<URtspMediaSource> RtspMediaSource = NewObject<URtspMediaSource>();
387       Записывает в RtspMediaSource->Host значение GetSettings()->IpAddress.IpAddressString
388       Записывает в RtspMediaSource->DecoderBufferSize значение 1
389       Записывает в RtspMediaSource->bProvideCpuBuffer значение true
391       Вызывает ConfigureMediaSource(RtspMediaSource)
393       Вызывает SetMediaSource(RtspMediaSource)
394       Вызывает SetMediaSourceName(GetDisplayName().ToString())
398     Вызывает StartStreaming_Implementation()
400     Записывает в bIsConnecting значение false
402   Иначе
402     Если (Event->ConnectionState == FConnectionStateChangedEvent::EState::Disconnected)
404       Вызывает StopStreaming_Implementation()
407 Объявляет — auto GetConnectionState = [](FConnectionStateChangedEvent::EState InConnectionState) -> ELiveLinkDeviceConnectionStatus { switch (InConnectionState) { case FConnectionStateChangedEvent::EState::Connecting: return ELiveLinkDeviceConnectionStatus::Connecting; case FConnectionStateChangedEvent::EState::Connected: return ELiveLinkDeviceConnectionStatus::Connected; case FConnectionStateChangedEvent::EState::Disconnected: case FConnectionStateChangedEvent::EState::Unknown: default: return ELiveLinkDeviceConnectionStatus::Disconnected; } };
422 Объявляет — ELiveLinkDeviceConnectionStatus ConnectionStatus = GetConnectionState(Event->ConnectionState);
424 Вызывает SetConnectionStatus(ConnectionStatus)
```

<a id="sym-858216"></a>

## ULiveLinkFaceDevice::HandleConnectionChanged::__anond439d1cd0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 408 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkFaceDevice::HandleConnectionChanged::__anond439d1cd0402(FConnectionStateChangedEvent::EState InConnectionState)
```

Лямбда AST · строки 408–420

```
407 Захват лямбды — []
409 Выбор ветви — switch (InConnectionState)
411   Ветка FConnectionStateChangedEvent::EState::Connecting
412     Возвращает ELiveLinkDeviceConnectionStatus::Connecting
413   Ветка FConnectionStateChangedEvent::EState::Connected
414     Возвращает ELiveLinkDeviceConnectionStatus::Connected
415   Ветка FConnectionStateChangedEvent::EState::Disconnected
416   Ветка FConnectionStateChangedEvent::EState::Unknown
417   Ветка default
418     Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-858217"></a>

## ULiveLinkFaceDevice::HandleCPSStateUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 427 · function

```
void ULiveLinkFaceDevice::HandleCPSStateUpdate(TSharedPtr<const UE::CaptureManager::FCaptureEvent> InEvent)
```

AST · строки 427–434

```
429 Объявляет — using namespace UE::CaptureManager;
431 Объявляет — TSharedPtr<const FCPSStateEvent> Event = StaticCastSharedPtr<const FCPSStateEvent>(InEvent);
433 Записывает в bIsRecording значение Event->GetStateResponse.IsRecording()
```

<a id="sym-858218"></a>

## ULiveLinkFaceDevice::HandleCPSEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 436 · function

```
void ULiveLinkFaceDevice::HandleCPSEvent(TSharedPtr<const UE::CaptureManager::FCaptureEvent> InEvent)
```

AST · строки 436–486

```
438 Объявляет — using namespace UE::CaptureManager;
440 Объявляет — TSharedPtr<const FCPSEvent> Event = StaticCastSharedPtr<const FCPSEvent>(InEvent);
442 Если (Event->UpdateMessage->GetAddressPath() == CPS::AddressPaths::GRecordingStatus)
444   Объявляет — TSharedPtr<FRecordingStatusUpdate> Update = StaticCastSharedPtr<FRecordingStatusUpdate>(Event->UpdateMessage);
445   Записывает в bIsRecording значение Update->IsRecording()
447 Иначе
447   Если (Event->UpdateMessage->GetAddressPath() == CPS::AddressPaths::GTakeAdded)
449     Объявляет — TSharedPtr<const FTakeAddedUpdate> TakeAddedUpdate = StaticCastSharedPtr<const FTakeAddedUpdate>(Event->UpdateMessage);
451     Объявляет — TProtocolResult<FGetTakeMetadataResponse::FTakeObject> FetchTakeResult = Device->FetchTake(TakeAddedUpdate->GetTakeName());
453     Если (FetchTakeResult.IsValid())
455       Объявляет — FGetTakeMetadataResponse::FTakeObject Take = FetchTakeResult.StealValue();
457       Объявляет — FString TakeName = Take.Name;
459       Объявляет — FTakeId TakeId = AddTake(ParseTakeMetadata(Take));
460       Вызывает Device->AddTakeMetadata(TakeId, MoveTemp(Take))
462       Вызывает PublishEvent<FIngestCapability_TakeAddedEvent>(TakeId)
464       Объявляет — TMap<FString, UE::CaptureManager::FTakeId> NameToIdMap;
465       Вызывает NameToIdMap.Add(TakeName, TakeId)
467       Вызывает FetchPreIngestFiles(MoveTemp(NameToIdMap))
470   Иначе
470     Если (Event->UpdateMessage->GetAddressPath() == CPS::AddressPaths::GTakeRemoved)
472       Объявляет — TSharedPtr<const FTakeRemovedUpdate> TakeRemoveUpdate = StaticCastSharedPtr<const FTakeRemovedUpdate>(Event->UpdateMessage);
474       Объявляет — FTakeId TakeId = Device->GetTakeId(TakeRemoveUpdate->GetTakeName());
476       Если (TakeId != INDEX_NONE)
478         Вызывает CancelIngest(TakeId)
480         Вызывает RemoveTake(TakeId)
481         Вызывает Device->RemoveTakeMetadata(TakeId)
483         Вызывает PublishEvent<FIngestCapability_TakeRemovedEvent>(TakeId)
```

<a id="sym-858219"></a>

## ULiveLinkFaceDevice::ParseTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 488 · function

```
FTakeMetadata ULiveLinkFaceDevice::ParseTakeMetadata(const UE::CaptureManager::FGetTakeMetadataResponse::FTakeObject & InTake)
```

AST · строки 488–508

```
490 Объявляет — FTakeMetadata TakeMetadata;
492 Записывает в TakeMetadata.Slate значение InTake.Slate
493 Записывает в TakeMetadata.TakeNumber значение InTake.TakeNumber
494 Объявляет — FDateTime DateTime = TakeMetadata.DateTime.Get(FDateTime());
495 Вызывает FDateTime::ParseIso8601(*InTake.DateTime, DateTime)
496 Записывает в TakeMetadata.DateTime значение DateTime
498 Объявляет — FTakeMetadata::FVideo Video;
499 Записывает в Video.FrameRate значение InTake.Video.FrameRate
500 Записывает в Video.FramesCount значение static_cast<uint32>(InTake.Video.Frames)
501 Записывает в Video.Format значение TEXT("mov")
502 Записывает в Video.FrameHeight значение InTake.Video.Height
503 Записывает в Video.FrameWidth значение InTake.Video.Width
505 Вызывает TakeMetadata.Video.Add(MoveTemp(Video))
507 Возвращает TakeMetadata
```

<a id="sym-858220"></a>

## ULiveLinkFaceDevice::OnExportProgressReport

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 510 · function

```
void ULiveLinkFaceDevice::OnExportProgressReport(float InProgress,TStrongObjectPtr<const UIngestCapability_ProcessHandle> InProcessHandle)
```

AST · строки 510–513

```
512 Вызывает ExecuteProcessProgressReporter(InProcessHandle.Get(), InProgress)
```

<a id="sym-858221"></a>

## ULiveLinkFaceDevice::OnExportFinished

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 515 · function

```
void ULiveLinkFaceDevice::OnExportFinished(UE::CaptureManager::TProtocolResult<void> InResult,FString InTakeName,TStrongObjectPtr<const UIngestCapability_ProcessHandle> InProcessHandle,TStrongObjectPtr<const UIngestCapability_Options> InIngestOptions)
```

AST · строки 515–564

```
520 Объявляет — using namespace UE::CaptureManager;
522 Объявляет — const FString DownloadedStorage = InIngestOptions->DownloadDirectory;
523 Объявляет — const FString DownloadedTake = FPaths::Combine(DownloadedStorage, InTakeName);
525 Если (InResult.HasValue())
527   Объявляет — FExtractionConfig ExtractionConfig;
528   Если (const UCaptureManagerSettings* CaptureManagerSettings = GetDefault<UCaptureManagerSettings>())
530     Если (CaptureManagerSettings->bEnableThirdPartyEncoder && !CaptureManagerSettings->ThirdPartyEncoder.FilePath.IsEmpty())
532       Записывает в ExtractionConfig.bUseFFprobe значение CaptureManagerSettings->bEnableThirdPartyEncoder
533       Записывает в ExtractionConfig.FFmpegPath значение CaptureManagerSettings->ThirdPartyEncoder.FilePath
537   Объявляет — TValueOrError<FTakeMetadata, ELiveLinkFaceExtractionError> ExtractResult = ExtractLiveLinkFaceMetadata(DownloadedTake, ExtractionConfig);
539   Если (ExtractResult.HasValue())
541     Объявляет — FTakeId TakeId = InProcessHandle->GetTakeId();
543     Объявляет — FScopeLock Lock(&DownloadedTakesMutex);
544     Вызывает DownloadedTakes.Add(TakeId, DownloadedTake)
545     Вызывает Lock.Unlock()
547     Вызывает UpdateTake(TakeId, ExtractResult.StealValue())
549     Вызывает ExecuteProcessFinishedReporter(InProcessHandle.Get(), MakeValue())
551   Иначе
553     Объявляет — TValueOrError<void, FIngestCapability_Error> Result = MakeError(FIngestCapability_Error::DownloaderError, TEXT("Failed to parse the take metadata"));
554     Вызывает ExecuteProcessFinishedReporter(InProcessHandle.Get(), MoveTemp(Result))
555     Вызывает IFileManager::Get().DeleteDirectory(*DownloadedTake, false, true)
558 Иначе
560   Объявляет — TValueOrError<void, FIngestCapability_Error> Result = MakeError(FIngestCapability_Error::DownloaderError, InResult.GetError().GetMessage());
561   Вызывает ExecuteProcessFinishedReporter(InProcessHandle.Get(), MoveTemp(Result))
562   Вызывает IFileManager::Get().DeleteDirectory(*DownloadedTake, false, true)
```

<a id="sym-858222"></a>

## ULiveLinkFaceDevice::FetchPreIngestFiles

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 567 · function

```
void ULiveLinkFaceDevice::FetchPreIngestFiles(TMap<FString,UE::CaptureManager::FTakeId> InNameToIdMap)
```

AST · строки 567–625

```
569 Объявляет — using namespace UE::CaptureManager;
571 Объявляет — FCPSDataStream::FFileExportFinished OnFileExportFinishedCallback = FCPSDataStream::FFileExportFinished::CreateLambda( [this, NameToIdMap = MoveTemp(InNameToIdMap)](TMap<FString, TMap<FString, TProtocolResult<FCPSDataStream::FData>>> InData) { for (const TPair<FString, TMap<FString, TProtocolResult<FCPSDataStream::FData>>>& TakePair : InData) { const FString& TakeName = TakePair.Key; for (const TPair<FString, TProtocolResult<FCPSDataStream::FData>>& FilePair : TakePair.Value) { const FString& FileName = FilePair.Key; TProtocolResult<FCPSDataStream::FData> Result = FilePair.Value; if (Result.HasError()) { continue; } if (const FTakeId* TakeId = NameToIdMap.Find(TakeName)) { TOptional<FTakeMetadata> TakeMetadataOpt = GetTakeMetadata(*TakeId); if (!TakeMetadataOpt.IsSet()) { return; } FTakeMetadata TakeMetadata = TakeMetadataOpt.GetValue(); FCPSDataStream::FData Data = Result.GetValue(); if (FileName == TEXT("thumbnail.jpg")) { TakeMetadata.Thumbnail = FTakeThumbnailData(MoveTemp(Data)); } else if (FileName == TEXT("video_metadata.json")) { FString DataString = FString(StringCast<UTF8CHAR>(reinterpret_cast<const char*>(Data.GetData()), Data.Num())); TArray<FText> ValidationFailures; TArray<FTakeMetadata::FVideo> ParsedVideoObject = LiveLinkMetadata::ParseOldLiveLinkVideoMetadataFromString(DataString, ValidationFailures); TakeMetadata.Video = ParsedVideoObject; } UpdateTake(*TakeId, MoveTemp(TakeMetadata)); PublishEvent<FIngestCapability_TakeUpdatedEvent>(*TakeId); } } } });
622 Объявляет — TUniquePtr<FCPSDataStream> DataStream = MakeUnique<FCPSDataStream>(MoveTemp(OnFileExportFinishedCallback));
624 Вызывает Device->FetchFiles(MoveTemp(DataStream), { TEXT("thumbnail.jpg"), TEXT("video_metadata.json") })
```

<a id="sym-858223"></a>

## ULiveLinkFaceDevice::FetchPreIngestFiles::__anond439d1cd0502

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 573 · function

```
ULiveLinkFaceDevice::FetchPreIngestFiles::__anond439d1cd0502(TMap<FString, TMap<FString, TProtocolResult<FCPSDataStream::FData>>> InData)
```

Лямбда AST · строки 573–620

```
572 Захват лямбды — [this, NameToIdMap = MoveTemp(InNameToIdMap)]
574 Перебор — for (const TPair<FString, TMap<FString, TProtocolResult<FCPSDataStream::FData>>>& TakePair : InData)
576   Объявляет — const FString& TakeName = TakePair.Key;
577   Перебор — for (const TPair<FString, TProtocolResult<FCPSDataStream::FData>>& FilePair : TakePair.Value)
579     Объявляет — const FString& FileName = FilePair.Key;
580     Объявляет — TProtocolResult<FCPSDataStream::FData> Result = FilePair.Value;
582     Если (Result.HasError())
584       Переходит к следующей итерации — continue;
587     Если (const FTakeId* TakeId = NameToIdMap.Find(TakeName))
589       Объявляет — TOptional<FTakeMetadata> TakeMetadataOpt = GetTakeMetadata(*TakeId);
590       Если (!TakeMetadataOpt.IsSet())
592         Завершает вызов без значения
595       Объявляет — FTakeMetadata TakeMetadata = TakeMetadataOpt.GetValue();
597       Объявляет — FCPSDataStream::FData Data = Result.GetValue();
599       Если (FileName == TEXT("thumbnail.jpg"))
601         Записывает в TakeMetadata.Thumbnail значение FTakeThumbnailData(MoveTemp(Data))
603       Иначе
603         Если (FileName == TEXT("video_metadata.json"))
606           Объявляет — FString DataString = FString(StringCast<UTF8CHAR>(reinterpret_cast<const char*>(Data.GetData()), Data.Num()));
608           Объявляет — TArray<FText> ValidationFailures;
609           Объявляет — TArray<FTakeMetadata::FVideo> ParsedVideoObject = LiveLinkMetadata::ParseOldLiveLinkVideoMetadataFromString(DataString, ValidationFailures);
611           Записывает в TakeMetadata.Video значение ParsedVideoObject
614       Вызывает UpdateTake(*TakeId, MoveTemp(TakeMetadata))
616       Вызывает PublishEvent<FIngestCapability_TakeUpdatedEvent>(*TakeId)
```

<a id="sym-858224"></a>

## ULiveLinkFaceDevice::RemoveDownloadedTakeData

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDevice.cpp, строка 627 · function

```
void ULiveLinkFaceDevice::RemoveDownloadedTakeData(const UE::CaptureManager::FTakeId InTakeId)
```

AST · строки 627–638

```
629 Объявляет — FScopeLock Lock(&DownloadedTakesMutex);
630 Объявляет — FString* DownloadedTake = DownloadedTakes.Find(InTakeId);
632 Если (!DownloadedTake)
634   Завершает вызов без значения
637 Вызывает IFileManager::Get().DeleteDirectory(**DownloadedTake, false, true)
```

<a id="sym-858225"></a>

## FCPSLiveLinkDeviceModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDeviceModule.cpp, строка 15 · function

```
void FCPSLiveLinkDeviceModule::StartupModule()
```

AST · строки 15–22

```
17 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
18 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FToggleConnectAction::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateRaw(this, &FCPSLiveLinkDeviceModule::GetToggleConnectCustomization))
20 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDeviceIpAddress::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateRaw(this, &FCPSLiveLinkDeviceModule::GetDeviceIpAddressCustomization))
```

<a id="sym-858226"></a>

## FCPSLiveLinkDeviceModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDeviceModule.cpp, строка 24 · function

```
void FCPSLiveLinkDeviceModule::ShutdownModule()
```

AST · строки 24–31

```
26 Если (UObjectInitialized())
28   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
29   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FToggleConnectAction::StaticStruct()->GetFName())
```

<a id="sym-858227"></a>

## FCPSLiveLinkDeviceModule::GetToggleConnectCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDeviceModule.cpp, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FCPSLiveLinkDeviceModule::GetToggleConnectCustomization()
```

AST · строки 35–38

```
37 Возвращает MakeShared<FToggleConnectActionCustomization>()
```

<a id="sym-858228"></a>

## FCPSLiveLinkDeviceModule::GetDeviceIpAddressCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDeviceModule.cpp, строка 40 · function

```
TSharedRef<IPropertyTypeCustomization> FCPSLiveLinkDeviceModule::GetDeviceIpAddressCustomization()
```

AST · строки 40–43

```
42 Возвращает MakeShared<FDeviceIpAddressCustomization>()
```

<a id="sym-858229"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Private/LiveLinkFaceDeviceModule.cpp, строка 46 · prototype

```
IMPLEMENT_MODULE(FCPSLiveLinkDeviceModule,CPSLiveLinkDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-858230"></a>

## FDeviceIpAddressCustomization::FDeviceIpAddressCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 23 · prototype

```
FDeviceIpAddressCustomization::FDeviceIpAddressCustomization()
```

[Разбор связанной реализации](symbols-0859.md#sym-858171)

<a id="sym-858231"></a>

## FDeviceIpAddressCustomization::CustomizeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 25 · prototype

```
void FDeviceIpAddressCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0859.md#sym-858172)

<a id="sym-858232"></a>

## FDeviceIpAddressCustomization::CustomizeChildren

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 26 · prototype

```
void FDeviceIpAddressCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0859.md#sym-858173)

<a id="sym-858233"></a>

## FDeviceIpAddressCustomization::VerifyIpAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 28 · prototype

```
TOptional<FText> FDeviceIpAddressCustomization::VerifyIpAddress(const FString & InIpAddress,TRange<int32> InIpAddressRange)
```

[Разбор связанной реализации](symbols-0859.md#sym-858174)

<a id="sym-858234"></a>

## FDeviceIpAddressCustomization::OnGetDeviceIpAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 31 · prototype

```
FText FDeviceIpAddressCustomization::OnGetDeviceIpAddress() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858175)

<a id="sym-858235"></a>

## FDeviceIpAddressCustomization::OnDeviceIpAddressVerify

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 32 · prototype

```
bool FDeviceIpAddressCustomization::OnDeviceIpAddressVerify(const FText & InText,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0859.md#sym-858176)

<a id="sym-858236"></a>

## FDeviceIpAddressCustomization::OnDeviceIpAddressCommited

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 33 · prototype

```
void FDeviceIpAddressCustomization::OnDeviceIpAddressCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0859.md#sym-858177)

<a id="sym-858237"></a>

## FDeviceIpAddressCustomization::IsReadOnly

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/DeviceIpAddressCustomization.h, строка 34 · prototype

```
bool FDeviceIpAddressCustomization::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858178)

<a id="sym-858238"></a>

## FToggleConnectActionCustomization::CustomizeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 26 · prototype

```
void FToggleConnectActionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0859.md#sym-858179)

<a id="sym-858239"></a>

## FToggleConnectActionCustomization::CustomizeChildren

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 29 · prototype

```
void FToggleConnectActionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0859.md#sym-858180)

<a id="sym-858240"></a>

## FToggleConnectActionCustomization::OnConnectionStatusChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 34 · prototype

```
void FToggleConnectActionCustomization::OnConnectionStatusChanged(ELiveLinkDeviceConnectionStatus InStatus)
```

[Разбор связанной реализации](symbols-0859.md#sym-858181)

<a id="sym-858241"></a>

## FToggleConnectActionCustomization::GetButtonName

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 36 · prototype

```
FText FToggleConnectActionCustomization::GetButtonName() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858182)

<a id="sym-858242"></a>

## FToggleConnectActionCustomization::OnConnectButtonToggled

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 37 · prototype

```
FReply FToggleConnectActionCustomization::OnConnectButtonToggled()
```

[Разбор связанной реализации](symbols-0859.md#sym-858183)

<a id="sym-858243"></a>

## FToggleConnectActionCustomization::IsConnectButtonEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 38 · prototype

```
bool FToggleConnectActionCustomization::IsConnectButtonEnabled() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858184)

<a id="sym-858244"></a>

## FToggleConnectActionCustomization::GetStopActionVisibility

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 40 · prototype

```
EVisibility FToggleConnectActionCustomization::GetStopActionVisibility() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858185)

<a id="sym-858245"></a>

## FToggleConnectActionCustomization::OnStopActionClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 41 · prototype

```
FReply FToggleConnectActionCustomization::OnStopActionClicked()
```

[Разбор связанной реализации](symbols-0859.md#sym-858186)

<a id="sym-858246"></a>

## FToggleConnectActionCustomization::GetStopActionTooltip

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 42 · prototype

```
FText FToggleConnectActionCustomization::GetStopActionTooltip() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858187)

<a id="sym-858247"></a>

## FToggleConnectActionCustomization::GetDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/Customizations/ToggleConnectActionCustomization.h, строка 44 · prototype

```
TObjectPtr<ULiveLinkDevice> FToggleConnectActionCustomization::GetDevice() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858188)

<a id="sym-858248"></a>

## ULiveLinkFaceDeviceSettings::ULiveLinkFaceDeviceSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 33 · function

```
ULiveLinkFaceDeviceSettings::ULiveLinkFaceDeviceSettings()
```

AST · строки 33–36

```
35 Записывает в DisplayName значение TEXT("Live Link Face")
```

<a id="sym-858249"></a>

## ULiveLinkFaceDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 59 · prototype

```
const ULiveLinkFaceDeviceSettings * ULiveLinkFaceDevice::GetSettings() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858190)

<a id="sym-858250"></a>

## ULiveLinkFaceDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 62 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkFaceDevice::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858191)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-858251"></a>

## ULiveLinkFaceDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 63 · prototype

```
EDeviceHealth ULiveLinkFaceDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858192)

<a id="sym-858252"></a>

## ULiveLinkFaceDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 64 · prototype

```
FText ULiveLinkFaceDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858193)

<a id="sym-858253"></a>

## ULiveLinkFaceDevice::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 66 · prototype

```
void ULiveLinkFaceDevice::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0859.md#sym-858194)

<a id="sym-858254"></a>

## ULiveLinkFaceDevice::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 67 · prototype

```
void ULiveLinkFaceDevice::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0859.md#sym-858195)

<a id="sym-858255"></a>

## ULiveLinkFaceDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 68 · prototype

```
void ULiveLinkFaceDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858196)

<a id="sym-858256"></a>

## ULiveLinkFaceDevice::OnSaveDeviceCapabilityData

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 70 · prototype

```
TMap<TSubclassOf<ULiveLinkDeviceCapability>,TObjectPtr<UObject>> ULiveLinkFaceDevice::OnSaveDeviceCapabilityData() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858197)

<a id="sym-858257"></a>

## ULiveLinkFaceDevice::OnLoadDeviceCapabilityData

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 71 · prototype

```
void ULiveLinkFaceDevice::OnLoadDeviceCapabilityData(TMap<TSubclassOf<ULiveLinkDeviceCapability>,TObjectPtr<UObject>> InCapabilityDataMap)
```

[Разбор связанной реализации](symbols-0859.md#sym-858198)

<a id="sym-858258"></a>

## ULiveLinkFaceDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 75 · prototype

```
FString ULiveLinkFaceDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858199)

<a id="sym-858259"></a>

## ULiveLinkFaceDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 78 · prototype

```
void ULiveLinkFaceDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858200)

Комментарий исходника

```
~ Begin ULiveLinkDeviceCapability_Ingest interface
```

<a id="sym-858260"></a>

## ULiveLinkFaceDevice::RunDownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 79 · prototype

```
void ULiveLinkFaceDevice::RunDownloadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0859.md#sym-858201)

<a id="sym-858261"></a>

## ULiveLinkFaceDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 80 · prototype

```
void ULiveLinkFaceDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0859.md#sym-858202)

<a id="sym-858262"></a>

## ULiveLinkFaceDevice::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 81 · prototype

```
void ULiveLinkFaceDevice::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

[Разбор связанной реализации](symbols-0859.md#sym-858205)

<a id="sym-858263"></a>

## ULiveLinkFaceDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 85 · prototype

```
ELiveLinkDeviceConnectionStatus ULiveLinkFaceDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858206)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-858264"></a>

## ULiveLinkFaceDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 86 · prototype

```
FString ULiveLinkFaceDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858207)

<a id="sym-858265"></a>

## ULiveLinkFaceDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 87 · prototype

```
bool ULiveLinkFaceDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0859.md#sym-858208)

<a id="sym-858266"></a>

## ULiveLinkFaceDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 90 · prototype

```
bool ULiveLinkFaceDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858209)

<a id="sym-858267"></a>

## ULiveLinkFaceDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 91 · prototype

```
bool ULiveLinkFaceDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858210)

<a id="sym-858268"></a>

## ULiveLinkFaceDevice::ConfigureMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 95 · function

```
void ULiveLinkFaceDevice::ConfigureMediaSource(URtspMediaSource * InMediaSource)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-858269"></a>

## ULiveLinkFaceDevice::StartRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 99 · prototype

```
bool ULiveLinkFaceDevice::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858212)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
```

<a id="sym-858270"></a>

## ULiveLinkFaceDevice::StopRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 100 · prototype

```
bool ULiveLinkFaceDevice::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858213)

<a id="sym-858271"></a>

## ULiveLinkFaceDevice::IsRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 101 · prototype

```
bool ULiveLinkFaceDevice::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858214)

<a id="sym-858272"></a>

## ULiveLinkFaceDevice::HandleConnectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 104 · prototype

```
void ULiveLinkFaceDevice::HandleConnectionChanged(TSharedPtr<const UE::CaptureManager::FCaptureEvent> InEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858215)

<a id="sym-858273"></a>

## ULiveLinkFaceDevice::HandleCPSStateUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 105 · prototype

```
void ULiveLinkFaceDevice::HandleCPSStateUpdate(TSharedPtr<const UE::CaptureManager::FCaptureEvent> InEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858217)

<a id="sym-858274"></a>

## ULiveLinkFaceDevice::HandleCPSEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 106 · prototype

```
void ULiveLinkFaceDevice::HandleCPSEvent(TSharedPtr<const UE::CaptureManager::FCaptureEvent> InEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858218)

<a id="sym-858275"></a>

## ULiveLinkFaceDevice::OnExportProgressReport

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 108 · prototype

```
void ULiveLinkFaceDevice::OnExportProgressReport(float InProgress,TStrongObjectPtr<const UIngestCapability_ProcessHandle> InProcessHandle)
```

[Разбор связанной реализации](symbols-0859.md#sym-858220)

<a id="sym-858276"></a>

## ULiveLinkFaceDevice::OnExportFinished

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 109 · prototype

```
void ULiveLinkFaceDevice::OnExportFinished(UE::CaptureManager::TProtocolResult<void> InResult,FString InTakeName,TStrongObjectPtr<const UIngestCapability_ProcessHandle> InProcessHandle,TStrongObjectPtr<const UIngestCapability_Options> InIngestOptions)
```

[Разбор связанной реализации](symbols-0859.md#sym-858221)

<a id="sym-858277"></a>

## ULiveLinkFaceDevice::ParseTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 114 · prototype

```
FTakeMetadata ULiveLinkFaceDevice::ParseTakeMetadata(const UE::CaptureManager::FGetTakeMetadataResponse::FTakeObject & InTake)
```

[Разбор связанной реализации](symbols-0859.md#sym-858219)

<a id="sym-858278"></a>

## ULiveLinkFaceDevice::FetchPreIngestFiles

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 116 · prototype

```
void ULiveLinkFaceDevice::FetchPreIngestFiles(TMap<FString,UE::CaptureManager::FTakeId> InNameToIdMap)
```

[Разбор связанной реализации](symbols-0859.md#sym-858222)

<a id="sym-858279"></a>

## ULiveLinkFaceDevice::RemoveDownloadedTakeData

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/Public/LiveLinkFaceDevice.h, строка 118 · prototype

```
void ULiveLinkFaceDevice::RemoveDownloadedTakeData(const UE::CaptureManager::FTakeId InTakeId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858224)

<a id="sym-858280"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMonoVideoIngestDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858281"></a>

## UMonoVideoIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 35 · function

```
const UMonoVideoIngestDeviceSettings * UMonoVideoIngestDevice::GetSettings() const
```

AST · строки 35–38

```
37 Возвращает GetDeviceSettings<UMonoVideoIngestDeviceSettings>()
```

<a id="sym-858282"></a>

## UMonoVideoIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 40 · function

```
TSubclassOf<ULiveLinkDeviceSettings> UMonoVideoIngestDevice::GetSettingsClass() const
```

Возвращает результат UMonoVideoIngestDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UMonoVideoIngestDeviceSettings::StaticClass()
```

<a id="sym-858283"></a>

## UMonoVideoIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 45 · function

```
EDeviceHealth UMonoVideoIngestDevice::GetDeviceHealth() const
```

AST · строки 45–48

```
47 Возвращает EDeviceHealth::Nominal
```

<a id="sym-858284"></a>

## UMonoVideoIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 50 · function

```
FText UMonoVideoIngestDevice::GetHealthText() const
```

Возвращает результат FText::FromString с аргументами "Nominal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FText::FromString("Nominal")
```

<a id="sym-858285"></a>

## UMonoVideoIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 55 · function

```
void UMonoVideoIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 55–76

```
57 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
59 Объявляет — const FName& PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
61 Если (GET_MEMBER_NAME_CHECKED(UMonoVideoIngestDeviceSettings, TakeDirectory) == PropertyName || GET_MEMBER_NAME_CHECKED(UMonoVideoIngestDeviceSettings, VideoDiscoveryExpression) == PropertyName)
64   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
66   Объявляет — FString Path = GetSettings()->TakeDirectory.Path;
67   Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
69     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
71   Иначе
73     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
```

<a id="sym-858286"></a>

## UMonoVideoIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 78 · function

```
FString UMonoVideoIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

AST · строки 78–86

```
80 Если (const FString* TakePath = FullTakePaths.Find(InTakeId))
82   Возвращает *TakePath
85 Возвращает FString()
```

<a id="sym-858287"></a>

## UMonoVideoIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 88 · function

```
void UMonoVideoIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 88–123

```
90 Объявляет — auto Task = [WeakThis = TWeakObjectPtr<UMonoVideoIngestDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]() { TStrongObjectPtr<UMonoVideoIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { UE_LOGF(LogMonoVideoIngestDevice, Warning, "Failed to ingest take, the device has been destroyed"); return; } static constexpr uint32 NumberOfTasks = 2; // Convert, Upload using namespace UE::CaptureManager; TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<UMonoVideoIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); })); This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress)); };
122 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-858288"></a>

## UMonoVideoIngestDevice::RunConvertAndUploadTake::__anondfe65b300102

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 93 · function

```
UMonoVideoIngestDevice::RunConvertAndUploadTake::__anondfe65b300102()
```

Лямбда AST · строки 93–120

```
90 Захват лямбды — [WeakThis = TWeakObjectPtr<UMonoVideoIngestDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]
94 Объявляет — TStrongObjectPtr<UMonoVideoIngestDevice> This = WeakThis.Pin();
96 Если (!This.IsValid())
98   Вызывает UE_LOGF(LogMonoVideoIngestDevice, Warning, "Failed to ingest take, the device has been destroyed")
99   Завершает вызов без значения
102 Объявляет — static constexpr uint32 NumberOfTasks = 2;
104 Объявляет — using namespace UE::CaptureManager;
105 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<UMonoVideoIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); }));
119 Вызывает This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress))
```

<a id="sym-858289"></a>

## UMonoVideoIngestDevice::RunConvertAndUploadTake::__anondfe65b300102::__anondfe65b300202

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 107 · function

```
UMonoVideoIngestDevice::RunConvertAndUploadTake::__anondfe65b300102::__anondfe65b300202(double InProgress)
```

Лямбда AST · строки 107–117

```
106 Захват лямбды — [WeakThis = WeakThis, ProcessHandle]
108 Объявляет — TStrongObjectPtr<UMonoVideoIngestDevice> This = WeakThis.Pin();
110 Если (!This.IsValid())
113   Завершает вызов без значения
116 Вызывает This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress)
```

<a id="sym-858290"></a>

## UMonoVideoIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 125 · function

```
void UMonoVideoIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 125–177

```
127 Вызывает RemoveAllTakes()
129 Объявляет — FString StoragePath = GetSettings()->TakeDirectory.Path;
130 Объявляет — int32 DirectoriesInterrogatedCount = 0;
131 Объявляет — const int32 DirectoriesToInterrogateInOneRun = 200;
133 Объявляет — TArray<FString> SupportedVideoFiles;
134 Объявляет — const bool bIterationResult = IFileManager::Get().IterateDirectoryRecursively(*StoragePath, [&](const TCHAR* InFileNameOrDirectory, bool bInIsDirectory) { if (IsUpdateTakeListAbortRequested()) { return false; } if (bInIsDirectory) { if (++DirectoriesInterrogatedCount > DirectoriesToInterrogateInOneRun) { return false; } } if (!bInIsDirectory && IsVideoFile(InFileNameOrDirectory)) { SupportedVideoFiles.Add(InFileNameOrDirectory); } return true; });
157 Перебор — for (const FString& SupportedVideoFile : SupportedVideoFiles)
159   Если (IsUpdateTakeListAbortRequested())
161     Вызывает ExecuteUpdateTakeListCallback(InCallback, TArray<int32>())
162     Завершает вызов без значения
165   Объявляет — TOptional<FTakeMetadata> TakeInfoResult = ReadTake(SupportedVideoFile);
167   Если (TakeInfoResult.IsSet())
169     Объявляет — int32 TakeId = AddTake(TakeInfoResult.GetValue());
170     Вызывает FullTakePaths.Add(TakeId, SupportedVideoFile)
172     Вызывает PublishEvent<FIngestCapability_TakeAddedEvent>(TakeId)
176 Вызывает ExecuteUpdateTakeListCallback(InCallback, Execute_GetTakeIdentifiers(this))
```

<a id="sym-858291"></a>

## UMonoVideoIngestDevice::RunUpdateTakeList::__anondfe65b300302

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 135 · function

```
UMonoVideoIngestDevice::RunUpdateTakeList::__anondfe65b300302(const TCHAR* InFileNameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 135–155

```
134 Захват лямбды — [&]
136 Если (IsUpdateTakeListAbortRequested())
138   Возвращает false
141 Если (bInIsDirectory)
143   Если (++DirectoriesInterrogatedCount > DirectoriesToInterrogateInOneRun)
145     Возвращает false
149 Если (!bInIsDirectory && IsVideoFile(InFileNameOrDirectory))
151   Вызывает SupportedVideoFiles.Add(InFileNameOrDirectory)
154 Возвращает true
```

<a id="sym-858292"></a>

## UMonoVideoIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 179 · function

```
ELiveLinkDeviceConnectionStatus UMonoVideoIngestDevice::GetConnectionStatus_Implementation() const
```

AST · строки 179–190

```
181 Объявляет — const UMonoVideoIngestDeviceSettings* DeviceSettings = GetSettings();
182 Объявляет — FString Path = DeviceSettings->TakeDirectory.Path;
184 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
186   Возвращает ELiveLinkDeviceConnectionStatus::Connected
189 Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-858293"></a>

## UMonoVideoIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 192 · function

```
FString UMonoVideoIngestDevice::GetHardwareId_Implementation() const
```

Возвращает результат FPlatformMisc::GetDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает FPlatformMisc::GetDeviceId()
```

<a id="sym-858294"></a>

## UMonoVideoIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 197 · function

```
bool UMonoVideoIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-858295"></a>

## UMonoVideoIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 202 · function

```
bool UMonoVideoIngestDevice::Connect_Implementation()
```

AST · строки 202–214

```
204 Объявляет — const UMonoVideoIngestDeviceSettings* DeviceSettings = GetSettings();
205 Объявляет — FString Path = DeviceSettings->TakeDirectory.Path;
207 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
209   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
210   Возвращает true
213 Возвращает false
```

<a id="sym-858296"></a>

## UMonoVideoIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 216 · function

```
bool UMonoVideoIngestDevice::Disconnect_Implementation()
```

AST · строки 216–220

```
218 Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
219 Возвращает true
```

<a id="sym-858297"></a>

## UMonoVideoIngestDevice::IsVideoFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 222 · function

```
bool UMonoVideoIngestDevice::IsVideoFile(const FString & InFileNameWithExtension)
```

AST · строки 222–227

```
224 Объявляет — FString Extension = FPaths::GetExtension(InFileNameWithExtension);
226 Возвращает UE::MonoVideoLiveLinkDevice::Private::SupportedVideoFormats.Contains(Extension)
```

<a id="sym-858298"></a>

## UMonoVideoIngestDevice::ReadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.cpp, строка 229 · function

```
TOptional<FTakeMetadata> UMonoVideoIngestDevice::ReadTake(const FString & InCurrentTakeFile) const
```

AST · строки 229–315

```
231 Объявляет — using namespace UE::CaptureManager;
233 Объявляет — FString FileNameFormat = GetSettings()->VideoDiscoveryExpression.Value;
234 Объявляет — FString FileName = FPaths::GetBaseFilename(InCurrentTakeFile);
236 Объявляет — FString SlateName;
237 Объявляет — FString Name;
238 Объявляет — int32 TakeNumber = INDEX_NONE;
240 Если (FileNameFormat != "<Auto>")
242   Объявляет — FTakeDiscoveryExpressionParser TokenParser(FileNameFormat, FileName, UE::MonoVideoLiveLinkDevice::Private::Delimiters);
243   Если (!TokenParser.Parse())
245     Вызывает UE_LOGF(LogMonoVideoIngestDevice, Warning, "Failed to match the specified format (%ls) with the video file (%ls)", *(FileNameFormat), *InCurrentTakeFile)
246     Возвращает {}
249   Записывает в SlateName значение TokenParser.GetSlateName()
250   Записывает в TakeNumber значение TokenParser.GetTakeNumber()
251   Записывает в Name значение TokenParser.GetName()
254 Если (TakeNumber == INDEX_NONE)
256   Записывает в TakeNumber значение 1
259 Если (Name.IsEmpty())
261   Записывает в Name значение TEXT("video")
264 Объявляет — FExtractionConfig ExtractionConfig;
265 Если (const UCaptureManagerSettings* CaptureManagerSettings = GetDefault<UCaptureManagerSettings>())
267   Если (CaptureManagerSettings->bEnableThirdPartyEncoder && !CaptureManagerSettings->ThirdPartyEncoder.FilePath.IsEmpty())
269     Записывает в ExtractionConfig.bUseFFprobe значение CaptureManagerSettings->bEnableThirdPartyEncoder
270     Записывает в ExtractionConfig.FFmpegPath значение CaptureManagerSettings->ThirdPartyEncoder.FilePath
274 Объявляет — FMonoVideoDescriptor Descriptor;
275 Записывает в Descriptor.VideoFilePath значение InCurrentTakeFile
276 Записывает в Descriptor.Slate значение SlateName
277 Записывает в Descriptor.TakeNumber значение TakeNumber
279 Объявляет — TValueOrError<FTakeMetadata, EMonoVideoExtractionError> Result = ExtractMonoVideoMetadata(MoveTemp(Descriptor), ExtractionConfig);
281 Если (Result.HasError())
283   Вызывает UE_LOGF(LogMonoVideoIngestDevice, Error, "Failed to extract metadata for video file \"%ls\"", *FPaths::GetCleanFilename(InCurrentTakeFile))
284   Возвращает {}
287 Объявляет — FTakeMetadata TakeMetadata = Result.StealValue();
291 Если (TakeMetadata.Video.Num() > 0)
293   Записывает в TakeMetadata.Video[0].Name значение MoveTemp(Name)
295   Если (!TakeMetadata.Video[0].TimecodeStart.IsSet())
297     Вызывает UE_LOGF(LogMonoVideoIngestDevice, Warning, "Failed to determine the timecode for the video file \"%ls\".", *FPaths::GetCleanFilename(InCurrentTakeFile))
300   Если (FMath::IsNearlyZero(TakeMetadata.Video[0].FrameRate))
302     Вызывает UE_LOGF(LogMonoVideoIngestDevice, Warning, "Failed to determine frame rate for video file: \"%ls\"", *FPaths::GetCleanFilename(InCurrentTakeFile))
307 Объявляет — FVideoDeviceThumbnailExtractor ThumbnailExtractor;
308 Объявляет — TOptional<FTakeThumbnailData::FRawImage> RawImageOpt = ThumbnailExtractor.ExtractThumbnail(InCurrentTakeFile);
309 Если (RawImageOpt.IsSet())
311   Записывает в TakeMetadata.Thumbnail значение MoveTemp(RawImageOpt.GetValue())
314 Возвращает TakeMetadata
```

<a id="sym-858299"></a>

## UMonoVideoIngestDeviceSettings::UMonoVideoIngestDeviceSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 26 · function

```
UMonoVideoIngestDeviceSettings::UMonoVideoIngestDeviceSettings()
```

AST · строки 26–30

```
28 Записывает в VideoDiscoveryExpression значение TEXT("<Auto>")
29 Записывает в DisplayName значение TEXT("Mono Video Ingest")
```

<a id="sym-858300"></a>

## UMonoVideoIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 71 · prototype

```
const UMonoVideoIngestDeviceSettings * UMonoVideoIngestDevice::GetSettings() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858281)

<a id="sym-858301"></a>

## UMonoVideoIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 74 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> UMonoVideoIngestDevice::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858282)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-858302"></a>

## UMonoVideoIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 75 · prototype

```
EDeviceHealth UMonoVideoIngestDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858283)

<a id="sym-858303"></a>

## UMonoVideoIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 76 · prototype

```
FText UMonoVideoIngestDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858284)

<a id="sym-858304"></a>

## UMonoVideoIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 78 · prototype

```
void UMonoVideoIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858285)

<a id="sym-858305"></a>

## UMonoVideoIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 82 · prototype

```
FString UMonoVideoIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858286)

<a id="sym-858306"></a>

## UMonoVideoIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 85 · prototype

```
void UMonoVideoIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0859.md#sym-858287)

Комментарий исходника

```
~ Begin ULiveLinkDeviceCapability_Ingest interface
```

<a id="sym-858307"></a>

## UMonoVideoIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 86 · prototype

```
void UMonoVideoIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858290)

<a id="sym-858308"></a>

## UMonoVideoIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 90 · prototype

```
ELiveLinkDeviceConnectionStatus UMonoVideoIngestDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858292)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-858309"></a>

## UMonoVideoIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 91 · prototype

```
FString UMonoVideoIngestDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858293)

<a id="sym-858310"></a>

## UMonoVideoIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 92 · prototype

```
bool UMonoVideoIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0859.md#sym-858294)

<a id="sym-858311"></a>

## UMonoVideoIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 93 · prototype

```
bool UMonoVideoIngestDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858295)

<a id="sym-858312"></a>

## UMonoVideoIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 94 · prototype

```
bool UMonoVideoIngestDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858296)

<a id="sym-858313"></a>

## UMonoVideoIngestDevice::IsVideoFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 97 · prototype

```
bool UMonoVideoIngestDevice::IsVideoFile(const FString & InFileNameWithExtension)
```

[Разбор связанной реализации](symbols-0859.md#sym-858297)

<a id="sym-858314"></a>

## UMonoVideoIngestDevice::ReadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDevice.h, строка 99 · prototype

```
TOptional<FTakeMetadata> UMonoVideoIngestDevice::ReadTake(const FString & InCurrentVideoFile) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858298)

<a id="sym-858315"></a>

## FMonoVideoIngestDeviceModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDeviceModule.cpp, строка 13 · function

```
void FMonoVideoIngestDeviceModule::StartupModule()
```

AST · строки 13–18

```
15 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
16 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FTakeDiscoveryExpression::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateRaw(this, &FMonoVideoIngestDeviceModule::GetTakeDiscoveryExpressionCustomization))
```

<a id="sym-858316"></a>

## FMonoVideoIngestDeviceModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDeviceModule.cpp, строка 20 · function

```
void FMonoVideoIngestDeviceModule::ShutdownModule()
```

AST · строки 20–27

```
22 Если (UObjectInitialized())
24   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FTakeDiscoveryExpression::StaticStruct()->GetFName())
```

<a id="sym-858317"></a>

## FMonoVideoIngestDeviceModule::GetTakeDiscoveryExpressionCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/Private/MonoVideoIngestDeviceModule.cpp, строка 31 · function

```
TSharedRef<IPropertyTypeCustomization> FMonoVideoIngestDeviceModule::GetTakeDiscoveryExpressionCustomization()
```

AST · строки 31–34

```
33 Возвращает MakeShared<FTakeDiscoveryExpressionCustomization>()
```

<a id="sym-858318"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStereoVideoIngestDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858319"></a>

## UStereoVideoIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 54 · function

```
const UStereoVideoIngestDeviceSettings * UStereoVideoIngestDevice::GetSettings() const
```

AST · строки 54–57

```
56 Возвращает GetDeviceSettings<UStereoVideoIngestDeviceSettings>()
```

<a id="sym-858320"></a>

## UStereoVideoIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 59 · function

```
TSubclassOf<ULiveLinkDeviceSettings> UStereoVideoIngestDevice::GetSettingsClass() const
```

Возвращает результат UStereoVideoIngestDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает UStereoVideoIngestDeviceSettings::StaticClass()
```

<a id="sym-858321"></a>

## UStereoVideoIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 64 · function

```
EDeviceHealth UStereoVideoIngestDevice::GetDeviceHealth() const
```

AST · строки 64–67

```
66 Возвращает EDeviceHealth::Nominal
```

<a id="sym-858322"></a>

## UStereoVideoIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 69 · function

```
FText UStereoVideoIngestDevice::GetHealthText() const
```

Возвращает результат FText::FromString с аргументами "Nominal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FText::FromString("Nominal")
```

<a id="sym-858323"></a>

## UStereoVideoIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 74 · function

```
void UStereoVideoIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 74–96

```
76 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
78 Объявляет — const FName& PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
80 Если (GET_MEMBER_NAME_CHECKED(UStereoVideoIngestDeviceSettings, TakeDirectory) == PropertyName || GET_MEMBER_NAME_CHECKED(UStereoVideoIngestDeviceSettings, VideoDiscoveryExpression) == PropertyName || GET_MEMBER_NAME_CHECKED(UStereoVideoIngestDeviceSettings, AudioDiscoveryExpression) == PropertyName)
84   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
86   Объявляет — FString Path = GetSettings()->TakeDirectory.Path;
87   Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
89     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
91   Иначе
93     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
```

<a id="sym-858324"></a>

## UStereoVideoIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 98 · function

```
FString UStereoVideoIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

AST · строки 98–106

```
100 Если (const FString* TakePath = FullTakePaths.Find(InTakeId))
102   Возвращает *TakePath
105 Возвращает FString()
```

<a id="sym-858325"></a>

## UStereoVideoIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 108 · function

```
void UStereoVideoIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 108–143

```
110 Объявляет — auto Task = [WeakThis = TWeakObjectPtr<UStereoVideoIngestDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]() { TStrongObjectPtr<UStereoVideoIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { UE_LOGF(LogStereoVideoIngestDevice, Warning, "Failed to ingest take, the device has been destroyed"); return; } static constexpr uint32 NumberOfTasks = 2; using namespace UE::CaptureManager; TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<UStereoVideoIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); })); This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress)); };
142 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-858326"></a>

## UStereoVideoIngestDevice::RunConvertAndUploadTake::__anone10d0ee20102

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 113 · function

```
UStereoVideoIngestDevice::RunConvertAndUploadTake::__anone10d0ee20102()
```

Лямбда AST · строки 113–140

```
110 Захват лямбды — [WeakThis = TWeakObjectPtr<UStereoVideoIngestDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]
114 Объявляет — TStrongObjectPtr<UStereoVideoIngestDevice> This = WeakThis.Pin();
116 Если (!This.IsValid())
118   Вызывает UE_LOGF(LogStereoVideoIngestDevice, Warning, "Failed to ingest take, the device has been destroyed")
119   Завершает вызов без значения
122 Объявляет — static constexpr uint32 NumberOfTasks = 2;
124 Объявляет — using namespace UE::CaptureManager;
125 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<UStereoVideoIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); }));
139 Вызывает This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress))
```

<a id="sym-858327"></a>

## UStereoVideoIngestDevice::RunConvertAndUploadTake::__anone10d0ee20102::__anone10d0ee20202

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 127 · function

```
UStereoVideoIngestDevice::RunConvertAndUploadTake::__anone10d0ee20102::__anone10d0ee20202(double InProgress)
```

Лямбда AST · строки 127–137

```
126 Захват лямбды — [WeakThis = WeakThis, ProcessHandle]
128 Объявляет — TStrongObjectPtr<UStereoVideoIngestDevice> This = WeakThis.Pin();
130 Если (!This.IsValid())
133   Завершает вызов без значения
136 Вызывает This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress)
```

<a id="sym-858328"></a>

## UStereoVideoIngestDevice::FTakeWithComponents::CountComponents

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 145 · function

```
int32 UStereoVideoIngestDevice::FTakeWithComponents::CountComponents(UStereoVideoIngestDevice::ETakeComponentType Type)
```

Границы Ctags · строки 145–156

```
147 Объявляет — int32 Count = 0;
148 Перебор — for (const UStereoVideoIngestDevice::FTakeWithComponents::Component& Component : Components)
150   Если (Component.Type == Type)
152     Операция — ++Count
155 Возвращает Count
```

<a id="sym-858329"></a>

## UStereoVideoIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 158 · function

```
void UStereoVideoIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 158–203

```
160 Вызывает RemoveAllTakes()
162 Объявляет — FString StoragePath = GetSettings()->TakeDirectory.Path;
164 Объявляет — TMap<FString, UStereoVideoIngestDevice::FTakeWithComponents> TakesWithComponentsCandidates = DiscoverTakes(StoragePath);
166 Объявляет — TArray<FString> SlateNames;
167 Вызывает TakesWithComponentsCandidates.GetKeys(SlateNames)
169 Перебор — for (const FString& SlateName : SlateNames)
171   Если (IsUpdateTakeListAbortRequested())
173     Вызывает ExecuteUpdateTakeListCallback(InCallback, TArray<int32>())
174     Завершает вызов без значения
177   Объявляет — FTakeWithComponents& TakeWithComponents = TakesWithComponentsCandidates[SlateName];
179   Объявляет — bool TakeAsExpected = ((TakeWithComponents.CountComponents(ETakeComponentType::VIDEO) == UE::StereoVideoLiveLinkDevice::Private::MaximumVideoFilesCountPerTake && TakeWithComponents.CountComponents(ETakeComponentType::IMAGE_SEQUENCE) == 0) || (TakeWithComponents.CountComponents(ETakeComponentType::VIDEO) == 0 && TakeWithComponents.CountComponents(ETakeComponentType::IMAGE_SEQUENCE) == UE::StereoVideoLiveLinkDevice::Private::MaximumVideoFilesCountPerTake)) && TakeWithComponents.CountComponents(ETakeComponentType::AUDIO) <= UE::StereoVideoLiveLinkDevice::Private::MaximumAudioFilesCountPerTake;
183   Если (!TakeAsExpected)
185     Вызывает UE_LOGF(LogStereoVideoIngestDevice, Warning, "Invalid take at '%ls'. Take should have exactly two video files or two image sequences. Optionally, one audio file.", *TakeWithComponents.TakePath)
186     Переходит к следующей итерации — continue;
189   Объявляет — TOptional<FTakeMetadata> TakeInfoResult = CreateTakeMetadata(TakeWithComponents);
191   Если (TakeInfoResult.IsSet())
193     Объявляет — FTakeMetadata TakeMetadata = TakeInfoResult.GetValue();
195     Объявляет — int32 TakeId = AddTake(MoveTemp(TakeMetadata));
196     Вызывает FullTakePaths.Add(TakeId, TakeWithComponents.TakePath)
198     Вызывает PublishEvent<FIngestCapability_TakeAddedEvent>(TakeId)
202 Вызывает ExecuteUpdateTakeListCallback(InCallback, Execute_GetTakeIdentifiers(this))
```

<a id="sym-858330"></a>

## UStereoVideoIngestDevice::DiscoverTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 205 · function

```
TMap<FString,UStereoVideoIngestDevice::FTakeWithComponents> UStereoVideoIngestDevice::DiscoverTakes(FString StoragePath)
```

AST · строки 205–244

```
207 Объявляет — TMap<FString, FTakeWithComponents> TakesWithComponentsCandidates;
209 Объявляет — int32 DirectoriesInterrogatedCount = 0;
211 Объявляет — const bool bIterationResult = IFileManager::Get().IterateDirectoryRecursively(*StoragePath, [&](const TCHAR* InPath, bool bInIsDirectory) { if (IsUpdateTakeListAbortRequested()) { return false; } if (bInIsDirectory) { if (++DirectoriesInterrogatedCount > UE::StereoVideoLiveLinkDevice::Private::DirectoriesCountToIterateForTakesSearch) { return false; } } FString Extension = FPaths::GetExtension(InPath); if (UE::StereoVideoLiveLinkDevice::Private::SupportedVideoExtensions.Contains(Extension)) { ExtractTakeComponents(InPath, StoragePath, ETakeComponentType::VIDEO, GetSettings()->VideoDiscoveryExpression.Value, "UnknownVideoName", TakesWithComponentsCandidates); } else if (UE::StereoVideoLiveLinkDevice::Private::SupportedImageSequenceExtensions.Contains(Extension)) { ExtractTakeComponents(InPath, StoragePath, ETakeComponentType::IMAGE_SEQUENCE, GetSettings()->VideoDiscoveryExpression.Value, "UnknownImageSequenceName", TakesWithComponentsCandidates); } else if (UE::StereoVideoLiveLinkDevice::Private::SupportedAudioExtensions.Contains(Extension)) { ExtractTakeComponents(InPath, StoragePath, ETakeComponentType::AUDIO, GetSettings()->AudioDiscoveryExpression.Value, "UnknownAudioName", TakesWithComponentsCandidates); } return true; });
243 Возвращает TakesWithComponentsCandidates
```

<a id="sym-858331"></a>

## UStereoVideoIngestDevice::DiscoverTakes::__anone10d0ee20302

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 212 · function

```
UStereoVideoIngestDevice::DiscoverTakes::__anone10d0ee20302(const TCHAR* InPath, bool bInIsDirectory)
```

Лямбда AST · строки 212–241

```
211 Захват лямбды — [&]
213 Если (IsUpdateTakeListAbortRequested())
215   Возвращает false
218 Если (bInIsDirectory)
220   Если (++DirectoriesInterrogatedCount > UE::StereoVideoLiveLinkDevice::Private::DirectoriesCountToIterateForTakesSearch)
222     Возвращает false
226 Объявляет — FString Extension = FPaths::GetExtension(InPath);
227 Если (UE::StereoVideoLiveLinkDevice::Private::SupportedVideoExtensions.Contains(Extension))
229   Вызывает ExtractTakeComponents(InPath, StoragePath, ETakeComponentType::VIDEO, GetSettings()->VideoDiscoveryExpression.Value, "UnknownVideoName", TakesWithComponentsCandidates)
231 Иначе
231   Если (UE::StereoVideoLiveLinkDevice::Private::SupportedImageSequenceExtensions.Contains(Extension))
233     Вызывает ExtractTakeComponents(InPath, StoragePath, ETakeComponentType::IMAGE_SEQUENCE, GetSettings()->VideoDiscoveryExpression.Value, "UnknownImageSequenceName", TakesWithComponentsCandidates)
235   Иначе
235     Если (UE::StereoVideoLiveLinkDevice::Private::SupportedAudioExtensions.Contains(Extension))
237       Вызывает ExtractTakeComponents(InPath, StoragePath, ETakeComponentType::AUDIO, GetSettings()->AudioDiscoveryExpression.Value, "UnknownAudioName", TakesWithComponentsCandidates)
240 Возвращает true
```

<a id="sym-858332"></a>

## UStereoVideoIngestDevice::ExtractTakeComponents

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 246 · function

```
void UStereoVideoIngestDevice::ExtractTakeComponents(FString ComponentPath,FString StoragePath,ETakeComponentType ComponentType,FString Format,FString UnknownComponentName,TMap<FString,UStereoVideoIngestDevice::FTakeWithComponents> & OutTakesWithComponentsCandidates)
```

AST · строки 246–270

```
248 Объявляет — TOptional<FTakeWithComponents> TakeWithComponents;
250 Если (Format == TEXT("<Auto>"))
252   Записывает в TakeWithComponents значение ExtractTakeComponentsFromDirectoryStructure(ComponentPath, StoragePath, ComponentType)
254 Иначе
256   Записывает в TakeWithComponents значение ExtractTakeComponentsUsingTokens(ComponentPath, StoragePath, Format, ComponentType)
259 Если (!TakeWithComponents.IsSet())
261   Объявляет — FString ComponentRootPath;
262   Объявляет — FString FileName;
263   Объявляет — FString Extension;
264   Вызывает FPaths::Split(ComponentPath, ComponentRootPath, FileName, Extension)
266   Записывает в TakeWithComponents значение { ComponentRootPath, "Slate name not determined", -1, {{UnknownComponentName, ComponentType, ComponentPath}} }
269 Вызывает GroupFoundComponents(OutTakesWithComponentsCandidates, TakeWithComponents.GetValue())
```

<a id="sym-858333"></a>

## UStereoVideoIngestDevice::ExtractTakeComponentsUsingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 272 · function

```
TOptional<UStereoVideoIngestDevice::FTakeWithComponents> UStereoVideoIngestDevice::ExtractTakeComponentsUsingTokens(FString ComponentPath,FString StoragePath,FString Format,ETakeComponentType ComponentType)
```

AST · строки 272–306

```
274 Объявляет — FStringView InPathStringView(ComponentPath);
275 Объявляет — FString RelativePath = FString(InPathStringView.SubStr(StoragePath.Len(), InPathStringView.Len() - StoragePath.Len()));
276 Объявляет — FString Extension = FPaths::GetExtension(RelativePath);
277 Объявляет — FString RelativePathNoExtension = RelativePath.Mid(0, RelativePath.Len() - Extension.Len() - 1);
279 Объявляет — FTakeDiscoveryExpressionParser TokenParser(Format, RelativePathNoExtension, UE::StereoVideoLiveLinkDevice::Private::Delimiters);
281 Объявляет — FString StorageLeafWithRelativePath = FPaths::GetPathLeaf(StoragePath) + RelativePathNoExtension;
282 Объявляет — FTakeDiscoveryExpressionParser WithLeafTokenParser(Format, StorageLeafWithRelativePath, UE::StereoVideoLiveLinkDevice::Private::Delimiters);
284 Объявляет — FString TakePath;
285 Объявляет — FTakeDiscoveryExpressionParser* SuccessfulParser = nullptr;
286 Если (TokenParser.Parse())
288   Записывает в SuccessfulParser значение &TokenParser
289   Объявляет — TArray<FString> RelativePathParts;
290   Вызывает FPaths::NormalizeDirectoryName(RelativePath)
291   Вызывает RelativePath.ParseIntoArray(RelativePathParts, TEXT("/"))
292   Записывает в TakePath значение StoragePath + TEXT("/") + RelativePathParts[0]
294 Иначе
294   Если (WithLeafTokenParser.Parse())
296     Записывает в SuccessfulParser значение &WithLeafTokenParser
297     Записывает в TakePath значение StoragePath
300 Если (SuccessfulParser != nullptr)
302   Возвращает FTakeWithComponents{ TakePath, SuccessfulParser->GetSlateName(), SuccessfulParser->GetTakeNumber(), { { SuccessfulParser->GetName(), ComponentType, ComponentPath } } }
305 Возвращает {}
```

<a id="sym-858334"></a>

## UStereoVideoIngestDevice::ExtractTakeComponentsFromDirectoryStructure

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 308 · function

```
TOptional<UStereoVideoIngestDevice::FTakeWithComponents> UStereoVideoIngestDevice::ExtractTakeComponentsFromDirectoryStructure(FString ComponentPath,FString StoragePath,ETakeComponentType ComponentType)
```

AST · строки 308–418

```
310 Объявляет — FStringView InPathStringView(ComponentPath);
311 Объявляет — FString RelativePath = FString(InPathStringView.SubStr(StoragePath.Len(), InPathStringView.Len() - StoragePath.Len()));
313 Объявляет — FString TakePath;
314 Объявляет — FString TakeName;
316 Если (ComponentType == ETakeComponentType::VIDEO || ComponentType == ETakeComponentType::AUDIO)
320   Записывает в TakeName значение FPaths::GetPathLeaf(StoragePath)
321   Записывает в TakePath значение StoragePath
325   Объявляет — bool bMoreAudioOrVideoFilesThanExpectedPerTake = false;
327   Объявляет — int32 DirectoriesInterrogatedCount = 0;
328   Объявляет — int32 VideoFilesFound = 0;
329   Объявляет — int32 AudioFilesFound = 0;
331   Объявляет — const bool bIterationResult = IFileManager::Get().IterateDirectoryRecursively(*StoragePath, [&](const TCHAR* InPath, bool bInIsDirectory) { if (bInIsDirectory) { if (++DirectoriesInterrogatedCount > UE::StereoVideoLiveLinkDevice::Private::DirectoriesCountToIterateForVideoAudioFilesSearch) { return false; } } FString Extension = FPaths::GetExtension(InPath); if (UE::StereoVideoLiveLinkDevice::Private::SupportedVideoExtensions.Contains(Extension)) { VideoFilesFound++; } else if (UE::StereoVideoLiveLinkDevice::Private::SupportedAudioExtensions.Contains(Extension)) { AudioFilesFound++; } if (VideoFilesFound > UE::StereoVideoLiveLinkDevice::Private::MaximumVideoFilesCountPerTake || AudioFilesFound > UE::StereoVideoLiveLinkDevice::Private::MaximumAudioFilesCountPerTake) { // Once we found more video or audio files than expected for one take, stop iteration over folders bMoreAudioOrVideoFilesThanExpectedPerTake = true; return false; } return true; });
365   Если (bMoreAudioOrVideoFilesThanExpectedPerTake)
368     Объявляет — TArray<FString> Parts;
369     Вызывает FPaths::NormalizeDirectoryName(RelativePath)
370     Вызывает RelativePath.ParseIntoArray(Parts, TEXT("/"))
371     Если (Parts.Num() > 1)
373       Записывает в TakeName значение Parts[0]
374       Записывает в TakePath значение StoragePath / TakeName
376     Иначе
379       Возвращает {}
383 Иначе
383   Если (ComponentType == ETakeComponentType::IMAGE_SEQUENCE)
386     Объявляет — TArray<FString> Parts;
387     Вызывает FPaths::NormalizeDirectoryName(RelativePath)
388     Вызывает RelativePath.ParseIntoArray(Parts, TEXT("/"))
389     Если (Parts.Num() > 2)
391       Записывает в TakeName значение Parts[0]
392       Записывает в TakePath значение StoragePath / TakeName
394     Иначе
396       Записывает в TakePath значение StoragePath
397       Записывает в TakeName значение FPaths::GetPathLeaf(StoragePath)
401     Объявляет — FString Filename, Extension;
402     Вызывает FPaths::Split(ComponentPath, ComponentPath, Filename, Extension)
406 Если (TakeName.IsEmpty())
408   Возвращает {}
411 Объявляет — FString SlateName = TakeName;
412 Объявляет — int32 TakeNumber = 1;
414 Объявляет — FString ComponentName = FPaths::GetCleanFilename(ComponentPath);
415 Вызывает UE::CaptureManager::SanitizePackagePath(ComponentName, '_')
417 Возвращает FTakeWithComponents { TakePath, SlateName, TakeNumber, { { ComponentName, ComponentType, ComponentPath } } }
```

<a id="sym-858335"></a>

## UStereoVideoIngestDevice::ExtractTakeComponentsFromDirectoryStructure::__anone10d0ee20402

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 332 · function

```
UStereoVideoIngestDevice::ExtractTakeComponentsFromDirectoryStructure::__anone10d0ee20402(const TCHAR* InPath, bool bInIsDirectory)
```

Лямбда AST · строки 332–360

```
331 Захват лямбды — [&]
333 Если (bInIsDirectory)
335   Если (++DirectoriesInterrogatedCount > UE::StereoVideoLiveLinkDevice::Private::DirectoriesCountToIterateForVideoAudioFilesSearch)
337     Возвращает false
341 Объявляет — FString Extension = FPaths::GetExtension(InPath);
342 Если (UE::StereoVideoLiveLinkDevice::Private::SupportedVideoExtensions.Contains(Extension))
344   Операция — VideoFilesFound++
346 Иначе
346   Если (UE::StereoVideoLiveLinkDevice::Private::SupportedAudioExtensions.Contains(Extension))
348     Операция — AudioFilesFound++
351 Если (VideoFilesFound > UE::StereoVideoLiveLinkDevice::Private::MaximumVideoFilesCountPerTake || AudioFilesFound > UE::StereoVideoLiveLinkDevice::Private::MaximumAudioFilesCountPerTake)
355   Записывает в bMoreAudioOrVideoFilesThanExpectedPerTake значение true
356   Возвращает false
359 Возвращает true
```

<a id="sym-858336"></a>

## UStereoVideoIngestDevice::GroupFoundComponents

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 420 · function

```
void UStereoVideoIngestDevice::GroupFoundComponents(TMap<FString,UStereoVideoIngestDevice::FTakeWithComponents> & TakesWithComponentsCandidates,FTakeWithComponents TakeWithComponents)
```

AST · строки 420–443

```
422 Объявляет — FString TakeIdentifier = TakeWithComponents.SlateName + FString::FromInt(TakeWithComponents.TakeNumber);
424 Объявляет — FTakeWithComponents* TakeWithComponentsPtr = TakesWithComponentsCandidates.Find(TakeIdentifier);
425 Если (TakeWithComponentsPtr == nullptr)
427   Записывает в TakeWithComponentsPtr значение &TakesWithComponentsCandidates.Add(TakeIdentifier, { TakeWithComponents.TakePath, TakeWithComponents.SlateName, TakeWithComponents.TakeNumber, {} })
430 Перебор — for (FTakeWithComponents::Component& Component : TakeWithComponents.Components)
432   Объявляет — FTakeWithComponents::Component* TakeComponentPtr = TakeWithComponentsPtr->Components.FindByPredicate( [&Component](const FTakeWithComponents::Component& Other) { return Other.Path == Component.Path; });
438   Если (TakeComponentPtr == nullptr)
440     Вызывает TakeWithComponentsPtr->Components.Add(MoveTemp(Component))
```

<a id="sym-858337"></a>

## UStereoVideoIngestDevice::GroupFoundComponents::__anone10d0ee20502

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 434 · function

```
UStereoVideoIngestDevice::GroupFoundComponents::__anone10d0ee20502(const FTakeWithComponents::Component& Other)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [&Component]
435 Возвращает Other.Path == Component.Path
```

<a id="sym-858338"></a>

## UStereoVideoIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 445 · function

```
ELiveLinkDeviceConnectionStatus UStereoVideoIngestDevice::GetConnectionStatus_Implementation() const
```

AST · строки 445–456

```
447 Объявляет — const UStereoVideoIngestDeviceSettings* DeviceSettings = GetSettings();
448 Объявляет — FString Path = DeviceSettings->TakeDirectory.Path;
450 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
452   Возвращает ELiveLinkDeviceConnectionStatus::Connected
455 Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-858339"></a>

## UStereoVideoIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 458 · function

```
FString UStereoVideoIngestDevice::GetHardwareId_Implementation() const
```

Возвращает результат FPlatformMisc::GetDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает FPlatformMisc::GetDeviceId()
```

<a id="sym-858340"></a>

## UStereoVideoIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 463 · function

```
bool UStereoVideoIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 463–466

```
465 Возвращает false
```

<a id="sym-858341"></a>

## UStereoVideoIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 468 · function

```
bool UStereoVideoIngestDevice::Connect_Implementation()
```

AST · строки 468–480

```
470 Объявляет — const UStereoVideoIngestDeviceSettings* DeviceSettings = GetSettings();
471 Объявляет — FString Path = DeviceSettings->TakeDirectory.Path;
473 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
475   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
476   Возвращает true
479 Возвращает false
```

<a id="sym-858342"></a>

## UStereoVideoIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 482 · function

```
bool UStereoVideoIngestDevice::Disconnect_Implementation()
```

AST · строки 482–486

```
484 Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
485 Возвращает true
```

<a id="sym-858343"></a>

## UStereoVideoIngestDevice::IsVideoFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 488 · function

```
bool UStereoVideoIngestDevice::IsVideoFile(const FString & InFileNameWithExtension)
```

AST · строки 488–493

```
490 Объявляет — FString Extension = FPaths::GetExtension(InFileNameWithExtension);
492 Возвращает UE::StereoVideoLiveLinkDevice::Private::SupportedVideoExtensions.Contains(Extension)
```

<a id="sym-858344"></a>

## UStereoVideoIngestDevice::IsFrameInSequenceFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 495 · function

```
bool UStereoVideoIngestDevice::IsFrameInSequenceFile(const FString & InFileNameWithExtension)
```

AST · строки 495–500

```
497 Объявляет — FString Extension = FPaths::GetExtension(InFileNameWithExtension);
499 Возвращает UE::StereoVideoLiveLinkDevice::Private::SupportedImageSequenceExtensions.Contains(Extension)
```

<a id="sym-858345"></a>

## UStereoVideoIngestDevice::IsAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 502 · function

```
bool UStereoVideoIngestDevice::IsAudioFile(const FString & InFileNameWithExtension)
```

AST · строки 502–507

```
504 Объявляет — FString Extension = FPaths::GetExtension(InFileNameWithExtension);
506 Возвращает UE::StereoVideoLiveLinkDevice::Private::SupportedAudioExtensions.Contains(Extension)
```

<a id="sym-858346"></a>

## UStereoVideoIngestDevice::CreateTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 509 · function

```
TOptional<FTakeMetadata> UStereoVideoIngestDevice::CreateTakeMetadata(const FTakeWithComponents & InTakeWithComponents) const
```

AST · строки 509–655

```
511 Объявляет — using namespace UE::CaptureManager;
514 Объявляет — TArray<FTakeWithComponents::Component> VideoComponents = InTakeWithComponents.Components.FilterByPredicate([](const FTakeWithComponents::Component& Component) { return Component.Type == ETakeComponentType::VIDEO || Component.Type == ETakeComponentType::IMAGE_SEQUENCE; });
519 Вызывает check(VideoComponents.Num() == UE::StereoVideoLiveLinkDevice::Private::MaximumVideoFilesCountPerTake)
521 Объявляет — TArray<FTakeWithComponents::Component> AudioComponents = InTakeWithComponents.Components.FilterByPredicate([](const FTakeWithComponents::Component& Component) { return Component.Type == ETakeComponentType::AUDIO; });
527 Объявляет — const FString& VideoPathA = VideoComponents[0].Path;
528 Объявляет — const FString& VideoPathB = VideoComponents[1].Path;
530 Объявляет — int32 TakeNumber = InTakeWithComponents.TakeNumber;
531 Если (TakeNumber == INDEX_NONE)
533   Записывает в TakeNumber значение 1
536 Объявляет — FExtractionConfig ExtractionConfig;
537 Если (const UCaptureManagerSettings* CaptureManagerSettings = GetDefault<UCaptureManagerSettings>())
539   Если (CaptureManagerSettings->bEnableThirdPartyEncoder && !CaptureManagerSettings->ThirdPartyEncoder.FilePath.IsEmpty())
541     Записывает в ExtractionConfig.bUseFFprobe значение CaptureManagerSettings->bEnableThirdPartyEncoder
542     Записывает в ExtractionConfig.FFmpegPath значение CaptureManagerSettings->ThirdPartyEncoder.FilePath
546 Объявляет — FStereoVideoDescriptor Descriptor;
547 Записывает в Descriptor.VideoPathA значение VideoPathA
548 Записывает в Descriptor.VideoPathB значение VideoPathB
549 Перебор — for (const FTakeWithComponents::Component& AudioComponent : AudioComponents)
551   Вызывает Descriptor.AudioFilePaths.Add(FPaths::ConvertRelativePathToFull(InTakeWithComponents.TakePath, AudioComponent.Path))
553 Записывает в Descriptor.Slate значение InTakeWithComponents.SlateName
554 Записывает в Descriptor.TakeNumber значение TakeNumber
556 Объявляет — TValueOrError<FTakeMetadata, EStereoVideoExtractionError> Result = ExtractStereoVideoMetadata(MoveTemp(Descriptor), ExtractionConfig);
558 Если (Result.HasError())
560   Вызывает UE_LOGF(LogStereoVideoIngestDevice, Error, "Failed to extract stereo metadata for take at '%ls'", *InTakeWithComponents.TakePath)
561   Возвращает {}
564 Объявляет — FTakeMetadata TakeMetadata = Result.StealValue();
568 Цикл — for (int32 VideoIndex = 0; VideoIndex < VideoComponents.Num() && VideoIndex < TakeMetadata.Video.Num(); ++VideoIndex)
570   Объявляет — FString Name = VideoComponents[VideoIndex].Name;
571   Если (Name.IsEmpty())
573     Записывает в Name значение VideoComponents[VideoIndex].Path.Mid(InTakeWithComponents.TakePath.Len() + 1)
574     Записывает в Name значение FPaths::GetCleanFilename(Name)
575     Вызывает SanitizePackagePath(Name, '_')
578   Если (VideoComponents.FindByPredicate([Name, Path = VideoComponents[VideoIndex].Path](const FTakeWithComponents::Component& InOther) { // Find component with the same name but different path return InOther.Name == Name && InOther.Path != Path; }))
585     Обновляет Name операцией += с TEXT("_") + FString::FromInt(VideoIndex)
588   Записывает в TakeMetadata.Video[VideoIndex].Name значение MoveTemp(Name)
590   Если (VideoComponents[VideoIndex].Type == ETakeComponentType::VIDEO)
592     Если (!TakeMetadata.Video[VideoIndex].TimecodeStart.IsSet())
594       Вызывает UE_LOGF(LogStereoVideoIngestDevice, Warning, "Failed to determine the timecode for the video file %ls.", *VideoComponents[VideoIndex].Path)
597     Если (FMath::IsNearlyZero(TakeMetadata.Video[VideoIndex].FrameRate))
599       Вызывает UE_LOGF(LogStereoVideoIngestDevice, Warning, "Failed to determine frame rate for video file: %ls", *VideoComponents[VideoIndex].Path)
605 Объявляет — int32 AudioNameCounter = 1;
606 Цикл — for (int32 AudioIndex = 0; AudioIndex < AudioComponents.Num() && AudioIndex < TakeMetadata.Audio.Num(); ++AudioIndex)
608   Объявляет — FString AudioName = AudioComponents[AudioIndex].Name;
609   Если (AudioName.IsEmpty())
611     Записывает в AudioName значение TEXT("audio") + FString::FromInt(AudioNameCounter)
613   Операция — ++AudioNameCounter
614   Записывает в TakeMetadata.Audio[AudioIndex].Name значение MoveTemp(AudioName)
618 Цикл — for (int32 VideoIndex = 0; VideoIndex < VideoComponents.Num(); ++VideoIndex)
620   Если (VideoComponents[VideoIndex].Type == ETakeComponentType::VIDEO)
622     Объявляет — FVideoDeviceThumbnailExtractor ThumbnailExtractor;
623     Объявляет — TOptional<FTakeThumbnailData::FRawImage> RawImageOpt = ThumbnailExtractor.ExtractThumbnail(VideoComponents[VideoIndex].Path);
624     Если (RawImageOpt.IsSet())
626       Записывает в TakeMetadata.Thumbnail значение MoveTemp(RawImageOpt.GetValue())
627       Выходит из ближайшего цикла или switch — break;
630   Иначе
632     Объявляет — bool bFound = false;
633     Вызывает IFileManager::Get().IterateDirectoryRecursively(*VideoComponents[VideoIndex].Path, [&](const TCHAR* InPath, bool bInIsDirectory) -> bool { if (!bInIsDirectory) { TArray<uint8> ThumbnailData; if (FFileHelper::LoadFileToArray(ThumbnailData, InPath)) { TakeMetadata.Thumbnail = ThumbnailData; bFound = true; } return false; } return true; })
647     Если (bFound)
649       Выходит из ближайшего цикла или switch — break;
654 Возвращает TakeMetadata
```

<a id="sym-858347"></a>

## UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20602

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 515 · function

```
UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20602(const FTakeWithComponents::Component& Component)
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — []
516 Возвращает Component.Type == ETakeComponentType::VIDEO || Component.Type == ETakeComponentType::IMAGE_SEQUENCE
```

<a id="sym-858348"></a>

## UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20702

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 522 · function

```
UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20702(const FTakeWithComponents::Component& Component)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — []
523 Возвращает Component.Type == ETakeComponentType::AUDIO
```

<a id="sym-858349"></a>

## UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20802

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 579 · function

```
UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20802(const FTakeWithComponents::Component& InOther)
```

Лямбда AST · строки 579–582

```
578 Захват лямбды — [Name, Path = VideoComponents[VideoIndex].Path]
581 Возвращает InOther.Name == Name && InOther.Path != Path
```

<a id="sym-858350"></a>

## UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20902

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.cpp, строка 634 · function

```
bool UStereoVideoIngestDevice::CreateTakeMetadata::__anone10d0ee20902(const TCHAR* InPath, bool bInIsDirectory)
```

Лямбда AST · строки 634–646

```
633 Захват лямбды — [&]
635 Если (!bInIsDirectory)
637   Объявляет — TArray<uint8> ThumbnailData;
638   Если (FFileHelper::LoadFileToArray(ThumbnailData, InPath))
640     Записывает в TakeMetadata.Thumbnail значение ThumbnailData
641     Записывает в bFound значение true
643   Возвращает false
645 Возвращает true
```

<a id="sym-858351"></a>

## UStereoVideoIngestDeviceSettings::UStereoVideoIngestDeviceSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 26 · function

```
UStereoVideoIngestDeviceSettings::UStereoVideoIngestDeviceSettings()
```

AST · строки 26–32

```
28 Записывает в VideoDiscoveryExpression значение TEXT("<Auto>")
29 Записывает в AudioDiscoveryExpression значение TEXT("<Auto>")
31 Записывает в DisplayName значение TEXT("Stereo Video Ingest")
```

<a id="sym-858352"></a>

## UStereoVideoIngestDevice::UStereoVideoIngestDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 95 · prototype

```
UStereoVideoIngestDevice::UStereoVideoIngestDevice()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858353"></a>

## UStereoVideoIngestDevice::~UStereoVideoIngestDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 96 · prototype

```
UStereoVideoIngestDevice::~UStereoVideoIngestDevice()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858354"></a>

## UStereoVideoIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 99 · prototype

```
const UStereoVideoIngestDeviceSettings * UStereoVideoIngestDevice::GetSettings() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858319)

<a id="sym-858355"></a>

## UStereoVideoIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 102 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> UStereoVideoIngestDevice::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858320)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-858356"></a>

## UStereoVideoIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 103 · prototype

```
EDeviceHealth UStereoVideoIngestDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858321)

<a id="sym-858357"></a>

## UStereoVideoIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 104 · prototype

```
FText UStereoVideoIngestDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858322)

<a id="sym-858358"></a>

## UStereoVideoIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 106 · prototype

```
void UStereoVideoIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858323)

<a id="sym-858359"></a>

## UStereoVideoIngestDevice::FTakeWithComponents::CountComponents

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 134 · prototype

```
int32 UStereoVideoIngestDevice::FTakeWithComponents::CountComponents(ETakeComponentType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-858360"></a>

## UStereoVideoIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 139 · prototype

```
FString UStereoVideoIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858324)

<a id="sym-858361"></a>

## UStereoVideoIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 142 · prototype

```
void UStereoVideoIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0859.md#sym-858325)

Комментарий исходника

```
~ Begin ULiveLinkDeviceCapability_Ingest interface
```

<a id="sym-858362"></a>

## UStereoVideoIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 144 · prototype

```
void UStereoVideoIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858329)

<a id="sym-858363"></a>

## UStereoVideoIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 148 · prototype

```
ELiveLinkDeviceConnectionStatus UStereoVideoIngestDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858338)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-858364"></a>

## UStereoVideoIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 149 · prototype

```
FString UStereoVideoIngestDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858339)

<a id="sym-858365"></a>

## UStereoVideoIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 150 · prototype

```
bool UStereoVideoIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0859.md#sym-858340)

<a id="sym-858366"></a>

## UStereoVideoIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 151 · prototype

```
bool UStereoVideoIngestDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858341)

<a id="sym-858367"></a>

## UStereoVideoIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 152 · prototype

```
bool UStereoVideoIngestDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858342)

<a id="sym-858368"></a>

## UStereoVideoIngestDevice::IsVideoFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 155 · prototype

```
bool UStereoVideoIngestDevice::IsVideoFile(const FString & InFileNameWithExtension)
```

[Разбор связанной реализации](symbols-0859.md#sym-858343)

<a id="sym-858369"></a>

## UStereoVideoIngestDevice::IsFrameInSequenceFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 156 · prototype

```
bool UStereoVideoIngestDevice::IsFrameInSequenceFile(const FString & InFileNameWithExtension)
```

[Разбор связанной реализации](symbols-0859.md#sym-858344)

<a id="sym-858370"></a>

## UStereoVideoIngestDevice::IsAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 157 · prototype

```
bool UStereoVideoIngestDevice::IsAudioFile(const FString & InFileNameWithExtension)
```

[Разбор связанной реализации](symbols-0859.md#sym-858345)

<a id="sym-858371"></a>

## UStereoVideoIngestDevice::ExtractTakeComponentsUsingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 159 · prototype

```
TOptional<FTakeWithComponents> UStereoVideoIngestDevice::ExtractTakeComponentsUsingTokens(FString ComponentPath,FString StoragePath,FString Format,ETakeComponentType ComponentType)
```

Реализация для этой записи пока не установлена.

<a id="sym-858372"></a>

## UStereoVideoIngestDevice::ExtractTakeComponentsFromDirectoryStructure

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 160 · prototype

```
TOptional<FTakeWithComponents> UStereoVideoIngestDevice::ExtractTakeComponentsFromDirectoryStructure(FString ComponentPath,FString StoragePath,ETakeComponentType ComponentType)
```

Реализация для этой записи пока не установлена.

<a id="sym-858373"></a>

## UStereoVideoIngestDevice::GroupFoundComponents

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 161 · prototype

```
void UStereoVideoIngestDevice::GroupFoundComponents(TMap<FString,UStereoVideoIngestDevice::FTakeWithComponents> & TakesWithComponentsCandidates,FTakeWithComponents TakeWithComponents)
```

[Разбор связанной реализации](symbols-0859.md#sym-858336)

<a id="sym-858374"></a>

## UStereoVideoIngestDevice::ExtractTakeComponents

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 162 · prototype

```
void UStereoVideoIngestDevice::ExtractTakeComponents(FString ComponentPath,FString StoragePath,ETakeComponentType ComponentType,FString Format,FString UnknownComponentName,TMap<FString,UStereoVideoIngestDevice::FTakeWithComponents> & OutTakesWithComponentsCandidates)
```

[Разбор связанной реализации](symbols-0859.md#sym-858332)

<a id="sym-858375"></a>

## UStereoVideoIngestDevice::DiscoverTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 163 · prototype

```
TMap<FString,FTakeWithComponents> UStereoVideoIngestDevice::DiscoverTakes(FString StoragePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-858376"></a>

## UStereoVideoIngestDevice::CreateTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDevice.h, строка 164 · prototype

```
TOptional<FTakeMetadata> UStereoVideoIngestDevice::CreateTakeMetadata(const FTakeWithComponents & InTakesWithComponents) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858346)

<a id="sym-858377"></a>

## FStereoVideoIngestDeviceModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDeviceModule.cpp, строка 13 · function

```
void FStereoVideoIngestDeviceModule::StartupModule()
```

AST · строки 13–18

```
15 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
16 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FTakeDiscoveryExpression::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateRaw(this, &FStereoVideoIngestDeviceModule::GetTakeDiscoveryExpressionCustomization))
```

<a id="sym-858378"></a>

## FStereoVideoIngestDeviceModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDeviceModule.cpp, строка 20 · function

```
void FStereoVideoIngestDeviceModule::ShutdownModule()
```

AST · строки 20–27

```
22 Если (UObjectInitialized())
24   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FTakeDiscoveryExpression::StaticStruct()->GetFName())
```

<a id="sym-858379"></a>

## FStereoVideoIngestDeviceModule::GetTakeDiscoveryExpressionCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/Private/StereoVideoIngestDeviceModule.cpp, строка 31 · function

```
TSharedRef<IPropertyTypeCustomization> FStereoVideoIngestDeviceModule::GetTakeDiscoveryExpressionCustomization()
```

AST · строки 31–34

```
33 Возвращает MakeShared<FTakeDiscoveryExpressionCustomization>()
```

<a id="sym-858380"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogTakeArchiveIngestDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-858381"></a>

## UTakeArchiveIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 17 · function

```
const UTakeArchiveIngestDeviceSettings * UTakeArchiveIngestDevice::GetSettings() const
```

AST · строки 17–20

```
19 Возвращает GetDeviceSettings<UTakeArchiveIngestDeviceSettings>()
```

<a id="sym-858382"></a>

## UTakeArchiveIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 22 · function

```
TSubclassOf<ULiveLinkDeviceSettings> UTakeArchiveIngestDevice::GetSettingsClass() const
```

Возвращает результат UTakeArchiveIngestDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UTakeArchiveIngestDeviceSettings::StaticClass()
```

<a id="sym-858383"></a>

## UTakeArchiveIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 27 · function

```
EDeviceHealth UTakeArchiveIngestDevice::GetDeviceHealth() const
```

AST · строки 27–30

```
29 Возвращает EDeviceHealth::Nominal
```

<a id="sym-858384"></a>

## UTakeArchiveIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 32 · function

```
FText UTakeArchiveIngestDevice::GetHealthText() const
```

Возвращает результат FText::FromString с аргументами "Nominal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FText::FromString("Nominal")
```

<a id="sym-858385"></a>

## UTakeArchiveIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 37 · function

```
void UTakeArchiveIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 37–55

```
39 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
41 Если (GET_MEMBER_NAME_CHECKED(UTakeArchiveIngestDeviceSettings, TakeDirectory) == InPropertyChangedEvent.GetMemberPropertyName())
43   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
45   Объявляет — FString Path = GetSettings()->TakeDirectory.Path;
46   Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
48     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
50   Иначе
52     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
```

<a id="sym-858386"></a>

## UTakeArchiveIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 57 · function

```
FString UTakeArchiveIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

AST · строки 57–67

```
59 Объявляет — FString StoragePath = GetSettings()->TakeDirectory.Path;
61 Если (const FString* RelativeTakePath = RelativeTakePaths.Find(InTakeId))
63   Возвращает FPaths::Combine(StoragePath, *RelativeTakePath)
66 Возвращает FString()
```

<a id="sym-858387"></a>

## UTakeArchiveIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 69 · function

```
void UTakeArchiveIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 69–104

```
71 Объявляет — auto Task = [WeakThis = TWeakObjectPtr<UTakeArchiveIngestDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]() { TStrongObjectPtr<UTakeArchiveIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { UE_LOGF(LogTakeArchiveIngestDevice, Warning, "Failed to ingest take, the device has been destroyed"); return; } static constexpr uint32 NumberOfTasks = 2; // Convert, Upload using namespace UE::CaptureManager; TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<UTakeArchiveIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); })); This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress)); };
103 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-858388"></a>

## UTakeArchiveIngestDevice::RunConvertAndUploadTake::__anon5a7cfc5e0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 74 · function

```
UTakeArchiveIngestDevice::RunConvertAndUploadTake::__anon5a7cfc5e0102()
```

Лямбда AST · строки 74–101

```
71 Захват лямбды — [WeakThis = TWeakObjectPtr<UTakeArchiveIngestDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]
75 Объявляет — TStrongObjectPtr<UTakeArchiveIngestDevice> This = WeakThis.Pin();
77 Если (!This.IsValid())
79   Вызывает UE_LOGF(LogTakeArchiveIngestDevice, Warning, "Failed to ingest take, the device has been destroyed")
80   Завершает вызов без значения
83 Объявляет — static constexpr uint32 NumberOfTasks = 2;
85 Объявляет — using namespace UE::CaptureManager;
86 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis = WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<UTakeArchiveIngestDevice> This = WeakThis.Pin(); if (!This.IsValid()) { // Don't log this one, just because it's called so frequently return; } This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); }));
100 Вызывает This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress))
```

<a id="sym-858389"></a>

## UTakeArchiveIngestDevice::RunConvertAndUploadTake::__anon5a7cfc5e0102::__anon5a7cfc5e0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 88 · function

```
UTakeArchiveIngestDevice::RunConvertAndUploadTake::__anon5a7cfc5e0102::__anon5a7cfc5e0202(double InProgress)
```

Лямбда AST · строки 88–98

```
87 Захват лямбды — [WeakThis = WeakThis, ProcessHandle]
89 Объявляет — TStrongObjectPtr<UTakeArchiveIngestDevice> This = WeakThis.Pin();
91 Если (!This.IsValid())
94   Завершает вызов без значения
97 Вызывает This->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress)
```

<a id="sym-858390"></a>

## UTakeArchiveIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 106 · function

```
void UTakeArchiveIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 106–173

```
108 Объявляет — using namespace UE::CaptureManager;
110 Вызывает RemoveAllTakes()
112 Объявляет — FString StoragePath = GetSettings()->TakeDirectory.Path;
114 Объявляет — TArray<FString> TakeMetadataFiles;
115 Объявляет — const bool bIterationResult = IFileManager::Get().IterateDirectoryRecursively(*StoragePath, [&](const TCHAR* InFileNameOrDirectory, bool bInIsDirectory) { if (IsUpdateTakeListAbortRequested()) { return false; } if (!bInIsDirectory) { const FString CurrentFileName = FPaths::GetCleanFilename(InFileNameOrDirectory); if (CurrentFileName == TEXT("take.json")) { TakeMetadataFiles.Add(InFileNameOrDirectory); } else if (FPaths::GetExtension(CurrentFileName) == FTakeMetadata::FileExtension) { TakeMetadataFiles.Add(InFileNameOrDirectory); } } return true; });
138 Объявляет — FExtractionConfig ExtractionConfig;
140 Если (const UCaptureManagerSettings* CaptureManagerSettings = GetDefault<UCaptureManagerSettings>())
142   Если (CaptureManagerSettings->bEnableThirdPartyEncoder && !CaptureManagerSettings->ThirdPartyEncoder.FilePath.IsEmpty())
144     Записывает в ExtractionConfig.bUseFFprobe значение CaptureManagerSettings->bEnableThirdPartyEncoder
145     Записывает в ExtractionConfig.FFmpegPath значение CaptureManagerSettings->ThirdPartyEncoder.FilePath
149 Перебор — for (const FString& CurrentTakeFile : TakeMetadataFiles)
151   Если (IsUpdateTakeListAbortRequested())
153     Вызывает ExecuteUpdateTakeListCallback(InCallback, TArray<int32>())
154     Завершает вызов без значения
157   Объявляет — TValueOrError<FTakeMetadata, ETakeArchiveExtractionError> TakeMetadata = ExtractTakeArchiveMetadata(CurrentTakeFile, ExtractionConfig);
159   Если (TakeMetadata.HasValue())
161     Объявляет — int32 TakeId = AddTake(TakeMetadata.StealValue());
162     Объявляет — FString CurrentDirectory = FPaths::GetPath(CurrentTakeFile);
164     Объявляет — FString TakePath = CurrentDirectory.Right(CurrentDirectory.Len() - StoragePath.Len());
165     Вызывает FPaths::NormalizeDirectoryName(TakePath)
166     Вызывает RelativeTakePaths.Add(TakeId, MoveTemp(TakePath))
168     Вызывает PublishEvent<FIngestCapability_TakeAddedEvent>(TakeId)
172 Вызывает ExecuteUpdateTakeListCallback(InCallback, Execute_GetTakeIdentifiers(this))
```

<a id="sym-858391"></a>

## UTakeArchiveIngestDevice::RunUpdateTakeList::__anon5a7cfc5e0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 116 · function

```
UTakeArchiveIngestDevice::RunUpdateTakeList::__anon5a7cfc5e0302(const TCHAR* InFileNameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 116–136

```
115 Захват лямбды — [&]
117 Если (IsUpdateTakeListAbortRequested())
119   Возвращает false
122 Если (!bInIsDirectory)
124   Объявляет — const FString CurrentFileName = FPaths::GetCleanFilename(InFileNameOrDirectory);
125   Если (CurrentFileName == TEXT("take.json"))
127     Вызывает TakeMetadataFiles.Add(InFileNameOrDirectory)
129   Иначе
129     Если (FPaths::GetExtension(CurrentFileName) == FTakeMetadata::FileExtension)
131       Вызывает TakeMetadataFiles.Add(InFileNameOrDirectory)
135 Возвращает true
```

<a id="sym-858392"></a>

## UTakeArchiveIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 175 · function

```
ELiveLinkDeviceConnectionStatus UTakeArchiveIngestDevice::GetConnectionStatus_Implementation() const
```

AST · строки 175–186

```
177 Объявляет — const UTakeArchiveIngestDeviceSettings* DeviceSettings = GetSettings();
178 Объявляет — FString Path = DeviceSettings->TakeDirectory.Path;
180 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
182   Возвращает ELiveLinkDeviceConnectionStatus::Connected
185 Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-858393"></a>

## UTakeArchiveIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 188 · function

```
FString UTakeArchiveIngestDevice::GetHardwareId_Implementation() const
```

Возвращает результат FPlatformMisc::GetDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FPlatformMisc::GetDeviceId()
```

<a id="sym-858394"></a>

## UTakeArchiveIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 193 · function

```
bool UTakeArchiveIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–196

```
195 Возвращает false
```

<a id="sym-858395"></a>

## UTakeArchiveIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 198 · function

```
bool UTakeArchiveIngestDevice::Connect_Implementation()
```

AST · строки 198–210

```
200 Объявляет — const UTakeArchiveIngestDeviceSettings* DeviceSettings = GetSettings();
201 Объявляет — FString Path = DeviceSettings->TakeDirectory.Path;
203 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
205   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
206   Возвращает true
209 Возвращает false
```

<a id="sym-858396"></a>

## UTakeArchiveIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.cpp, строка 212 · function

```
bool UTakeArchiveIngestDevice::Disconnect_Implementation()
```

AST · строки 212–216

```
214 Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
215 Возвращает true
```

<a id="sym-858397"></a>

## UTakeArchiveIngestDeviceSettings::UTakeArchiveIngestDeviceSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 26 · function

```
UTakeArchiveIngestDeviceSettings::UTakeArchiveIngestDeviceSettings()
```

AST · строки 26–29

```
28 Записывает в DisplayName значение TEXT("Take Archive Ingest")
```

<a id="sym-858398"></a>

## UTakeArchiveIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 45 · prototype

```
const UTakeArchiveIngestDeviceSettings * UTakeArchiveIngestDevice::GetSettings() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858381)

<a id="sym-858399"></a>

## UTakeArchiveIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 48 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> UTakeArchiveIngestDevice::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858382)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-858400"></a>

## UTakeArchiveIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 49 · prototype

```
EDeviceHealth UTakeArchiveIngestDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858383)

<a id="sym-858401"></a>

## UTakeArchiveIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 50 · prototype

```
FText UTakeArchiveIngestDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858384)

<a id="sym-858402"></a>

## UTakeArchiveIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 52 · prototype

```
void UTakeArchiveIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858385)

<a id="sym-858403"></a>

## UTakeArchiveIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 56 · prototype

```
FString UTakeArchiveIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858386)

<a id="sym-858404"></a>

## UTakeArchiveIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 59 · prototype

```
void UTakeArchiveIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0859.md#sym-858387)

Комментарий исходника

```
~ Begin ULiveLinkDeviceCapability_Ingest interface
```

<a id="sym-858405"></a>

## UTakeArchiveIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 60 · prototype

```
void UTakeArchiveIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858390)

<a id="sym-858406"></a>

## UTakeArchiveIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 64 · prototype

```
ELiveLinkDeviceConnectionStatus UTakeArchiveIngestDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858392)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-858407"></a>

## UTakeArchiveIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 65 · prototype

```
FString UTakeArchiveIngestDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858393)

<a id="sym-858408"></a>

## UTakeArchiveIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 66 · prototype

```
bool UTakeArchiveIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0859.md#sym-858394)

<a id="sym-858409"></a>

## UTakeArchiveIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 67 · prototype

```
bool UTakeArchiveIngestDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858395)

<a id="sym-858410"></a>

## UTakeArchiveIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/TakeArchiveIngestDevice.h, строка 68 · prototype

```
bool UTakeArchiveIngestDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858396)

<a id="sym-858411"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/Private/Utils/TakeArchiveIngestDeviceLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTakeArchiveIngestDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-858412"></a>

## FTakeDiscoveryExpressionCustomization::FTakeDiscoveryExpressionCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 9 · function

```
FTakeDiscoveryExpressionCustomization::FTakeDiscoveryExpressionCustomization()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-858413"></a>

## FTakeDiscoveryExpressionCustomization::CustomizeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 13 · function

```
void FTakeDiscoveryExpressionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-858414"></a>

## FTakeDiscoveryExpressionCustomization::CustomizeChildren

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 17 · function

```
void FTakeDiscoveryExpressionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–38

```
19 Записывает в ExpressionProperty значение PropertyHandle
21 Операция — ChildBuilder.AddProperty(PropertyHandle) .CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FTakeDiscoveryExpressionCustomization::OnGetExpressionValue) .OnVerifyTextChanged(this, &FTakeDiscoveryExpressionCustomization::OnExpressionValidate) .OnTextCommitted(this, &FTakeDiscoveryExpressionCustomization::OnExpressionCommited) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsReadOnly(this, &FTakeDiscoveryExpressionCustomization::IsReadOnly) ]
```

<a id="sym-858415"></a>

## FTakeDiscoveryExpressionCustomization::ValidateExpression

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 40 · function

```
TOptional<FText> FTakeDiscoveryExpressionCustomization::ValidateExpression(const FString & InExpression)
```

AST · строки 40–86

```
42 Если (InExpression.IsEmpty())
44   Возвращает LOCTEXT("Discovery_Expression_Empty", "Expression field must not be empty")
47 Если (InExpression == "<Auto>")
49   Возвращает {}
52 Объявляет — TArray<FString> MandatoryExpressionParts = { "<Slate>", "<Name>" };
54 Перебор — for (const FString& ExpressionPart : MandatoryExpressionParts)
56   Объявляет — int32 FoundIndex = InExpression.Find(ExpressionPart);
57   Если (FoundIndex == INDEX_NONE)
59     Возвращает FText::Format(LOCTEXT("Discovery_Expression_Missing_Mandatory_Part", "Missing mandatory part: {0}"), FText::FromString(ExpressionPart))
62   Записывает в FoundIndex значение InExpression.Find(ExpressionPart, ESearchCase::CaseSensitive, ESearchDir::FromStart, FoundIndex + 1)
63   Если (FoundIndex != INDEX_NONE)
65     Возвращает FText::Format(LOCTEXT("Discovery_Expression_Part_Repetition", "Multiple expression parts: {0}"), FText::FromString(ExpressionPart))
69 Объявляет — TArray<FString> OptionalExpressionParts = { "<Take>" };
71 Перебор — for (const FString& ExpressionPart : OptionalExpressionParts)
73   Объявляет — int32 FoundIndex = InExpression.Find(ExpressionPart);
74   Если (FoundIndex != INDEX_NONE)
76     Записывает в FoundIndex значение InExpression.Find(ExpressionPart, ESearchCase::CaseSensitive, ESearchDir::FromStart, FoundIndex + 1)
78     Если (FoundIndex != INDEX_NONE)
80       Возвращает FText::Format(LOCTEXT("Discovery_Expression_Part_Repetition", "Multiple expression parts: {0}"), FText::FromString(ExpressionPart))
85 Возвращает {}
```

<a id="sym-858416"></a>

## FTakeDiscoveryExpressionCustomization::OnGetExpressionValue

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 88 · function

```
FText FTakeDiscoveryExpressionCustomization::OnGetExpressionValue() const
```

AST · строки 88–100

```
90 Объявляет — TArray<void*> RawValue;
91 Вызывает ExpressionProperty->AccessRawData(RawValue)
93 Если (RawValue.Num())
95   Объявляет — const FTakeDiscoveryExpression* Expression = static_cast<const FTakeDiscoveryExpression*>(RawValue[0]);
96   Возвращает FText::FromString(Expression->Value)
99 Возвращает FText::GetEmpty()
```

<a id="sym-858417"></a>

## FTakeDiscoveryExpressionCustomization::OnExpressionValidate

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 102 · function

```
bool FTakeDiscoveryExpressionCustomization::OnExpressionValidate(const FText & InText,FText & OutErrorText)
```

AST · строки 102–115

```
104 Объявляет — FString Value = InText.ToString();
106 Объявляет — TOptional<FText> MaybeError = ValidateExpression(InText.ToString());
108 Если (MaybeError.IsSet())
110   Записывает в OutErrorText значение MaybeError.GetValue()
111   Возвращает false
114 Возвращает true
```

<a id="sym-858418"></a>

## FTakeDiscoveryExpressionCustomization::OnExpressionCommited

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 117 · function

```
void FTakeDiscoveryExpressionCustomization::OnExpressionCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 117–143

```
119 Если (CommitInfo == ETextCommit::Type::OnCleared)
121   Завершает вызов без значения
124 Объявляет — TArray<void*> RawValue;
125 Вызывает ExpressionProperty->AccessRawData(RawValue)
127 Объявляет — FString Value = InText.ToString();
129 Если (RawValue.Num())
131   Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("DiscoveryExpression_SetProperty", "Edit {0}"), ExpressionProperty->GetPropertyDisplayName()))
133   Вызывает ExpressionProperty->NotifyPreChange()
135   Объявляет — FTakeDiscoveryExpression* TakesDiscoveryTokesPtr = static_cast<FTakeDiscoveryExpression*>(RawValue[0]);
136   Записывает в TakesDiscoveryTokesPtr->Value значение MoveTemp(Value)
138   Вызывает ExpressionProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
139   Вызывает ExpressionProperty->NotifyFinishedChangingProperties()
141   Вызывает GEditor->EndTransaction()
```

<a id="sym-858419"></a>

## FTakeDiscoveryExpressionCustomization::IsReadOnly

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Customizations/TakeDiscoveryExpressionCustomization.cpp, строка 145 · function

```
bool FTakeDiscoveryExpressionCustomization::IsReadOnly() const
```

AST · строки 145–148

```
147 Возвращает !ExpressionProperty->IsEditable()
```

<a id="sym-858420"></a>

## FTakeDiscoveryExpressionParserTest1::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 18 · function

```
bool FTakeDiscoveryExpressionParserTest1::RunTest(const FString & Parameters)
```

AST · строки 18–35

```
20 Объявляет — FString InputFormat = TEXT("<Slate>_<Take>_<Name>");
22 Объявляет — FString SlateName = TEXT("SlateName");
23 Объявляет — int32 TakeNumber = 10;
24 Объявляет — FString Name = TEXT("Name");
26 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, TakeNumber, Name });
28 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
29 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
30 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
31 Вызывает TestEqual(TEXT("Take Number matches"), TakeNumber, Parser.GetTakeNumber())
32 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
34 Возвращает true
```

<a id="sym-858421"></a>

## FTakeDiscoveryExpressionParserTest2::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 40 · function

```
bool FTakeDiscoveryExpressionParserTest2::RunTest(const FString & Parameters)
```

AST · строки 40–54

```
42 Объявляет — FString InputFormat = TEXT("<Take>_<Name>");
44 Объявляет — FString SlateName = TEXT("SlateName");
45 Объявляет — int32 TakeNumber = 10;
46 Объявляет — FString Name = TEXT("Name");
48 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, TakeNumber, Name });
50 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
51 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
53 Возвращает true
```

<a id="sym-858422"></a>

## FTakeDiscoveryExpressionParserTest3::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 59 · function

```
bool FTakeDiscoveryExpressionParserTest3::RunTest(const FString & Parameters)
```

AST · строки 59–74

```
61 Объявляет — FString InputFormat = TEXT("<Slate>_<Name>_<Any>");
63 Объявляет — FString SlateName = TEXT("SlateName");
64 Объявляет — FString Name = TEXT("Name");
66 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_TestingAnythingHere"), { SlateName, Name });
68 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
69 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
70 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
71 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
73 Возвращает true
```

<a id="sym-858423"></a>

## FTakeDiscoveryExpressionParserTest4::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 79 · function

```
bool FTakeDiscoveryExpressionParserTest4::RunTest(const FString & Parameters)
```

AST · строки 79–92

```
81 Объявляет — FString InputFormat = TEXT("<Slate>_<Name>_");
83 Объявляет — FString SlateName = TEXT("SlateName");
84 Объявляет — FString Name = TEXT("Name");
86 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_TestingAnythingHere"), { SlateName, Name });
88 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
89 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
91 Возвращает true
```

<a id="sym-858424"></a>

## FTakeDiscoveryExpressionParserTest5::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 97 · function

```
bool FTakeDiscoveryExpressionParserTest5::RunTest(const FString & Parameters)
```

AST · строки 97–114

```
99 Объявляет — FString CustomString = TEXT("CustomString");
101 Объявляет — FString InputFormat = FString::Format(TEXT("<Slate>_<Name>_{0}"), { CustomString });
103 Объявляет — FString SlateName = TEXT("SlateName");
104 Объявляет — FString Name = TEXT("Name");
106 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, Name, CustomString });
108 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
109 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
110 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
111 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
113 Возвращает true
```

<a id="sym-858425"></a>

## FTakeDiscoveryExpressionParserTest6::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 119 · function

```
bool FTakeDiscoveryExpressionParserTest6::RunTest(const FString & Parameters)
```

AST · строки 119–135

```
121 Объявляет — FString CustomString = TEXT("CustomString");
123 Объявляет — FString InputFormat = FString::Format(TEXT("<Slate>_<Name>_{0}"), { CustomString });
125 Объявляет — FString SlateName = TEXT("SlateName");
126 Объявляет — FString Name = TEXT("Name");
128 Объявляет — FString InvalidCustomString = TEXT("InvalidCustomString");
129 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, Name, InvalidCustomString });
131 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
132 Вызывает TestFalse(TEXT("Parse fail"), Parser.Parse())
134 Возвращает true
```

<a id="sym-858426"></a>

## FTakeDiscoveryExpressionParserTest7::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 140 · function

```
bool FTakeDiscoveryExpressionParserTest7::RunTest(const FString & Parameters)
```

AST · строки 140–155

```
142 Объявляет — FString InputFormat = TEXT("<Any>_<Slate>_<Name>");
144 Объявляет — FString SlateName = TEXT("SlateName");
145 Объявляет — FString Name = TEXT("Name");
147 Объявляет — FString FormattedValue = FString::Format(TEXT("TestingAnythingHere_{0}_{1}"), { SlateName, Name });
149 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
150 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
151 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
152 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
154 Возвращает true
```

<a id="sym-858427"></a>

## FTakeDiscoveryExpressionParserTest8::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 160 · function

```
bool FTakeDiscoveryExpressionParserTest8::RunTest(const FString & Parameters)
```

AST · строки 160–173

```
162 Объявляет — FString InputFormat = TEXT("_<Slate>_<Name>");
164 Объявляет — FString SlateName = TEXT("SlateName");
165 Объявляет — FString Name = TEXT("Name");
167 Объявляет — FString FormattedValue = FString::Format(TEXT("TestingAnythingHere_{0}_{1}"), { SlateName, Name });
169 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
170 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
172 Возвращает true
```

<a id="sym-858428"></a>

## FTakeDiscoveryExpressionParserTest9::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 178 · function

```
bool FTakeDiscoveryExpressionParserTest9::RunTest(const FString & Parameters)
```

AST · строки 178–195

```
180 Объявляет — FString CustomString = TEXT("CustomString");
182 Объявляет — FString InputFormat = FString::Format(TEXT("{0}_<Slate>_<Name>"), { CustomString });
184 Объявляет — FString SlateName = TEXT("SlateName");
185 Объявляет — FString Name = TEXT("Name");
187 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { CustomString, SlateName, Name });
189 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
190 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
191 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
192 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
194 Возвращает true
```

<a id="sym-858429"></a>

## FTakeDiscoveryExpressionParserTest10::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 200 · function

```
bool FTakeDiscoveryExpressionParserTest10::RunTest(const FString & Parameters)
```

AST · строки 200–216

```
202 Объявляет — FString CustomString = TEXT("CustomString");
204 Объявляет — FString InputFormat = FString::Format(TEXT("{0}_<Slate>_<Name>"), { CustomString });
206 Объявляет — FString SlateName = TEXT("SlateName");
207 Объявляет — FString Name = TEXT("Name");
209 Объявляет — FString InvalidCustomString = TEXT("InvalidCustomString");
210 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { InvalidCustomString, SlateName, Name });
212 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
213 Вызывает TestFalse(TEXT("Parse fail"), Parser.Parse())
215 Возвращает true
```

<a id="sym-858430"></a>

## FTakeDiscoveryExpressionParserTest11::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 221 · function

```
bool FTakeDiscoveryExpressionParserTest11::RunTest(const FString & Parameters)
```

AST · строки 221–236

```
223 Объявляет — FString InputFormat = TEXT("<Slate>_<Any>_<Name>");
225 Объявляет — FString SlateName = TEXT("SlateName");
226 Объявляет — FString Name = TEXT("Name");
228 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_TestingAnythingHere_{1}"), { SlateName, Name });
230 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
231 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
232 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
233 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
235 Возвращает true
```

<a id="sym-858431"></a>

## FTakeDiscoveryExpressionParserTest12::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 241 · function

```
bool FTakeDiscoveryExpressionParserTest12::RunTest(const FString & Parameters)
```

AST · строки 241–254

```
243 Объявляет — FString InputFormat = TEXT("<Slate>_<Name>");
245 Объявляет — FString SlateName = TEXT("SlateName");
246 Объявляет — FString Name = TEXT("Name");
248 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_TestingAnythingHere_{1}"), { SlateName, Name });
250 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
251 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
253 Возвращает true
```

<a id="sym-858432"></a>

## FTakeDiscoveryExpressionParserTest13::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 259 · function

```
bool FTakeDiscoveryExpressionParserTest13::RunTest(const FString & Parameters)
```

AST · строки 259–276

```
261 Объявляет — FString CustomString = TEXT("CustomString");
263 Объявляет — FString InputFormat = FString::Format(TEXT("<Slate>_{0}_<Name>"), { CustomString });
265 Объявляет — FString SlateName = TEXT("SlateName");
266 Объявляет — FString Name = TEXT("Name");
268 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, CustomString, Name });
270 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
271 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
272 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
273 Вызывает TestEqual(TEXT("Name matches"), Name, Parser.GetName())
275 Возвращает true
```

<a id="sym-858433"></a>

## FTakeDiscoveryExpressionParserTest14::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 281 · function

```
bool FTakeDiscoveryExpressionParserTest14::RunTest(const FString & Parameters)
```

AST · строки 281–297

```
283 Объявляет — FString CustomString = TEXT("CustomString");
285 Объявляет — FString InputFormat = FString::Format(TEXT("<Slate>_{0}_<Name>"), { CustomString });
287 Объявляет — FString SlateName = TEXT("SlateName");
288 Объявляет — FString Name = TEXT("Name");
290 Объявляет — FString InvalidCustomString = TEXT("InvalidCustomString");
291 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, InvalidCustomString, Name });
293 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
294 Вызывает TestFalse(TEXT("Parse fail"), Parser.Parse())
296 Возвращает true
```

<a id="sym-858434"></a>

## FTakeDiscoveryExpressionParserTest15::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 302 · function

```
bool FTakeDiscoveryExpressionParserTest15::RunTest(const FString & Parameters)
```

AST · строки 302–316

```
304 Объявляет — FString InputFormat = TEXT("<Slate>_<Take>-<Name>");
306 Объявляет — FString SlateName = TEXT("SlateName");
307 Объявляет — int32 TakeNumber = 10;
308 Объявляет — FString Name = TEXT("Name");
310 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}-{2}"), { SlateName, TakeNumber, Name });
312 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
313 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
315 Возвращает true
```

<a id="sym-858435"></a>

## FTakeDiscoveryExpressionParserTest16::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 321 · function

```
bool FTakeDiscoveryExpressionParserTest16::RunTest(const FString & Parameters)
```

AST · строки 321–335

```
323 Объявляет — FString InputFormat = TEXT("{Slate}-{Name}");
325 Объявляет — FString SlateName = TEXT("SlateName");
326 Объявляет — int32 TakeNumber = 10;
327 Объявляет — FString Name = TEXT("Name");
329 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}-{2}"), { SlateName, TakeNumber, Name });
331 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
332 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
334 Возвращает true
```

<a id="sym-858436"></a>

## FTakeDiscoveryExpressionParserTest17::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 340 · function

```
bool FTakeDiscoveryExpressionParserTest17::RunTest(const FString & Parameters)
```

AST · строки 340–354

```
342 Объявляет — FString InputFormat = TEXT("<Slate>");
344 Объявляет — FString SlateName = TEXT("SlateName");
345 Объявляет — int32 TakeNumber = 10;
347 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}"), { SlateName });
349 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
350 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
351 Вызывает TestEqual(TEXT("Slate Name matches"), SlateName, Parser.GetSlateName())
353 Возвращает true
```

<a id="sym-858437"></a>

## FTakeDiscoveryExpressionParserTest18::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 359 · function

```
bool FTakeDiscoveryExpressionParserTest18::RunTest(const FString & Parameters)
```

AST · строки 359–373

```
361 Объявляет — FString InputFormat = TEXT("TestingString");
362 Объявляет — FString TestingString = TEXT("TestingString");
364 Объявляет — int32 NoTakeNumber = INDEX_NONE;
366 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(TestingString), Delimiters);
367 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
368 Вызывает TestTrue(TEXT("Slate Name empty"), Parser.GetSlateName().IsEmpty())
369 Вызывает TestEqual(TEXT("Take Number invalid"), NoTakeNumber, Parser.GetTakeNumber())
370 Вызывает TestTrue(TEXT("Name empty"), Parser.GetName().IsEmpty())
372 Возвращает true
```

<a id="sym-858438"></a>

## FTakeDiscoveryExpressionParserTest19::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 378 · function

```
bool FTakeDiscoveryExpressionParserTest19::RunTest(const FString & Parameters)
```

AST · строки 378–391

```
380 Объявляет — FString InputFormat = TEXT("");
382 Объявляет — FString SlateName = TEXT("SlateName");
383 Объявляет — int32 TakeNumber = 10;
385 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}"), { SlateName, TakeNumber });
387 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
388 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
390 Возвращает true
```

<a id="sym-858439"></a>

## FTakeDiscoveryExpressionParserTest20::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 396 · function

```
bool FTakeDiscoveryExpressionParserTest20::RunTest(const FString & Parameters)
```

AST · строки 396–409

```
398 Объявляет — FString InputFormat = TEXT("______");
400 Объявляет — FString SlateName = TEXT("SlateName");
401 Объявляет — int32 TakeNumber = 10;
403 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}"), { SlateName, TakeNumber });
405 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
406 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
408 Возвращает true
```

<a id="sym-858440"></a>

## FTakeDiscoveryExpressionParserTest21::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 414 · function

```
bool FTakeDiscoveryExpressionParserTest21::RunTest(const FString & Parameters)
```

AST · строки 414–427

```
416 Объявляет — FString InputFormat = TEXT("_");
418 Объявляет — FString SlateName = TEXT("SlateName");
419 Объявляет — int32 TakeNumber = 10;
421 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}_{1}"), { SlateName, TakeNumber });
423 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
424 Вызывает TestFalse(TEXT("Parse failed"), Parser.Parse())
426 Возвращает true
```

<a id="sym-858441"></a>

## FTakeDiscoveryExpressionParserTest22::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Tests/TestVideoDeviceDiscoveryExpressionParser.cpp, строка 432 · function

```
bool FTakeDiscoveryExpressionParserTest22::RunTest(const FString & Parameters)
```

AST · строки 432–446

```
434 Объявляет — FString InputFormat = TEXT("<Slate>/<Take>-<Name>");
436 Объявляет — FString SlateName = TEXT("SlateName");
437 Объявляет — int32 TakeNumber = 10;
438 Объявляет — FString Name = TEXT("Name");
440 Объявляет — FString FormattedValue = FString::Format(TEXT("{0}/{1}-{2}"), { SlateName, TakeNumber, Name });
442 Объявляет — FTakeDiscoveryExpressionParser Parser(MoveTemp(InputFormat), MoveTemp(FormattedValue), Delimiters);
443 Вызывает TestTrue(TEXT("Parse succeeded"), Parser.Parse())
445 Возвращает true
```

<a id="sym-858442"></a>

## FTakeDiscoveryExpressionParser::FTakeDiscoveryExpressionParser

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 14 · function

```
FTakeDiscoveryExpressionParser::FTakeDiscoveryExpressionParser(const FString & InFormat,const FString & InFormattedValue,const TArray<FString::ElementType> & InDelimiters)
```

AST · строки 14–19

```
15 Инициализирует — : Format(InFormat) , FormattedValue(InFormattedValue) , AllowedDelimiters(InDelimiters)
18 Пустое тело функции.
```

<a id="sym-858443"></a>

## FTakeDiscoveryExpressionParser::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 21 · function

```
bool FTakeDiscoveryExpressionParser::Parse()
```

AST · строки 21–43

```
24 Объявляет — TArray<FString::ElementType> FoundDelimiters;
25 Перебор — for (FString::ElementType AllowedDelimiter : AllowedDelimiters)
27   Объявляет — FString AllowedDelimiterStr;
28   Вызывает AllowedDelimiterStr.AppendChar(AllowedDelimiter)
29   Если (Format.Contains(AllowedDelimiterStr))
31     Вызывает FoundDelimiters.Add(AllowedDelimiter)
35 Объявляет — TOptional<FComponentValueMap> ComponentValueMap = ParseWithDelimiters(FoundDelimiters);
37 Если (!ComponentValueMap.IsSet())
39   Возвращает false
42 Возвращает DetermineValues(MoveTemp(ComponentValueMap.GetValue()))
```

<a id="sym-858444"></a>

## FTakeDiscoveryExpressionParser::ParseWithDelimiters

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 45 · function

```
TOptional<FTakeDiscoveryExpressionParser::FComponentValueMap> FTakeDiscoveryExpressionParser::ParseWithDelimiters(TArray<FString::ElementType> InDelimiters) const
```

AST · строки 45–73

```
47 Объявляет — TArray<FString> FormatComponents = ParseWithDelimiters(Format, InDelimiters);
49 Если (FormatComponents.IsEmpty())
51   Возвращает {}
54 Объявляет — TArray<FString> FileNameComponents = ParseWithDelimiters(FormattedValue, InDelimiters);
56 Если (FileNameComponents.IsEmpty())
58   Возвращает {}
61 Если (FormatComponents.Num() != FileNameComponents.Num())
63   Возвращает {}
66 Объявляет — FComponentValueMap ComponentValueMap;
67 Цикл — for (int32 Index = 0; Index < FileNameComponents.Num(); ++Index)
69   Вызывает ComponentValueMap.Add(FormatComponents[Index], FileNameComponents[Index])
72 Возвращает ComponentValueMap
```

<a id="sym-858445"></a>

## FTakeDiscoveryExpressionParser::ParseWithDelimiters

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 75 · function

```
TArray<FString> FTakeDiscoveryExpressionParser::ParseWithDelimiters(FString InString,const TArray<FString::ElementType> & InDelimiters,int32 InDelimiterIndex) const
```

AST · строки 75–100

```
77 Объявляет — TArray<FString> Result;
78 Если (InDelimiterIndex >= InDelimiters.Num())
80   Вызывает Result.Add(InString)
81   Возвращает Result
84 Объявляет — FString Delimiter;
85 Вызывает Delimiter.AppendChar(InDelimiters[InDelimiterIndex])
87 Объявляет — TArray<FString> HalfwaySplitComponents;
89 Вызывает InString.ParseIntoArray(HalfwaySplitComponents, *Delimiter)
91 Перебор — for (const FString& Component : HalfwaySplitComponents)
93   Перебор — for (const FString& Part : ParseWithDelimiters(Component, InDelimiters, InDelimiterIndex + 1))
95     Вызывает Result.Add(Part)
99 Возвращает Result
```

<a id="sym-858446"></a>

## FTakeDiscoveryExpressionParser::ParseWithoutDelimiters

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 103 · function

```
TOptional<FTakeDiscoveryExpressionParser::FComponentValueMap> FTakeDiscoveryExpressionParser::ParseWithoutDelimiters() const
```

AST · строки 103–109

```
105 Объявляет — FComponentValueMap ComponentValueMap;
106 Вызывает ComponentValueMap.Add(Format, FormattedValue)
108 Возвращает ComponentValueMap
```

<a id="sym-858447"></a>

## FTakeDiscoveryExpressionParser::DetermineValues

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 111 · function

```
bool FTakeDiscoveryExpressionParser::DetermineValues(FComponentValueMap InComponentValueMap)
```

AST · строки 111–142

```
113 Если (const FString* MaybeSlateName = InComponentValueMap.Find(SlateNameToken))
115   Записывает в SlateName значение *MaybeSlateName
116   Вызывает InComponentValueMap.Remove(SlateNameToken)
119 Если (const FString* MaybeTakeNumber = InComponentValueMap.Find(TakeNumberToken))
121   Записывает в TakeNumber значение FCString::Atoi(**MaybeTakeNumber)
122   Вызывает InComponentValueMap.Remove(TakeNumberToken)
125 Если (const FString* MaybeName = InComponentValueMap.Find(NameToken))
127   Записывает в Name значение *MaybeName
128   Вызывает InComponentValueMap.Remove(NameToken)
131 Вызывает InComponentValueMap.Remove(AnyToken)
133 Перебор — for (const TPair<FString, FString>& AdditionalComponentValue : InComponentValueMap)
135   Если (AdditionalComponentValue.Key != AdditionalComponentValue.Value)
137     Возвращает false
141 Возвращает true
```

<a id="sym-858448"></a>

## FTakeDiscoveryExpressionParser::GetSlateName

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 144 · function

```
FString FTakeDiscoveryExpressionParser::GetSlateName() const
```

AST · строки 144–147

```
146 Возвращает SlateName
```

<a id="sym-858449"></a>

## FTakeDiscoveryExpressionParser::GetTakeNumber

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 149 · function

```
int32 FTakeDiscoveryExpressionParser::GetTakeNumber() const
```

AST · строки 149–152

```
151 Возвращает TakeNumber
```

<a id="sym-858450"></a>

## FTakeDiscoveryExpressionParser::GetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/TakeDiscoveryExpressionParser.cpp, строка 154 · function

```
FString FTakeDiscoveryExpressionParser::GetName() const
```

AST · строки 154–157

```
156 Возвращает Name
```

<a id="sym-858451"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/VideoDeviceThumbnailExtractor.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVideoDeviceThumbnailExtractor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858452"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::FVideoDeviceThumbnailExtractor

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/VideoDeviceThumbnailExtractor.cpp, строка 20 · prototype

```
UE::CaptureManager::FVideoDeviceThumbnailExtractor::FVideoDeviceThumbnailExtractor()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858453"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ExtractThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/VideoDeviceThumbnailExtractor.cpp, строка 22 · function

```
TOptional<FTakeThumbnailData::FRawImage> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ExtractThumbnail(const FString & InCurrentFile)
```

AST · строки 22–89

```
24 Объявляет — FMediaRWManager& MediaManager = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW").Get();
26 Объявляет — TArray<FColor> Thumbnail;
27 Объявляет — int32 Width = 0;
28 Объявляет — int32 Height = 0;
31 Объявляет — const UCaptureManagerSettings* Settings = GetDefault<UCaptureManagerSettings>();
32 Если (Settings->bEnableThirdPartyEncoder)
34   Записывает в Thumbnail значение ObtainThumbnailFromThirdPartyEncoder(Settings->ThirdPartyEncoder.FilePath, InCurrentFile)
36   Если (Thumbnail.IsEmpty())
38     Возвращает {}
43   Записывает в Width значение ThirdPartyEncoderThumbnailWidth
44   Записывает в Height значение Thumbnail.Num() / Width
46 Иначе
48   Объявляет — TValueOrError<TUniquePtr<IVideoReader>, FText> VideoReaderResult = MediaManager.CreateVideoReader(InCurrentFile);
49   Если (VideoReaderResult.HasValue())
51     Объявляет — TUniquePtr<IVideoReader> VideoReader = VideoReaderResult.StealValue();
52     Объявляет — TValueOrError<TUniquePtr<UE::CaptureManager::FMediaTextureSample>, FText> TextureSampleResult = VideoReader->Next();
53     Если (TextureSampleResult.HasValue())
55       Объявляет — const UE::CaptureManager::FMediaTextureSample* Sample = TextureSampleResult.GetValue().Get();
57       Если (Sample)
59         Записывает в Thumbnail значение ConvertThumbnailFromSample(Sample)
60         Записывает в Width значение Sample->Dimensions.X
61         Записывает в Height значение Sample->Dimensions.Y
64     Иначе
66       Объявляет — FText ErrorText = TextureSampleResult.StealError();
67       Вызывает UE_LOGF(LogVideoDeviceThumbnailExtractor, Warning, "Couldn't obtain the thumbnail from the video %ls : %ls", *InCurrentFile, *ErrorText.ToString())
70   Иначе
72     Объявляет — FText ErrorText = VideoReaderResult.StealError();
73     Вызывает UE_LOGF(LogVideoDeviceThumbnailExtractor, Warning, "Couldn't open video file %ls : %ls", *InCurrentFile, *ErrorText.ToString())
77 Если (Thumbnail.IsEmpty())
79   Возвращает {}
82 Объявляет — FTakeThumbnailData::FRawImage RawImage;
83 Записывает в RawImage.DecompressedImageData значение MoveTemp(Thumbnail)
84 Записывает в RawImage.Width значение Width
85 Записывает в RawImage.Height значение Height
86 Записывает в RawImage.Format значение ERawImageFormat::BGRA8
88 Возвращает RawImage
```

<a id="sym-858454"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ConvertThumbnailFromSample

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/VideoDeviceThumbnailExtractor.cpp, строка 91 · function

```
TArray<FColor> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ConvertThumbnailFromSample(const FMediaTextureSample * InSample)
```

AST · строки 91–172

```
93 Объявляет — EMediaTexturePixelFormat SampleFormat = InSample->CurrentFormat;
94 Объявляет — const TArray<uint8>& Buffer = InSample->Buffer;
96 Объявляет — TArray<FColor> ThumbnailRawColorData;
97 Выбор ветви — switch (SampleFormat)
99   Ветка EMediaTexturePixelFormat::U8_Mono
101     Вызывает ThumbnailRawColorData.Reserve(Buffer.Num())
102     Перебор — for (const uint8& Value : Buffer)
104       Вызывает ThumbnailRawColorData.Add(FColor(Value, Value, Value))
106     Выходит из ближайшего цикла или switch — break;
108   Ветка EMediaTexturePixelFormat::U8_RGB
110     Объявляет — const int32 NumChannels = 3;
111     Вызывает check(Buffer.Num() % NumChannels == 0)
113     Вызывает ThumbnailRawColorData.Reserve(Buffer.Num() / NumChannels)
114     Цикл — for (int32 ValueIndex = 0; ValueIndex < Buffer.Num(); ValueIndex += NumChannels)
116       Вызывает ThumbnailRawColorData.Add(FColor(Buffer[ValueIndex], Buffer[ValueIndex + 1], Buffer[ValueIndex + 2]))
118     Выходит из ближайшего цикла или switch — break;
120   Ветка EMediaTexturePixelFormat::U8_BGR
122     Объявляет — const int32 NumChannels = 3;
123     Вызывает check(Buffer.Num() % NumChannels == 0)
125     Вызывает ThumbnailRawColorData.Reserve(Buffer.Num() / NumChannels)
126     Цикл — for (int32 ValueIndex = 0; ValueIndex < Buffer.Num(); ValueIndex += NumChannels)
128       Вызывает ThumbnailRawColorData.Add(FColor(Buffer[ValueIndex + 2], Buffer[ValueIndex + 1], Buffer[ValueIndex]))
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EMediaTexturePixelFormat::U8_RGBA
134     Объявляет — const int32 NumChannels = 4;
135     Вызывает check(Buffer.Num() % NumChannels == 0)
137     Вызывает ThumbnailRawColorData.Reserve(Buffer.Num() / NumChannels)
138     Цикл — for (int32 ValueIndex = 0; ValueIndex < Buffer.Num(); ValueIndex += NumChannels)
140       Вызывает ThumbnailRawColorData.Add(FColor(Buffer[ValueIndex], Buffer[ValueIndex + 1], Buffer[ValueIndex + 2], Buffer[ValueIndex + 3]))
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EMediaTexturePixelFormat::U8_BGRA
146     Объявляет — const int32 NumChannels = 4;
147     Вызывает check(Buffer.Num() % NumChannels == 0)
149     Вызывает ThumbnailRawColorData.Reserve(Buffer.Num() / NumChannels)
150     Цикл — for (int32 ValueIndex = 0; ValueIndex < Buffer.Num(); ValueIndex += NumChannels)
152       Вызывает ThumbnailRawColorData.Add(FColor(Buffer[ValueIndex + 2], Buffer[ValueIndex + 1], Buffer[ValueIndex], Buffer[ValueIndex + 3]))
154     Выходит из ближайшего цикла или switch — break;
156   Ветка EMediaTexturePixelFormat::U8_I420
157     Записывает в ThumbnailRawColorData значение UE::CaptureManager::UEConvertI420ToBGRA(InSample)
158     Выходит из ближайшего цикла или switch — break;
159   Ветка EMediaTexturePixelFormat::U8_NV12
160     Записывает в ThumbnailRawColorData значение UE::CaptureManager::UEConvertNV12ToBGRA(InSample)
161     Выходит из ближайшего цикла или switch — break;
162   Ветка EMediaTexturePixelFormat::U8_YUY2
163     Записывает в ThumbnailRawColorData значение UE::CaptureManager::UEConvertYUY2ToBGRA(InSample)
164     Выходит из ближайшего цикла или switch — break;
165   Ветка default
167     Вызывает UE_LOGF(LogVideoDeviceThumbnailExtractor, Warning, "Unsupported image format")
171 Возвращает ThumbnailRawColorData
```

<a id="sym-858455"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ObtainThumbnailFromThirdPartyEncoder

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Private/Utils/VideoDeviceThumbnailExtractor.cpp, строка 174 · function

```
TArray<FColor> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ObtainThumbnailFromThirdPartyEncoder(const FString & InEncoderPath,const FString & InCurrentFile)
```

AST · строки 174–206

```
176 Объявляет — FString ScaleArg = FString::Printf(TEXT("scale=%d:-1"), ThirdPartyEncoderThumbnailWidth);
178 Объявляет — FString CommandLineArgs = FString::Format(TEXT("-hide_banner -loglevel error -i \"{0}\" -map v:0 -vf \"thumbnail=2, {1}\" -frames:v 1 -f rawvideo -pix_fmt rgb24 -"), { InCurrentFile, ScaleArg });
180 Объявляет — FProcessRunnerResult RunnerResult = FProcessRunner::Run(InEncoderPath, CommandLineArgs);
182 Если (!RunnerResult.HasValue())
184   Возвращает TArray<FColor>()
187 Объявляет — TArray<uint8> ThumbnailRawData = RunnerResult.StealValue();
188 Объявляет — int32 ThumbnailNumBytes = ThumbnailRawData.Num();
190 Объявляет — constexpr int32 NumChannels = 3;
191 Если (ThumbnailNumBytes % NumChannels != 0)
193   Вызывает UE_LOGF(LogVideoDeviceThumbnailExtractor, Warning, "Thumbnail raw data is malformed and the byte count is not a multiple of %d. Num bytes is %d", NumChannels, ThumbnailNumBytes)
194   Возвращает TArray<FColor>()
197 Объявляет — TArray<FColor> ThumbnailRawColorData;
198 Вызывает ThumbnailRawColorData.Reserve(ThumbnailNumBytes / NumChannels)
200 Цикл — for (int32 ValueIndex = 0; ValueIndex < ThumbnailNumBytes; ValueIndex += NumChannels)
202   Вызывает ThumbnailRawColorData.Add(FColor(ThumbnailRawData[ValueIndex], ThumbnailRawData[ValueIndex + 1], ThumbnailRawData[ValueIndex + 2]))
205 Возвращает ThumbnailRawColorData
```

<a id="sym-858456"></a>

## FTakeDiscoveryExpression::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 19 · function

```
FTakeDiscoveryExpression FTakeDiscoveryExpression::operator =(const FString & InValue)
```

AST · строки 19–23

```
21 Записывает в Value значение InValue
22 Возвращает *this
```

<a id="sym-858457"></a>

## FTakeDiscoveryExpressionCustomization::FTakeDiscoveryExpressionCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 29 · prototype

```
FTakeDiscoveryExpressionCustomization::FTakeDiscoveryExpressionCustomization()
```

[Разбор связанной реализации](symbols-0859.md#sym-858412)

<a id="sym-858458"></a>

## FTakeDiscoveryExpressionCustomization::CustomizeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 31 · prototype

```
void FTakeDiscoveryExpressionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0859.md#sym-858413)

<a id="sym-858459"></a>

## FTakeDiscoveryExpressionCustomization::CustomizeChildren

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 32 · prototype

```
void FTakeDiscoveryExpressionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0859.md#sym-858414)

<a id="sym-858460"></a>

## FTakeDiscoveryExpressionCustomization::OnGetExpressionValue

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 35 · prototype

```
FText FTakeDiscoveryExpressionCustomization::OnGetExpressionValue() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858416)

<a id="sym-858461"></a>

## FTakeDiscoveryExpressionCustomization::OnExpressionValidate

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 36 · prototype

```
bool FTakeDiscoveryExpressionCustomization::OnExpressionValidate(const FText & InText,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0859.md#sym-858417)

<a id="sym-858462"></a>

## FTakeDiscoveryExpressionCustomization::OnExpressionCommited

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 37 · prototype

```
void FTakeDiscoveryExpressionCustomization::OnExpressionCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0859.md#sym-858418)

<a id="sym-858463"></a>

## FTakeDiscoveryExpressionCustomization::IsReadOnly

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 38 · prototype

```
bool FTakeDiscoveryExpressionCustomization::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858419)

<a id="sym-858464"></a>

## FTakeDiscoveryExpressionCustomization::ValidateExpression

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Customizations/TakeDiscoveryExpressionCustomization.h, строка 39 · prototype

```
TOptional<FText> FTakeDiscoveryExpressionCustomization::ValidateExpression(const FString & InTokens)
```

[Разбор связанной реализации](symbols-0859.md#sym-858415)

<a id="sym-858465"></a>

## FTakeDiscoveryExpressionParser::FTakeDiscoveryExpressionParser

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 16 · prototype

```
FTakeDiscoveryExpressionParser::FTakeDiscoveryExpressionParser(const FString & InFormat,const FString & InFormattedValue,const TArray<FString::ElementType> & InDelimiters)
```

[Разбор связанной реализации](symbols-0859.md#sym-858442)

<a id="sym-858466"></a>

## FTakeDiscoveryExpressionParser::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 18 · prototype

```
bool FTakeDiscoveryExpressionParser::Parse()
```

[Разбор связанной реализации](symbols-0859.md#sym-858443)

<a id="sym-858467"></a>

## FTakeDiscoveryExpressionParser::GetSlateName

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 20 · prototype

```
FString FTakeDiscoveryExpressionParser::GetSlateName() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858448)

<a id="sym-858468"></a>

## FTakeDiscoveryExpressionParser::GetTakeNumber

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 21 · prototype

```
int32 FTakeDiscoveryExpressionParser::GetTakeNumber() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858449)

<a id="sym-858469"></a>

## FTakeDiscoveryExpressionParser::GetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 22 · prototype

```
FString FTakeDiscoveryExpressionParser::GetName() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858450)

<a id="sym-858470"></a>

## FTakeDiscoveryExpressionParser::ParseWithDelimiters

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 28 · prototype

```
TOptional<FComponentValueMap> FTakeDiscoveryExpressionParser::ParseWithDelimiters(TArray<FString::ElementType> InDelimiters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-858471"></a>

## FTakeDiscoveryExpressionParser::ParseWithoutDelimiters

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 29 · prototype

```
TOptional<FComponentValueMap> FTakeDiscoveryExpressionParser::ParseWithoutDelimiters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-858472"></a>

## FTakeDiscoveryExpressionParser::ParseWithDelimiters

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 30 · prototype

```
TArray<FString> FTakeDiscoveryExpressionParser::ParseWithDelimiters(FString InString,const TArray<FString::ElementType> & InDelimiters,int32 InDelimiterIndex=0) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858445)

<a id="sym-858473"></a>

## FTakeDiscoveryExpressionParser::DetermineValues

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/TakeDiscoveryExpressionParser.h, строка 32 · prototype

```
bool FTakeDiscoveryExpressionParser::DetermineValues(FComponentValueMap InComponentValueMap)
```

[Разбор связанной реализации](symbols-0859.md#sym-858447)

<a id="sym-858474"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::FVideoDeviceThumbnailExtractor

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/VideoDeviceThumbnailExtractor.h, строка 20 · prototype

```
UE_INTERNAL UE_API UE::CaptureManager::FVideoDeviceThumbnailExtractor::FVideoDeviceThumbnailExtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-858475"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ExtractThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/VideoDeviceThumbnailExtractor.h, строка 22 · prototype

```
UE_INTERNAL UE_API TOptional<FTakeThumbnailData::FRawImage> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ExtractThumbnail(const FString & InCurrentFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-858476"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ConvertThumbnailFromSample

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/VideoDeviceThumbnailExtractor.h, строка 26 · prototype

```
TArray<FColor> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ConvertThumbnailFromSample(const struct FMediaTextureSample * InSample)
```

[Разбор связанной реализации](symbols-0859.md#sym-858454)

<a id="sym-858477"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ObtainThumbnailFromThirdPartyEncoder

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/VideoDeviceThumbnailExtractor.h, строка 30 · prototype

```
TArray<FColor> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ObtainThumbnailFromThirdPartyEncoder(const FString & InEncoderPath,const FString & InCurrentFile)
```

[Разбор связанной реализации](symbols-0859.md#sym-858455)

<a id="sym-858478"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::RunProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/VideoDeviceThumbnailExtractor.h, строка 32 · prototype

```
TArray<uint8> UE::CaptureManager::FVideoDeviceThumbnailExtractor::RunProcess(const FString & InProcessName,const FString & InProcessArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-858479"></a>

## UE::CaptureManager::FVideoDeviceThumbnailExtractor::ReadFromPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/Public/Utils/VideoDeviceThumbnailExtractor.h, строка 33 · prototype

```
TArray<uint8> UE::CaptureManager::FVideoDeviceThumbnailExtractor::ReadFromPipe(void * InPipe)
```

Реализация для этой записи пока не установлена.

<a id="sym-858480"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 10 · function

```
void UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch(UCaptureManagerDeviceSession * Session,const TArray<FCaptureManagerDeviceTakeInfo> & Takes,FString DownloadRootDirectory,FCaptureManagerBatchDownloadTakeResult OnTakeSuccess,FCaptureManagerBatchDownloadTakeFailed OnTakeFailed,FCaptureManagerDeviceDownloadProgress OnTakeProgress,FCaptureManagerBatchDownloadComplete OnAllComplete)
```

AST · строки 10–151

```
19 Если (!Session)
21   Объявляет — const int32 TakeCount = Takes.Num();
22   Объявляет — TArray<FString> TakeNames;
23   Вызывает TakeNames.Reserve(TakeCount)
24   Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
26     Вызывает TakeNames.Add(Take.TakeName)
28   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeFailed, OnAllComplete, TakeNames = MoveTemp(TakeNames), TakeCount]() { const FText ErrorMessage = LOCTEXT("NullSessionBatch", "Session is null"); for (int32 Index = 0; Index < TakeCount; ++Index) { OnTakeFailed.ExecuteIfBound(nullptr, TakeNames[Index], ECaptureManagerDeviceError::InvalidArgument, ErrorMessage, TakeCount - Index - 1); } OnAllComplete.ExecuteIfBound(nullptr, 0, TakeCount); } )
39   Завершает вызов без значения
42 Если (Takes.IsEmpty())
44   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnAllComplete, Session]() { OnAllComplete.ExecuteIfBound(Session, 0, 0); } )
50   Завершает вызов без значения
53 Объявляет — TStrongObjectPtr<UCaptureManagerDeviceSession> StrongSession(Session);
54 Объявляет — TArray<FString> Names;
55 Вызывает Names.Reserve(Takes.Num())
56 Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
58   Вызывает Names.Add(Take.TakeName)
61 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [StrongSession = MoveTemp(StrongSession), Names = MoveTemp(Names), DownloadRootDirectory = MoveTemp(DownloadRootDirectory), OnTakeSuccess = MoveTemp(OnTakeSuccess), OnTakeFailed = MoveTemp(OnTakeFailed), OnTakeProgress = MoveTemp(OnTakeProgress), OnAllComplete = MoveTemp(OnAllComplete)]() mutable { StrongSession->ClearDownloadCancelRequest(); int32 SucceededCount = 0; int32 FailedCount = 0; const int32 TotalCount = Names.Num(); UCaptureManagerDeviceSession* SessionPtr = StrongSession.Get(); auto ReportSkippedTakes = [&OnTakeFailed, &StrongSession, &Names, &FailedCount, TotalCount](int32 StartIndex, ECaptureManagerDeviceError ErrorCode, const FText& ErrorMessage) { for (int32 SkipIndex = StartIndex; SkipIndex < TotalCount; ++SkipIndex) { ++FailedCount; FString SkippedName = Names[SkipIndex]; int32 SkipRemaining = TotalCount - SkipIndex - 1; ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeFailed, StrongSession, ErrorCode, SkippedName = MoveTemp(SkippedName), ErrorMessage, SkipRemaining]() { OnTakeFailed.ExecuteIfBound(StrongSession.Get(), SkippedName, ErrorCode, ErrorMessage, SkipRemaining); } ); } }; for (int32 Index = 0; Index < TotalCount; ++Index) { if (StrongSession->IsDownloadCancelRequested()) { ReportSkippedTakes(Index, ECaptureManagerDeviceError::Canceled, LOCTEXT("BatchCanceled", "Batch canceled")); break; } const FString& TakeName = Names[Index]; const int32 RemainingCount = TotalCount - Index - 1; UCaptureManagerDeviceSession::FOnDownloadProgress ProgressCallback; if (OnTakeProgress.IsBound()) { ProgressCallback = [OnTakeProgress, SessionPtr, TakeName](float Progress) { OnTakeProgress.ExecuteIfBound(SessionPtr, TakeName, Progress); }; } FString TakeDirectory; FText ErrorMessage; ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError; const bool bSuccess = StrongSession->DownloadTake( TakeName, DownloadRootDirectory, TakeDirectory, ErrorCode, ErrorMessage, MoveTemp(ProgressCallback)); if (bSuccess) { ++SucceededCount; ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeSuccess, StrongSession, TakeName, TakeDirectory = MoveTemp(TakeDirectory), RemainingCount]() { OnTakeSuccess.ExecuteIfBound(StrongSession.Get(), TakeName, TakeDirectory, RemainingCount); } ); } else { ++FailedCount; ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeFailed, StrongSession, TakeName, ErrorCode, ErrorMessage = MoveTemp(ErrorMessage), RemainingCount]() { OnTakeFailed.ExecuteIfBound(StrongSession.Get(), TakeName, ErrorCode, ErrorMessage, RemainingCount); } ); if (ErrorCode == ECaptureManagerDeviceError::Canceled || ErrorCode == ECaptureManagerDeviceError::Disconnected) { ReportSkippedTakes(Index + 1, ErrorCode, LOCTEXT("BatchAborted", "Batch aborted")); break; } } } ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnAllComplete, StrongSession, SucceededCount, FailedCount]() { OnAllComplete.ExecuteIfBound(StrongSession.Get(), SucceededCount, FailedCount); } ); } )
```

<a id="sym-858481"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 30 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620102()
```

Лямбда AST · строки 30–37

```
29 Захват лямбды — [OnTakeFailed, OnAllComplete, TakeNames = MoveTemp(TakeNames), TakeCount]
31 Объявляет — const FText ErrorMessage = LOCTEXT("NullSessionBatch", "Session is null");
32 Цикл — for (int32 Index = 0; Index < TakeCount; ++Index)
34   Вызывает OnTakeFailed.ExecuteIfBound(nullptr, TakeNames[Index], ECaptureManagerDeviceError::InvalidArgument, ErrorMessage, TakeCount - Index - 1)
36 Вызывает OnAllComplete.ExecuteIfBound(nullptr, 0, TakeCount)
```

<a id="sym-858482"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 46 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620202()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [OnAllComplete, Session]
47 Вызывает OnAllComplete.ExecuteIfBound(Session, 0, 0)
```

<a id="sym-858483"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 64 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302()
```

Лямбда AST · строки 64–149

```
62 Захват лямбды — [StrongSession = MoveTemp(StrongSession), Names = MoveTemp(Names), DownloadRootDirectory = MoveTemp(DownloadRootDirectory), OnTakeSuccess = MoveTemp(OnTakeSuccess), OnTakeFailed = MoveTemp(OnTakeFailed), OnTakeProgress = MoveTemp(OnTakeProgress), OnAllComplete = MoveTemp(OnAllComplete)]
65 Вызывает StrongSession->ClearDownloadCancelRequest()
67 Объявляет — int32 SucceededCount = 0;
68 Объявляет — int32 FailedCount = 0;
69 Объявляет — const int32 TotalCount = Names.Num();
70 Объявляет — UCaptureManagerDeviceSession* SessionPtr = StrongSession.Get();
72 Объявляет — auto ReportSkippedTakes = [&OnTakeFailed, &StrongSession, &Names, &FailedCount, TotalCount](int32 StartIndex, ECaptureManagerDeviceError ErrorCode, const FText& ErrorMessage) { for (int32 SkipIndex = StartIndex; SkipIndex < TotalCount; ++SkipIndex) { ++FailedCount; FString SkippedName = Names[SkipIndex]; int32 SkipRemaining = TotalCount - SkipIndex - 1; ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeFailed, StrongSession, ErrorCode, SkippedName = MoveTemp(SkippedName), ErrorMessage, SkipRemaining]() { OnTakeFailed.ExecuteIfBound(StrongSession.Get(), SkippedName, ErrorCode, ErrorMessage, SkipRemaining); } ); } };
88 Цикл — for (int32 Index = 0; Index < TotalCount; ++Index)
90   Если (StrongSession->IsDownloadCancelRequested())
92     Вызывает ReportSkippedTakes(Index, ECaptureManagerDeviceError::Canceled, LOCTEXT("BatchCanceled", "Batch canceled"))
93     Выходит из ближайшего цикла или switch — break;
96   Объявляет — const FString& TakeName = Names[Index];
97   Объявляет — const int32 RemainingCount = TotalCount - Index - 1;
99   Объявляет — UCaptureManagerDeviceSession::FOnDownloadProgress ProgressCallback;
100   Если (OnTakeProgress.IsBound())
102     Записывает в ProgressCallback значение [OnTakeProgress, SessionPtr, TakeName](float Progress) { OnTakeProgress.ExecuteIfBound(SessionPtr, TakeName, Progress); }
108   Объявляет — FString TakeDirectory;
109   Объявляет — FText ErrorMessage;
110   Объявляет — ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError;
111   Объявляет — const bool bSuccess = StrongSession->DownloadTake( TakeName, DownloadRootDirectory, TakeDirectory, ErrorCode, ErrorMessage, MoveTemp(ProgressCallback));
114   Если (bSuccess)
116     Операция — ++SucceededCount
117     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeSuccess, StrongSession, TakeName, TakeDirectory = MoveTemp(TakeDirectory), RemainingCount]() { OnTakeSuccess.ExecuteIfBound(StrongSession.Get(), TakeName, TakeDirectory, RemainingCount); } )
124   Иначе
126     Операция — ++FailedCount
127     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeFailed, StrongSession, TakeName, ErrorCode, ErrorMessage = MoveTemp(ErrorMessage), RemainingCount]() { OnTakeFailed.ExecuteIfBound(StrongSession.Get(), TakeName, ErrorCode, ErrorMessage, RemainingCount); } )
134     Если (ErrorCode == ECaptureManagerDeviceError::Canceled || ErrorCode == ECaptureManagerDeviceError::Disconnected)
137       Вызывает ReportSkippedTakes(Index + 1, ErrorCode, LOCTEXT("BatchAborted", "Batch aborted"))
138       Выходит из ближайшего цикла или switch — break;
143 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnAllComplete, StrongSession, SucceededCount, FailedCount]() { OnAllComplete.ExecuteIfBound(StrongSession.Get(), SucceededCount, FailedCount); } )
```

<a id="sym-858484"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 73 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620402(int32 StartIndex, ECaptureManagerDeviceError ErrorCode, const FText& ErrorMessage)
```

Лямбда AST · строки 73–86

```
72 Захват лямбды — [&OnTakeFailed, &StrongSession, &Names, &FailedCount, TotalCount]
74 Цикл — for (int32 SkipIndex = StartIndex; SkipIndex < TotalCount; ++SkipIndex)
76   Операция — ++FailedCount
77   Объявляет — FString SkippedName = Names[SkipIndex];
78   Объявляет — int32 SkipRemaining = TotalCount - SkipIndex - 1;
79   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnTakeFailed, StrongSession, ErrorCode, SkippedName = MoveTemp(SkippedName), ErrorMessage, SkipRemaining]() { OnTakeFailed.ExecuteIfBound(StrongSession.Get(), SkippedName, ErrorCode, ErrorMessage, SkipRemaining); } )
```

<a id="sym-858485"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620402::__anon6ff324620502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 81 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620402::__anon6ff324620502()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [OnTakeFailed, StrongSession, ErrorCode, SkippedName = MoveTemp(SkippedName), ErrorMessage, SkipRemaining]
82 Вызывает OnTakeFailed.ExecuteIfBound(StrongSession.Get(), SkippedName, ErrorCode, ErrorMessage, SkipRemaining)
```

<a id="sym-858486"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620602

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 103 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620602(float Progress)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [OnTakeProgress, SessionPtr, TakeName]
104 Вызывает OnTakeProgress.ExecuteIfBound(SessionPtr, TakeName, Progress)
```

<a id="sym-858487"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620702

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 119 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620702()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [OnTakeSuccess, StrongSession, TakeName, TakeDirectory = MoveTemp(TakeDirectory), RemainingCount]
120 Вызывает OnTakeSuccess.ExecuteIfBound(StrongSession.Get(), TakeName, TakeDirectory, RemainingCount)
```

<a id="sym-858488"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620802

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 129 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620802()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [OnTakeFailed, StrongSession, TakeName, ErrorCode, ErrorMessage = MoveTemp(ErrorMessage), RemainingCount]
130 Вызывает OnTakeFailed.ExecuteIfBound(StrongSession.Get(), TakeName, ErrorCode, ErrorMessage, RemainingCount)
```

<a id="sym-858489"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620902

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 145 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch::__anon6ff324620302::__anon6ff324620902()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [OnAllComplete, StrongSession, SucceededCount, FailedCount]
146 Вызывает OnAllComplete.ExecuteIfBound(StrongSession.Get(), SucceededCount, FailedCount)
```

<a id="sym-858490"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatchSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 153 · function

```
TArray<FCaptureManagerBatchDownloadResult> UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatchSync(UCaptureManagerDeviceSession * Session,const TArray<FCaptureManagerDeviceTakeInfo> & Takes,const FString & DownloadRootDirectory)
```

AST · строки 153–205

```
158 Объявляет — TArray<FCaptureManagerBatchDownloadResult> Results;
160 Если (!Session || Takes.IsEmpty())
162   Возвращает Results
165 Вызывает Session->ClearDownloadCancelRequest()
166 Вызывает Results.Reserve(Takes.Num())
168 Объявляет — auto SkipRemaining = [&Results, &Takes](int32 StartIndex, ECaptureManagerDeviceError ErrorCode, const FText& ErrorMessage) { for (int32 Index = StartIndex; Index < Takes.Num(); ++Index) { FCaptureManagerBatchDownloadResult& Skipped = Results.AddDefaulted_GetRef(); Skipped.TakeName = Takes[Index].TakeName; Skipped.ErrorCode = ErrorCode; Skipped.ErrorMessage = ErrorMessage; } };
179 Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
181   Объявляет — const FString& TakeName = Take.TakeName;
183   Если (Session->IsDownloadCancelRequested())
185     Вызывает SkipRemaining(Results.Num(), ECaptureManagerDeviceError::Canceled, LOCTEXT("BatchSyncCanceled", "Batch canceled"))
186     Выходит из ближайшего цикла или switch — break;
189   Объявляет — FCaptureManagerBatchDownloadResult& Result = Results.AddDefaulted_GetRef();
190   Записывает в Result.TakeName значение TakeName
192   Записывает в Result.bSuccess значение Session->DownloadTake( TakeName, DownloadRootDirectory, Result.TakeDirectoryPath, Result.ErrorCode, Result.ErrorMessage)
196   Если (Result.ErrorCode == ECaptureManagerDeviceError::Canceled || Result.ErrorCode == ECaptureManagerDeviceError::Disconnected)
199     Вызывает SkipRemaining(Results.Num(), Result.ErrorCode, LOCTEXT("BatchSyncAborted", "Batch aborted"))
200     Выходит из ближайшего цикла или switch — break;
204 Возвращает Results
```

<a id="sym-858491"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatchSync::__anon6ff324620a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 169 · function

```
UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatchSync::__anon6ff324620a02(int32 StartIndex, ECaptureManagerDeviceError ErrorCode, const FText& ErrorMessage)
```

Лямбда AST · строки 169–177

```
168 Захват лямбды — [&Results, &Takes]
170 Цикл — for (int32 Index = StartIndex; Index < Takes.Num(); ++Index)
172   Объявляет — FCaptureManagerBatchDownloadResult& Skipped = Results.AddDefaulted_GetRef();
173   Записывает в Skipped.TakeName значение Takes[Index].TakeName
174   Записывает в Skipped.ErrorCode значение ErrorCode
175   Записывает в Skipped.ErrorMessage значение ErrorMessage
```

<a id="sym-858492"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::CancelBatchDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.cpp, строка 207 · function

```
void UCaptureManagerDeviceBatchDownloadLibrary::CancelBatchDownload(UCaptureManagerDeviceSession * Session)
```

AST · строки 207–214

```
210 Если (Session)
212   Вызывает Session->CancelAllDownloads()
```

<a id="sym-858493"></a>

## DECLARE_DYNAMIC_DELEGATE_FourParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.h, строка 11 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FourParams(FCaptureManagerBatchDownloadTakeResult,UCaptureManagerDeviceSession *,Session,FString,TakeName,FString,TakeDirectoryPath,int32,RemainingCount)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerBatchDownloadTakeResult,UCaptureManagerDeviceSession *,Session,FString,TakeName,FString,TakeDirectoryPath,int32,RemainingCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:79  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-858494"></a>

## DECLARE_DYNAMIC_DELEGATE_FiveParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.h, строка 13 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FiveParams(FCaptureManagerBatchDownloadTakeFailed,UCaptureManagerDeviceSession *,Session,FString,TakeName,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage,int32,RemainingCount)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerBatchDownloadTakeFailed,UCaptureManagerDeviceSession *,Session,FString,TakeName,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage,int32,RemainingCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:88  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-858495"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.h, строка 15 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerBatchDownloadComplete,UCaptureManagerDeviceSession *,Session,int32,SucceededCount,int32,FailedCount)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerBatchDownloadComplete,UCaptureManagerDeviceSession *,Session,int32,SucceededCount,int32,FailedCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858496"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.h, строка 60 · prototype

```
void UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatch(UCaptureManagerDeviceSession * Session,const TArray<FCaptureManagerDeviceTakeInfo> & Takes,FString DownloadRootDirectory,FCaptureManagerBatchDownloadTakeResult OnTakeSuccess,FCaptureManagerBatchDownloadTakeFailed OnTakeFailed,FCaptureManagerDeviceDownloadProgress OnTakeProgress,FCaptureManagerBatchDownloadComplete OnAllComplete)
```

[Разбор связанной реализации](symbols-0859.md#sym-858480)

<a id="sym-858497"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatchSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.h, строка 81 · prototype

```
TArray<FCaptureManagerBatchDownloadResult> UCaptureManagerDeviceBatchDownloadLibrary::DownloadDeviceTakesBatchSync(UCaptureManagerDeviceSession * Session,const TArray<FCaptureManagerDeviceTakeInfo> & Takes,const FString & DownloadRootDirectory)
```

[Разбор связанной реализации](symbols-0859.md#sym-858490)

<a id="sym-858498"></a>

## UCaptureManagerDeviceBatchDownloadLibrary::CancelBatchDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBatchDownloadLibrary.h, строка 95 · prototype

```
void UCaptureManagerDeviceBatchDownloadLibrary::CancelBatchDownload(UCaptureManagerDeviceSession * Session)
```

[Разбор связанной реализации](symbols-0859.md#sym-858492)

<a id="sym-858499"></a>

## ResolveDeviceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 10 · function

```
FString ResolveDeviceName(const FString & DeviceName,const FString & IpAddress,int32 Port)
```

AST · строки 10–15

```
12 Возвращает DeviceName.IsEmpty() ? FString::Printf(TEXT("%s:%d"), *IpAddress, Port) : DeviceName
```

<a id="sym-858500"></a>

## UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 17 · function

```
void UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice(FString DeviceName,FString IpAddress,int32 Port,int32 TimeoutSeconds,FCaptureManagerDeviceConnected OnSuccess,FCaptureManagerDeviceConnectFailed OnFailure)
```

AST · строки 17–62

```
25 Объявляет — FString ResolvedName = ResolveDeviceName(DeviceName, IpAddress, Port);
27 Объявляет — UCaptureManagerDeviceSession* Session = NewObject<UCaptureManagerDeviceSession>();
28 Записывает в Session->Name значение ResolvedName
29 Объявляет — TStrongObjectPtr<UCaptureManagerDeviceSession> StrongSession(Session);
31 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [StrongSession = MoveTemp(StrongSession), ResolvedName = MoveTemp(ResolvedName), IpAddress = MoveTemp(IpAddress), Port, TimeoutSeconds, OnSuccess = MoveTemp(OnSuccess), OnFailure = MoveTemp(OnFailure)]() mutable { ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError; FText ErrorMessage; const bool bConnected = StrongSession->Connect( IpAddress, Port, TimeoutSeconds, ErrorCode, ErrorMessage); TStrongObjectPtr<UCaptureManagerDeviceSession> ResultSession; if (bConnected) { ResultSession = MoveTemp(StrongSession); } ExecuteOnGameThread(UE_SOURCE_LOCATION, [ResultSession = MoveTemp(ResultSession), ResolvedName = MoveTemp(ResolvedName), ErrorCode, ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]() { if (ResultSession.IsValid()) { OnSuccess.ExecuteIfBound(ResultSession.Get()); } else { OnFailure.ExecuteIfBound(ResolvedName, ErrorCode, ErrorMessage); } } ); } )
```

<a id="sym-858501"></a>

## UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice::__anon46df7bfd0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 34 · function

```
UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice::__anon46df7bfd0102()
```

Лямбда AST · строки 34–60

```
32 Захват лямбды — [StrongSession = MoveTemp(StrongSession), ResolvedName = MoveTemp(ResolvedName), IpAddress = MoveTemp(IpAddress), Port, TimeoutSeconds, OnSuccess = MoveTemp(OnSuccess), OnFailure = MoveTemp(OnFailure)]
35 Объявляет — ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError;
36 Объявляет — FText ErrorMessage;
37 Объявляет — const bool bConnected = StrongSession->Connect( IpAddress, Port, TimeoutSeconds, ErrorCode, ErrorMessage);
40 Объявляет — TStrongObjectPtr<UCaptureManagerDeviceSession> ResultSession;
41 Если (bConnected)
43   Записывает в ResultSession значение MoveTemp(StrongSession)
46 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ResultSession = MoveTemp(ResultSession), ResolvedName = MoveTemp(ResolvedName), ErrorCode, ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]() { if (ResultSession.IsValid()) { OnSuccess.ExecuteIfBound(ResultSession.Get()); } else { OnFailure.ExecuteIfBound(ResolvedName, ErrorCode, ErrorMessage); } } )
```

<a id="sym-858502"></a>

## UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice::__anon46df7bfd0102::__anon46df7bfd0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 49 · function

```
UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice::__anon46df7bfd0102::__anon46df7bfd0202()
```

Лямбда AST · строки 49–58

```
47 Захват лямбды — [ResultSession = MoveTemp(ResultSession), ResolvedName = MoveTemp(ResolvedName), ErrorCode, ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]
50 Если (ResultSession.IsValid())
52   Вызывает OnSuccess.ExecuteIfBound(ResultSession.Get())
54 Иначе
56   Вызывает OnFailure.ExecuteIfBound(ResolvedName, ErrorCode, ErrorMessage)
```

<a id="sym-858503"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 64 · function

```
void UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes(UCaptureManagerDeviceSession * Session,FCaptureManagerDeviceGetTakesResult OnSuccess,FCaptureManagerDeviceGetTakesFailed OnFailure)
```

AST · строки 64–104

```
69 Если (!Session)
71   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnFailure]() { OnFailure.ExecuteIfBound(nullptr, ECaptureManagerDeviceError::InvalidArgument, LOCTEXT("NullSessionGetTakes", "Session is null")); } )
77   Завершает вызов без значения
80 Объявляет — TStrongObjectPtr<UCaptureManagerDeviceSession> StrongSession(Session);
82 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [StrongSession = MoveTemp(StrongSession), OnSuccess = MoveTemp(OnSuccess), OnFailure = MoveTemp(OnFailure)]() mutable { ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError; FText ErrorMessage; TArray<FCaptureManagerDeviceTakeInfo> Takes = GetDeviceTakesSync(StrongSession.Get(), ErrorCode, ErrorMessage); ExecuteOnGameThread(UE_SOURCE_LOCATION, [StrongSession, ErrorCode, Takes = MoveTemp(Takes), ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]() { if (ErrorCode == ECaptureManagerDeviceError::NoError) { OnSuccess.ExecuteIfBound(StrongSession.Get(), Takes); } else { OnFailure.ExecuteIfBound(StrongSession.Get(), ErrorCode, ErrorMessage); } } ); } )
```

<a id="sym-858504"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes::__anon46df7bfd0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 73 · function

```
UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes::__anon46df7bfd0302()
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [OnFailure]
74 Вызывает OnFailure.ExecuteIfBound(nullptr, ECaptureManagerDeviceError::InvalidArgument, LOCTEXT("NullSessionGetTakes", "Session is null"))
```

<a id="sym-858505"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes::__anon46df7bfd0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 84 · function

```
UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes::__anon46df7bfd0402()
```

Лямбда AST · строки 84–102

```
83 Захват лямбды — [StrongSession = MoveTemp(StrongSession), OnSuccess = MoveTemp(OnSuccess), OnFailure = MoveTemp(OnFailure)]
85 Объявляет — ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError;
86 Объявляет — FText ErrorMessage;
87 Объявляет — TArray<FCaptureManagerDeviceTakeInfo> Takes = GetDeviceTakesSync(StrongSession.Get(), ErrorCode, ErrorMessage);
89 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [StrongSession, ErrorCode, Takes = MoveTemp(Takes), ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]() { if (ErrorCode == ECaptureManagerDeviceError::NoError) { OnSuccess.ExecuteIfBound(StrongSession.Get(), Takes); } else { OnFailure.ExecuteIfBound(StrongSession.Get(), ErrorCode, ErrorMessage); } } )
```

<a id="sym-858506"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes::__anon46df7bfd0402::__anon46df7bfd0502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 91 · function

```
UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes::__anon46df7bfd0402::__anon46df7bfd0502()
```

Лямбда AST · строки 91–100

```
90 Захват лямбды — [StrongSession, ErrorCode, Takes = MoveTemp(Takes), ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]
92 Если (ErrorCode == ECaptureManagerDeviceError::NoError)
94   Вызывает OnSuccess.ExecuteIfBound(StrongSession.Get(), Takes)
96 Иначе
98   Вызывает OnFailure.ExecuteIfBound(StrongSession.Get(), ErrorCode, ErrorMessage)
```

<a id="sym-858507"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 106 · function

```
void UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake(UCaptureManagerDeviceSession * Session,FString TakeName,FString DownloadRootDirectory,FCaptureManagerDeviceDownloadResult OnSuccess,FCaptureManagerDeviceDownloadFailed OnFailure,FCaptureManagerDeviceDownloadProgress OnProgress)
```

AST · строки 106–160

```
114 Если (!Session)
116   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnFailure, TakeName]() { OnFailure.ExecuteIfBound(nullptr, TakeName, ECaptureManagerDeviceError::InvalidArgument, LOCTEXT("NullSessionDownload", "Session is null")); } )
122   Завершает вызов без значения
125 Объявляет — TStrongObjectPtr<UCaptureManagerDeviceSession> StrongSession(Session);
127 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [StrongSession = MoveTemp(StrongSession), TakeName = MoveTemp(TakeName), DownloadRootDirectory = MoveTemp(DownloadRootDirectory), OnSuccess = MoveTemp(OnSuccess), OnFailure = MoveTemp(OnFailure), OnProgress = MoveTemp(OnProgress)]() mutable { UCaptureManagerDeviceSession::FOnDownloadProgress ProgressCallback; if (OnProgress.IsBound()) { UCaptureManagerDeviceSession* SessionPtr = StrongSession.Get(); ProgressCallback = [OnProgress, SessionPtr, TakeName](float Progress) { OnProgress.ExecuteIfBound(SessionPtr, TakeName, Progress); }; } FString TakeDirectory; FText ErrorMessage; ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError; const bool bSuccess = StrongSession->DownloadTake(TakeName, DownloadRootDirectory, TakeDirectory, ErrorCode, ErrorMessage, MoveTemp(ProgressCallback)); ExecuteOnGameThread(UE_SOURCE_LOCATION, [StrongSession, bSuccess, ErrorCode, TakeName = MoveTemp(TakeName), TakeDirectory = MoveTemp(TakeDirectory), ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]() { if (bSuccess) { OnSuccess.ExecuteIfBound(StrongSession.Get(), TakeName, TakeDirectory); } else { OnFailure.ExecuteIfBound(StrongSession.Get(), TakeName, ErrorCode, ErrorMessage); } } ); } )
```

<a id="sym-858508"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0602

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 118 · function

```
UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0602()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [OnFailure, TakeName]
119 Вызывает OnFailure.ExecuteIfBound(nullptr, TakeName, ECaptureManagerDeviceError::InvalidArgument, LOCTEXT("NullSessionDownload", "Session is null"))
```

<a id="sym-858509"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0702

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 129 · function

```
UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0702()
```

Лямбда AST · строки 129–158

```
128 Захват лямбды — [StrongSession = MoveTemp(StrongSession), TakeName = MoveTemp(TakeName), DownloadRootDirectory = MoveTemp(DownloadRootDirectory), OnSuccess = MoveTemp(OnSuccess), OnFailure = MoveTemp(OnFailure), OnProgress = MoveTemp(OnProgress)]
130 Объявляет — UCaptureManagerDeviceSession::FOnDownloadProgress ProgressCallback;
131 Если (OnProgress.IsBound())
133   Объявляет — UCaptureManagerDeviceSession* SessionPtr = StrongSession.Get();
134   Записывает в ProgressCallback значение [OnProgress, SessionPtr, TakeName](float Progress) { OnProgress.ExecuteIfBound(SessionPtr, TakeName, Progress); }
140 Объявляет — FString TakeDirectory;
141 Объявляет — FText ErrorMessage;
142 Объявляет — ECaptureManagerDeviceError ErrorCode = ECaptureManagerDeviceError::NoError;
143 Объявляет — const bool bSuccess = StrongSession->DownloadTake(TakeName, DownloadRootDirectory, TakeDirectory, ErrorCode, ErrorMessage, MoveTemp(ProgressCallback));
145 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [StrongSession, bSuccess, ErrorCode, TakeName = MoveTemp(TakeName), TakeDirectory = MoveTemp(TakeDirectory), ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]() { if (bSuccess) { OnSuccess.ExecuteIfBound(StrongSession.Get(), TakeName, TakeDirectory); } else { OnFailure.ExecuteIfBound(StrongSession.Get(), TakeName, ErrorCode, ErrorMessage); } } )
```

<a id="sym-858510"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0702::__anon46df7bfd0802

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 135 · function

```
UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0702::__anon46df7bfd0802(float Progress)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [OnProgress, SessionPtr, TakeName]
136 Вызывает OnProgress.ExecuteIfBound(SessionPtr, TakeName, Progress)
```

<a id="sym-858511"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0702::__anon46df7bfd0902

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 147 · function

```
UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake::__anon46df7bfd0702::__anon46df7bfd0902()
```

Лямбда AST · строки 147–156

```
146 Захват лямбды — [StrongSession, bSuccess, ErrorCode, TakeName = MoveTemp(TakeName), TakeDirectory = MoveTemp(TakeDirectory), ErrorMessage = MoveTemp(ErrorMessage), OnSuccess, OnFailure]
148 Если (bSuccess)
150   Вызывает OnSuccess.ExecuteIfBound(StrongSession.Get(), TakeName, TakeDirectory)
152 Иначе
154   Вызывает OnFailure.ExecuteIfBound(StrongSession.Get(), TakeName, ErrorCode, ErrorMessage)
```

<a id="sym-858512"></a>

## UCaptureManagerDeviceBlueprintLibrary::CancelDeviceDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 162 · function

```
bool UCaptureManagerDeviceBlueprintLibrary::CancelDeviceDownload(UCaptureManagerDeviceSession * Session,FString TakeName,FText & ErrorMessage)
```

AST · строки 162–174

```
167 Если (!Session)
169   Записывает в ErrorMessage значение LOCTEXT("NullSessionCancel", "Session is null")
170   Возвращает false
173 Возвращает Session->CancelDownload(TakeName, ErrorMessage)
```

<a id="sym-858513"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 176 · function

```
void UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice(UCaptureManagerDeviceSession * Session,FCaptureManagerDeviceDisconnected OnComplete)
```

AST · строки 176–206

```
180 Если (!Session)
182   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnComplete]() { OnComplete.ExecuteIfBound(); } )
188   Завершает вызов без значения
191 Объявляет — TStrongObjectPtr<UCaptureManagerDeviceSession> StrongSession(Session);
193 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [StrongSession = MoveTemp(StrongSession), OnComplete = MoveTemp(OnComplete)]() { StrongSession->Disconnect(); ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnComplete]() { OnComplete.ExecuteIfBound(); } ); } )
```

<a id="sym-858514"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice::__anon46df7bfd0a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 184 · function

```
UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice::__anon46df7bfd0a02()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [OnComplete]
185 Вызывает OnComplete.ExecuteIfBound()
```

<a id="sym-858515"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice::__anon46df7bfd0b02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 195 · function

```
UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice::__anon46df7bfd0b02()
```

Лямбда AST · строки 195–204

```
194 Захват лямбды — [StrongSession = MoveTemp(StrongSession), OnComplete = MoveTemp(OnComplete)]
196 Вызывает StrongSession->Disconnect()
198 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnComplete]() { OnComplete.ExecuteIfBound(); } )
```

<a id="sym-858516"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice::__anon46df7bfd0b02::__anon46df7bfd0c02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 200 · function

```
UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice::__anon46df7bfd0b02::__anon46df7bfd0c02()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [OnComplete]
201 Вызывает OnComplete.ExecuteIfBound()
```

<a id="sym-858517"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDeviceSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 208 · function

```
void UCaptureManagerDeviceBlueprintLibrary::DisconnectDeviceSync(UCaptureManagerDeviceSession * Session)
```

AST · строки 208–214

```
210 Если (Session)
212   Вызывает Session->Disconnect()
```

<a id="sym-858518"></a>

## UCaptureManagerDeviceBlueprintLibrary::ConnectToDeviceSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 216 · function

```
UCaptureManagerDeviceSession * UCaptureManagerDeviceBlueprintLibrary::ConnectToDeviceSync(const FString & DeviceName,const FString & IpAddress,int32 Port,int32 TimeoutSeconds,ECaptureManagerDeviceError & ErrorCode,FText & ErrorMessage)
```

AST · строки 216–235

```
224 Записывает в ErrorCode значение ECaptureManagerDeviceError::NoError
226 Объявляет — UCaptureManagerDeviceSession* Session = NewObject<UCaptureManagerDeviceSession>();
227 Записывает в Session->Name значение ResolveDeviceName(DeviceName, IpAddress, Port)
229 Если (!Session->Connect(IpAddress, Port, TimeoutSeconds, ErrorCode, ErrorMessage))
231   Возвращает nullptr
234 Возвращает Session
```

<a id="sym-858519"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakesSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 237 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakesSync(UCaptureManagerDeviceSession * Session,ECaptureManagerDeviceError & ErrorCode,FText & ErrorMessage)
```

AST · строки 237–254

```
242 Объявляет — TArray<FCaptureManagerDeviceTakeInfo> Takes;
243 Записывает в ErrorCode значение ECaptureManagerDeviceError::NoError
245 Если (!Session)
247   Записывает в ErrorCode значение ECaptureManagerDeviceError::InvalidArgument
248   Записывает в ErrorMessage значение LOCTEXT("NullSessionGetTakesSync", "Session is null")
249   Возвращает Takes
252 Вызывает Session->FetchTakes(Takes, ErrorCode, ErrorMessage)
253 Возвращает Takes
```

<a id="sym-858520"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTakeSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.cpp, строка 256 · function

```
FString UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTakeSync(UCaptureManagerDeviceSession * Session,const FString & TakeName,const FString & DownloadRootDirectory,ECaptureManagerDeviceError & ErrorCode,FText & ErrorMessage)
```

AST · строки 256–279

```
263 Записывает в ErrorCode значение ECaptureManagerDeviceError::NoError
265 Если (!Session)
267   Записывает в ErrorCode значение ECaptureManagerDeviceError::InvalidArgument
268   Записывает в ErrorMessage значение LOCTEXT("NullSessionDownloadSync", "Session is null")
269   Возвращает FString()
272 Объявляет — FString TakeDirectory;
273 Если (!Session->DownloadTake(TakeName, DownloadRootDirectory, TakeDirectory, ErrorCode, ErrorMessage))
275   Возвращает FString()
278 Возвращает TakeDirectory
```

<a id="sym-858521"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 10 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FCaptureManagerDeviceConnected,UCaptureManagerDeviceSession *,Session)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceConnected,UCaptureManagerDeviceSession *,Session). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-858522"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 11 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerDeviceConnectFailed,FString,DeviceName,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceConnectFailed,FString,DeviceName,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858523"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 12 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FCaptureManagerDeviceGetTakesResult,UCaptureManagerDeviceSession *,Session,const TArray<FCaptureManagerDeviceTakeInfo> &,Takes)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceGetTakesResult,UCaptureManagerDeviceSession *,Session,const TArray<FCaptureManagerDeviceTakeInfo> &,Takes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-858524"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 13 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerDeviceGetTakesFailed,UCaptureManagerDeviceSession *,Session,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceGetTakesFailed,UCaptureManagerDeviceSession *,Session,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858525"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 14 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerDeviceDownloadResult,UCaptureManagerDeviceSession *,Session,FString,TakeName,FString,TakeDirectoryPath)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceDownloadResult,UCaptureManagerDeviceSession *,Session,FString,TakeName,FString,TakeDirectoryPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858526"></a>

## DECLARE_DYNAMIC_DELEGATE_FourParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 15 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FourParams(FCaptureManagerDeviceDownloadFailed,UCaptureManagerDeviceSession *,Session,FString,TakeName,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceDownloadFailed,UCaptureManagerDeviceSession *,Session,FString,TakeName,ECaptureManagerDeviceError,ErrorCode,FText,ErrorMessage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:79  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-858527"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 16 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerDeviceDownloadProgress,UCaptureManagerDeviceSession *,Session,FString,TakeName,float,Progress)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceDownloadProgress,UCaptureManagerDeviceSession *,Session,FString,TakeName,float,Progress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858528"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 17 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FCaptureManagerDeviceDisconnected)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerDeviceDisconnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-858529"></a>

## UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 45 · prototype

```
void UCaptureManagerDeviceBlueprintLibrary::ConnectToDevice(FString DeviceName,FString IpAddress,int32 Port,int32 TimeoutSeconds,FCaptureManagerDeviceConnected OnSuccess,FCaptureManagerDeviceConnectFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858500)

<a id="sym-858530"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 64 · prototype

```
void UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakes(UCaptureManagerDeviceSession * Session,FCaptureManagerDeviceGetTakesResult OnSuccess,FCaptureManagerDeviceGetTakesFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858503)

<a id="sym-858531"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 83 · prototype

```
void UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTake(UCaptureManagerDeviceSession * Session,FString TakeName,FString DownloadRootDirectory,FCaptureManagerDeviceDownloadResult OnSuccess,FCaptureManagerDeviceDownloadFailed OnFailure,FCaptureManagerDeviceDownloadProgress OnProgress)
```

[Разбор связанной реализации](symbols-0859.md#sym-858507)

<a id="sym-858532"></a>

## UCaptureManagerDeviceBlueprintLibrary::CancelDeviceDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 103 · prototype

```
bool UCaptureManagerDeviceBlueprintLibrary::CancelDeviceDownload(UCaptureManagerDeviceSession * Session,FString TakeName,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858512)

<a id="sym-858533"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 117 · prototype

```
void UCaptureManagerDeviceBlueprintLibrary::DisconnectDevice(UCaptureManagerDeviceSession * Session,FCaptureManagerDeviceDisconnected OnComplete)
```

[Разбор связанной реализации](symbols-0859.md#sym-858513)

<a id="sym-858534"></a>

## UCaptureManagerDeviceBlueprintLibrary::DisconnectDeviceSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 130 · prototype

```
void UCaptureManagerDeviceBlueprintLibrary::DisconnectDeviceSync(UCaptureManagerDeviceSession * Session)
```

[Разбор связанной реализации](symbols-0859.md#sym-858517)

<a id="sym-858535"></a>

## UCaptureManagerDeviceBlueprintLibrary::ConnectToDeviceSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 150 · prototype

```
UCaptureManagerDeviceSession * UCaptureManagerDeviceBlueprintLibrary::ConnectToDeviceSync(const FString & DeviceName,const FString & IpAddress,int32 Port,int32 TimeoutSeconds,ECaptureManagerDeviceError & ErrorCode,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858518)

<a id="sym-858536"></a>

## UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakesSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 171 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceBlueprintLibrary::GetDeviceTakesSync(UCaptureManagerDeviceSession * Session,ECaptureManagerDeviceError & ErrorCode,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858519)

<a id="sym-858537"></a>

## UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTakeSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintLibrary.h, строка 192 · prototype

```
FString UCaptureManagerDeviceBlueprintLibrary::DownloadDeviceTakeSync(UCaptureManagerDeviceSession * Session,const FString & TakeName,const FString & DownloadRootDirectory,ECaptureManagerDeviceError & ErrorCode,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858520)

<a id="sym-858538"></a>

## FCaptureManagerDeviceBlueprintModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.cpp, строка 8 · function

```
void FCaptureManagerDeviceBlueprintModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-858539"></a>

## FCaptureManagerDeviceBlueprintModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.cpp, строка 12 · function

```
void FCaptureManagerDeviceBlueprintModule::ShutdownModule()
```

AST · строки 12–23

```
14 Объявляет — TArray<TStrongObjectPtr<UCaptureManagerDeviceSession>> Sessions;
16 Объявляет — FScopeLock Lock(&SessionsMutex);
17 Записывает в Sessions значение MoveTemp(ActiveSessions)
19 Перебор — for (TStrongObjectPtr<UCaptureManagerDeviceSession>& Session : Sessions)
21   Вызывает Session->Disconnect()
```

<a id="sym-858540"></a>

## FCaptureManagerDeviceBlueprintModule::RegisterSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.cpp, строка 25 · function

```
void FCaptureManagerDeviceBlueprintModule::RegisterSession(UCaptureManagerDeviceSession * Session)
```

AST · строки 25–32

```
27 Если (Session)
29   Объявляет — FScopeLock Lock(&SessionsMutex);
30   Вызывает ActiveSessions.Emplace(Session)
```

<a id="sym-858541"></a>

## FCaptureManagerDeviceBlueprintModule::UnregisterSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.cpp, строка 34 · function

```
void FCaptureManagerDeviceBlueprintModule::UnregisterSession(UCaptureManagerDeviceSession * Session)
```

AST · строки 34–41

```
36 Объявляет — FScopeLock Lock(&SessionsMutex);
37 Вызывает ActiveSessions.RemoveAll([Session](const TStrongObjectPtr<UCaptureManagerDeviceSession>& Entry) { return Entry.Get() == Session; })
```

<a id="sym-858542"></a>

## FCaptureManagerDeviceBlueprintModule::UnregisterSession::__anona0e4982e0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.cpp, строка 38 · function

```
FCaptureManagerDeviceBlueprintModule::UnregisterSession::__anona0e4982e0102(const TStrongObjectPtr<UCaptureManagerDeviceSession>& Entry)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [Session]
39 Возвращает Entry.Get() == Session
```

<a id="sym-858543"></a>

## FCaptureManagerDeviceBlueprintModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.h, строка 13 · prototype

```
void FCaptureManagerDeviceBlueprintModule::StartupModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858538)

<a id="sym-858544"></a>

## FCaptureManagerDeviceBlueprintModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.h, строка 14 · prototype

```
void FCaptureManagerDeviceBlueprintModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858539)

<a id="sym-858545"></a>

## FCaptureManagerDeviceBlueprintModule::RegisterSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.h, строка 16 · prototype

```
void FCaptureManagerDeviceBlueprintModule::RegisterSession(UCaptureManagerDeviceSession * Session)
```

[Разбор связанной реализации](symbols-0859.md#sym-858540)

<a id="sym-858546"></a>

## FCaptureManagerDeviceBlueprintModule::UnregisterSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceBlueprintModule.h, строка 17 · prototype

```
void FCaptureManagerDeviceBlueprintModule::UnregisterSession(UCaptureManagerDeviceSession * Session)
```

[Разбор связанной реализации](symbols-0859.md#sym-858541)

<a id="sym-858547"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858548"></a>

## UE::CaptureManager::FOperationGate::FOperationGate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 36 · function

```
UE::CaptureManager::FOperationGate::FOperationGate()
```

Передаёт управление OperationsComplete->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OperationsComplete->Trigger()
```

<a id="sym-858549"></a>

## UE::CaptureManager::FOperationGate::FGuard::FGuard

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 44 · prototype

```
UE::CaptureManager::FOperationGate::FGuard::FGuard()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858550"></a>

## UE::CaptureManager::FOperationGate::FGuard::~FGuard

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 46 · function

```
UE::CaptureManager::FOperationGate::FGuard::~FGuard()
```

AST · строки 46–52

```
48 Если (Gate)
50   Вызывает Gate->Release()
```

<a id="sym-858551"></a>

## UE::CaptureManager::FOperationGate::FGuard::FGuard

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 54 · function

```
UE::CaptureManager::FOperationGate::FGuard::FGuard(FGuard && Other)
```

AST · строки 54–54

```
54 Инициализирует — : Gate(Other.Gate)
54 Записывает в Other.Gate значение nullptr
```

<a id="sym-858552"></a>

## UE::CaptureManager::FOperationGate::FGuard::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 56 · function

```
FGuard & UE::CaptureManager::FOperationGate::FGuard::operator =(FGuard && Other)
```

Границы Ctags · строки 56–68

```
58 Если (this != &Other)
60   Если (Gate)
62     Вызывает Gate->Release()
64   Записывает в Gate значение Other.Gate
65   Записывает в Other.Gate значение nullptr
67 Возвращает *this
```

<a id="sym-858553"></a>

## UE::CaptureManager::FOperationGate::FGuard::FGuard

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 70 · prototype

```
UE::CaptureManager::FOperationGate::FGuard::FGuard(const FGuard &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-858554"></a>

## UE::CaptureManager::FOperationGate::FGuard::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 71 · prototype

```
FGuard & UE::CaptureManager::FOperationGate::FGuard::operator =(const FGuard &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-858555"></a>

## UE::CaptureManager::FOperationGate::FGuard::operator bool

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 73 · function

```
UE::CaptureManager::FOperationGate::FGuard::operator bool() const
```

Результат определяет оператор != для левого операнда Gate и правого операнда nullptr.

Границы Ctags · строки 73–73

```
73 Возвращает Gate != nullptr
```

<a id="sym-858556"></a>

## UE::CaptureManager::FOperationGate::FGuard::FGuard

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 77 · function

```
UE::CaptureManager::FOperationGate::FGuard::FGuard(FOperationGate * InGate)
```

AST · строки 77–77

```
77 Инициализирует — : Gate(InGate)
77 Пустое тело функции.
```

<a id="sym-858557"></a>

## UE::CaptureManager::FOperationGate::Acquire

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 81 · function

```
FGuard UE::CaptureManager::FOperationGate::Acquire()
```

AST · строки 81–89

```
83 Объявляет — FScopeLock Lock(&Mutex);
84 Если (++ActiveCount == 1)
86   Вызывает OperationsComplete->Reset()
88 Возвращает FGuard(this)
```

<a id="sym-858558"></a>

## UE::CaptureManager::FOperationGate::WaitForAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 91 · function

```
bool UE::CaptureManager::FOperationGate::WaitForAll(FTimespan Timeout)
```

Возвращает результат OperationsComplete->Wait с аргументами Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает OperationsComplete->Wait(Timeout)
```

<a id="sym-858559"></a>

## UE::CaptureManager::FOperationGate::Release

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 97 · function

```
void UE::CaptureManager::FOperationGate::Release()
```

AST · строки 97–104

```
99 Объявляет — FScopeLock Lock(&Mutex);
100 Если (--ActiveCount == 0)
102   Вызывает OperationsComplete->Trigger()
```

<a id="sym-858560"></a>

## UE::CaptureManager::FDownloadRegistry::Register

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 113 · function

```
FTakeId UE::CaptureManager::FDownloadRegistry::Register(const FString & TakeName)
```

AST · строки 113–123

```
115 Объявляет — FScopeLock Lock(&Mutex);
116 Если (ActiveDownloads.Contains(TakeName))
118   Возвращает 0
120 Объявляет — FTakeId Id = NextId++;
121 Вызывает ActiveDownloads.Add(TakeName, Id)
122 Возвращает Id
```

<a id="sym-858561"></a>

## UE::CaptureManager::FDownloadRegistry::Unregister

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 125 · function

```
void UE::CaptureManager::FDownloadRegistry::Unregister(const FString & TakeName)
```

AST · строки 125–129

```
127 Объявляет — FScopeLock Lock(&Mutex);
128 Вызывает ActiveDownloads.Remove(TakeName)
```

<a id="sym-858562"></a>

## UE::CaptureManager::FDownloadRegistry::Find

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 131 · function

```
TOptional<FTakeId> UE::CaptureManager::FDownloadRegistry::Find(const FString & TakeName)
```

AST · строки 131–140

```
133 Объявляет — FScopeLock Lock(&Mutex);
134 Объявляет — const FTakeId* FoundId = ActiveDownloads.Find(TakeName);
135 Если (!FoundId)
137   Возвращает {}
139 Возвращает *FoundId
```

<a id="sym-858563"></a>

## UE::CaptureManager::FScopedOperation::operator bool

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 152 · function

```
UE::CaptureManager::FScopedOperation::operator bool() const
```

Возвращает результат Impl.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–152

```
152 Возвращает Impl.IsValid()
```

<a id="sym-858564"></a>

## UE::CaptureManager::FScopedOperation::operator ->

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 153 · function

```
UCaptureManagerDeviceSession::FImpl * UE::CaptureManager::FScopedOperation::operator ->() const
```

Возвращает результат Impl.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает Impl.Get()
```

<a id="sym-858565"></a>

## UCaptureManagerDeviceSession::AcquireImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 171 · function

```
TSharedPtr<UCaptureManagerDeviceSession::FImpl,ESPMode::ThreadSafe> UCaptureManagerDeviceSession::AcquireImpl() const
```

AST · строки 171–175

```
173 Объявляет — FScopeLock Lock(&ImplMutex);
174 Возвращает Impl
```

<a id="sym-858566"></a>

## UCaptureManagerDeviceSession::AcquireImplForOperation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 177 · function

```
UE::CaptureManager::FScopedOperation UCaptureManagerDeviceSession::AcquireImplForOperation() const
```

AST · строки 177–187

```
179 Объявляет — using namespace UE::CaptureManager;
181 Объявляет — FScopeLock Lock(&ImplMutex);
182 Если (!Impl || !Impl->Device || !Impl->Device->IsConnected())
184   Возвращает {}
186 Возвращает FScopedOperation{ Impl, Impl->OperationGate.Acquire() }
```

<a id="sym-858567"></a>

## UCaptureManagerDeviceSession::~UCaptureManagerDeviceSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 189 · function

```
UCaptureManagerDeviceSession::~UCaptureManagerDeviceSession()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Disconnect()
```

<a id="sym-858568"></a>

## UCaptureManagerDeviceSession::Connect

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 194 · function

```
bool UCaptureManagerDeviceSession::Connect(const FString & IpAddress,int32 Port,int32 TimeoutSeconds,ECaptureManagerDeviceError & OutErrorCode,FText & OutErrorMessage)
```

AST · строки 194–275

```
196 Объявляет — using namespace UE::CaptureManager;
198 Вызывает Disconnect()
201 Объявляет — FScopeLock Lock(&ImplMutex);
202 Записывает в bConnectCanceled значение false
205 Записывает в OutErrorCode значение ECaptureManagerDeviceError::NoError
207 Если (IpAddress.IsEmpty())
209   Записывает в OutErrorCode значение ECaptureManagerDeviceError::InvalidArgument
210   Записывает в OutErrorMessage значение LOCTEXT("EmptyIpAddress", "IP address must not be empty")
211   Возвращает false
214 Если (Port <= 0 || Port > 65535)
216   Записывает в OutErrorCode значение ECaptureManagerDeviceError::InvalidArgument
217   Записывает в OutErrorMessage значение LOCTEXT("InvalidPort", "Port must be between 1 and 65535")
218   Возвращает false
221 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> NewImpl = MakeShared<FImpl, ESPMode::ThreadSafe>();
222 Записывает в NewImpl->Device значение FCPSDevice::MakeCPSDevice(IpAddress, static_cast<uint16>(Port))
224 Если (!NewImpl->Device)
226   Записывает в OutErrorCode значение ECaptureManagerDeviceError::Unknown
227   Записывает в OutErrorMessage значение LOCTEXT("FailedToCreateDevice", "Failed to create device connection")
228   Возвращает false
231 Объявляет — TSharedRef<FEventRef> ConnectedEvent = MakeShared<FEventRef>();
233 Вызывает NewImpl->Device->SubscribeToEvent( FConnectionStateChangedEvent::Name, FCaptureEventHandler( [ConnectedEvent](TSharedPtr<const FCaptureEvent> InEvent) { const FConnectionStateChangedEvent& ConnectionEvent = static_cast<const FConnectionStateChangedEvent&>(*InEvent); if (ConnectionEvent.ConnectionState == FConnectionStateChangedEvent::EState::Connected) { (*ConnectedEvent)->Trigger(); } }, EDelegateExecutionThread::InternalThread ) )
248 Вызывает NewImpl->Device->InitiateConnect()
250 Объявляет — const bool bConnected = (*ConnectedEvent)->Wait(FTimespan::FromSeconds(TimeoutSeconds));
252 Вызывает NewImpl->Device->UnsubscribeAll()
254 Если (!bConnected)
256   Записывает в OutErrorCode значение ECaptureManagerDeviceError::ConnectionTimeout
257   Записывает в OutErrorMessage значение LOCTEXT("ConnectionTimedOut", "Timed out waiting for device to connect")
258   Вызывает NewImpl->Device->Stop()
259   Возвращает false
263 Объявляет — FScopeLock Lock(&ImplMutex);
264 Если (bConnectCanceled)
266   Вызывает NewImpl->Device->Stop()
267   Записывает в OutErrorCode значение ECaptureManagerDeviceError::Canceled
268   Записывает в OutErrorMessage значение LOCTEXT("ConnectCanceled", "Connect was canceled by a concurrent disconnect")
269   Возвращает false
271 Записывает в Impl значение MoveTemp(NewImpl)
273 Вызывает FModuleManager::GetModuleChecked<FCaptureManagerDeviceBlueprintModule>("CaptureManagerDeviceBlueprint").RegisterSession(this)
274 Возвращает true
```

<a id="sym-858569"></a>

## UCaptureManagerDeviceSession::Connect::__anonf2e59bd70102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 237 · function

```
UCaptureManagerDeviceSession::Connect::__anonf2e59bd70102(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 237–243

```
236 Захват лямбды — [ConnectedEvent]
238 Объявляет — const FConnectionStateChangedEvent& ConnectionEvent = static_cast<const FConnectionStateChangedEvent&>(*InEvent);
239 Если (ConnectionEvent.ConnectionState == FConnectionStateChangedEvent::EState::Connected)
241   Вызывает (*ConnectedEvent)->Trigger()
```

<a id="sym-858570"></a>

## UCaptureManagerDeviceSession::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 277 · function

```
void UCaptureManagerDeviceSession::Disconnect()
```

AST · строки 277–298

```
279 Если (FCaptureManagerDeviceBlueprintModule* Module = FModuleManager::GetModulePtr<FCaptureManagerDeviceBlueprintModule>("CaptureManagerDeviceBlueprint"))
281   Вызывает Module->UnregisterSession(this)
283 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> LocalImpl;
285 Объявляет — FScopeLock Lock(&ImplMutex);
286 Записывает в bConnectCanceled значение true
287 Записывает в LocalImpl значение MoveTemp(Impl)
289 Если (LocalImpl && LocalImpl->Device)
291   Вызывает LocalImpl->Device->CancelAllExports()
292   Если (!LocalImpl->OperationGate.WaitForAll(FTimespan::FromSeconds(CVarDisconnectTimeoutSeconds.GetValueOnAnyThread())))
294     Вызывает UE_LOG(LogCaptureManagerDevice, Error, TEXT("Timed out waiting for operations to complete during disconnect"))
296   Вызывает LocalImpl->Device->Stop()
```

<a id="sym-858571"></a>

## UCaptureManagerDeviceSession::FetchTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 300 · function

```
bool UCaptureManagerDeviceSession::FetchTakes(TArray<FCaptureManagerDeviceTakeInfo> & OutTakes,ECaptureManagerDeviceError & OutErrorCode,FText & OutErrorMessage)
```

AST · строки 300–346

```
302 Объявляет — using namespace UE::CaptureManager;
304 Записывает в OutErrorCode значение ECaptureManagerDeviceError::NoError
306 Объявляет — FScopedOperation Op = AcquireImplForOperation();
307 Если (!Op)
309   Записывает в OutErrorCode значение ECaptureManagerDeviceError::Disconnected
310   Записывает в OutErrorMessage значение LOCTEXT("NotConnected", "Device is not connected")
311   Возвращает false
314 Объявляет — TProtocolResult<TArray<FGetTakeMetadataResponse::FTakeObject>> Result = Op->Device->FetchTakeList();
316 Если (Result.HasError())
318   Записывает в OutErrorCode значение ECaptureManagerDeviceError::ProtocolError
319   Записывает в OutErrorMessage значение FText::FromString(Result.GetError().GetMessage())
320   Возвращает false
323 Вызывает OutTakes.Empty()
325 Перебор — for (const FGetTakeMetadataResponse::FTakeObject& Take : Result.GetValue())
327   Объявляет — FCaptureManagerDeviceTakeInfo Info;
328   Записывает в Info.TakeName значение Take.Name
329   Записывает в Info.Slate значение Take.Slate
330   Записывает в Info.TakeNumber значение Take.TakeNumber
331   Если (!FDateTime::ParseIso8601(*Take.DateTime, Info.DateTime))
333     Вызывает UE_LOG(LogCaptureManagerDevice, Warning, TEXT("Failed to parse DateTime '%s' for take '%s'"), *Take.DateTime, *Take.Name)
335   Объявляет — int64 TotalSize = 0;
336   Перебор — for (const FGetTakeMetadataResponse::FFileObject& File : Take.Files)
338     Обновляет TotalSize операцией += с static_cast<int64>(File.Length)
340   Записывает в Info.TotalSizeBytes значение TotalSize
342   Вызывает OutTakes.Add(MoveTemp(Info))
345 Возвращает true
```

<a id="sym-858572"></a>

## UCaptureManagerDeviceSession::DownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 348 · function

```
bool UCaptureManagerDeviceSession::DownloadTake(const FString & TakeName,const FString & DownloadRootDirectory,FString & OutTakeDirectory,ECaptureManagerDeviceError & OutErrorCode,FText & OutErrorMessage,FOnDownloadProgress OnProgress)
```

AST с фрагментами · строки 348–530

```
350 Объявляет — using namespace UE::CaptureManager;
352 Записывает в OutErrorCode значение ECaptureManagerDeviceError::NoError
354 Объявляет — FScopedOperation Op = AcquireImplForOperation();
355 Если (!Op)
357   Записывает в OutErrorCode значение ECaptureManagerDeviceError::Disconnected
358   Записывает в OutErrorMessage значение LOCTEXT("NotConnectedDownload", "Device is not connected")
359   Возвращает false
362 Объявляет — TProtocolResult<FGetTakeMetadataResponse::FTakeObject> FetchResult = Op->Device->FetchTake(TakeName);
363 Если (FetchResult.HasError())
365   Записывает в OutErrorCode значение ECaptureManagerDeviceError::TakeNotFound
366   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeNotFoundOnDeviceFormat", "Take '{0}' not found on device: {1}"), FText::FromString(TakeName), FText::FromString(FetchResult.GetError().GetMessage()) )
371   Возвращает false
374 Объявляет — FGetTakeMetadataResponse::FTakeObject Take = FetchResult.StealValue();
376 Объявляет — FTakeId TakeId = Op->Downloads.Register(TakeName);
377 Если (!TakeId)
379   Записывает в OutErrorCode значение ECaptureManagerDeviceError::InvalidArgument
380   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("DuplicateDownloadFormat", "Take '{0}' is already being downloaded"), FText::FromString(TakeName) )
384   Возвращает false
387 Операция — ON_SCOPE_EXIT { Op->Downloads.Unregister(TakeName); }
392 Объявляет — FString TakeDirectory = FPaths::Combine(DownloadRootDirectory, TakeName);
393 Вызывает FPaths::CollapseRelativeDirectories(TakeDirectory)
394 Если (!FPaths::IsUnderDirectory(TakeDirectory, DownloadRootDirectory))
396   Записывает в OutErrorCode значение ECaptureManagerDeviceError::InvalidArgument
397   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeNameInvalidPathFormat", "Take name '{0}' contains path components that resolve outside the download directory"), FText::FromString(TakeName) )
401   Возвращает false
404 Если (IFileManager::Get().DirectoryExists(*TakeDirectory))
406   Вызывает UE_LOG(LogCaptureManagerDevice, Log, TEXT("Replacing existing take directory: %s"), *TakeDirectory)
407   Если (!IFileManager::Get().DeleteDirectory(*TakeDirectory, false, true))
409     Записывает в OutErrorCode значение ECaptureManagerDeviceError::DownloadFailed
410     Записывает в OutErrorMessage значение FText::Format( LOCTEXT("DeleteDirectoryFailedFormat", "Failed to remove existing take directory '{0}'"), FText::FromString(TakeDirectory) )
414     Возвращает false
418 Вызывает Op->Device->AddTakeMetadata(TakeId, Take)
420 Объявляет — uint64 TotalSize = 0;
421 Перебор — for (const FGetTakeMetadataResponse::FFileObject& File : Take.Files)
423   Обновляет TotalSize операцией += с File.Length
426 Объявляет — TSharedRef<FEventRef> ExportCompleteEvent = MakeShared<FEventRef>();
427 Объявляет — TSharedRef<TProtocolResult<void>> ExportResult = MakeShared<TProtocolResult<void>>(TInPlaceType<void>{});
429 Объявляет — TUniquePtr<FCPSFileStream> Stream = MakeUnique<FCPSFileStream>(DownloadRootDirectory, TotalSize);
431 Если (OnProgress && TotalSize > 0)
433   Объявляет — TSharedPtr<std::atomic<float>> LastReportedProgress = MakeShared<std::atomic<float>>(0.0f);
434   Вызывает Stream->SetProgressHandler( FCPSFileStream::FReportProgress::CreateLambda( [OnProgress, LastReportedProgress](float InProgress) { if (InProgress - *LastReportedProgress >= 0.01f) { *LastReportedProgress = InProgress; FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [OnProgress, InProgress](float) { OnProgress(InProgress); return false; } ) ); } } ) )
456 Вызывает Stream->SetExportFinished( FCPSFileStream::FExportFinished::CreateLambda( [ExportCompleteEvent, ExportResult, OnProgress](TProtocolResult<void> InResult) { if (OnProgress && !InResult.HasError()) { FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [OnProgress](float) { OnProgress(1.0f); return false; } ) ); } *ExportResult = MoveTemp(InResult); (*ExportCompleteEvent)->Trigger(); } ) )
478 Вызывает Op->Device->StartExport(TakeId, MoveTemp(Stream))
480 Объявляет — bool bDisconnected = false;
481 Объявляет — bool bTimedOut = false;
482 Объявляет — const double TimeoutSeconds = CVarDownloadTimeoutSeconds.GetValueOnAnyThread();
483 Объявляет — const double StartTime = FPlatformTime::Seconds();
484 Цикл с условием — while (!(*ExportCompleteEvent)->Wait(FTimespan::FromSeconds(1.0)))
486   Если (!Op->Device->IsConnected())
488     Записывает в bDisconnected значение true
489     Выходит из ближайшего цикла или switch — break;
491   Если (FPlatformTime::Seconds() - StartTime >= TimeoutSeconds)
493     Записывает в bTimedOut значение true
494     Выходит из ближайшего цикла или switch — break;
498 Если (bDisconnected || bTimedOut)
500   Вызывает Op->Device->CancelExport(TakeId)
503 Вызывает Op->Device->RemoveTakeMetadata(TakeId)
505 Если (bDisconnected)
507   Записывает в OutErrorCode значение ECaptureManagerDeviceError::Disconnected
508   Записывает в OutErrorMessage значение LOCTEXT("DisconnectedDuringDownload", "Device disconnected during download")
509   Возвращает false
512 Если (bTimedOut)
514   Записывает в OutErrorCode значение ECaptureManagerDeviceError::DownloadFailed
515   Записывает в OutErrorMessage значение LOCTEXT("DownloadTimedOut", "Download timed out")
516   Возвращает false
519 Если (ExportResult->HasError())
521   Записывает в OutErrorCode значение ExportResult->GetError().GetCode() == FExportClient::AbortedError ? ECaptureManagerDeviceError::Canceled : ECaptureManagerDeviceError::DownloadFailed
524   Записывает в OutErrorMessage значение FText::FromString(ExportResult->GetError().GetMessage())
525   Возвращает false
528 Записывает в OutTakeDirectory значение TakeDirectory
529 Возвращает true
```

<a id="sym-858573"></a>

## UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 437 · function

```
UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70202(float InProgress)
```

Лямбда AST · строки 437–451

```
436 Захват лямбды — [OnProgress, LastReportedProgress]
438 Если (InProgress - *LastReportedProgress >= 0.01f)
440   Записывает в *LastReportedProgress значение InProgress
441   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [OnProgress, InProgress](float) { OnProgress(InProgress); return false; } ) )
```

<a id="sym-858574"></a>

## UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70202::__anonf2e59bd70302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 444 · function

```
UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70202::__anonf2e59bd70302(float)
```

Лямбда AST · строки 444–447

```
443 Захват лямбды — [OnProgress, InProgress]
445 Вызывает OnProgress(InProgress)
446 Возвращает false
```

<a id="sym-858575"></a>

## UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 459 · function

```
UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70402(TProtocolResult<void> InResult)
```

Лямбда AST · строки 459–474

```
458 Захват лямбды — [ExportCompleteEvent, ExportResult, OnProgress]
460 Если (OnProgress && !InResult.HasError())
462   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [OnProgress](float) { OnProgress(1.0f); return false; } ) )
472 Записывает в *ExportResult значение MoveTemp(InResult)
473 Вызывает (*ExportCompleteEvent)->Trigger()
```

<a id="sym-858576"></a>

## UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70402::__anonf2e59bd70502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 465 · function

```
UCaptureManagerDeviceSession::DownloadTake::__anonf2e59bd70402::__anonf2e59bd70502(float)
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — [OnProgress]
466 Вызывает OnProgress(1.0f)
467 Возвращает false
```

<a id="sym-858577"></a>

## UCaptureManagerDeviceSession::CancelDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 532 · function

```
bool UCaptureManagerDeviceSession::CancelDownload(const FString & TakeName,FText & OutErrorMessage)
```

AST · строки 532–555

```
534 Объявляет — using namespace UE::CaptureManager;
536 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> LocalImpl = AcquireImpl();
537 Если (!LocalImpl || !LocalImpl->Device)
539   Записывает в OutErrorMessage значение LOCTEXT("NotConnectedCancel", "Device is not connected")
540   Возвращает false
543 Объявляет — TOptional<FTakeId> TakeId = LocalImpl->Downloads.Find(TakeName);
544 Если (!TakeId.IsSet())
546   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("NoActiveDownloadFormat", "No active download for take '{0}'"), FText::FromString(TakeName) )
550   Возвращает false
553 Вызывает LocalImpl->Device->CancelExport(TakeId.GetValue())
554 Возвращает true
```

<a id="sym-858578"></a>

## UCaptureManagerDeviceSession::CancelAllDownloads

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 557 · function

```
void UCaptureManagerDeviceSession::CancelAllDownloads()
```

AST · строки 557–570

```
559 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> LocalImpl = AcquireImpl();
560 Если (!LocalImpl)
562   Завершает вызов без значения
564 Вызывает LocalImpl->bDownloadCancelRequested.store(true)
566 Если (LocalImpl->Device)
568   Вызывает LocalImpl->Device->CancelAllExports()
```

<a id="sym-858579"></a>

## UCaptureManagerDeviceSession::IsDownloadCancelRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 572 · function

```
bool UCaptureManagerDeviceSession::IsDownloadCancelRequested() const
```

AST · строки 572–576

```
574 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> LocalImpl = AcquireImpl();
575 Возвращает LocalImpl && LocalImpl->bDownloadCancelRequested.load()
```

<a id="sym-858580"></a>

## UCaptureManagerDeviceSession::ClearDownloadCancelRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 578 · function

```
void UCaptureManagerDeviceSession::ClearDownloadCancelRequest()
```

AST · строки 578–585

```
580 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> LocalImpl = AcquireImpl();
581 Если (LocalImpl)
583   Вызывает LocalImpl->bDownloadCancelRequested.store(false)
```

<a id="sym-858581"></a>

## UCaptureManagerDeviceSession::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.cpp, строка 587 · function

```
bool UCaptureManagerDeviceSession::IsConnected() const
```

AST · строки 587–591

```
589 Объявляет — TSharedPtr<FImpl, ESPMode::ThreadSafe> LocalImpl = AcquireImpl();
590 Возвращает LocalImpl && LocalImpl->Device && LocalImpl->Device->IsConnected()
```

<a id="sym-858582"></a>

## UCaptureManagerDeviceSession::~UCaptureManagerDeviceSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 68 · prototype

```
UCaptureManagerDeviceSession::~UCaptureManagerDeviceSession()
```

[Разбор связанной реализации](symbols-0859.md#sym-858567)

<a id="sym-858583"></a>

## UCaptureManagerDeviceSession::Connect

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 74 · prototype

```
bool UCaptureManagerDeviceSession::Connect(const FString & IpAddress,int32 Port,int32 TimeoutSeconds,ECaptureManagerDeviceError & OutErrorCode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858568)

<a id="sym-858584"></a>

## UCaptureManagerDeviceSession::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 75 · prototype

```
void UCaptureManagerDeviceSession::Disconnect()
```

[Разбор связанной реализации](symbols-0859.md#sym-858570)

<a id="sym-858585"></a>

## UCaptureManagerDeviceSession::FetchTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 77 · prototype

```
bool UCaptureManagerDeviceSession::FetchTakes(TArray<FCaptureManagerDeviceTakeInfo> & OutTakes,ECaptureManagerDeviceError & OutErrorCode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858571)

<a id="sym-858586"></a>

## UCaptureManagerDeviceSession::DownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 80 · prototype

```
bool UCaptureManagerDeviceSession::DownloadTake(const FString & TakeName,const FString & DownloadRootDirectory,FString & OutTakeDirectory,ECaptureManagerDeviceError & OutErrorCode,FText & OutErrorMessage,FOnDownloadProgress OnProgress=nullptr)
```

[Разбор связанной реализации](symbols-0859.md#sym-858572)

<a id="sym-858587"></a>

## UCaptureManagerDeviceSession::CancelDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 82 · prototype

```
bool UCaptureManagerDeviceSession::CancelDownload(const FString & TakeName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858577)

<a id="sym-858588"></a>

## UCaptureManagerDeviceSession::CancelAllDownloads

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 84 · prototype

```
void UCaptureManagerDeviceSession::CancelAllDownloads()
```

[Разбор связанной реализации](symbols-0859.md#sym-858578)

<a id="sym-858589"></a>

## UCaptureManagerDeviceSession::IsDownloadCancelRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 85 · prototype

```
bool UCaptureManagerDeviceSession::IsDownloadCancelRequested() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858579)

<a id="sym-858590"></a>

## UCaptureManagerDeviceSession::ClearDownloadCancelRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 86 · prototype

```
void UCaptureManagerDeviceSession::ClearDownloadCancelRequest()
```

[Разбор связанной реализации](symbols-0859.md#sym-858580)

<a id="sym-858591"></a>

## UCaptureManagerDeviceSession::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 89 · prototype

```
bool UCaptureManagerDeviceSession::IsConnected() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858581)

<a id="sym-858592"></a>

## UCaptureManagerDeviceSession::AcquireImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 96 · prototype

```
TSharedPtr<FImpl,ESPMode::ThreadSafe> UCaptureManagerDeviceSession::AcquireImpl() const
```

Комментарий исходника

```
Returns the current FImpl, or null if disconnected. Does not prevent Disconnect() from proceeding.
```

<a id="sym-858593"></a>

## UCaptureManagerDeviceSession::AcquireImplForOperation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceSession.h, строка 99 · prototype

```
UE::CaptureManager::FScopedOperation UCaptureManagerDeviceSession::AcquireImplForOperation() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858566)

Комментарий исходника

```
Returns a scoped handle that keeps an operation in-flight so Disconnect() waits for it to finish.
The operation is automatically released when the handle is destroyed.
```

<a id="sym-858594"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesBySlate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 5 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesBySlate(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,FString SlatePattern,bool bExclude)
```

AST · строки 5–25

```
10 Если (SlatePattern.IsEmpty())
12   Возвращает Takes
15 Объявляет — TArray<FCaptureManagerDeviceTakeInfo> Result;
16 Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
18   Объявляет — const bool bMatches = Take.Slate.MatchesWildcard(SlatePattern, ESearchCase::IgnoreCase);
19   Если (bMatches != bExclude)
21     Вызывает Result.Add(Take)
24 Возвращает Result
```

<a id="sym-858595"></a>

## SortAndTruncate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 27 · function

```
TArray<FCaptureManagerDeviceTakeInfo> SortAndTruncate(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count,TFunctionRef<bool (const FCaptureManagerDeviceTakeInfo &,const FCaptureManagerDeviceTakeInfo &)> Comparator)
```

AST · строки 27–39

```
32 Объявляет — TArray<FCaptureManagerDeviceTakeInfo> Sorted = Takes;
33 Вызывает Sorted.Sort(Comparator)
34 Если (Count > 0 && Count < Sorted.Num())
36   Вызывает Sorted.SetNum(Count)
38 Возвращает Sorted
```

<a id="sym-858596"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLatestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 41 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetLatestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

AST · строки 41–49

```
45 Возвращает SortAndTruncate(Takes, Count, [](const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B) { return A.DateTime > B.DateTime; })
```

<a id="sym-858597"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLatestTakes::__anon5248e0060102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 46 · function

```
UCaptureManagerDeviceTakeFiltersLibrary::GetLatestTakes::__anon5248e0060102(const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает A.DateTime > B.DateTime
```

<a id="sym-858598"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetOldestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 51 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetOldestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

AST · строки 51–59

```
55 Возвращает SortAndTruncate(Takes, Count, [](const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B) { return A.DateTime < B.DateTime; })
```

<a id="sym-858599"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetOldestTakes::__anon5248e0060202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 56 · function

```
UCaptureManagerDeviceTakeFiltersLibrary::GetOldestTakes::__anon5248e0060202(const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает A.DateTime < B.DateTime
```

<a id="sym-858600"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLargestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 61 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetLargestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

AST · строки 61–69

```
65 Возвращает SortAndTruncate(Takes, Count, [](const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B) { return A.TotalSizeBytes > B.TotalSizeBytes; })
```

<a id="sym-858601"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLargestTakes::__anon5248e0060302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 66 · function

```
UCaptureManagerDeviceTakeFiltersLibrary::GetLargestTakes::__anon5248e0060302(const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает A.TotalSizeBytes > B.TotalSizeBytes
```

<a id="sym-858602"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetSmallestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 71 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetSmallestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

AST · строки 71–79

```
75 Возвращает SortAndTruncate(Takes, Count, [](const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B) { return A.TotalSizeBytes < B.TotalSizeBytes; })
```

<a id="sym-858603"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetSmallestTakes::__anon5248e0060402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 76 · function

```
UCaptureManagerDeviceTakeFiltersLibrary::GetSmallestTakes::__anon5248e0060402(const FCaptureManagerDeviceTakeInfo& A, const FCaptureManagerDeviceTakeInfo& B)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает A.TotalSizeBytes < B.TotalSizeBytes
```

<a id="sym-858604"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLatestSlate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 81 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetLatestSlate(const TArray<FCaptureManagerDeviceTakeInfo> & Takes)
```

AST · строки 81–109

```
84 Если (Takes.IsEmpty())
86   Возвращает {}
89 Объявляет — const FCaptureManagerDeviceTakeInfo* Latest = &Takes[0];
90 Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
92   Если (Take.DateTime > Latest->DateTime)
94     Записывает в Latest значение &Take
98 Объявляет — const FString& SlateName = Latest->Slate;
100 Объявляет — TArray<FCaptureManagerDeviceTakeInfo> Result;
101 Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
103   Если (Take.Slate == SlateName)
105     Вызывает Result.Add(Take)
108 Возвращает Result
```

<a id="sym-858605"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesByDateRange

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.cpp, строка 111 · function

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesByDateRange(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,FDateTime AfterDateTime,FDateTime BeforeDateTime)
```

AST · строки 111–138

```
116 Объявляет — const bool bHasAfter = AfterDateTime != FDateTime();
117 Объявляет — const bool bHasBefore = BeforeDateTime != FDateTime();
119 Если (!bHasAfter && !bHasBefore)
121   Возвращает Takes
124 Объявляет — TArray<FCaptureManagerDeviceTakeInfo> Result;
125 Перебор — for (const FCaptureManagerDeviceTakeInfo& Take : Takes)
127   Если (bHasAfter && Take.DateTime < AfterDateTime)
129     Переходит к следующей итерации — continue;
131   Если (bHasBefore && Take.DateTime > BeforeDateTime)
133     Переходит к следующей итерации — continue;
135   Вызывает Result.Add(Take)
137 Возвращает Result
```

<a id="sym-858606"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesBySlate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 24 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesBySlate(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,FString SlatePattern,bool bExclude=false)
```

[Разбор связанной реализации](symbols-0859.md#sym-858594)

<a id="sym-858607"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesByDateRange

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 37 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::FilterTakesByDateRange(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,FDateTime AfterDateTime,FDateTime BeforeDateTime)
```

[Разбор связанной реализации](symbols-0859.md#sym-858605)

<a id="sym-858608"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLatestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 51 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetLatestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

[Разбор связанной реализации](symbols-0859.md#sym-858596)

<a id="sym-858609"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetOldestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 64 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetOldestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

[Разбор связанной реализации](symbols-0859.md#sym-858598)

<a id="sym-858610"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLargestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 77 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetLargestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

[Разбор связанной реализации](symbols-0859.md#sym-858600)

<a id="sym-858611"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetSmallestTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 90 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetSmallestTakes(const TArray<FCaptureManagerDeviceTakeInfo> & Takes,int32 Count)
```

[Разбор связанной реализации](symbols-0859.md#sym-858602)

<a id="sym-858612"></a>

## UCaptureManagerDeviceTakeFiltersLibrary::GetLatestSlate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/Private/CaptureManagerDeviceTakeFiltersLibrary.h, строка 102 · prototype

```
TArray<FCaptureManagerDeviceTakeInfo> UCaptureManagerDeviceTakeFiltersLibrary::GetLatestSlate(const TArray<FCaptureManagerDeviceTakeInfo> & Takes)
```

[Разбор связанной реализации](symbols-0859.md#sym-858604)

<a id="sym-858613"></a>

## FCaptureManagerEditorSettingsModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.cpp, строка 14 · function

```
void FCaptureManagerEditorSettingsModule::StartupModule()
```

AST · строки 14–21

```
16 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCaptureManagerEditorSettingsModule::PostEngineInit)
17 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FCaptureManagerEditorSettingsModule::EnginePreExit)
19 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Вызывает PropertyModule.RegisterCustomClassLayout(UCaptureManagerEditorSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCaptureManagerEditorSettingsCustomization::MakeInstance))
```

<a id="sym-858614"></a>

## FCaptureManagerEditorSettingsModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.cpp, строка 23 · function

```
void FCaptureManagerEditorSettingsModule::ShutdownModule()
```

AST · строки 23–27

```
25 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
26 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-858615"></a>

## FCaptureManagerEditorSettingsModule::PostEngineInit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.cpp, строка 29 · function

```
void FCaptureManagerEditorSettingsModule::PostEngineInit()
```

AST · строки 29–34

```
31 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
32 Вызывает check(Settings)
33 Вызывает Settings->Initialize()
```

<a id="sym-858616"></a>

## FCaptureManagerEditorSettingsModule::EnginePreExit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.cpp, строка 36 · function

```
void FCaptureManagerEditorSettingsModule::EnginePreExit()
```

AST · строки 36–42

```
38 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
40   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Capture Manager")
```

<a id="sym-858617"></a>

## FCaptureManagerEditorSettingsModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.h, строка 12 · prototype

```
void FCaptureManagerEditorSettingsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858613)

<a id="sym-858618"></a>

## FCaptureManagerEditorSettingsModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.h, строка 13 · prototype

```
void FCaptureManagerEditorSettingsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858614)

<a id="sym-858619"></a>

## FCaptureManagerEditorSettingsModule::PostEngineInit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.h, строка 17 · prototype

```
void FCaptureManagerEditorSettingsModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0859.md#sym-858615)

<a id="sym-858620"></a>

## FCaptureManagerEditorSettingsModule::EnginePreExit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/CaptureManagerEditorSettingsModule.h, строка 18 · prototype

```
void FCaptureManagerEditorSettingsModule::EnginePreExit()
```

[Разбор связанной реализации](symbols-0859.md#sym-858616)

<a id="sym-858621"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerEditorSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858622"></a>

## DisplayNotification

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 52 · function

```
void DisplayNotification(UE::CaptureManager::Private::ServerLaunchState InState)
```

AST · строки 52–81

```
54 Объявляет — using namespace UE::CaptureManager::Private;
56 Объявляет — FString Message;
57 Объявляет — SNotificationItem::ECompletionState CompletionState;
58 Выбор ветви — switch (InState)
60   Ветка ServerLaunchState::ALREADY_RUNNING
61     Записывает в Message значение "The Ingest Server is already running."
62     Записывает в CompletionState значение SNotificationItem::CS_None
63     Выходит из ближайшего цикла или switch — break;
64   Ветка ServerLaunchState::SUCCESS
65     Записывает в Message значение "Successfully launched the Ingest Server"
66     Записывает в CompletionState значение SNotificationItem::CS_Success
67     Выходит из ближайшего цикла или switch — break;
68   Ветка ServerLaunchState::FAILURE
69   Ветка default
70     Записывает в Message значение "Failed to launch the Ingest Server"
71     Записывает в CompletionState значение SNotificationItem::CS_Fail
72     Выходит из ближайшего цикла или switch — break;
74 Объявляет — FNotificationInfo Info(FText::FromString(Message));
75 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
77 Если (Notification)
79   Вызывает Notification->SetCompletionState(CompletionState)
```

<a id="sym-858623"></a>

## UCaptureManagerEditorSettings::StartIngestServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 83 · function

```
bool UCaptureManagerEditorSettings::StartIngestServer()
```

AST · строки 83–101

```
85 Объявляет — using namespace UE::CaptureManager::Private;
87 Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
90 Объявляет — FText IngestServerStartingMessage = LOCTEXT("IngestServerStarting", "Starting the Ingest Server ...");
91 Вызывает UE_LOGF(LogCaptureManagerEditorSettings, Display, "%ls", *IngestServerStartingMessage.ToString())
93 Объявляет — bool bResult = LiveLinkHubExportServerModule.StartExportServer(IngestServerPort);
95 Вызывает DisplayNotification(bResult ? ServerLaunchState::SUCCESS : ServerLaunchState::FAILURE)
97 Объявляет — FText Message = bResult ? LOCTEXT("IngestServerStart_Success", "Ingest Server started") : LOCTEXT("IngestServerStart_Failure", "Failed to start the Ingest Server");
98 Вызывает UE_LOGF(LogCaptureManagerEditorSettings, Display, "%ls", *Message.ToString())
100 Возвращает bResult
```

<a id="sym-858624"></a>

## UCaptureManagerEditorSettings::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 103 · function

```
void UCaptureManagerEditorSettings::Initialize()
```

AST · строки 103–184

```
105 Объявляет — using namespace UE::CaptureManager::Private;
107 Записывает в CategoryName значение "Plugins"
109 Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
112 Записывает в HubMessagingModule значение &FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging")
113 Вызывает HubMessagingModule->OnConnectionEstablished().AddUObject(this, &UCaptureManagerEditorSettings::OnHubConnectionEstablished)
115 Записывает в LiveLinkClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
117 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddWeakLambda(this, [](const FName& InFeatureName, IModularFeature* InFeature) { if (UObjectInitialized() && InFeatureName == ILiveLinkClient::ModularFeatureName) { if (UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>()) { Settings->LiveLinkClient = nullptr; } } } )
130 Если (GEditor)
133   Объявляет — constexpr bool bLoop = true;
134   Если (GEditor->IsTimerManagerValid())
136     Вызывает GEditor->GetTimerManager()->SetTimer(TimerHandle, FTimerDelegate::CreateUObject(this, &UCaptureManagerEditorSettings::CheckHubConnection), CheckConnectionIntervalSeconds, bLoop)
140   Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
141   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
142   Объявляет — FToolMenuSection& Section = Menu->AddSection("VirtualProductionSection", LOCTEXT("VirtualProductionSection", "Virtual Production"));
144   Вызывает Section.AddMenuEntry("IngestServer", LOCTEXT("IngestServerLabel", "Ingest Server"), LOCTEXT("IngestServerTooltip", "Launch the Capture Manager Ingest Server."), FSlateIcon(FCaptureManagerStyle::Get().GetStyleSetName(), "CaptureManagerIcon"), FUIAction(FExecuteAction::CreateLambda([this, &LiveLinkHubExportServerModule]() { if (!LiveLinkHubExportServerModule.IsExportServerRunning()) { StartIngestServer(); } else { DisplayNotification(ServerLaunchState::ALREADY_RUNNING); } }) ) )
162 Вызывает InitializeValuesIfNotSet()
164 Записывает в GeneralNamingTokens значение NewObject<UCaptureManagerIngestNamingTokens>(this, UCaptureManagerIngestNamingTokens::StaticClass())
165 Вызывает GeneralNamingTokens->CreateDefaultTokens()
167 Записывает в VideoNamingTokens значение NewObject<UCaptureManagerVideoNamingTokens>(this, UCaptureManagerVideoNamingTokens::StaticClass())
168 Вызывает VideoNamingTokens->CreateDefaultTokens()
170 Записывает в AudioNamingTokens значение NewObject<UCaptureManagerAudioNamingTokens>(this, UCaptureManagerAudioNamingTokens::StaticClass())
171 Вызывает AudioNamingTokens->CreateDefaultTokens()
173 Записывает в CalibrationNamingTokens значение NewObject<UCaptureManagerCalibrationNamingTokens>(this, UCaptureManagerCalibrationNamingTokens::StaticClass())
174 Вызывает CalibrationNamingTokens->CreateDefaultTokens()
176 Записывает в LensFileNamingTokens значение NewObject<UCaptureManagerLensFileNamingTokens>(this, UCaptureManagerLensFileNamingTokens::StaticClass())
177 Вызывает LensFileNamingTokens->CreateDefaultTokens()
179 Записывает в VideoEncoderNamingTokens значение NewObject<UCaptureManagerVideoEncoderTokens>(this, UCaptureManagerVideoEncoderTokens::StaticClass())
180 Вызывает VideoEncoderNamingTokens->CreateDefaultTokens()
182 Записывает в AudioEncoderNamingTokens значение NewObject<UCaptureManagerAudioEncoderTokens>(this, UCaptureManagerAudioEncoderTokens::StaticClass())
183 Вызывает AudioEncoderNamingTokens->CreateDefaultTokens()
```

<a id="sym-858625"></a>

## UCaptureManagerEditorSettings::Initialize::__anon3972f00e0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 119 · function

```
UCaptureManagerEditorSettings::Initialize::__anon3972f00e0102(const FName& InFeatureName, IModularFeature* InFeature)
```

Лямбда AST · строки 119–127

```
118 Захват лямбды — []
120 Если (UObjectInitialized() && InFeatureName == ILiveLinkClient::ModularFeatureName)
122   Если (UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>())
124     Записывает в Settings->LiveLinkClient значение nullptr
```

<a id="sym-858626"></a>

## UCaptureManagerEditorSettings::Initialize::__anon3972f00e0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 148 · function

```
UCaptureManagerEditorSettings::Initialize::__anon3972f00e0202()
```

Лямбда AST · строки 148–157

```
148 Захват лямбды — [this, &LiveLinkHubExportServerModule]
149 Если (!LiveLinkHubExportServerModule.IsExportServerRunning())
151   Вызывает StartIngestServer()
153 Иначе
155   Вызывает DisplayNotification(ServerLaunchState::ALREADY_RUNNING)
```

<a id="sym-858627"></a>

## UCaptureManagerEditorSettings::GetGeneralNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 186 · function

```
TObjectPtr<const UCaptureManagerIngestNamingTokens> UCaptureManagerEditorSettings::GetGeneralNamingTokens() const
```

AST · строки 186–189

```
188 Возвращает GeneralNamingTokens
```

<a id="sym-858628"></a>

## UCaptureManagerEditorSettings::GetVideoNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 191 · function

```
TObjectPtr<const UCaptureManagerVideoNamingTokens> UCaptureManagerEditorSettings::GetVideoNamingTokens() const
```

AST · строки 191–194

```
193 Возвращает VideoNamingTokens
```

<a id="sym-858629"></a>

## UCaptureManagerEditorSettings::GetAudioNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 196 · function

```
TObjectPtr<const UCaptureManagerAudioNamingTokens> UCaptureManagerEditorSettings::GetAudioNamingTokens() const
```

AST · строки 196–199

```
198 Возвращает AudioNamingTokens
```

<a id="sym-858630"></a>

## UCaptureManagerEditorSettings::GetCalibrationNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 201 · function

```
TObjectPtr<const UCaptureManagerCalibrationNamingTokens> UCaptureManagerEditorSettings::GetCalibrationNamingTokens() const
```

AST · строки 201–204

```
203 Возвращает CalibrationNamingTokens
```

<a id="sym-858631"></a>

## UCaptureManagerEditorSettings::GetLensFileNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 206 · function

```
TObjectPtr<const UCaptureManagerLensFileNamingTokens> UCaptureManagerEditorSettings::GetLensFileNamingTokens() const
```

AST · строки 206–209

```
208 Возвращает LensFileNamingTokens
```

<a id="sym-858632"></a>

## UCaptureManagerEditorSettings::GetVideoEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 211 · function

```
TObjectPtr<const UCaptureManagerVideoEncoderTokens> UCaptureManagerEditorSettings::GetVideoEncoderNamingTokens() const
```

AST · строки 211–214

```
213 Возвращает VideoEncoderNamingTokens
```

<a id="sym-858633"></a>

## UCaptureManagerEditorSettings::GetAudioEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 216 · function

```
TObjectPtr<const UCaptureManagerAudioEncoderTokens> UCaptureManagerEditorSettings::GetAudioEncoderNamingTokens() const
```

AST · строки 216–219

```
218 Возвращает AudioEncoderNamingTokens
```

<a id="sym-858634"></a>

## UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 221 · function

```
UCaptureManagerEditorSettings * UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings()
```

AST · строки 221–224

```
223 Возвращает GetMutableDefault<UCaptureManagerEditorSettings>()
```

<a id="sym-858635"></a>

## UCaptureManagerEditorSettings::SetMediaDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 227 · function

```
void UCaptureManagerEditorSettings::SetMediaDirectory(const FDirectoryPath & InMediaDirectory)
```

AST · строки 227–251

```
229 Записывает в MediaDirectory значение InMediaDirectory
232 Объявляет — TGuardValue<bool> ProgrammaticSetterGuard(bInProgrammaticSetter, true);
234 Объявляет — FProperty* MediaDirectoryProperty = FindFProperty<FProperty>(UCaptureManagerEditorSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, MediaDirectory));
236 Если (MediaDirectoryProperty)
238   Объявляет — FPropertyChangedEvent MediaDirectoryChangedEvent = FPropertyChangedEvent(MediaDirectoryProperty, EPropertyChangeType::ValueSet);
239   Вызывает PostEditChangeProperty(MediaDirectoryChangedEvent)
241 Иначе
243   Объявляет — FText MediaDirectoryFailedMessage = LOCTEXT("FailedToFindMediaDirectory", "Failed to find MediaDirectory property for reflection. Settings will save but PostEditChangeProperty notifications may not fire correctly.");
244   Вызывает UE_LOGF(LogCaptureManagerEditorSettings, Warning, "%ls", *MediaDirectoryFailedMessage.ToString())
248   Вызывает OnCaptureManagerEditorSettingsChanged.Broadcast()
250 Вызывает SaveConfig()
```

<a id="sym-858636"></a>

## UCaptureManagerEditorSettings::SetImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 253 · function

```
void UCaptureManagerEditorSettings::SetImportDirectory(const FDirectoryPath & InImportDirectory)
```

AST · строки 253–351

```
255 Объявляет — bool bIsValidPath = false;
256 Объявляет — FText ValidationError;
258 Если (!InImportDirectory.Path.IsEmpty())
260   Если (InImportDirectory.Path.EndsWith(TEXT("/")))
262     Записывает в ValidationError значение FText::Format( LOCTEXT("ImportDirectoryTrailingSlash", "Import Directory path cannot end with a trailing slash. Invalid path: {0}"), FText::FromString(InImportDirectory.Path))
267   Иначе
267     Если (FPackageName::IsValidLongPackageName(InImportDirectory.Path, false))
269       Объявляет — FString InContentRoot;
270       Объявляет — FString InRelativePath;
271       Объявляет — FString InLeafName;
273       Если (FPackageName::SplitLongPackageName(InImportDirectory.Path, InContentRoot, InRelativePath, InLeafName))
280         Если (!InContentRoot.StartsWith(TEXT("/Engine")) && !InContentRoot.StartsWith(TEXT("/Script")) && !InContentRoot.StartsWith(TEXT("/Temp")))
284           Записывает в bIsValidPath значение true
286         Иначе
288           Записывает в ValidationError значение FText::Format( LOCTEXT("ImportDirectoryReadOnlyRoot", "Import Directory cannot be in a read-only content root: {0}"), FText::FromString(InContentRoot))
294       Иначе
296         Записывает в ValidationError значение FText::Format( LOCTEXT("ImportDirectoryCannotParse", "Could not parse import directory path: {0}"), FText::FromString(InImportDirectory.Path))
302     Иначе
304       Записывает в ValidationError значение FText::Format( LOCTEXT("ImportDirectoryInvalidPackageName", "Import Directory must be a valid package path. Invalid path: {0}"), FText::FromString(InImportDirectory.Path))
310 Иначе
312   Записывает в ValidationError значение LOCTEXT("ImportDirectoryEmpty", "Import Directory cannot be empty. Provide a valid writeable content path.")
316 Если (!bIsValidPath)
318   Вызывает UE_LOGF(LogCaptureManagerEditorSettings, Error, "%ls", *ValidationError.ToString())
319   Вызывает ResetImportDirectory()
321 Иначе
323   Записывает в ImportDirectory значение InImportDirectory
326 Вызывает SaveConfig()
329 Объявляет — TGuardValue<bool> ProgrammaticSetterGuard(bInProgrammaticSetter, true);
331 Объявляет — FProperty* ImportDirectoryProperty = FindFProperty<FProperty>(UCaptureManagerEditorSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, ImportDirectory));
335 Если (ImportDirectoryProperty)
337   Объявляет — FPropertyChangedEvent ImportDirectoryChangedEvent = FPropertyChangedEvent(ImportDirectoryProperty, EPropertyChangeType::ValueSet);
339   Вызывает PostEditChangeProperty(ImportDirectoryChangedEvent)
341 Иначе
343   Объявляет — FText ImportDirectoryFailedMessage = LOCTEXT("FailedToFindImportDirectory", "Failed to find ImportDirectory property for reflection. Settings will save but PostEditChangeProperty notifications may not fire correctly.");
344   Вызывает UE_LOGF(LogCaptureManagerEditorSettings, Warning, "%ls", *ImportDirectoryFailedMessage.ToString())
349   Вызывает OnCaptureManagerEditorSettingsChanged.Broadcast()
```

<a id="sym-858637"></a>

## UCaptureManagerEditorSettings::GetVerifiedImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 354 · function

```
FString UCaptureManagerEditorSettings::GetVerifiedImportDirectory()
```

AST · строки 354–371

```
356 Если (ImportDirectory.Path.IsEmpty())
358   Вызывает ResetImportDirectory()
360 Иначе
362   Объявляет — FString BaseImportDirectory = GetBaseImportDirectory();
363   Если (BaseImportDirectory != CachedBaseImportDirectory)
365     Вызывает ImportDirectory.Path.ReplaceInline(*CachedBaseImportDirectory, *BaseImportDirectory)
366     Записывает в CachedBaseImportDirectory значение MoveTemp(BaseImportDirectory)
370 Возвращает ImportDirectory.Path
```

<a id="sym-858638"></a>

## UCaptureManagerEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 373 · function

```
void UCaptureManagerEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 373–389

```
375 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
378 Если (!bInProgrammaticSetter)
380   Вызывает InitializeValuesIfNotSet()
383 Ветка препроцессора — #if WITH_EDITOR
384   Если (InPropertyChangedEvent.Property != nullptr)
386     Вызывает OnCaptureManagerEditorSettingsChanged.Broadcast()
```

<a id="sym-858639"></a>

## UCaptureManagerEditorSettings::GetBaseImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 391 · function

```
FString UCaptureManagerEditorSettings::GetBaseImportDirectory() const
```

AST · строки 391–397

```
393 Объявляет — static const FString DefaultRelativePath = TEXT("/Game/");
394 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
396 Возвращает ContentBrowserModule.Get().GetInitialPathToSaveAsset(FContentBrowserItemPath(DefaultRelativePath, EContentBrowserPathType::Internal)).GetInternalPathString()
```

<a id="sym-858640"></a>

## UCaptureManagerEditorSettings::ResetImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 399 · function

```
void UCaptureManagerEditorSettings::ResetImportDirectory()
```

AST · строки 399–405

```
401 Объявляет — using namespace UE::CaptureManager;
403 Записывает в CachedBaseImportDirectory значение GetBaseImportDirectory()
404 Записывает в ImportDirectory.Path значение FPaths::Combine(CachedBaseImportDirectory, Private::DefaultImportDirectory)
```

<a id="sym-858641"></a>

## UCaptureManagerEditorSettings::InitializeValuesIfNotSet

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 407 · function

```
void UCaptureManagerEditorSettings::InitializeValuesIfNotSet()
```

AST · строки 407–479

```
409 Объявляет — using namespace UE::CaptureManager;
411 Если (MediaDirectory.Path.IsEmpty())
413   Записывает в MediaDirectory.Path значение FPaths::Combine(FPlatformProcess::UserSettingsDir(), Private::DefaultMediaDirectory)
416 Если (ImportDirectory.Path.IsEmpty())
418   Вызывает ResetImportDirectory()
421 Если (CaptureDataAssetName.IsEmpty())
423   Записывает в CaptureDataAssetName значение Private::DefaultCaptureDataAssetName
426 Если (ImageSequenceAssetName.IsEmpty())
428   Записывает в ImageSequenceAssetName значение Private::DefaultImageSequenceAssetName
431 Если (DepthSequenceAssetName.IsEmpty())
433   Записывает в DepthSequenceAssetName значение Private::DefaultDepthSequenceAssetName
436 Если (SoundwaveAssetName.IsEmpty())
438   Записывает в SoundwaveAssetName значение Private::DefaultAudioAssetName
441 Если (CalibrationAssetName.IsEmpty())
443   Записывает в CalibrationAssetName значение Private::DefaultCalibAssetName
446 Если (LensFileAssetName.IsEmpty())
448   Записывает в LensFileAssetName значение Private::DefaultLensFileAssetName
452 Если (CustomVideoCommandArguments.IsEmpty())
454   Записывает в CustomVideoCommandArguments значение FString(UE::CaptureManager::EncoderDefaults::VideoCommandArgs)
457 Если (CustomAudioCommandArguments.IsEmpty())
459   Записывает в CustomAudioCommandArguments значение FString(UE::CaptureManager::EncoderDefaults::AudioCommandArgs)
462 Вызывает CustomVideoCommandArguments.ReplaceInline(TEXT("{InputFileName}"), TEXT("{input}"))
463 Вызывает CustomVideoCommandArguments.ReplaceInline(TEXT("{OutputFileName}"), TEXT("{output}"))
464 Вызывает CustomVideoCommandArguments.ReplaceInline(TEXT("{ConversionFilters}"), TEXT("{params}"))
466 Вызывает CustomAudioCommandArguments.ReplaceInline(TEXT("{InputFileName}"), TEXT("{input}"))
467 Вызывает CustomAudioCommandArguments.ReplaceInline(TEXT("{OutputFileName}"), TEXT("{output}"))
472 Если (CustomVideoCommandArguments == UE::CaptureManager::EncoderDefaults::LegacyVideoCommandArgs_NoFpsMode)
474   Записывает в CustomVideoCommandArguments значение FString(UE::CaptureManager::EncoderDefaults::VideoCommandArgs)
475   Вызывает UpdateSinglePropertyInConfigFile( GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, CustomVideoCommandArguments)), GetDefaultConfigFilename())
```

<a id="sym-858642"></a>

## UCaptureManagerEditorSettings::OnHubConnectionEstablished

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 481 · function

```
void UCaptureManagerEditorSettings::OnHubConnectionEstablished(FGuid SourceId)
```

AST · строки 481–499

```
483 Объявляет — using namespace UE::CaptureManager::Private;
485 Вызывает DetectedHubsArray.Emplace(SourceId)
487 Если (bLaunchIngestServerOnLiveLinkHubConnection)
489   Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
492   Если (!LiveLinkHubExportServerModule.IsExportServerRunning())
494     Объявляет — FText ConnectedToHubMessage = FText::Format(LOCTEXT("ConnectedToHubInstance", "Connected to Live Link Hub instance [{0}]"), FText::FromString(SourceId.ToString()));
495     Вызывает UE_LOGF(LogCaptureManagerEditorSettings, Display, "%ls", *ConnectedToHubMessage.ToString())
496     Вызывает StartIngestServer()
```

<a id="sym-858643"></a>

## UCaptureManagerEditorSettings::CheckHubConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 501 · function

```
void UCaptureManagerEditorSettings::CheckHubConnection()
```

AST · строки 501–536

```
503 Если (bLaunchIngestServerOnLiveLinkHubConnection)
505   Объявляет — using namespace UE::CaptureManager::Private;
507   Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
510   Объявляет — TArray<FGuid> InvalidSources;
512   Перебор — for (const FGuid& HubId : DetectedHubsArray)
514     Если (LiveLinkClient && LiveLinkClient->IsSourceStillValid(HubId))
517       Если (!LiveLinkHubExportServerModule.IsExportServerRunning())
519         Если (StartIngestServer())
521           Завершает вызов без значения
525     Иначе
527       Вызывает InvalidSources.Add(HubId)
531   Вызывает DetectedHubsArray.RemoveAll([&InvalidSources](const auto& Item) { return InvalidSources.Contains(Item); })
```

<a id="sym-858644"></a>

## UCaptureManagerEditorSettings::CheckHubConnection::__anon3972f00e0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettings.cpp, строка 532 · function

```
UCaptureManagerEditorSettings::CheckHubConnection::__anon3972f00e0302(const auto& Item)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [&InvalidSources]
533 Возвращает InvalidSources.Contains(Item)
```

<a id="sym-858645"></a>

## FCaptureManagerEditorSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FCaptureManagerEditorSettingsCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FCaptureManagerEditorSettingsCustomization>()
```

<a id="sym-858646"></a>

## FCaptureManagerEditorSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.cpp, строка 23 · function

```
void FCaptureManagerEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 23–145

```
29 Объявляет — auto BuildSlate = [this](const TSharedRef<IPropertyHandle> InHandle, IDetailPropertyRow* InPropertyRow, const FNamingTokenFilterArgs& InTokenArgs) { InPropertyRow->CustomWidget() .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(STextBlock) .Text(InHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableText) .IsReadOnly(true) .Text_Raw(this, &FCaptureManagerEditorSettingsCustomization::GetDisplayTokenText, InTokenArgs) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]; };
53 Объявляет — FNamingTokenFilterArgs DefaultArgs({ {}, false });
56 Объявляет — const TSharedRef<IPropertyHandle> ImportTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, ImportTokens));
57 Объявляет — IDetailPropertyRow* ImportTokensRow = InDetailBuilder.EditDefaultProperty(ImportTokensHandle);
58 Вызывает check(ImportTokensRow)
60 Объявляет — FNamingTokenFilterArgs ImportArgs = DefaultArgs;
61 Если (const TObjectPtr<const UCaptureManagerIngestNamingTokens> Tokens = GetDefault<UCaptureManagerEditorSettings>()->GetGeneralNamingTokens())
63   Вызывает ImportArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
65 Вызывает BuildSlate(ImportTokensHandle, ImportTokensRow, ImportArgs)
68 Объявляет — const TSharedRef<IPropertyHandle> VideoTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, VideoTokens));
69 Объявляет — IDetailPropertyRow* VideoTokensRow = InDetailBuilder.EditDefaultProperty(VideoTokensHandle);
70 Вызывает check(VideoTokensRow)
72 Объявляет — FNamingTokenFilterArgs VideoArgs = DefaultArgs;
73 Если (const TObjectPtr<const UCaptureManagerVideoNamingTokens> VideoTokens = GetDefault<UCaptureManagerEditorSettings>()->GetVideoNamingTokens())
75   Вызывает VideoArgs.AdditionalNamespacesToInclude.Add(VideoTokens->GetNamespace())
77 Вызывает BuildSlate(VideoTokensHandle, VideoTokensRow, VideoArgs)
80 Объявляет — const TSharedRef<IPropertyHandle> AudioTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, AudioTokens));
81 Объявляет — IDetailPropertyRow* AudioTokensRow = InDetailBuilder.EditDefaultProperty(AudioTokensHandle);
82 Вызывает check(AudioTokensRow)
84 Объявляет — FNamingTokenFilterArgs AudioArgs = DefaultArgs;
85 Если (const TObjectPtr<const UCaptureManagerAudioNamingTokens> AudioTokens = GetDefault<UCaptureManagerEditorSettings>()->GetAudioNamingTokens())
87   Вызывает AudioArgs.AdditionalNamespacesToInclude.Add(AudioTokens->GetNamespace())
89 Вызывает BuildSlate(AudioTokensHandle, AudioTokensRow, AudioArgs)
92 Объявляет — const TSharedRef<IPropertyHandle> CalibTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, CalibrationTokens));
93 Объявляет — IDetailPropertyRow* CalibTokensRow = InDetailBuilder.EditDefaultProperty(CalibTokensHandle);
94 Вызывает check(CalibTokensRow)
96 Объявляет — FNamingTokenFilterArgs CalibArgs = DefaultArgs;
97 Если (const TObjectPtr<const UCaptureManagerCalibrationNamingTokens> CalibTokens = GetDefault<UCaptureManagerEditorSettings>()->GetCalibrationNamingTokens())
99   Вызывает CalibArgs.AdditionalNamespacesToInclude.Add(CalibTokens->GetNamespace())
101 Вызывает BuildSlate(CalibTokensHandle, CalibTokensRow, CalibArgs)
104 Объявляет — const TSharedRef<IPropertyHandle> LensFileTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, LensFileTokens));
105 Объявляет — IDetailPropertyRow* LensFileTokensRow = InDetailBuilder.EditDefaultProperty(LensFileTokensHandle);
106 Вызывает check(LensFileTokensRow)
108 Объявляет — FNamingTokenFilterArgs LensFileArgs = DefaultArgs;
109 Если (const TObjectPtr<const UCaptureManagerLensFileNamingTokens> LensFileTokens = GetDefault<UCaptureManagerEditorSettings>()->GetLensFileNamingTokens())
111   Вызывает LensFileArgs.AdditionalNamespacesToInclude.Add(LensFileTokens->GetNamespace())
113 Вызывает BuildSlate(LensFileTokensHandle, LensFileTokensRow, LensFileArgs)
116 Объявляет — const TSharedRef<IPropertyHandle> VideoCommandTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, VideoCommandTokens));
117 Объявляет — IDetailPropertyRow* VideoCommandTokensRow = InDetailBuilder.EditDefaultProperty(VideoCommandTokensHandle);
118 Вызывает check(VideoCommandTokensRow)
120 Объявляет — FNamingTokenFilterArgs VideoCommandArgs = DefaultArgs;
121 Если (const TObjectPtr<const UCaptureManagerVideoEncoderTokens> VideoTokens = GetDefault<UCaptureManagerEditorSettings>()->GetVideoEncoderNamingTokens())
123   Вызывает VideoCommandArgs.AdditionalNamespacesToInclude.Add(VideoTokens->GetNamespace())
125 Вызывает BuildSlate(VideoCommandTokensHandle, VideoCommandTokensRow, VideoCommandArgs)
128 Объявляет — const TSharedRef<IPropertyHandle> AudioCommandTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, AudioCommandTokens));
129 Объявляет — IDetailPropertyRow* AudioCommandTokensRow = InDetailBuilder.EditDefaultProperty(AudioCommandTokensHandle);
130 Вызывает check(AudioCommandTokensRow)
132 Объявляет — FNamingTokenFilterArgs AudioCommandArgs = DefaultArgs;
133 Если (const TObjectPtr<const UCaptureManagerAudioEncoderTokens> AudioTokens = GetDefault<UCaptureManagerEditorSettings>()->GetAudioEncoderNamingTokens())
135   Вызывает AudioCommandArgs.AdditionalNamespacesToInclude.Add(AudioTokens->GetNamespace())
137 Вызывает BuildSlate(AudioCommandTokensHandle, AudioCommandTokensRow, AudioCommandArgs)
140 Объявляет — const TSharedRef<IPropertyHandle> GlobalTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerEditorSettings, GlobalTokens));
141 Объявляет — IDetailPropertyRow* GlobalTokensRow = InDetailBuilder.EditDefaultProperty(GlobalTokensHandle);
142 Вызывает check(GlobalTokensRow)
144 Вызывает BuildSlate(GlobalTokensHandle, GlobalTokensRow, FNamingTokenFilterArgs())
```

<a id="sym-858647"></a>

## FCaptureManagerEditorSettingsCustomization::CustomizeDetails::__anon64ff22470102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.cpp, строка 29 · function

```
FCaptureManagerEditorSettingsCustomization::CustomizeDetails::__anon64ff22470102(const TSharedRef<IPropertyHandle> InHandle, IDetailPropertyRow* InPropertyRow, const FNamingTokenFilterArgs& InTokenArgs)
```

Лямбда AST · строки 29–51

```
29 Захват лямбды — [this]
30 Операция — InPropertyRow->CustomWidget() .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(STextBlock) .Text(InHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableText) .IsReadOnly(true) .Text_Raw(this, &FCaptureManagerEditorSettingsCustomization::GetDisplayTokenText, InTokenArgs) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-858648"></a>

## FCaptureManagerEditorSettingsCustomization::GetDisplayTokenText

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.cpp, строка 147 · function

```
FText FCaptureManagerEditorSettingsCustomization::GetDisplayTokenText(FNamingTokenFilterArgs InArgs) const
```

AST · строки 147–155

```
149 Объявляет — FString FormattedTokensString = TEXT("None");
150 Если (GEngine)
152   Записывает в FormattedTokensString значение GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->GetFormattedTokensStringForDisplay(MoveTemp(InArgs))
154 Возвращает FText::FromString(FormattedTokensString)
```

<a id="sym-858649"></a>

## FCaptureManagerEditorSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCaptureManagerEditorSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0859.md#sym-858645)

<a id="sym-858650"></a>

## FCaptureManagerEditorSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.h, строка 17 · prototype

```
void FCaptureManagerEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0859.md#sym-858646)

<a id="sym-858651"></a>

## FCaptureManagerEditorSettingsCustomization::GetDisplayTokenText

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorSettingsCustomization.h, строка 20 · prototype

```
FText FCaptureManagerEditorSettingsCustomization::GetDisplayTokenText(FNamingTokenFilterArgs InArgs) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858648)

<a id="sym-858652"></a>

## UCaptureManagerIngestNamingTokens::UCaptureManagerIngestNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 10 · function

```
UCaptureManagerIngestNamingTokens::UCaptureManagerIngestNamingTokens()
```

AST · строки 10–18

```
12 Записывает в Namespace значение TEXT("cmi")
14 Вызывает IngestGeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::IdKey), { FString(UE::CaptureManager::GeneralTokens::IdKey), LOCTEXT("DeviceId", "Unique Id")})
15 Вызывает IngestGeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::DeviceKey), { FString(UE::CaptureManager::GeneralTokens::DeviceKey), LOCTEXT("DeviceName", "Device User Name")})
16 Вызывает IngestGeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::SlateKey), { FString(UE::CaptureManager::GeneralTokens::SlateKey), LOCTEXT("DeviceSlate", "Slate")})
17 Вызывает IngestGeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::TakeKey), { FString(UE::CaptureManager::GeneralTokens::TakeKey), LOCTEXT("DeviceTake", "Take")})
```

<a id="sym-858653"></a>

## UCaptureManagerIngestNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 20 · function

```
UE::CaptureManager::FIngestToken UCaptureManagerIngestNamingTokens::GetToken(const FString & InKey) const
```

AST · строки 20–24

```
22 Вызывает check(IngestGeneralTokens.Contains(InKey))
23 Возвращает IngestGeneralTokens[InKey]
```

<a id="sym-858654"></a>

## UCaptureManagerIngestNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 26 · function

```
void UCaptureManagerIngestNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 26–43

```
28 Вызывает Super::OnCreateDefaultTokens(OutTokens)
30 Перебор — for (const TPair<FString, UE::CaptureManager::FIngestToken>& Token : IngestGeneralTokens)
32   Вызывает OutTokens.Emplace( Token.Value.Name, Token.Value.Description, FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda( [Name = Token.Value.Name] { return FText::FromString(Name); } ) )
```

<a id="sym-858655"></a>

## UCaptureManagerIngestNamingTokens::OnCreateDefaultTokens::__anone882210d0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 36 · function

```
UCaptureManagerIngestNamingTokens::OnCreateDefaultTokens::__anone882210d0102
```

Лямбда AST · строки 36–38

```
36 Захват лямбды — [Name = Token.Value.Name]
37 Возвращает FText::FromString(Name)
```

<a id="sym-858656"></a>

## UCaptureManagerIngestNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 45 · function

```
void UCaptureManagerIngestNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-858657"></a>

## UCaptureManagerIngestNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 50 · function

```
void UCaptureManagerIngestNamingTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-858658"></a>

## UCaptureManagerVideoNamingTokens::UCaptureManagerVideoNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 56 · function

```
UCaptureManagerVideoNamingTokens::UCaptureManagerVideoNamingTokens()
```

AST · строки 56–62

```
58 Записывает в Namespace значение TEXT("cmv")
60 Вызывает IngestVideoTokens.Emplace(FString(UE::CaptureManager::VideoTokens::NameKey), { FString(UE::CaptureManager::VideoTokens::NameKey), LOCTEXT("VideoName", "Name (used to identify a track of recorded data)") })
61 Вызывает IngestVideoTokens.Emplace(FString(UE::CaptureManager::VideoTokens::FrameRateKey), { FString(UE::CaptureManager::VideoTokens::FrameRateKey), LOCTEXT("VideoFrameRate", "Frame Rate") })
```

<a id="sym-858659"></a>

## UCaptureManagerVideoNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 64 · function

```
UE::CaptureManager::FIngestToken UCaptureManagerVideoNamingTokens::GetToken(const FString & InKey) const
```

AST · строки 64–68

```
66 Вызывает check(IngestVideoTokens.Contains(InKey))
67 Возвращает IngestVideoTokens[InKey]
```

<a id="sym-858660"></a>

## UCaptureManagerVideoNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 70 · function

```
void UCaptureManagerVideoNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 70–87

```
72 Вызывает Super::OnCreateDefaultTokens(OutTokens)
74 Перебор — for (const TPair<FString, UE::CaptureManager::FIngestToken>& Token : IngestVideoTokens)
76   Вызывает OutTokens.Emplace( Token.Value.Name, Token.Value.Description, FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda( [Name = Token.Value.Name] { return FText::FromString(Name); } ) )
```

<a id="sym-858661"></a>

## UCaptureManagerVideoNamingTokens::OnCreateDefaultTokens::__anone882210d0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 80 · function

```
UCaptureManagerVideoNamingTokens::OnCreateDefaultTokens::__anone882210d0202
```

Лямбда AST · строки 80–82

```
80 Захват лямбды — [Name = Token.Value.Name]
81 Возвращает FText::FromString(Name)
```

<a id="sym-858662"></a>

## UCaptureManagerVideoNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 89 · function

```
void UCaptureManagerVideoNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-858663"></a>

## UCaptureManagerVideoNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 94 · function

```
void UCaptureManagerVideoNamingTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-858664"></a>

## UCaptureManagerAudioNamingTokens::UCaptureManagerAudioNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 100 · function

```
UCaptureManagerAudioNamingTokens::UCaptureManagerAudioNamingTokens()
```

AST · строки 100–105

```
102 Записывает в Namespace значение TEXT("cma")
104 Вызывает IngestAudioTokens.Emplace(FString(UE::CaptureManager::AudioTokens::NameKey), { FString(UE::CaptureManager::AudioTokens::NameKey), LOCTEXT("AudioName", "Name (used to identify a track of recorded data)") })
```

<a id="sym-858665"></a>

## UCaptureManagerAudioNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 107 · function

```
UE::CaptureManager::FIngestToken UCaptureManagerAudioNamingTokens::GetToken(const FString & InKey) const
```

AST · строки 107–111

```
109 Вызывает check(IngestAudioTokens.Contains(InKey))
110 Возвращает IngestAudioTokens[InKey]
```

<a id="sym-858666"></a>

## UCaptureManagerAudioNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 113 · function

```
void UCaptureManagerAudioNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 113–130

```
115 Вызывает Super::OnCreateDefaultTokens(OutTokens)
117 Перебор — for (const TPair<FString, UE::CaptureManager::FIngestToken>& Token : IngestAudioTokens)
119   Вызывает OutTokens.Emplace( Token.Value.Name, Token.Value.Description, FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda( [Name = Token.Value.Name] { return FText::FromString(Name); } ) )
```

<a id="sym-858667"></a>

## UCaptureManagerAudioNamingTokens::OnCreateDefaultTokens::__anone882210d0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 123 · function

```
UCaptureManagerAudioNamingTokens::OnCreateDefaultTokens::__anone882210d0302
```

Лямбда AST · строки 123–125

```
123 Захват лямбды — [Name = Token.Value.Name]
124 Возвращает FText::FromString(Name)
```

<a id="sym-858668"></a>

## UCaptureManagerAudioNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 132 · function

```
void UCaptureManagerAudioNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-858669"></a>

## UCaptureManagerAudioNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 137 · function

```
void UCaptureManagerAudioNamingTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-858670"></a>

## UCaptureManagerCalibrationNamingTokens::UCaptureManagerCalibrationNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 143 · function

```
UCaptureManagerCalibrationNamingTokens::UCaptureManagerCalibrationNamingTokens()
```

AST · строки 143–148

```
145 Записывает в Namespace значение TEXT("cmc")
147 Вызывает IngestCalibTokens.Emplace(FString(UE::CaptureManager::CalibTokens::NameKey), { FString(UE::CaptureManager::CalibTokens::NameKey), LOCTEXT("CalibrationName", "Name (used to identify a track of recorded data)") })
```

<a id="sym-858671"></a>

## UCaptureManagerCalibrationNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 150 · function

```
UE::CaptureManager::FIngestToken UCaptureManagerCalibrationNamingTokens::GetToken(const FString & InKey) const
```

AST · строки 150–154

```
152 Вызывает check(IngestCalibTokens.Contains(InKey))
153 Возвращает IngestCalibTokens[InKey]
```

<a id="sym-858672"></a>

## UCaptureManagerCalibrationNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 156 · function

```
void UCaptureManagerCalibrationNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 156–173

```
158 Вызывает Super::OnCreateDefaultTokens(OutTokens)
160 Перебор — for (const TPair<FString, UE::CaptureManager::FIngestToken>& Token : IngestCalibTokens)
162   Вызывает OutTokens.Emplace( Token.Value.Name, Token.Value.Description, FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda( [Name = Token.Value.Name] { return FText::FromString(Name); } ) )
```

<a id="sym-858673"></a>

## UCaptureManagerCalibrationNamingTokens::OnCreateDefaultTokens::__anone882210d0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 166 · function

```
UCaptureManagerCalibrationNamingTokens::OnCreateDefaultTokens::__anone882210d0402
```

Лямбда AST · строки 166–168

```
166 Захват лямбды — [Name = Token.Value.Name]
167 Возвращает FText::FromString(Name)
```

<a id="sym-858674"></a>

## UCaptureManagerCalibrationNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 175 · function

```
void UCaptureManagerCalibrationNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-858675"></a>

## UCaptureManagerCalibrationNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 180 · function

```
void UCaptureManagerCalibrationNamingTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-858676"></a>

## UCaptureManagerLensFileNamingTokens::UCaptureManagerLensFileNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 186 · function

```
UCaptureManagerLensFileNamingTokens::UCaptureManagerLensFileNamingTokens()
```

AST · строки 186–191

```
188 Записывает в Namespace значение TEXT("cml")
190 Вызывает IngestLensFileTokens.Emplace(FString(UE::CaptureManager::LensFileTokens::CameraNameKey), { FString(UE::CaptureManager::LensFileTokens::CameraNameKey), LOCTEXT("CalibrationCameraName", "Camera Name") })
```

<a id="sym-858677"></a>

## UCaptureManagerLensFileNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 193 · function

```
UE::CaptureManager::FIngestToken UCaptureManagerLensFileNamingTokens::GetToken(const FString & InKey) const
```

AST · строки 193–197

```
195 Вызывает check(IngestLensFileTokens.Contains(InKey))
196 Возвращает IngestLensFileTokens[InKey]
```

<a id="sym-858678"></a>

## UCaptureManagerLensFileNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 199 · function

```
void UCaptureManagerLensFileNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 199–216

```
201 Вызывает Super::OnCreateDefaultTokens(OutTokens)
203 Перебор — for (const TPair<FString, UE::CaptureManager::FIngestToken>& Token : IngestLensFileTokens)
205   Вызывает OutTokens.Emplace( Token.Value.Name, Token.Value.Description, FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda( [Name = Token.Value.Name] { return FText::FromString(Name); } ) )
```

<a id="sym-858679"></a>

## UCaptureManagerLensFileNamingTokens::OnCreateDefaultTokens::__anone882210d0502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 209 · function

```
UCaptureManagerLensFileNamingTokens::OnCreateDefaultTokens::__anone882210d0502
```

Лямбда AST · строки 209–211

```
209 Захват лямбды — [Name = Token.Value.Name]
210 Возвращает FText::FromString(Name)
```

<a id="sym-858680"></a>

## UCaptureManagerLensFileNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 218 · function

```
void UCaptureManagerLensFileNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-858681"></a>

## UCaptureManagerLensFileNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Settings/CaptureManagerEditorTemplateTokens.cpp, строка 223 · function

```
void UCaptureManagerLensFileNamingTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-858682"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 19 · function

```
END_DEFINE_SPEC(FCaptureManagerEditorSettingsSpec)
```

Границы Ctags · строки 19–541

```
24 Вызывает Describe("CaptureManagerEditorSettings", [this] { BeforeEach([this] { TestSettings = GetMutableDefault<UCaptureManagerEditorSettings>(); // Fail the test immediately if settings object cannot be retrieved if (!TestSettings) { AddError(TEXT("Failed to retrieve UCaptureManagerEditorSettings - module may not be loaded")); return; } OriginalImportPath = TestSettings->ImportDirectory.Path; OriginalMediaPath = TestSettings->MediaDirectory.Path; }); AfterEach([this] { if (TestSettings) { TestSettings->ImportDirectory.Path = OriginalImportPath; TestSettings->MediaDirectory.Path = OriginalMediaPath; } }); Describe("SetImportDirectory", [this] { It("should accept valid /Game paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Game/CaptureManager/ValidTest"); TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should be set to valid path"), TestSettings->ImportDirectory.Path, ValidPath.Path); }); It("should accept valid /VerseDevices paths (UEFN)", [this] { // Skip this test if /VerseDevices is not a valid package root if (!FPackageName::IsValidLongPackageName(TEXT("/VerseDevices/Test"), false)) { AddInfo(TEXT("Skipping test: /VerseDevices is not a valid package root in this environment(requires UEFN)")); return; } FDirectoryPath ValidPath; ValidPath.Path = TEXT("/VerseDevices/CaptureManager/ValidTest"); TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should accept UEFN content root"), TestSettings->ImportDirectory.Path, ValidPath.Path); }); It("should reject paths with trailing slashes", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Game/CaptureManager/Test/"); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory path cannot end with a trailing slash"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject empty paths", [this] { FDirectoryPath EmptyPath; EmptyPath.Path = TEXT(""); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory cannot be empty"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(EmptyPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject read-only content roots like /Engine", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Engine/Content/Test"); AddExpectedError(TEXT("Import Directory cannot be in a read-only content root"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject read-only content roots like /Script", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Script/SomeModule"); AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject read-only content roots like /Temp", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Temp/TempFolder"); AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject invalid package paths (filesystem paths)", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("C:/SomeFolder/Test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject invalid package paths (relative paths)", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("../Content/Test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject Unix filesystem paths", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/usr/local/test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid Unix path"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should accept plugin content roots", [this] { // Check if a test plugin path is valid in this environment FString TestPluginPath = TEXT("/CaptureManagerCore/Content/Test"); if (!FPackageName::IsValidLongPackageName(TestPluginPath, false)) { AddInfo(TEXT("Skipping test: Test plugin path is not available in this environment")); return; } FDirectoryPath ValidPath; ValidPath.Path = TestPluginPath; TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should accept plugin paths"), TestSettings->ImportDirectory.Path, ValidPath.Path); }); It("should persist changes correctly", [this] { FDirectoryPath NewPath; NewPath.Path = TEXT("/Game/TestPersistence"); TestSettings->SetImportDirectory(NewPath); TestEqual(TEXT("Import directory should be persisted"), TestSettings->ImportDirectory.Path, NewPath.Path); FDirectoryPath AnotherPath; AnotherPath.Path = TEXT("/Game/AnotherLocation"); TestSettings->SetImportDirectory(AnotherPath); TestEqual(TEXT("Import directory should update to new value"), TestSettings->ImportDirectory.Path, AnotherPath.Path); }); }); Describe("SetMediaDirectory", [this] { It("should accept relative paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("../Saved/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept relative paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept empty paths", [this] { FDirectoryPath EmptyPath; EmptyPath.Path = TEXT(""); TestSettings->SetMediaDirectory(EmptyPath); TestEqual(TEXT("Media directory should accept empty paths"), TestSettings->MediaDirectory.Path, EmptyPath.Path); }); It("should persist changes correctly", [this] { FDirectoryPath NewPath; NewPath.Path = TEXT("../Saved/NewMediaLocation"); TestSettings->SetMediaDirectory(NewPath); TestEqual(TEXT("Media directory should be persisted"), TestSettings->MediaDirectory.Path, NewPath.Path); FDirectoryPath AnotherPath; AnotherPath.Path = TEXT("../Saved/AnotherMediaLocation"); TestSettings->SetMediaDirectory(AnotherPath); TestEqual(TEXT("Media directory should update to new value"), TestSettings->MediaDirectory.Path, AnotherPath.Path); }); #if PLATFORM_WINDOWS It("should accept Windows absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("C:/MediaStorage/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Windows absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept Windows UNC network paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("\\\\NetworkShare\\Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Windows UNC network paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); #endif #if PLATFORM_MAC It("should accept Mac absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Users/username/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Mac absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept Mac external drive paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Volumes/ExternalDrive/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Mac external drive paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); #endif #if PLATFORM_LINUX It("should accept Linux absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/home/user/captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Linux absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept Linux mount paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/mnt/storage/captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Linux mount paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); #endif }); Describe("GetCaptureManagerEditorSettings", [this] { It("should return a valid settings object", [this] { UCaptureManagerEditorSettings* Settings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestNotNull(TEXT("GetCaptureManagerEditorSettings should return valid object"), Settings); }); It("should return the same instance on multiple calls (singleton)", [this] { UCaptureManagerEditorSettings* Settings1 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); UCaptureManagerEditorSettings* Settings2 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestEqual(TEXT("GetCaptureManagerEditorSettings should return singleton"), Settings1, Settings2); }); It("should return same instance as GetMutableDefault", [this] { UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); UCaptureManagerEditorSettings* MutableDefaultSettings = GetMutableDefault<UCaptureManagerEditorSettings>(); TestEqual(TEXT("Static getter should return same instance as GetMutableDefault"), StaticGetterSettings, MutableDefaultSettings); }); It("should return same instance as used in tests", [this] { UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestEqual(TEXT("Static getter should return same instance as TestSettings"), StaticGetterSettings, TestSettings); }); }); Describe("Edge Cases", [this] { It("should handle rapid successive changes to ImportDirectory", [this] { // Rapidly change ImportDirectory multiple times for (int32 i = 0; i < 10; i++) { FDirectoryPath NewPath; NewPath.Path = FString::Printf(TEXT("/Game/RapidChange_%d"), i); TestSettings->SetImportDirectory(NewPath); } TestEqual(TEXT("Last rapid change should be persisted"), TestSettings->ImportDirectory.Path, TEXT("/Game/RapidChange_9")); }); It("should handle rapid successive changes to MediaDirectory", [this] { // Rapidly change MediaDirectory multiple times for (int32 i = 0; i < 10; i++) { FDirectoryPath NewPath; NewPath.Path = FString::Printf(TEXT("../Saved/RapidChange_%d"), i); TestSettings->SetMediaDirectory(NewPath); } TestEqual(TEXT("Last rapid media change should be persisted"), TestSettings->MediaDirectory.Path, TEXT("../Saved/RapidChange_9")); }); It("should handle very long ImportDirectory paths", [this] { FString LongPath = TEXT("/Game"); for (int32 i = 0; i < 20; i++) { LongPath += TEXT("/VeryLongFolderName"); } FDirectoryPath ValidPath; ValidPath.Path = LongPath; TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Very long path should be accepted"), TestSettings->ImportDirectory.Path, LongPath); }); It("should handle paths with special characters in ImportDirectory", [this] { FDirectoryPath PathWithUnderscore; PathWithUnderscore.Path = TEXT("/Game/Folder_With_Underscores"); TestSettings->SetImportDirectory(PathWithUnderscore); TestEqual(TEXT("Path with underscores should be accepted"), TestSettings->ImportDirectory.Path, PathWithUnderscore.Path); }); It("should handle paths with numbers in ImportDirectory", [this] { FDirectoryPath PathWithNumbers; PathWithNumbers.Path = TEXT("/Game/Folder123/Test456"); TestSettings->SetImportDirectory(PathWithNumbers); TestEqual(TEXT("Path with numbers should be accepted"), TestSettings->ImportDirectory.Path, PathWithNumbers.Path); }); It("should reject ImportDirectory paths with invalid characters", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Game/Invalid*Path"); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); }); })
```

<a id="sym-858683"></a>

## END_DEFINE_SPEC::__anonc333019b0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anonc333019b0102
```

Лямбда AST · строки 25–540

```
24 Захват лямбды — [this]
26 Вызывает BeforeEach([this] { TestSettings = GetMutableDefault<UCaptureManagerEditorSettings>(); // Fail the test immediately if settings object cannot be retrieved if (!TestSettings) { AddError(TEXT("Failed to retrieve UCaptureManagerEditorSettings - module may not be loaded")); return; } OriginalImportPath = TestSettings->ImportDirectory.Path; OriginalMediaPath = TestSettings->MediaDirectory.Path; })
42 Вызывает AfterEach([this] { if (TestSettings) { TestSettings->ImportDirectory.Path = OriginalImportPath; TestSettings->MediaDirectory.Path = OriginalMediaPath; } })
51 Вызывает Describe("SetImportDirectory", [this] { It("should accept valid /Game paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Game/CaptureManager/ValidTest"); TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should be set to valid path"), TestSettings->ImportDirectory.Path, ValidPath.Path); }); It("should accept valid /VerseDevices paths (UEFN)", [this] { // Skip this test if /VerseDevices is not a valid package root if (!FPackageName::IsValidLongPackageName(TEXT("/VerseDevices/Test"), false)) { AddInfo(TEXT("Skipping test: /VerseDevices is not a valid package root in this environment(requires UEFN)")); return; } FDirectoryPath ValidPath; ValidPath.Path = TEXT("/VerseDevices/CaptureManager/ValidTest"); TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should accept UEFN content root"), TestSettings->ImportDirectory.Path, ValidPath.Path); }); It("should reject paths with trailing slashes", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Game/CaptureManager/Test/"); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory path cannot end with a trailing slash"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject empty paths", [this] { FDirectoryPath EmptyPath; EmptyPath.Path = TEXT(""); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory cannot be empty"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(EmptyPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject read-only content roots like /Engine", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Engine/Content/Test"); AddExpectedError(TEXT("Import Directory cannot be in a read-only content root"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject read-only content roots like /Script", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Script/SomeModule"); AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject read-only content roots like /Temp", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Temp/TempFolder"); AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject invalid package paths (filesystem paths)", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("C:/SomeFolder/Test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject invalid package paths (relative paths)", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("../Content/Test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should reject Unix filesystem paths", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/usr/local/test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid Unix path"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); It("should accept plugin content roots", [this] { // Check if a test plugin path is valid in this environment FString TestPluginPath = TEXT("/CaptureManagerCore/Content/Test"); if (!FPackageName::IsValidLongPackageName(TestPluginPath, false)) { AddInfo(TEXT("Skipping test: Test plugin path is not available in this environment")); return; } FDirectoryPath ValidPath; ValidPath.Path = TestPluginPath; TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should accept plugin paths"), TestSettings->ImportDirectory.Path, ValidPath.Path); }); It("should persist changes correctly", [this] { FDirectoryPath NewPath; NewPath.Path = TEXT("/Game/TestPersistence"); TestSettings->SetImportDirectory(NewPath); TestEqual(TEXT("Import directory should be persisted"), TestSettings->ImportDirectory.Path, NewPath.Path); FDirectoryPath AnotherPath; AnotherPath.Path = TEXT("/Game/AnotherLocation"); TestSettings->SetImportDirectory(AnotherPath); TestEqual(TEXT("Import directory should update to new value"), TestSettings->ImportDirectory.Path, AnotherPath.Path); }); })
275 Вызывает Describe("SetMediaDirectory", [this] { It("should accept relative paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("../Saved/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept relative paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept empty paths", [this] { FDirectoryPath EmptyPath; EmptyPath.Path = TEXT(""); TestSettings->SetMediaDirectory(EmptyPath); TestEqual(TEXT("Media directory should accept empty paths"), TestSettings->MediaDirectory.Path, EmptyPath.Path); }); It("should persist changes correctly", [this] { FDirectoryPath NewPath; NewPath.Path = TEXT("../Saved/NewMediaLocation"); TestSettings->SetMediaDirectory(NewPath); TestEqual(TEXT("Media directory should be persisted"), TestSettings->MediaDirectory.Path, NewPath.Path); FDirectoryPath AnotherPath; AnotherPath.Path = TEXT("../Saved/AnotherMediaLocation"); TestSettings->SetMediaDirectory(AnotherPath); TestEqual(TEXT("Media directory should update to new value"), TestSettings->MediaDirectory.Path, AnotherPath.Path); }); #if PLATFORM_WINDOWS It("should accept Windows absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("C:/MediaStorage/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Windows absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept Windows UNC network paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("\\\\NetworkShare\\Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Windows UNC network paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); #endif #if PLATFORM_MAC It("should accept Mac absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Users/username/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Mac absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept Mac external drive paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Volumes/ExternalDrive/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Mac external drive paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); #endif #if PLATFORM_LINUX It("should accept Linux absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/home/user/captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Linux absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); It("should accept Linux mount paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/mnt/storage/captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Linux mount paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); }); #endif })
401 Вызывает Describe("GetCaptureManagerEditorSettings", [this] { It("should return a valid settings object", [this] { UCaptureManagerEditorSettings* Settings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestNotNull(TEXT("GetCaptureManagerEditorSettings should return valid object"), Settings); }); It("should return the same instance on multiple calls (singleton)", [this] { UCaptureManagerEditorSettings* Settings1 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); UCaptureManagerEditorSettings* Settings2 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestEqual(TEXT("GetCaptureManagerEditorSettings should return singleton"), Settings1, Settings2); }); It("should return same instance as GetMutableDefault", [this] { UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); UCaptureManagerEditorSettings* MutableDefaultSettings = GetMutableDefault<UCaptureManagerEditorSettings>(); TestEqual(TEXT("Static getter should return same instance as GetMutableDefault"), StaticGetterSettings, MutableDefaultSettings); }); It("should return same instance as used in tests", [this] { UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestEqual(TEXT("Static getter should return same instance as TestSettings"), StaticGetterSettings, TestSettings); }); })
447 Вызывает Describe("Edge Cases", [this] { It("should handle rapid successive changes to ImportDirectory", [this] { // Rapidly change ImportDirectory multiple times for (int32 i = 0; i < 10; i++) { FDirectoryPath NewPath; NewPath.Path = FString::Printf(TEXT("/Game/RapidChange_%d"), i); TestSettings->SetImportDirectory(NewPath); } TestEqual(TEXT("Last rapid change should be persisted"), TestSettings->ImportDirectory.Path, TEXT("/Game/RapidChange_9")); }); It("should handle rapid successive changes to MediaDirectory", [this] { // Rapidly change MediaDirectory multiple times for (int32 i = 0; i < 10; i++) { FDirectoryPath NewPath; NewPath.Path = FString::Printf(TEXT("../Saved/RapidChange_%d"), i); TestSettings->SetMediaDirectory(NewPath); } TestEqual(TEXT("Last rapid media change should be persisted"), TestSettings->MediaDirectory.Path, TEXT("../Saved/RapidChange_9")); }); It("should handle very long ImportDirectory paths", [this] { FString LongPath = TEXT("/Game"); for (int32 i = 0; i < 20; i++) { LongPath += TEXT("/VeryLongFolderName"); } FDirectoryPath ValidPath; ValidPath.Path = LongPath; TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Very long path should be accepted"), TestSettings->ImportDirectory.Path, LongPath); }); It("should handle paths with special characters in ImportDirectory", [this] { FDirectoryPath PathWithUnderscore; PathWithUnderscore.Path = TEXT("/Game/Folder_With_Underscores"); TestSettings->SetImportDirectory(PathWithUnderscore); TestEqual(TEXT("Path with underscores should be accepted"), TestSettings->ImportDirectory.Path, PathWithUnderscore.Path); }); It("should handle paths with numbers in ImportDirectory", [this] { FDirectoryPath PathWithNumbers; PathWithNumbers.Path = TEXT("/Game/Folder123/Test456"); TestSettings->SetImportDirectory(PathWithNumbers); TestEqual(TEXT("Path with numbers should be accepted"), TestSettings->ImportDirectory.Path, PathWithNumbers.Path); }); It("should reject ImportDirectory paths with invalid characters", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Game/Invalid*Path"); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); }); })
```

<a id="sym-858684"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 27 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0202
```

Лямбда AST · строки 27–40

```
26 Захват лямбды — [this]
28 Записывает в TestSettings значение GetMutableDefault<UCaptureManagerEditorSettings>()
31 Если (!TestSettings)
33   Вызывает AddError(TEXT("Failed to retrieve UCaptureManagerEditorSettings - module may not be loaded"))
34   Завершает вызов без значения
37 Записывает в OriginalImportPath значение TestSettings->ImportDirectory.Path
38 Записывает в OriginalMediaPath значение TestSettings->MediaDirectory.Path
```

<a id="sym-858685"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 43 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0302
```

Лямбда AST · строки 43–49

```
42 Захват лямбды — [this]
44 Если (TestSettings)
46   Записывает в TestSettings->ImportDirectory.Path значение OriginalImportPath
47   Записывает в TestSettings->MediaDirectory.Path значение OriginalMediaPath
```

<a id="sym-858686"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 52 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402
```

Лямбда AST · строки 52–273

```
51 Захват лямбды — [this]
53 Вызывает It("should accept valid /Game paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Game/CaptureManager/ValidTest"); TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should be set to valid path"), TestSettings->ImportDirectory.Path, ValidPath.Path); })
65 Вызывает It("should accept valid /VerseDevices paths (UEFN)", [this] { // Skip this test if /VerseDevices is not a valid package root if (!FPackageName::IsValidLongPackageName(TEXT("/VerseDevices/Test"), false)) { AddInfo(TEXT("Skipping test: /VerseDevices is not a valid package root in this environment(requires UEFN)")); return; } FDirectoryPath ValidPath; ValidPath.Path = TEXT("/VerseDevices/CaptureManager/ValidTest"); TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should accept UEFN content root"), TestSettings->ImportDirectory.Path, ValidPath.Path); })
84 Вызывает It("should reject paths with trailing slashes", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Game/CaptureManager/Test/"); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory path cannot end with a trailing slash"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
103 Вызывает It("should reject empty paths", [this] { FDirectoryPath EmptyPath; EmptyPath.Path = TEXT(""); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory cannot be empty"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(EmptyPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
122 Вызывает It("should reject read-only content roots like /Engine", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Engine/Content/Test"); AddExpectedError(TEXT("Import Directory cannot be in a read-only content root"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
141 Вызывает It("should reject read-only content roots like /Script", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Script/SomeModule"); AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
159 Вызывает It("should reject read-only content roots like /Temp", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Temp/TempFolder"); AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
177 Вызывает It("should reject invalid package paths (filesystem paths)", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("C:/SomeFolder/Test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
196 Вызывает It("should reject invalid package paths (relative paths)", [this] { FString OriginalPath = TestSettings->ImportDirectory.Path; FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("../Content/Test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
215 Вызывает It("should reject Unix filesystem paths", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/usr/local/test"); AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid Unix path"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
232 Вызывает It("should accept plugin content roots", [this] { // Check if a test plugin path is valid in this environment FString TestPluginPath = TEXT("/CaptureManagerCore/Content/Test"); if (!FPackageName::IsValidLongPackageName(TestPluginPath, false)) { AddInfo(TEXT("Skipping test: Test plugin path is not available in this environment")); return; } FDirectoryPath ValidPath; ValidPath.Path = TestPluginPath; TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Import directory should accept plugin paths"), TestSettings->ImportDirectory.Path, ValidPath.Path); })
253 Вызывает It("should persist changes correctly", [this] { FDirectoryPath NewPath; NewPath.Path = TEXT("/Game/TestPersistence"); TestSettings->SetImportDirectory(NewPath); TestEqual(TEXT("Import directory should be persisted"), TestSettings->ImportDirectory.Path, NewPath.Path); FDirectoryPath AnotherPath; AnotherPath.Path = TEXT("/Game/AnotherLocation"); TestSettings->SetImportDirectory(AnotherPath); TestEqual(TEXT("Import directory should update to new value"), TestSettings->ImportDirectory.Path, AnotherPath.Path); })
```

<a id="sym-858687"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0502
```

Лямбда AST · строки 54–63

```
53 Захват лямбды — [this]
55 Объявляет — FDirectoryPath ValidPath;
56 Записывает в ValidPath.Path значение TEXT("/Game/CaptureManager/ValidTest")
58 Вызывает TestSettings->SetImportDirectory(ValidPath)
60 Вызывает TestEqual(TEXT("Import directory should be set to valid path"), TestSettings->ImportDirectory.Path, ValidPath.Path)
```

<a id="sym-858688"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0602

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0602
```

Лямбда AST · строки 66–82

```
65 Захват лямбды — [this]
68 Если (!FPackageName::IsValidLongPackageName(TEXT("/VerseDevices/Test"), false))
70   Вызывает AddInfo(TEXT("Skipping test: /VerseDevices is not a valid package root in this environment(requires UEFN)"))
71   Завершает вызов без значения
74 Объявляет — FDirectoryPath ValidPath;
75 Записывает в ValidPath.Path значение TEXT("/VerseDevices/CaptureManager/ValidTest")
77 Вызывает TestSettings->SetImportDirectory(ValidPath)
79 Вызывает TestEqual(TEXT("Import directory should accept UEFN content root"), TestSettings->ImportDirectory.Path, ValidPath.Path)
```

<a id="sym-858689"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0702

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 85 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0702
```

Лямбда AST · строки 85–101

```
84 Захват лямбды — [this]
86 Объявляет — FDirectoryPath InvalidPath;
87 Записывает в InvalidPath.Path значение TEXT("/Game/CaptureManager/Test/")
89 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
91 Вызывает AddExpectedError(TEXT("Import Directory path cannot end with a trailing slash"), EAutomationExpectedErrorFlags::Contains, 1)
94 Вызывает TestSettings->SetImportDirectory(InvalidPath)
96 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
99 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858690"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0802

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0802
```

Лямбда AST · строки 104–120

```
103 Захват лямбды — [this]
105 Объявляет — FDirectoryPath EmptyPath;
106 Записывает в EmptyPath.Path значение TEXT("")
108 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
110 Вызывает AddExpectedError(TEXT("Import Directory cannot be empty"), EAutomationExpectedErrorFlags::Contains, 1)
113 Вызывает TestSettings->SetImportDirectory(EmptyPath)
115 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
118 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858691"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0902

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0902
```

Лямбда AST · строки 123–139

```
122 Захват лямбды — [this]
124 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
126 Объявляет — FDirectoryPath InvalidPath;
127 Записывает в InvalidPath.Path значение TEXT("/Engine/Content/Test")
129 Вызывает AddExpectedError(TEXT("Import Directory cannot be in a read-only content root"), EAutomationExpectedErrorFlags::Contains, 1)
132 Вызывает TestSettings->SetImportDirectory(InvalidPath)
134 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
137 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858692"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 142 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0a02
```

Лямбда AST · строки 142–157

```
141 Захват лямбды — [this]
143 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
145 Объявляет — FDirectoryPath InvalidPath;
146 Записывает в InvalidPath.Path значение TEXT("/Script/SomeModule")
148 Вызывает AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1)
150 Вызывает TestSettings->SetImportDirectory(InvalidPath)
152 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
155 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858693"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0b02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0b02
```

Лямбда AST · строки 160–175

```
159 Захват лямбды — [this]
161 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
163 Объявляет — FDirectoryPath InvalidPath;
164 Записывает в InvalidPath.Path значение TEXT("/Temp/TempFolder")
166 Вызывает AddExpectedError(TEXT("Import Directory"), EAutomationExpectedErrorFlags::Contains, 1)
168 Вызывает TestSettings->SetImportDirectory(InvalidPath)
170 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
173 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858694"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0c02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0c02
```

Лямбда AST · строки 178–194

```
177 Захват лямбды — [this]
179 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
181 Объявляет — FDirectoryPath InvalidPath;
182 Записывает в InvalidPath.Path значение TEXT("C:/SomeFolder/Test")
184 Вызывает AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1)
187 Вызывает TestSettings->SetImportDirectory(InvalidPath)
189 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
192 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858695"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0d02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 197 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0d02
```

Лямбда AST · строки 197–213

```
196 Захват лямбды — [this]
198 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
200 Объявляет — FDirectoryPath InvalidPath;
201 Записывает в InvalidPath.Path значение TEXT("../Content/Test")
203 Вызывает AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1)
206 Вызывает TestSettings->SetImportDirectory(InvalidPath)
208 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
211 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858696"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0e02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0e02
```

Лямбда AST · строки 216–230

```
215 Захват лямбды — [this]
217 Объявляет — FDirectoryPath InvalidPath;
218 Записывает в InvalidPath.Path значение TEXT("/usr/local/test")
220 Вызывает AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1)
223 Вызывает TestSettings->SetImportDirectory(InvalidPath)
225 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
228 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid Unix path"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858697"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0f02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 233 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b0f02
```

Лямбда AST · строки 233–251

```
232 Захват лямбды — [this]
235 Объявляет — FString TestPluginPath = TEXT("/CaptureManagerCore/Content/Test");
237 Если (!FPackageName::IsValidLongPackageName(TestPluginPath, false))
239   Вызывает AddInfo(TEXT("Skipping test: Test plugin path is not available in this environment"))
240   Завершает вызов без значения
243 Объявляет — FDirectoryPath ValidPath;
244 Записывает в ValidPath.Path значение TestPluginPath
246 Вызывает TestSettings->SetImportDirectory(ValidPath)
248 Вызывает TestEqual(TEXT("Import directory should accept plugin paths"), TestSettings->ImportDirectory.Path, ValidPath.Path)
```

<a id="sym-858698"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b1002

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 254 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b0402::__anonc333019b1002
```

Лямбда AST · строки 254–272

```
253 Захват лямбды — [this]
255 Объявляет — FDirectoryPath NewPath;
256 Записывает в NewPath.Path значение TEXT("/Game/TestPersistence")
258 Вызывает TestSettings->SetImportDirectory(NewPath)
260 Вызывает TestEqual(TEXT("Import directory should be persisted"), TestSettings->ImportDirectory.Path, NewPath.Path)
264 Объявляет — FDirectoryPath AnotherPath;
265 Записывает в AnotherPath.Path значение TEXT("/Game/AnotherLocation")
267 Вызывает TestSettings->SetImportDirectory(AnotherPath)
269 Вызывает TestEqual(TEXT("Import directory should update to new value"), TestSettings->ImportDirectory.Path, AnotherPath.Path)
```

<a id="sym-858699"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 276 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102
```

Лямбда AST · строки 276–399

```
275 Захват лямбды — [this]
277 Вызывает It("should accept relative paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("../Saved/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept relative paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
289 Вызывает It("should accept empty paths", [this] { FDirectoryPath EmptyPath; EmptyPath.Path = TEXT(""); TestSettings->SetMediaDirectory(EmptyPath); TestEqual(TEXT("Media directory should accept empty paths"), TestSettings->MediaDirectory.Path, EmptyPath.Path); })
301 Вызывает It("should persist changes correctly", [this] { FDirectoryPath NewPath; NewPath.Path = TEXT("../Saved/NewMediaLocation"); TestSettings->SetMediaDirectory(NewPath); TestEqual(TEXT("Media directory should be persisted"), TestSettings->MediaDirectory.Path, NewPath.Path); FDirectoryPath AnotherPath; AnotherPath.Path = TEXT("../Saved/AnotherMediaLocation"); TestSettings->SetMediaDirectory(AnotherPath); TestEqual(TEXT("Media directory should update to new value"), TestSettings->MediaDirectory.Path, AnotherPath.Path); })
322 Ветка препроцессора — #if PLATFORM_WINDOWS
323   Вызывает It("should accept Windows absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("C:/MediaStorage/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Windows absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
335   Вызывает It("should accept Windows UNC network paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("\\\\NetworkShare\\Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Windows UNC network paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
348 Ветка препроцессора — #if PLATFORM_MAC
349   Вызывает It("should accept Mac absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Users/username/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Mac absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
361   Вызывает It("should accept Mac external drive paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/Volumes/ExternalDrive/Captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Mac external drive paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
374 Ветка препроцессора — #if PLATFORM_LINUX
375   Вызывает It("should accept Linux absolute paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/home/user/captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Linux absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
387   Вызывает It("should accept Linux mount paths", [this] { FDirectoryPath ValidPath; ValidPath.Path = TEXT("/mnt/storage/captures"); TestSettings->SetMediaDirectory(ValidPath); TestEqual(TEXT("Media directory should accept Linux mount paths"), TestSettings->MediaDirectory.Path, ValidPath.Path); })
```

<a id="sym-858700"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 278 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1202
```

Лямбда AST · строки 278–287

```
277 Захват лямбды — [this]
279 Объявляет — FDirectoryPath ValidPath;
280 Записывает в ValidPath.Path значение TEXT("../Saved/Captures")
282 Вызывает TestSettings->SetMediaDirectory(ValidPath)
284 Вызывает TestEqual(TEXT("Media directory should accept relative paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858701"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 290 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1302
```

Лямбда AST · строки 290–299

```
289 Захват лямбды — [this]
291 Объявляет — FDirectoryPath EmptyPath;
292 Записывает в EmptyPath.Path значение TEXT("")
294 Вызывает TestSettings->SetMediaDirectory(EmptyPath)
296 Вызывает TestEqual(TEXT("Media directory should accept empty paths"), TestSettings->MediaDirectory.Path, EmptyPath.Path)
```

<a id="sym-858702"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 302 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1402
```

Лямбда AST · строки 302–320

```
301 Захват лямбды — [this]
303 Объявляет — FDirectoryPath NewPath;
304 Записывает в NewPath.Path значение TEXT("../Saved/NewMediaLocation")
306 Вызывает TestSettings->SetMediaDirectory(NewPath)
308 Вызывает TestEqual(TEXT("Media directory should be persisted"), TestSettings->MediaDirectory.Path, NewPath.Path)
312 Объявляет — FDirectoryPath AnotherPath;
313 Записывает в AnotherPath.Path значение TEXT("../Saved/AnotherMediaLocation")
315 Вызывает TestSettings->SetMediaDirectory(AnotherPath)
317 Вызывает TestEqual(TEXT("Media directory should update to new value"), TestSettings->MediaDirectory.Path, AnotherPath.Path)
```

<a id="sym-858703"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 324 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1502
```

Лямбда AST · строки 324–333

```
323 Захват лямбды — [this]
325 Объявляет — FDirectoryPath ValidPath;
326 Записывает в ValidPath.Path значение TEXT("C:/MediaStorage/Captures")
328 Вызывает TestSettings->SetMediaDirectory(ValidPath)
330 Вызывает TestEqual(TEXT("Media directory should accept Windows absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858704"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1602

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 336 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1602
```

Лямбда AST · строки 336–345

```
335 Захват лямбды — [this]
337 Объявляет — FDirectoryPath ValidPath;
338 Записывает в ValidPath.Path значение TEXT("\\\\NetworkShare\\Captures")
340 Вызывает TestSettings->SetMediaDirectory(ValidPath)
342 Вызывает TestEqual(TEXT("Media directory should accept Windows UNC network paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858705"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1702

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 350 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1702
```

Лямбда AST · строки 350–359

```
349 Захват лямбды — [this]
351 Объявляет — FDirectoryPath ValidPath;
352 Записывает в ValidPath.Path значение TEXT("/Users/username/Captures")
354 Вызывает TestSettings->SetMediaDirectory(ValidPath)
356 Вызывает TestEqual(TEXT("Media directory should accept Mac absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858706"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1802

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 362 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1802
```

Лямбда AST · строки 362–371

```
361 Захват лямбды — [this]
363 Объявляет — FDirectoryPath ValidPath;
364 Записывает в ValidPath.Path значение TEXT("/Volumes/ExternalDrive/Captures")
366 Вызывает TestSettings->SetMediaDirectory(ValidPath)
368 Вызывает TestEqual(TEXT("Media directory should accept Mac external drive paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858707"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1902

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 376 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1902
```

Лямбда AST · строки 376–385

```
375 Захват лямбды — [this]
377 Объявляет — FDirectoryPath ValidPath;
378 Записывает в ValidPath.Path значение TEXT("/home/user/captures")
380 Вызывает TestSettings->SetMediaDirectory(ValidPath)
382 Вызывает TestEqual(TEXT("Media directory should accept Linux absolute paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858708"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 388 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1102::__anonc333019b1a02
```

Лямбда AST · строки 388–397

```
387 Захват лямбды — [this]
389 Объявляет — FDirectoryPath ValidPath;
390 Записывает в ValidPath.Path значение TEXT("/mnt/storage/captures")
392 Вызывает TestSettings->SetMediaDirectory(ValidPath)
394 Вызывает TestEqual(TEXT("Media directory should accept Linux mount paths"), TestSettings->MediaDirectory.Path, ValidPath.Path)
```

<a id="sym-858709"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 402 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02
```

Лямбда AST · строки 402–445

```
401 Захват лямбды — [this]
403 Вызывает It("should return a valid settings object", [this] { UCaptureManagerEditorSettings* Settings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestNotNull(TEXT("GetCaptureManagerEditorSettings should return valid object"), Settings); })
412 Вызывает It("should return the same instance on multiple calls (singleton)", [this] { UCaptureManagerEditorSettings* Settings1 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); UCaptureManagerEditorSettings* Settings2 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestEqual(TEXT("GetCaptureManagerEditorSettings should return singleton"), Settings1, Settings2); })
424 Вызывает It("should return same instance as GetMutableDefault", [this] { UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); UCaptureManagerEditorSettings* MutableDefaultSettings = GetMutableDefault<UCaptureManagerEditorSettings>(); TestEqual(TEXT("Static getter should return same instance as GetMutableDefault"), StaticGetterSettings, MutableDefaultSettings); })
436 Вызывает It("should return same instance as used in tests", [this] { UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings(); TestEqual(TEXT("Static getter should return same instance as TestSettings"), StaticGetterSettings, TestSettings); })
```

<a id="sym-858710"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1c02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 404 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1c02
```

Лямбда AST · строки 404–410

```
403 Захват лямбды — [this]
405 Объявляет — UCaptureManagerEditorSettings* Settings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings();
408 Вызывает TestNotNull(TEXT("GetCaptureManagerEditorSettings should return valid object"), Settings)
```

<a id="sym-858711"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1d02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 413 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1d02
```

Лямбда AST · строки 413–422

```
412 Захват лямбды — [this]
414 Объявляет — UCaptureManagerEditorSettings* Settings1 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings();
416 Объявляет — UCaptureManagerEditorSettings* Settings2 = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings();
419 Вызывает TestEqual(TEXT("GetCaptureManagerEditorSettings should return singleton"), Settings1, Settings2)
```

<a id="sym-858712"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1e02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 425 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1e02
```

Лямбда AST · строки 425–434

```
424 Захват лямбды — [this]
426 Объявляет — UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings();
428 Объявляет — UCaptureManagerEditorSettings* MutableDefaultSettings = GetMutableDefault<UCaptureManagerEditorSettings>();
431 Вызывает TestEqual(TEXT("Static getter should return same instance as GetMutableDefault"), StaticGetterSettings, MutableDefaultSettings)
```

<a id="sym-858713"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1f02

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 437 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b1b02::__anonc333019b1f02
```

Лямбда AST · строки 437–444

```
436 Захват лямбды — [this]
438 Объявляет — UCaptureManagerEditorSettings* StaticGetterSettings = UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings();
441 Вызывает TestEqual(TEXT("Static getter should return same instance as TestSettings"), StaticGetterSettings, TestSettings)
```

<a id="sym-858714"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 448 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002
```

Лямбда AST · строки 448–539

```
447 Захват лямбды — [this]
449 Вызывает It("should handle rapid successive changes to ImportDirectory", [this] { // Rapidly change ImportDirectory multiple times for (int32 i = 0; i < 10; i++) { FDirectoryPath NewPath; NewPath.Path = FString::Printf(TEXT("/Game/RapidChange_%d"), i); TestSettings->SetImportDirectory(NewPath); } TestEqual(TEXT("Last rapid change should be persisted"), TestSettings->ImportDirectory.Path, TEXT("/Game/RapidChange_9")); })
464 Вызывает It("should handle rapid successive changes to MediaDirectory", [this] { // Rapidly change MediaDirectory multiple times for (int32 i = 0; i < 10; i++) { FDirectoryPath NewPath; NewPath.Path = FString::Printf(TEXT("../Saved/RapidChange_%d"), i); TestSettings->SetMediaDirectory(NewPath); } TestEqual(TEXT("Last rapid media change should be persisted"), TestSettings->MediaDirectory.Path, TEXT("../Saved/RapidChange_9")); })
479 Вызывает It("should handle very long ImportDirectory paths", [this] { FString LongPath = TEXT("/Game"); for (int32 i = 0; i < 20; i++) { LongPath += TEXT("/VeryLongFolderName"); } FDirectoryPath ValidPath; ValidPath.Path = LongPath; TestSettings->SetImportDirectory(ValidPath); TestEqual(TEXT("Very long path should be accepted"), TestSettings->ImportDirectory.Path, LongPath); })
497 Вызывает It("should handle paths with special characters in ImportDirectory", [this] { FDirectoryPath PathWithUnderscore; PathWithUnderscore.Path = TEXT("/Game/Folder_With_Underscores"); TestSettings->SetImportDirectory(PathWithUnderscore); TestEqual(TEXT("Path with underscores should be accepted"), TestSettings->ImportDirectory.Path, PathWithUnderscore.Path); })
509 Вызывает It("should handle paths with numbers in ImportDirectory", [this] { FDirectoryPath PathWithNumbers; PathWithNumbers.Path = TEXT("/Game/Folder123/Test456"); TestSettings->SetImportDirectory(PathWithNumbers); TestEqual(TEXT("Path with numbers should be accepted"), TestSettings->ImportDirectory.Path, PathWithNumbers.Path); })
521 Вызывает It("should reject ImportDirectory paths with invalid characters", [this] { FDirectoryPath InvalidPath; InvalidPath.Path = TEXT("/Game/Invalid*Path"); FString OriginalPath = TestSettings->ImportDirectory.Path; AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1); TestSettings->SetImportDirectory(InvalidPath); TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty()); TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports"))); })
```

<a id="sym-858715"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 450 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2102
```

Лямбда AST · строки 450–462

```
449 Захват лямбды — [this]
452 Цикл — for (int32 i = 0; i < 10; i++)
454   Объявляет — FDirectoryPath NewPath;
455   Записывает в NewPath.Path значение FString::Printf(TEXT("/Game/RapidChange_%d"), i)
456   Вызывает TestSettings->SetImportDirectory(NewPath)
459 Вызывает TestEqual(TEXT("Last rapid change should be persisted"), TestSettings->ImportDirectory.Path, TEXT("/Game/RapidChange_9"))
```

<a id="sym-858716"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 465 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2202
```

Лямбда AST · строки 465–477

```
464 Захват лямбды — [this]
467 Цикл — for (int32 i = 0; i < 10; i++)
469   Объявляет — FDirectoryPath NewPath;
470   Записывает в NewPath.Path значение FString::Printf(TEXT("../Saved/RapidChange_%d"), i)
471   Вызывает TestSettings->SetMediaDirectory(NewPath)
474 Вызывает TestEqual(TEXT("Last rapid media change should be persisted"), TestSettings->MediaDirectory.Path, TEXT("../Saved/RapidChange_9"))
```

<a id="sym-858717"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 480 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2302
```

Лямбда AST · строки 480–495

```
479 Захват лямбды — [this]
481 Объявляет — FString LongPath = TEXT("/Game");
482 Цикл — for (int32 i = 0; i < 20; i++)
484   Обновляет LongPath операцией += с TEXT("/VeryLongFolderName")
487 Объявляет — FDirectoryPath ValidPath;
488 Записывает в ValidPath.Path значение LongPath
490 Вызывает TestSettings->SetImportDirectory(ValidPath)
492 Вызывает TestEqual(TEXT("Very long path should be accepted"), TestSettings->ImportDirectory.Path, LongPath)
```

<a id="sym-858718"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 498 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2402
```

Лямбда AST · строки 498–507

```
497 Захват лямбды — [this]
499 Объявляет — FDirectoryPath PathWithUnderscore;
500 Записывает в PathWithUnderscore.Path значение TEXT("/Game/Folder_With_Underscores")
502 Вызывает TestSettings->SetImportDirectory(PathWithUnderscore)
504 Вызывает TestEqual(TEXT("Path with underscores should be accepted"), TestSettings->ImportDirectory.Path, PathWithUnderscore.Path)
```

<a id="sym-858719"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 510 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2502
```

Лямбда AST · строки 510–519

```
509 Захват лямбды — [this]
511 Объявляет — FDirectoryPath PathWithNumbers;
512 Записывает в PathWithNumbers.Path значение TEXT("/Game/Folder123/Test456")
514 Вызывает TestSettings->SetImportDirectory(PathWithNumbers)
516 Вызывает TestEqual(TEXT("Path with numbers should be accepted"), TestSettings->ImportDirectory.Path, PathWithNumbers.Path)
```

<a id="sym-858720"></a>

## END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2602

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Private/Tests/CaptureManagerEditorSettingsSpec.cpp, строка 522 · function

```
END_DEFINE_SPEC::__anonc333019b0102::__anonc333019b2002::__anonc333019b2602
```

Лямбда AST · строки 522–538

```
521 Захват лямбды — [this]
523 Объявляет — FDirectoryPath InvalidPath;
524 Записывает в InvalidPath.Path значение TEXT("/Game/Invalid*Path")
526 Объявляет — FString OriginalPath = TestSettings->ImportDirectory.Path;
528 Вызывает AddExpectedError(TEXT("Import Directory must be a valid package path"), EAutomationExpectedErrorFlags::Contains, 1)
531 Вызывает TestSettings->SetImportDirectory(InvalidPath)
533 Вызывает TestFalse(TEXT("Import directory should not be empty after reset"), TestSettings->ImportDirectory.Path.IsEmpty())
536 Вызывает TestTrue(TEXT("Import directory should be reset to default after invalid input"), TestSettings->ImportDirectory.Path.Contains(TEXT("CaptureManager/Imports")))
```

<a id="sym-858721"></a>

## UCaptureManagerEditorSettings::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 28 · prototype

```
UE_API void UCaptureManagerEditorSettings::Initialize()
```

[Разбор связанной реализации](symbols-0859.md#sym-858624)

<a id="sym-858722"></a>

## UCaptureManagerEditorSettings::GetGeneralNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 31 · prototype

```
UE_API TObjectPtr<const UCaptureManagerIngestNamingTokens> UCaptureManagerEditorSettings::GetGeneralNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858627)

Комментарий исходника

```
Get the import naming tokens for Capture Manager Editor.
```

<a id="sym-858723"></a>

## UCaptureManagerEditorSettings::GetVideoNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 34 · prototype

```
UE_API TObjectPtr<const UCaptureManagerVideoNamingTokens> UCaptureManagerEditorSettings::GetVideoNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858628)

Комментарий исходника

```
Get the video naming tokens for Capture Manager Editor.
```

<a id="sym-858724"></a>

## UCaptureManagerEditorSettings::GetAudioNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 37 · prototype

```
UE_API TObjectPtr<const UCaptureManagerAudioNamingTokens> UCaptureManagerEditorSettings::GetAudioNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858629)

Комментарий исходника

```
Get the audio naming tokens for Capture Manager Editor.
```

<a id="sym-858725"></a>

## UCaptureManagerEditorSettings::GetCalibrationNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 40 · prototype

```
UE_API TObjectPtr<const UCaptureManagerCalibrationNamingTokens> UCaptureManagerEditorSettings::GetCalibrationNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858630)

Комментарий исходника

```
Get the calibration naming tokens for Capture Manager Editor.
```

<a id="sym-858726"></a>

## UCaptureManagerEditorSettings::GetLensFileNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 43 · prototype

```
UE_API TObjectPtr<const UCaptureManagerLensFileNamingTokens> UCaptureManagerEditorSettings::GetLensFileNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858631)

Комментарий исходника

```
Get the calibration lens file naming tokens for Capture Manager Editor.
```

<a id="sym-858727"></a>

## UCaptureManagerEditorSettings::GetVideoEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 46 · prototype

```
UE_API TObjectPtr<const UCaptureManagerVideoEncoderTokens> UCaptureManagerEditorSettings::GetVideoEncoderNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858632)

Комментарий исходника

```
Get the video encoder naming tokens for Capture Manager Editor.
```

<a id="sym-858728"></a>

## UCaptureManagerEditorSettings::GetAudioEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 49 · prototype

```
UE_API TObjectPtr<const UCaptureManagerAudioEncoderTokens> UCaptureManagerEditorSettings::GetAudioEncoderNamingTokens() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858633)

Комментарий исходника

```
Get the audio encoder naming tokens for Capture Manager Editor.
```

<a id="sym-858729"></a>

## UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 56 · prototype

```
UE_API UCaptureManagerEditorSettings * UCaptureManagerEditorSettings::GetCaptureManagerEditorSettings()
```

[Разбор связанной реализации](symbols-0859.md#sym-858634)

Комментарий исходника

```
Get the Capture Manager Editor settings uobject
@return Settings Object.
```

<a id="sym-858730"></a>

## UCaptureManagerEditorSettings::SetMediaDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 62 · prototype

```
UE_API void UCaptureManagerEditorSettings::SetMediaDirectory(const FDirectoryPath & InMediaDirectory)
```

[Разбор связанной реализации](symbols-0859.md#sym-858635)

Комментарий исходника

```
Set the Media Directory in Capture Manager Editor Settings
```

<a id="sym-858731"></a>

## UCaptureManagerEditorSettings::SetImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 70 · prototype

```
UE_API void UCaptureManagerEditorSettings::SetImportDirectory(const FDirectoryPath & InImportDirectory)
```

[Разбор связанной реализации](symbols-0859.md#sym-858636)

<a id="sym-858732"></a>

## UCaptureManagerEditorSettings::GetVerifiedImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 181 · prototype

```
UE_API FString UCaptureManagerEditorSettings::GetVerifiedImportDirectory()
```

[Разбор связанной реализации](symbols-0859.md#sym-858637)

Комментарий исходника

```
Returns verified import directory. Avoid accessing Import Directory property directly.
```

<a id="sym-858733"></a>

## UCaptureManagerEditorSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 185 · prototype

```
UCaptureManagerEditorSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnCaptureManagerEditorSettingsChanged)
```

Явное объявление · строки 185–185

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCaptureManagerEditorSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-858734"></a>

## UCaptureManagerEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 194 · prototype

```
UE_API void UCaptureManagerEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0859.md#sym-858638)

<a id="sym-858735"></a>

## UCaptureManagerEditorSettings::GetBaseImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 196 · prototype

```
UE_API FString UCaptureManagerEditorSettings::GetBaseImportDirectory() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858639)

<a id="sym-858736"></a>

## UCaptureManagerEditorSettings::ResetImportDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 197 · prototype

```
UE_API void UCaptureManagerEditorSettings::ResetImportDirectory()
```

[Разбор связанной реализации](symbols-0859.md#sym-858640)

<a id="sym-858737"></a>

## UCaptureManagerEditorSettings::InitializeValuesIfNotSet

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 198 · prototype

```
UE_API void UCaptureManagerEditorSettings::InitializeValuesIfNotSet()
```

[Разбор связанной реализации](symbols-0859.md#sym-858641)

<a id="sym-858738"></a>

## UCaptureManagerEditorSettings::OnHubConnectionEstablished

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 201 · prototype

```
UE_API void UCaptureManagerEditorSettings::OnHubConnectionEstablished(FGuid SourceId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858642)

Комментарий исходника

```
Handler used to update the connection state and source id when a connection with a hub instance is established.
```

<a id="sym-858739"></a>

## UCaptureManagerEditorSettings::CheckHubConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 204 · prototype

```
UE_API void UCaptureManagerEditorSettings::CheckHubConnection()
```

[Разбор связанной реализации](symbols-0859.md#sym-858643)

Комментарий исходника

```
Check whether the hub connection is still active.
```

<a id="sym-858740"></a>

## UCaptureManagerEditorSettings::StartIngestServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorSettings.h, строка 207 · prototype

```
UE_API bool UCaptureManagerEditorSettings::StartIngestServer()
```

[Разбор связанной реализации](symbols-0859.md#sym-858623)

Комментарий исходника

```
Start the ingest server
```

<a id="sym-858741"></a>

## UCaptureManagerIngestNamingTokens::UCaptureManagerIngestNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 56 · prototype

```
UE_API UCaptureManagerIngestNamingTokens::UCaptureManagerIngestNamingTokens()
```

[Разбор связанной реализации](symbols-0859.md#sym-858652)

<a id="sym-858742"></a>

## UCaptureManagerIngestNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 58 · prototype

```
UE_API UE::CaptureManager::FIngestToken UCaptureManagerIngestNamingTokens::GetToken(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858653)

<a id="sym-858743"></a>

## UCaptureManagerIngestNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 62 · prototype

```
UE_API void UCaptureManagerIngestNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0859.md#sym-858654)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-858744"></a>

## UCaptureManagerIngestNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 63 · prototype

```
UE_API void UCaptureManagerIngestNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858656)

<a id="sym-858745"></a>

## UCaptureManagerIngestNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 64 · prototype

```
UE_API void UCaptureManagerIngestNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858657)

<a id="sym-858746"></a>

## UCaptureManagerVideoNamingTokens::UCaptureManagerVideoNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 77 · prototype

```
UE_API UCaptureManagerVideoNamingTokens::UCaptureManagerVideoNamingTokens()
```

[Разбор связанной реализации](symbols-0859.md#sym-858658)

<a id="sym-858747"></a>

## UCaptureManagerVideoNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 79 · prototype

```
UE_API UE::CaptureManager::FIngestToken UCaptureManagerVideoNamingTokens::GetToken(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858659)

<a id="sym-858748"></a>

## UCaptureManagerVideoNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 83 · prototype

```
UE_API void UCaptureManagerVideoNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0859.md#sym-858660)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-858749"></a>

## UCaptureManagerVideoNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 84 · prototype

```
UE_API void UCaptureManagerVideoNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858662)

<a id="sym-858750"></a>

## UCaptureManagerVideoNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 85 · prototype

```
UE_API void UCaptureManagerVideoNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858663)

<a id="sym-858751"></a>

## UCaptureManagerAudioNamingTokens::UCaptureManagerAudioNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 98 · prototype

```
UE_API UCaptureManagerAudioNamingTokens::UCaptureManagerAudioNamingTokens()
```

[Разбор связанной реализации](symbols-0859.md#sym-858664)

<a id="sym-858752"></a>

## UCaptureManagerAudioNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 100 · prototype

```
UE_API UE::CaptureManager::FIngestToken UCaptureManagerAudioNamingTokens::GetToken(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858665)

<a id="sym-858753"></a>

## UCaptureManagerAudioNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 104 · prototype

```
UE_API void UCaptureManagerAudioNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0859.md#sym-858666)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-858754"></a>

## UCaptureManagerAudioNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 105 · prototype

```
UE_API void UCaptureManagerAudioNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858668)

<a id="sym-858755"></a>

## UCaptureManagerAudioNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 106 · prototype

```
UE_API void UCaptureManagerAudioNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858669)

<a id="sym-858756"></a>

## UCaptureManagerCalibrationNamingTokens::UCaptureManagerCalibrationNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 119 · prototype

```
UE_API UCaptureManagerCalibrationNamingTokens::UCaptureManagerCalibrationNamingTokens()
```

[Разбор связанной реализации](symbols-0859.md#sym-858670)

<a id="sym-858757"></a>

## UCaptureManagerCalibrationNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 121 · prototype

```
UE_API UE::CaptureManager::FIngestToken UCaptureManagerCalibrationNamingTokens::GetToken(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858671)

<a id="sym-858758"></a>

## UCaptureManagerCalibrationNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 125 · prototype

```
UE_API void UCaptureManagerCalibrationNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0859.md#sym-858672)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-858759"></a>

## UCaptureManagerCalibrationNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 126 · prototype

```
UE_API void UCaptureManagerCalibrationNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858674)

<a id="sym-858760"></a>

## UCaptureManagerCalibrationNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 127 · prototype

```
UE_API void UCaptureManagerCalibrationNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858675)

<a id="sym-858761"></a>

## UCaptureManagerLensFileNamingTokens::UCaptureManagerLensFileNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 140 · prototype

```
UE_API UCaptureManagerLensFileNamingTokens::UCaptureManagerLensFileNamingTokens()
```

[Разбор связанной реализации](symbols-0859.md#sym-858676)

<a id="sym-858762"></a>

## UCaptureManagerLensFileNamingTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 142 · prototype

```
UE_API UE::CaptureManager::FIngestToken UCaptureManagerLensFileNamingTokens::GetToken(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858677)

<a id="sym-858763"></a>

## UCaptureManagerLensFileNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 146 · prototype

```
UE_API void UCaptureManagerLensFileNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0859.md#sym-858678)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-858764"></a>

## UCaptureManagerLensFileNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 147 · prototype

```
UE_API void UCaptureManagerLensFileNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858680)

<a id="sym-858765"></a>

## UCaptureManagerLensFileNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/Public/Settings/CaptureManagerEditorTemplateTokens.h, строка 148 · prototype

```
UE_API void UCaptureManagerLensFileNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0859.md#sym-858681)

<a id="sym-858766"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerFindTakes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858767"></a>

## UE::CaptureManager::FindTakes::Private::GetExtensionLower

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 20 · function

```
FString UE::CaptureManager::FindTakes::Private::GetExtensionLower(const TCHAR * InPath)
```

AST · строки 20–23

```
22 Возвращает FPaths::GetExtension(InPath).ToLower()
```

<a id="sym-858768"></a>

## UE::CaptureManager::FindTakes::Private::DirectoryContainsImageSequence

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 27 · function

```
bool UE::CaptureManager::FindTakes::Private::DirectoryContainsImageSequence(const FString & DirPath)
```

AST · строки 27–44

```
29 Объявляет — int32 ImageCount = 0;
30 Вызывает IFileManager::Get().IterateDirectory(*DirPath, [&ImageCount](const TCHAR* InFilePath, bool bIsDirectory) -> bool { if (!bIsDirectory && UE::CaptureManager::IsImageExtension(GetExtensionLower(InFilePath))) { ++ImageCount; if (ImageCount > 1) { return false; } } return true; })
43 Возвращает ImageCount > 1
```

<a id="sym-858769"></a>

## UE::CaptureManager::FindTakes::Private::DirectoryContainsImageSequence::__anone4b1c5960102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 32 · function

```
bool UE::CaptureManager::FindTakes::Private::DirectoryContainsImageSequence::__anone4b1c5960102(const TCHAR* InFilePath, bool bIsDirectory)
```

Лямбда AST · строки 32–42

```
31 Захват лямбды — [&ImageCount]
33 Если (!bIsDirectory && UE::CaptureManager::IsImageExtension(GetExtensionLower(InFilePath)))
35   Операция — ++ImageCount
36   Если (ImageCount > 1)
38     Возвращает false
41 Возвращает true
```

<a id="sym-858770"></a>

## UE::CaptureManager::FindTakes::Private::InventoryDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 46 · function

```
FCaptureManagerTakeDirectoryInfo UE::CaptureManager::FindTakes::Private::InventoryDirectory(const FString & InDirectoryPath)
```

AST · строки 46–129

```
48 Объявляет — FCaptureManagerTakeDirectoryInfo Result;
49 Записывает в Result.Path значение InDirectoryPath
51 Объявляет — bool bHasFrameLog = false;
52 Объявляет — bool bHasVideoMetadata = false;
53 Объявляет — int32 CptakeCount = 0;
55 Вызывает IFileManager::Get().IterateDirectory(*InDirectoryPath, [&](const TCHAR* InFilePath, bool bIsDirectory) -> bool { if (bIsDirectory) { if (DirectoryContainsImageSequence(InFilePath)) { Result.ImageSeqDirs.Add(FString(InFilePath)); } } else { const FString Ext = GetExtensionLower(InFilePath); const FString CleanFilename = FPaths::GetCleanFilename(InFilePath).ToLower(); if (UE::CaptureManager::IsVideoExtension(Ext)) { Result.VideoFiles.Add(FString(InFilePath)); } else if (UE::CaptureManager::IsAudioExtension(Ext)) { Result.AudioFiles.Add(FString(InFilePath)); } else if (CleanFilename == CalibJson) { Result.CalibrationFiles.Add(FString(InFilePath)); } else if (Ext == FTakeMetadata::FileExtension) { ++CptakeCount; } if (CleanFilename == TEXT("frame_log.csv")) { bHasFrameLog = true; } if (CleanFilename == TEXT("video_metadata.json")) { bHasVideoMetadata = true; } } return true; })
100 Записывает в Result.bIsLiveLinkFace значение bHasFrameLog && bHasVideoMetadata
101 Записывает в Result.bIsTakeArchive значение (CptakeCount == 1)
103 Если (CptakeCount > 1)
105   Вызывает UE_LOG(LogCaptureManagerFindTakes, Warning, TEXT("Directory '%s' contains %d .cptake files; only single-archive directories are supported. Skipping."), *InDirectoryPath, CptakeCount)
113 Если (Result.bIsTakeArchive)
115   Вызывает Result.VideoFiles.Empty()
116   Вызывает Result.ImageSeqDirs.Empty()
117   Вызывает Result.AudioFiles.Empty()
118   Вызывает Result.CalibrationFiles.Empty()
120 Иначе
122   Вызывает Result.VideoFiles.Sort()
123   Вызывает Result.ImageSeqDirs.Sort()
124   Вызывает Result.AudioFiles.Sort()
125   Вызывает Result.CalibrationFiles.Sort()
128 Возвращает Result
```

<a id="sym-858771"></a>

## UE::CaptureManager::FindTakes::Private::InventoryDirectory::__anone4b1c5960202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 57 · function

```
bool UE::CaptureManager::FindTakes::Private::InventoryDirectory::__anone4b1c5960202(const TCHAR* InFilePath, bool bIsDirectory)
```

Лямбда AST · строки 57–98

```
56 Захват лямбды — [&]
58 Если (bIsDirectory)
60   Если (DirectoryContainsImageSequence(InFilePath))
62     Вызывает Result.ImageSeqDirs.Add(FString(InFilePath))
65 Иначе
67   Объявляет — const FString Ext = GetExtensionLower(InFilePath);
68   Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(InFilePath).ToLower();
70   Если (UE::CaptureManager::IsVideoExtension(Ext))
72     Вызывает Result.VideoFiles.Add(FString(InFilePath))
74   Иначе
74     Если (UE::CaptureManager::IsAudioExtension(Ext))
76       Вызывает Result.AudioFiles.Add(FString(InFilePath))
78     Иначе
78       Если (CleanFilename == CalibJson)
80         Вызывает Result.CalibrationFiles.Add(FString(InFilePath))
82       Иначе
82         Если (Ext == FTakeMetadata::FileExtension)
84           Операция — ++CptakeCount
87   Если (CleanFilename == TEXT("frame_log.csv"))
89     Записывает в bHasFrameLog значение true
92   Если (CleanFilename == TEXT("video_metadata.json"))
94     Записывает в bHasVideoMetadata значение true
97 Возвращает true
```

<a id="sym-858772"></a>

## UE::CaptureManager::FindTakes::Private::HasCaptureArtifacts

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 131 · function

```
bool UE::CaptureManager::FindTakes::Private::HasCaptureArtifacts(const FCaptureManagerTakeDirectoryInfo & Dir)
```

AST · строки 131–139

```
133 Возвращает Dir.bIsTakeArchive || Dir.bIsLiveLinkFace || Dir.VideoFiles.Num() > 0 || Dir.ImageSeqDirs.Num() > 0 || Dir.AudioFiles.Num() > 0 || Dir.CalibrationFiles.Num() > 0
```

<a id="sym-858773"></a>

## UE::CaptureManager::FindTakes::Private::FindTakesRecursive

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 141 · function

```
void UE::CaptureManager::FindTakes::Private::FindTakesRecursive(const FString & InDirectory,TArray<FCaptureManagerTakeDirectoryInfo> & OutResults,int32 Depth=0)
```

AST · строки 141–174

```
143 Если (Depth >= MaxRecursionDepth)
145   Вызывает UE_LOG(LogCaptureManagerFindTakes, Warning, TEXT("FindTakeDirectories: maximum recursion depth (%d) reached at '%s'. Subdirectories will not be scanned."), MaxRecursionDepth, *InDirectory )
149   Завершает вызов без значения
152 Вызывает IFileManager::Get().IterateDirectory(*InDirectory, [&](const TCHAR* InPath, bool bIsDirectory) -> bool { if (!bIsDirectory) { return true; } FCaptureManagerTakeDirectoryInfo Contents = InventoryDirectory(FString(InPath)); if (HasCaptureArtifacts(Contents)) { OutResults.Add(MoveTemp(Contents)); // Do not recurse into directories identified as takes } else { FindTakesRecursive(FString(InPath), OutResults, Depth + 1); } return true; })
```

<a id="sym-858774"></a>

## UE::CaptureManager::FindTakes::Private::FindTakesRecursive::__anone4b1c5960302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 154 · function

```
bool UE::CaptureManager::FindTakes::Private::FindTakesRecursive::__anone4b1c5960302(const TCHAR* InPath, bool bIsDirectory)
```

Лямбда AST · строки 154–173

```
153 Захват лямбды — [&]
155 Если (!bIsDirectory)
157   Возвращает true
160 Объявляет — FCaptureManagerTakeDirectoryInfo Contents = InventoryDirectory(FString(InPath));
162 Если (HasCaptureArtifacts(Contents))
164   Вызывает OutResults.Add(MoveTemp(Contents))
167 Иначе
169   Вызывает FindTakesRecursive(FString(InPath), OutResults, Depth + 1)
172 Возвращает true
```

<a id="sym-858775"></a>

## UE::CaptureManager::FindTakesInDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.cpp, строка 181 · function

```
TArray<FCaptureManagerTakeDirectoryInfo> UE::CaptureManager::FindTakesInDirectory(const FString & InSearchDirectory,bool bRecursive)
```

AST · строки 181–202

```
183 Объявляет — TArray<FCaptureManagerTakeDirectoryInfo> Result;
185 Если (InSearchDirectory.IsEmpty() || !FPaths::DirectoryExists(InSearchDirectory))
187   Возвращает Result
190 Объявляет — FCaptureManagerTakeDirectoryInfo RootContents = FindTakes::Private::InventoryDirectory(InSearchDirectory);
191 Если (FindTakes::Private::HasCaptureArtifacts(RootContents))
193   Вызывает Result.Add(MoveTemp(RootContents))
196 Если (bRecursive)
198   Вызывает FindTakes::Private::FindTakesRecursive(InSearchDirectory, Result)
201 Возвращает Result
```

<a id="sym-858776"></a>

## UE::CaptureManager::FindTakesInDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerFindTakes.h, строка 10 · prototype

```
TArray<FCaptureManagerTakeDirectoryInfo> UE::CaptureManager::FindTakesInDirectory(const FString & InSearchDirectory,bool bRecursive)
```

[Разбор связанной реализации](symbols-0859.md#sym-858775)

<a id="sym-858777"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogCaptureManagerIngest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-858778"></a>

## UE::CaptureManager::Ingest::Private::EvaluateMediaDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 38 · function

```
FString UE::CaptureManager::Ingest::Private::EvaluateMediaDirectory(const FTakeMetadata & InMetadata,const UCaptureManagerEditorSettings * Settings)
```

AST · строки 38–73

```
40 Объявляет — FStringFormatNamedArguments GeneralNamedArgs;
41 Если (const TObjectPtr<const UCaptureManagerIngestNamingTokens> Tokens = Settings->GetGeneralNamingTokens())
43   Вызывает GeneralNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::IdKey)).Name, InMetadata.UniqueId)
44   Вызывает GeneralNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::DeviceKey)).Name, InMetadata.Device.Model)
45   Вызывает GeneralNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::SlateKey)).Name, InMetadata.Slate)
46   Вызывает GeneralNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::TakeKey)).Name, InMetadata.TakeNumber)
49 Объявляет — FString MediaDir = FString::Format(*Settings->MediaDirectory.Path, GeneralNamedArgs);
51 Объявляет — FString Result;
53 Вызывает CallOnGameThread( [&Result, &MediaDir, Settings]() { UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine ? GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>() : nullptr; if (!NamingTokensSubsystem) { return; } FNamingTokenFilterArgs NamingTokenArgs; if (const TObjectPtr<const UCaptureManagerIngestNamingTokens> Tokens = Settings->GetGeneralNamingTokens()) { NamingTokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace()); } Result = NamingTokensSubsystem->EvaluateTokenString(MediaDir, NamingTokenArgs).EvaluatedText.ToString(); } )
72 Возвращает Result
```

<a id="sym-858779"></a>

## UE::CaptureManager::Ingest::Private::EvaluateMediaDirectory::__anonb7542fb10102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 55 · function

```
UE::CaptureManager::Ingest::Private::EvaluateMediaDirectory::__anonb7542fb10102()
```

Лямбда AST · строки 55–69

```
54 Захват лямбды — [&Result, &MediaDir, Settings]
56 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine ? GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>() : nullptr;
57 Если (!NamingTokensSubsystem)
59   Завершает вызов без значения
62 Объявляет — FNamingTokenFilterArgs NamingTokenArgs;
63 Если (const TObjectPtr<const UCaptureManagerIngestNamingTokens> Tokens = Settings->GetGeneralNamingTokens())
65   Вызывает NamingTokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
68 Записывает в Result значение NamingTokensSubsystem->EvaluateTokenString(MediaDir, NamingTokenArgs).EvaluatedText.ToString()
```

<a id="sym-858780"></a>

## UE::CaptureManager::Ingest::Private::GetValidatedSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 75 · function

```
const UCaptureManagerEditorSettings * UE::CaptureManager::Ingest::Private::GetValidatedSettings(FText & OutErrorMessage)
```

AST · строки 75–92

```
77 Объявляет — const UCaptureManagerEditorSettings* Settings = GetDefault<UCaptureManagerEditorSettings>();
79 Если (!Settings)
81   Записывает в OutErrorMessage значение LOCTEXT("SettingsNotFound", "Failed to retrieve Capture Manager editor settings")
82   Возвращает nullptr
85 Если (Settings->MediaDirectory.Path.IsEmpty())
87   Записывает в OutErrorMessage значение LOCTEXT("MediaDirectoryEmpty", "Media directory cannot be empty")
88   Возвращает nullptr
91 Возвращает Settings
```

<a id="sym-858781"></a>

## UE::CaptureManager::Ingest::Private::MakeExtractionConfig

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 94 · function

```
FExtractionConfig UE::CaptureManager::Ingest::Private::MakeExtractionConfig(const UCaptureManagerEditorSettings * Settings)
```

AST · строки 94–100

```
96 Объявляет — FExtractionConfig Params;
97 Записывает в Params.bUseFFprobe значение Settings->bEnableThirdPartyEncoder
98 Записывает в Params.FFmpegPath значение Settings->ThirdPartyEncoder.FilePath
99 Возвращает Params
```

<a id="sym-858782"></a>

## UE::CaptureManager::Ingest::Private::BuildPipelineOptions

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 102 · function

```
bool UE::CaptureManager::Ingest::Private::BuildPipelineOptions(const FTakeMetadata & InMetadata,const UCaptureManagerEditorSettings * Settings,FIngestPipelineOptions & OutOptions,FText & OutErrorMessage)
```

AST · строки 102–133

```
109 Объявляет — const FString WorkingDirectory = EvaluateMediaDirectory(InMetadata, Settings);
110 Если (WorkingDirectory.IsEmpty())
112   Записывает в OutErrorMessage значение LOCTEXT("MediaDirectoryEvaluatedEmpty", "Media directory evaluated to an empty path")
113   Возвращает false
116 Записывает в OutOptions.WorkingDirectory значение WorkingDirectory
117 Записывает в OutOptions.bAutoSaveAssets значение Settings->bAutoSaveAssets
119 Если (Settings->bEnableThirdPartyEncoder)
121   Если (Settings->ThirdPartyEncoder.FilePath.IsEmpty())
123     Записывает в OutErrorMessage значение LOCTEXT("EncoderPathEmpty", "Third party encoder is enabled but no path is configured")
124     Возвращает false
127   Записывает в OutOptions.EncoderPath значение Settings->ThirdPartyEncoder.FilePath
128   Записывает в OutOptions.CustomAudioCommandArguments значение Settings->CustomAudioCommandArguments
129   Записывает в OutOptions.CustomVideoCommandArguments значение Settings->CustomVideoCommandArguments
132 Возвращает true
```

<a id="sym-858783"></a>

## IngestTakeArchive_Internal

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 146 · function

```
UFootageCaptureData * IngestTakeArchive_Internal(const FString & InTakeArchivePath,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage,TOptional<UE::CaptureManager::FStopToken> InStopToken={} )
```

AST · строки 146–244

```
153 Объявляет — using namespace UE::CaptureManager;
155 Если (InTakeArchivePath.IsEmpty())
157   Записывает в OutErrorMessage значение LOCTEXT("TakeArchivePathEmpty", "Take archive path was empty")
158   Возвращает nullptr
161 Объявляет — FString TakeMetadataFilePath = InTakeArchivePath;
163 Если (FPaths::DirectoryExists(TakeMetadataFilePath))
165   Объявляет — TArray<FString> TakeFiles;
166   Вызывает IFileManager::Get().FindFiles( TakeFiles, *(FPaths::Combine(TakeMetadataFilePath, TEXT("*.") + FTakeMetadata::FileExtension)), true, false )
173   Если (TakeFiles.Num() == 0)
175     Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeArchiveNoCptakeInDir", "Directory does not contain a .cptake file: {0}"), FText::FromString(TakeMetadataFilePath) )
179     Возвращает nullptr
182   Если (TakeFiles.Num() > 1)
184     Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeArchiveMultipleCptakeInDir", "Directory contains multiple .cptake files: {0}"), FText::FromString(TakeMetadataFilePath) )
188     Возвращает nullptr
191   Записывает в TakeMetadataFilePath значение FPaths::Combine(TakeMetadataFilePath, TakeFiles[0])
194 Если (!FPaths::FileExists(TakeMetadataFilePath))
196   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeArchiveFileNotFound", "Take metadata file path does not exist, or is not a regular file: {0}"), FText::FromString(TakeMetadataFilePath) )
200   Возвращает nullptr
203 Объявляет — const UCaptureManagerEditorSettings* Settings = Ingest::Private::GetValidatedSettings(OutErrorMessage);
204 Если (!Settings)
206   Возвращает nullptr
209 Объявляет — TValueOrError<FTakeMetadata, ETakeArchiveExtractionError> TakeMetadata = ExtractTakeArchiveMetadata(TakeMetadataFilePath, Ingest::Private::MakeExtractionConfig(Settings));
212 Если (TakeMetadata.HasError())
214   Выбор ветви — switch (TakeMetadata.GetError())
216     Ветка ETakeArchiveExtractionError::MetadataFileNotFound
217       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeArchiveMetadataFileNotFound", "Take metadata file does not exist: {0}"), FText::FromString(TakeMetadataFilePath))
220       Выходит из ближайшего цикла или switch — break;
221     Ветка ETakeArchiveExtractionError::MetadataFormatNotRecognized
222       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeArchiveMetadataFormatNotRecognized", "Could not parse take metadata: {0}"), FText::FromString(TakeMetadataFilePath))
225       Выходит из ближайшего цикла или switch — break;
226     Ветка default
227       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TakeArchiveExtractionFailed", "Failed to extract metadata from: {0}"), FText::FromString(TakeMetadataFilePath))
230       Выходит из ближайшего цикла или switch — break;
232   Возвращает nullptr
235 Объявляет — FIngestPipelineOptions Options;
236 Если (!Ingest::Private::BuildPipelineOptions(TakeMetadata.GetValue(), Settings, Options, OutErrorMessage))
238   Возвращает nullptr
242 Объявляет — const FString TakeOriginDirectory = FPaths::GetPath(TakeMetadataFilePath);
243 Возвращает IngestFromMetadata(TakeMetadata.GetValue(), TakeOriginDirectory, InParams, Options, OutErrorMessage, InStopToken)
```

<a id="sym-858784"></a>

## IngestMonoVideo_Internal

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 246 · function

```
UFootageCaptureData * IngestMonoVideo_Internal(const FString & InVideoFilePath,const FString & InAudioFilePath,const FString & InSlate,int32 InTakeNumber,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage,TOptional<UE::CaptureManager::FStopToken> InStopToken={} )
```

AST · строки 246–319

```
256 Объявляет — using namespace UE::CaptureManager;
258 Если (InVideoFilePath.IsEmpty())
260   Записывает в OutErrorMessage значение LOCTEXT("MonoVideoPathEmpty", "Video file path was empty")
261   Возвращает nullptr
264 Объявляет — const UCaptureManagerEditorSettings* Settings = Ingest::Private::GetValidatedSettings(OutErrorMessage);
265 Если (!Settings)
267   Возвращает nullptr
270 Объявляет — FMonoVideoDescriptor Descriptor;
271 Записывает в Descriptor.VideoFilePath значение InVideoFilePath
272 Если (!InAudioFilePath.IsEmpty())
274   Вызывает Descriptor.AudioFilePaths.Add(InAudioFilePath)
276 Записывает в Descriptor.Slate значение InSlate
277 Записывает в Descriptor.TakeNumber значение InTakeNumber
279 Объявляет — TValueOrError<FTakeMetadata, EMonoVideoExtractionError> TakeMetadata = ExtractMonoVideoMetadata(Descriptor, Ingest::Private::MakeExtractionConfig(Settings));
282 Если (TakeMetadata.HasError())
284   Выбор ветви — switch (TakeMetadata.GetError())
286     Ветка EMonoVideoExtractionError::VideoFileNotFound
287       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MonoVideoFileNotFound", "Video file does not exist: {0}"), FText::FromString(InVideoFilePath))
290       Выходит из ближайшего цикла или switch — break;
291     Ветка EMonoVideoExtractionError::UnsupportedVideoFormat
292       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MonoVideoUnsupportedFormat", "Unsupported video format '{0}'. Expected mp4 or mov"), FText::FromString(FPaths::GetExtension(InVideoFilePath)))
295       Выходит из ближайшего цикла или switch — break;
296     Ветка EMonoVideoExtractionError::AudioFileNotFound
297       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MonoAudioFileNotFound", "Audio file does not exist: {0}"), FText::FromString(InAudioFilePath))
300       Выходит из ближайшего цикла или switch — break;
301     Ветка default
302       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MonoVideoExtractionFailed", "Failed to extract metadata from: {0}"), FText::FromString(InVideoFilePath))
305       Выходит из ближайшего цикла или switch — break;
307   Возвращает nullptr
310 Объявляет — FIngestPipelineOptions Options;
311 Если (!Ingest::Private::BuildPipelineOptions(TakeMetadata.GetValue(), Settings, Options, OutErrorMessage))
313   Возвращает nullptr
317 Объявляет — const FString TakeOriginDirectory = FPaths::GetPath(InVideoFilePath);
318 Возвращает IngestFromMetadata(TakeMetadata.GetValue(), TakeOriginDirectory, InParams, Options, OutErrorMessage, InStopToken)
```

<a id="sym-858785"></a>

## IngestStereoVideo_Internal

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 321 · function

```
UFootageCaptureData * IngestStereoVideo_Internal(const FString & InVideoPathA,const FString & InVideoPathB,const FString & InAudioFilePath,const FString & InCalibrationFilePath,const FString & InSlate,int32 InTakeNumber,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage,TOptional<UE::CaptureManager::FStopToken> InStopToken={} )
```

AST · строки 321–429

```
333 Объявляет — using namespace UE::CaptureManager;
335 Если (InVideoPathA.IsEmpty())
337   Записывает в OutErrorMessage значение LOCTEXT("StereoVideoAPathEmpty", "Video A path was empty")
338   Возвращает nullptr
341 Если (InVideoPathB.IsEmpty())
343   Записывает в OutErrorMessage значение LOCTEXT("StereoVideoBPathEmpty", "Video B path was empty")
344   Возвращает nullptr
347 Объявляет — const UCaptureManagerEditorSettings* Settings = Ingest::Private::GetValidatedSettings(OutErrorMessage);
348 Если (!Settings)
350   Возвращает nullptr
353 Объявляет — FStereoVideoDescriptor Descriptor;
354 Записывает в Descriptor.VideoPathA значение InVideoPathA
355 Записывает в Descriptor.VideoPathB значение InVideoPathB
356 Если (!InAudioFilePath.IsEmpty())
358   Вызывает Descriptor.AudioFilePaths.Add(InAudioFilePath)
360 Записывает в Descriptor.CalibrationFilePath значение InCalibrationFilePath
361 Записывает в Descriptor.Slate значение InSlate
362 Записывает в Descriptor.TakeNumber значение InTakeNumber
364 Объявляет — TValueOrError<FTakeMetadata, EStereoVideoExtractionError> TakeMetadata = ExtractStereoVideoMetadata(Descriptor, Ingest::Private::MakeExtractionConfig(Settings));
367 Если (TakeMetadata.HasError())
369   Выбор ветви — switch (TakeMetadata.GetError())
371     Ветка EStereoVideoExtractionError::VideoANotFound
372       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoVideoANotFound", "Video A does not exist: {0}"), FText::FromString(InVideoPathA))
375       Выходит из ближайшего цикла или switch — break;
376     Ветка EStereoVideoExtractionError::VideoBNotFound
377       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoVideoBNotFound", "Video B does not exist: {0}"), FText::FromString(InVideoPathB))
380       Выходит из ближайшего цикла или switch — break;
381     Ветка EStereoVideoExtractionError::UnsupportedVideoFormatA
382       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoVideoUnsupportedFormatA", "Unsupported format for Video A '{0}': expected .mp4/.mov file or image-sequence folder"), FText::FromString(InVideoPathA))
385       Выходит из ближайшего цикла или switch — break;
386     Ветка EStereoVideoExtractionError::UnsupportedVideoFormatB
387       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoVideoUnsupportedFormatB", "Unsupported format for Video B '{0}': expected .mp4/.mov file or image-sequence folder"), FText::FromString(InVideoPathB))
390       Выходит из ближайшего цикла или switch — break;
391     Ветка EStereoVideoExtractionError::VideoTypeMismatch
392       Записывает в OutErrorMessage значение LOCTEXT("StereoVideoTypeMismatch", "Video A and Video B must be the same type: both video files or both image-sequence folders")
394       Выходит из ближайшего цикла или switch — break;
395     Ветка EStereoVideoExtractionError::AudioFileNotFound
396       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoAudioNotFound", "Audio file does not exist: {0}"), FText::FromString(InAudioFilePath))
399       Выходит из ближайшего цикла или switch — break;
400     Ветка EStereoVideoExtractionError::CalibrationFileNotFound
401       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoCalibrationNotFound", "Calibration file does not exist: {0}"), FText::FromString(InCalibrationFilePath))
404       Выходит из ближайшего цикла или switch — break;
405     Ветка EStereoVideoExtractionError::CalibrationFormatUnrecognized
406       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoCalibrationFormatUnrecognized", "Cannot determine calibration format for '{0}'. Expected OpenCV or Unreal JSON."), FText::FromString(InCalibrationFilePath))
410       Выходит из ближайшего цикла или switch — break;
411     Ветка default
412       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("StereoVideoExtractionFailed", "Failed to extract stereo video metadata from: {0}"), FText::FromString(InVideoPathA))
415       Выходит из ближайшего цикла или switch — break;
417   Возвращает nullptr
420 Объявляет — FIngestPipelineOptions Options;
421 Если (!Ingest::Private::BuildPipelineOptions(TakeMetadata.GetValue(), Settings, Options, OutErrorMessage))
423   Возвращает nullptr
427 Объявляет — const FString TakeOriginDirectory = FPaths::GetPath(InVideoPathA);
428 Возвращает IngestFromMetadata(TakeMetadata.GetValue(), TakeOriginDirectory, InParams, Options, OutErrorMessage, InStopToken)
```

<a id="sym-858786"></a>

## IngestLiveLinkFace_Internal

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 431 · function

```
UFootageCaptureData * IngestLiveLinkFace_Internal(const FString & InTakeDirectoryPath,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage,TOptional<UE::CaptureManager::FStopToken> InStopToken={} )
```

AST · строки 431–505

```
438 Объявляет — using namespace UE::CaptureManager;
440 Если (InTakeDirectoryPath.IsEmpty())
442   Записывает в OutErrorMessage значение LOCTEXT("LiveLinkFacePathEmpty", "Take directory path was empty")
443   Возвращает nullptr
446 Если (!FPaths::DirectoryExists(InTakeDirectoryPath))
448   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("LiveLinkFaceDirectoryNotFound", "Take directory does not exist: {0}"), FText::FromString(InTakeDirectoryPath) )
452   Возвращает nullptr
455 Объявляет — const UCaptureManagerEditorSettings* Settings = Ingest::Private::GetValidatedSettings(OutErrorMessage);
456 Если (!Settings)
458   Возвращает nullptr
461 Объявляет — TValueOrError<FTakeMetadata, ELiveLinkFaceExtractionError> TakeMetadata = ExtractLiveLinkFaceMetadata(InTakeDirectoryPath, Ingest::Private::MakeExtractionConfig(Settings));
464 Если (TakeMetadata.HasError())
466   Выбор ветви — switch (TakeMetadata.GetError())
468     Ветка ELiveLinkFaceExtractionError::DirectoryNotFound
469       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("LiveLinkFaceExtractionDirectoryNotFound", "Take directory does not exist: {0}"), FText::FromString(InTakeDirectoryPath))
472       Выходит из ближайшего цикла или switch — break;
473     Ветка ELiveLinkFaceExtractionError::MetadataFileNotFound
474       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("LiveLinkFaceMetadataFileNotFound", "No take metadata found in directory: {0}"), FText::FromString(InTakeDirectoryPath))
477       Выходит из ближайшего цикла или switch — break;
478     Ветка ELiveLinkFaceExtractionError::MetadataFormatNotRecognized
479       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("LiveLinkFaceMetadataFormatNotRecognized", "Could not parse take metadata in directory: {0}"), FText::FromString(InTakeDirectoryPath))
482       Выходит из ближайшего цикла или switch — break;
483     Ветка ELiveLinkFaceExtractionError::MultipleMetadataFilesFound
484       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("LiveLinkFaceMultipleMetadataFiles", "Multiple .cptake files found in directory: {0}"), FText::FromString(InTakeDirectoryPath))
487       Выходит из ближайшего цикла или switch — break;
488     Ветка default
489       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("LiveLinkFaceExtractionFailed", "Failed to extract metadata from: {0}"), FText::FromString(InTakeDirectoryPath))
492       Выходит из ближайшего цикла или switch — break;
494   Возвращает nullptr
497 Объявляет — FIngestPipelineOptions Options;
498 Если (!Ingest::Private::BuildPipelineOptions(TakeMetadata.GetValue(), Settings, Options, OutErrorMessage))
500   Возвращает nullptr
504 Возвращает IngestFromMetadata(TakeMetadata.GetValue(), InTakeDirectoryPath, InParams, Options, OutErrorMessage, InStopToken)
```

<a id="sym-858787"></a>

## IngestCalibration_Internal

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 507 · function

```
UFootageCaptureData * IngestCalibration_Internal(const FString & InCalibrationFilePath,const FString & InCalibrationName,FText & OutErrorMessage,TOptional<UE::CaptureManager::FStopToken> InStopToken={} )
```

AST · строки 507–580

```
514 Объявляет — using namespace UE::CaptureManager;
516 Если (InCalibrationFilePath.IsEmpty())
518   Записывает в OutErrorMessage значение LOCTEXT("CalibrationPathEmpty", "Calibration file path was empty")
519   Возвращает nullptr
522 Если (!FPaths::FileExists(InCalibrationFilePath))
524   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("CalibrationFileNotFound", "Calibration file does not exist: {0}"), FText::FromString(InCalibrationFilePath))
527   Возвращает nullptr
530 Если (InCalibrationName.IsEmpty())
532   Записывает в OutErrorMessage значение LOCTEXT("CalibrationNameEmpty", "Calibration name was empty")
533   Возвращает nullptr
536 Объявляет — const UCaptureManagerEditorSettings* Settings = Ingest::Private::GetValidatedSettings(OutErrorMessage);
537 Если (!Settings)
539   Возвращает nullptr
542 Объявляет — const FString CalibrationFormat = DetectCalibrationFormat(InCalibrationFilePath);
543 Если (CalibrationFormat.IsEmpty())
545   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("CalibrationFormatUnrecognized", "Cannot determine calibration format for '{0}'. Expected OpenCV or Unreal JSON."), FText::FromString(InCalibrationFilePath))
549   Возвращает nullptr
552 Объявляет — FTakeMetadata Metadata;
553 Записывает в Metadata.Version.Major значение 4
554 Записывает в Metadata.Version.Minor значение 1
555 Объявляет — FString Slate = InCalibrationName;
556 Вызывает SanitizePackagePath(Slate, TEXT('_'))
557 Записывает в Metadata.Slate значение MoveTemp(Slate)
558 Записывает в Metadata.TakeNumber значение 1
559 Записывает в Metadata.UniqueId значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
560 Записывает в Metadata.Device.Name значение TEXT("Calibration")
561 Записывает в Metadata.Device.Type значение TEXT("Calibration")
562 Записывает в Metadata.Device.Model значение TEXT("Calibration")
564 Объявляет — FTakeMetadata::FCalibration Calibration;
565 Записывает в Calibration.Name значение InCalibrationName
566 Записывает в Calibration.Path значение InCalibrationFilePath
567 Записывает в Calibration.Format значение CalibrationFormat
568 Вызывает Metadata.Calibration.Add(MoveTemp(Calibration))
570 Объявляет — FIngestPipelineOptions Options;
571 Если (!Ingest::Private::BuildPipelineOptions(Metadata, Settings, Options, OutErrorMessage))
573   Возвращает nullptr
577 Объявляет — const FString TakeOriginDirectory = FPaths::GetPath(InCalibrationFilePath);
578 Объявляет — const FCaptureManagerConversionParams DefaultParams;
579 Возвращает IngestFromMetadata(Metadata, TakeOriginDirectory, DefaultParams, Options, OutErrorMessage, InStopToken)
```

<a id="sym-858788"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestTakeArchiveSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 586 · function

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestTakeArchiveSync(const FString & InTakeArchivePath,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage)
```

Возвращает результат IngestTakeArchive_Internal с аргументами InTakeArchivePath, InParams, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–593

```
592 Возвращает IngestTakeArchive_Internal(InTakeArchivePath, InParams, OutErrorMessage)
```

<a id="sym-858789"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestTakeArchive

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 595 · function

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestTakeArchive(FString InTakeArchivePath,FCaptureManagerConversionParams InParams,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 595–613

```
602 Возвращает UE::CaptureManager::RunIngestAsync( ECaptureManagerIngestType::TakeArchive, [Path = MoveTemp(InTakeArchivePath), Params = MoveTemp(InParams)] (FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken) { UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as TakeArchive (IngestId=%d): %s"), IngestId, *Path); return IngestTakeArchive_Internal(Path, Params, OutError, StopToken); }, MoveTemp(OnSuccess), MoveTemp(OnFailure) )
```

<a id="sym-858790"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestTakeArchive::__anonb7542fb10202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 606 · function

```
UCaptureManagerIngestBlueprintLibrary::IngestTakeArchive::__anonb7542fb10202(FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken)
```

Лямбда AST · строки 606–609

```
604 Захват лямбды — [Path = MoveTemp(InTakeArchivePath), Params = MoveTemp(InParams)]
607 Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as TakeArchive (IngestId=%d): %s"), IngestId, *Path)
608 Возвращает IngestTakeArchive_Internal(Path, Params, OutError, StopToken)
```

<a id="sym-858791"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestMonoVideoSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 615 · function

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestMonoVideoSync(const FString & InVideoFilePath,const FString & InAudioFilePath,const FString & InSlate,int32 InTakeNumber,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage)
```

Возвращает результат IngestMonoVideo_Internal с аргументами InVideoFilePath, InAudioFilePath, InSlate, InTakeNumber, InParams, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–625

```
624 Возвращает IngestMonoVideo_Internal(InVideoFilePath, InAudioFilePath, InSlate, InTakeNumber, InParams, OutErrorMessage)
```

<a id="sym-858792"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestMonoVideo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 627 · function

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestMonoVideo(FString InVideoFilePath,FString InAudioFilePath,FString InSlate,int32 InTakeNumber,FCaptureManagerConversionParams InParams,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 627–649

```
637 Возвращает UE::CaptureManager::RunIngestAsync( ECaptureManagerIngestType::MonoVideo, [VideoPath = MoveTemp(InVideoFilePath), AudioPath = MoveTemp(InAudioFilePath), Slate = MoveTemp(InSlate), TakeNumber = InTakeNumber, Params = MoveTemp(InParams)] (FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken) { UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as MonoVideo (IngestId=%d): %s"), IngestId, *VideoPath); return IngestMonoVideo_Internal(VideoPath, AudioPath, Slate, TakeNumber, Params, OutError, StopToken); }, MoveTemp(OnSuccess), MoveTemp(OnFailure) )
```

<a id="sym-858793"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestMonoVideo::__anonb7542fb10302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 642 · function

```
UCaptureManagerIngestBlueprintLibrary::IngestMonoVideo::__anonb7542fb10302(FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken)
```

Лямбда AST · строки 642–645

```
639 Захват лямбды — [VideoPath = MoveTemp(InVideoFilePath), AudioPath = MoveTemp(InAudioFilePath), Slate = MoveTemp(InSlate), TakeNumber = InTakeNumber, Params = MoveTemp(InParams)]
643 Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as MonoVideo (IngestId=%d): %s"), IngestId, *VideoPath)
644 Возвращает IngestMonoVideo_Internal(VideoPath, AudioPath, Slate, TakeNumber, Params, OutError, StopToken)
```

<a id="sym-858794"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestStereoVideoSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 651 · function

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestStereoVideoSync(const FString & InVideoPathA,const FString & InVideoPathB,const FString & InAudioFilePath,const FString & InCalibrationFilePath,const FString & InSlate,int32 InTakeNumber,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage)
```

Возвращает результат IngestStereoVideo_Internal с аргументами InVideoPathA, InVideoPathB, InAudioFilePath, InCalibrationFilePath, InSlate, InTakeNumber, InParams, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–663

```
662 Возвращает IngestStereoVideo_Internal(InVideoPathA, InVideoPathB, InAudioFilePath, InCalibrationFilePath, InSlate, InTakeNumber, InParams, OutErrorMessage)
```

<a id="sym-858795"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestStereoVideo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 665 · function

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestStereoVideo(FString InVideoPathA,FString InVideoPathB,FString InAudioFilePath,FString InCalibrationFilePath,FString InSlate,int32 InTakeNumber,FCaptureManagerConversionParams InParams,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 665–691

```
677 Возвращает UE::CaptureManager::RunIngestAsync( ECaptureManagerIngestType::StereoVideo, [VideoA = MoveTemp(InVideoPathA), VideoB = MoveTemp(InVideoPathB), Audio = MoveTemp(InAudioFilePath), Calibration = MoveTemp(InCalibrationFilePath), Slate = MoveTemp(InSlate), TakeNumber = InTakeNumber, Params = MoveTemp(InParams)] (FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken) { UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as StereoVideo (IngestId=%d): A=%s, B=%s"), IngestId, *VideoA, *VideoB); return IngestStereoVideo_Internal(VideoA, VideoB, Audio, Calibration, Slate, TakeNumber, Params, OutError, StopToken); }, MoveTemp(OnSuccess), MoveTemp(OnFailure) )
```

<a id="sym-858796"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestStereoVideo::__anonb7542fb10402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 684 · function

```
UCaptureManagerIngestBlueprintLibrary::IngestStereoVideo::__anonb7542fb10402(FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken)
```

Лямбда AST · строки 684–687

```
679 Захват лямбды — [VideoA = MoveTemp(InVideoPathA), VideoB = MoveTemp(InVideoPathB), Audio = MoveTemp(InAudioFilePath), Calibration = MoveTemp(InCalibrationFilePath), Slate = MoveTemp(InSlate), TakeNumber = InTakeNumber, Params = MoveTemp(InParams)]
685 Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as StereoVideo (IngestId=%d): A=%s, B=%s"), IngestId, *VideoA, *VideoB)
686 Возвращает IngestStereoVideo_Internal(VideoA, VideoB, Audio, Calibration, Slate, TakeNumber, Params, OutError, StopToken)
```

<a id="sym-858797"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFaceSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 693 · function

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFaceSync(const FString & InTakeDirectoryPath,const FCaptureManagerConversionParams & InParams,FText & OutErrorMessage)
```

Возвращает результат IngestLiveLinkFace_Internal с аргументами InTakeDirectoryPath, InParams, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–700

```
699 Возвращает IngestLiveLinkFace_Internal(InTakeDirectoryPath, InParams, OutErrorMessage)
```

<a id="sym-858798"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFace

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 702 · function

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFace(FString InTakeDirectoryPath,FCaptureManagerConversionParams InParams,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 702–720

```
709 Возвращает UE::CaptureManager::RunIngestAsync( ECaptureManagerIngestType::LiveLinkFace, [Path = MoveTemp(InTakeDirectoryPath), Params = MoveTemp(InParams)] (FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken) { UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as LiveLinkFace (IngestId=%d): %s"), IngestId, *Path); return IngestLiveLinkFace_Internal(Path, Params, OutError, StopToken); }, MoveTemp(OnSuccess), MoveTemp(OnFailure) )
```

<a id="sym-858799"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFace::__anonb7542fb10502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 713 · function

```
UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFace::__anonb7542fb10502(FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken)
```

Лямбда AST · строки 713–716

```
711 Захват лямбды — [Path = MoveTemp(InTakeDirectoryPath), Params = MoveTemp(InParams)]
714 Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting as LiveLinkFace (IngestId=%d): %s"), IngestId, *Path)
715 Возвращает IngestLiveLinkFace_Internal(Path, Params, OutError, StopToken)
```

<a id="sym-858800"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestCalibrationSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 722 · function

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestCalibrationSync(const FString & InCalibrationFilePath,const FString & InCalibrationName,FText & OutErrorMessage)
```

Возвращает результат IngestCalibration_Internal с аргументами InCalibrationFilePath, InCalibrationName, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–729

```
728 Возвращает IngestCalibration_Internal(InCalibrationFilePath, InCalibrationName, OutErrorMessage)
```

<a id="sym-858801"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestCalibration

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 731 · function

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestCalibration(FString InCalibrationFilePath,FString InCalibrationName,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 731–749

```
738 Возвращает UE::CaptureManager::RunIngestAsync( ECaptureManagerIngestType::Calibration, [CalibPath = MoveTemp(InCalibrationFilePath), CalibName = MoveTemp(InCalibrationName)] (FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken) { UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting calibration (IngestId=%d): %s"), IngestId, *CalibPath); return IngestCalibration_Internal(CalibPath, CalibName, OutError, StopToken); }, MoveTemp(OnSuccess), MoveTemp(OnFailure) )
```

<a id="sym-858802"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestCalibration::__anonb7542fb10602

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 742 · function

```
UCaptureManagerIngestBlueprintLibrary::IngestCalibration::__anonb7542fb10602(FText& OutError, int32 IngestId, const UE::CaptureManager::FStopToken& StopToken)
```

Лямбда AST · строки 742–745

```
740 Захват лямбды — [CalibPath = MoveTemp(InCalibrationFilePath), CalibName = MoveTemp(InCalibrationName)]
743 Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingesting calibration (IngestId=%d): %s"), IngestId, *CalibPath)
744 Возвращает IngestCalibration_Internal(CalibPath, CalibName, OutError, StopToken)
```

<a id="sym-858803"></a>

## UCaptureManagerIngestBlueprintLibrary::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 751 · function

```
bool UCaptureManagerIngestBlueprintLibrary::CancelIngest(int32 InIngestId)
```

Возвращает результат UE::CaptureManager::CancelIngest с аргументами InIngestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает UE::CaptureManager::CancelIngest(InIngestId)
```

<a id="sym-858804"></a>

## UCaptureManagerIngestBlueprintLibrary::FindTakeDirectories

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.cpp, строка 756 · function

```
TArray<FCaptureManagerTakeDirectoryInfo> UCaptureManagerIngestBlueprintLibrary::FindTakeDirectories(const FString & InSearchDirectory,bool bRecursive)
```

Возвращает результат UE::CaptureManager::FindTakesInDirectory с аргументами InSearchDirectory, bRecursive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–762

```
761 Возвращает UE::CaptureManager::FindTakesInDirectory(InSearchDirectory, bRecursive)
```

<a id="sym-858805"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 101 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerIngestSuccess,int32,IngestId,ECaptureManagerIngestType,IngestType,UFootageCaptureData *,FootageCaptureData)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerIngestSuccess,int32,IngestId,ECaptureManagerIngestType,IngestType,UFootageCaptureData *,FootageCaptureData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858806"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 102 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FCaptureManagerIngestFailed,int32,IngestId,ECaptureManagerIngestType,IngestType,FText,ErrorMessage)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (FCaptureManagerIngestFailed,int32,IngestId,ECaptureManagerIngestType,IngestType,FText,ErrorMessage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-858807"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestTakeArchiveSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 119 · prototype

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestTakeArchiveSync(const FString & TakeArchivePath,const FCaptureManagerConversionParams & Params,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858788)

Комментарий исходника

```
Import a take archive (.cptake). Accepts a directory path or a direct path to the .cptake file.
Slate, take number, and device info are read from the archive metadata.

@param TakeArchivePath		Path to the take directory or .cptake file. If a directory is given, searches for a .cptake file automatically.
@param Params				Conversion settings (pixel format, rotation, output formats).
@param OutErrorMessage		Set on failure; describes what went wrong.
```

<a id="sym-858808"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestTakeArchive

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 135 · prototype

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestTakeArchive(FString TakeArchivePath,FCaptureManagerConversionParams Params,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858789)

Комментарий исходника

```
Import a take archive (.cptake) asynchronously. Accepts a directory path or a direct path to the .cptake file.
Slate, take number, and device info are read from the archive metadata.

@param TakeArchivePath		Path to the take directory or .cptake file. If a directory is given, searches for a .cptake file automatically.
@param Params				Conversion settings (pixel format, rotation, output formats).
@param OnSuccess				Called on the game thread when the import completes successfully.
@param OnFailure				Called on the game thread if the import fails.
```

<a id="sym-858809"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestMonoVideoSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 153 · prototype

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestMonoVideoSync(const FString & VideoFilePath,const FString & AudioFilePath,const FString & Slate,int32 TakeNumber,const FCaptureManagerConversionParams & Params,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858791)

Комментарий исходника

```
Import a single-camera video file (.mp4 or .mov).

@param VideoFilePath			Path to the video file.
@param AudioFilePath			Optional. Path to a separate audio file. Leave empty to use embedded audio if present.
@param Slate					Optional. Slate name for the imported take. Derived from the video filename if empty.
@param TakeNumber			Optional. Take number. Defaults to 1 if less than 1.
@param Params				Conversion settings (pixel format, rotation, output formats).
@param OutErrorMessage		Set on failure; describes what went wrong.
```

<a id="sym-858810"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestMonoVideo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 174 · prototype

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestMonoVideo(FString VideoFilePath,FString AudioFilePath,FString Slate,int32 TakeNumber,FCaptureManagerConversionParams Params,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858792)

Комментарий исходника

```
Import a single-camera video file (.mp4 or .mov) asynchronously.

@param VideoFilePath			Path to the video file.
@param AudioFilePath			Optional. Path to a separate audio file. Leave empty to use embedded audio if present.
@param Slate					Optional. Slate name for the imported take. Derived from the video filename if empty.
@param TakeNumber			Optional. Take number. Defaults to 1 if less than 1.
@param Params				Conversion settings (pixel format, rotation, output formats).
@param OnSuccess				Called on the game thread when the import completes successfully.
@param OnFailure				Called on the game thread if the import fails.
```

<a id="sym-858811"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestStereoVideoSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 197 · prototype

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestStereoVideoSync(const FString & VideoPathA,const FString & VideoPathB,const FString & AudioFilePath,const FString & CalibrationFilePath,const FString & Slate,int32 TakeNumber,const FCaptureManagerConversionParams & Params,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858794)

Комментарий исходника

```
Import a dual-camera stereo video. Pass two video files (.mp4/.mov) or two image-sequence folders.

@param VideoPathA				Path to the first video file or image-sequence folder. Becomes the default primary camera for MHA processing.
@param VideoPathB				Path to the second video file or image-sequence folder. Must be the same type as the first video (both files, or both folders). Becomes the secondary view, resolved automatically.
@param AudioFilePath				Optional. Path to a dedicated audio file. Leave empty if there is no separate audio.
@param CalibrationFilePath		Optional. Path to a calibration file (.json). Format (OpenCV or Unreal) is auto-detected from JSON structure. Leave empty if not available.
@param Slate						Optional. Slate name for the imported take. Derived from the first video's filename if empty.
@param TakeNumber				Optional. Take number. Defaults to 1 if less than 1.
@param Params					Conversion settings (pixel format, rotation, output formats).
@param OutErrorMessage			Set on failure; describes what went wrong.
```

<a id="sym-858812"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestStereoVideo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 222 · prototype

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestStereoVideo(FString VideoPathA,FString VideoPathB,FString AudioFilePath,FString CalibrationFilePath,FString Slate,int32 TakeNumber,FCaptureManagerConversionParams Params,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858795)

Комментарий исходника

```
Import a dual-camera stereo video asynchronously. Pass two video files (.mp4/.mov) or two image-sequence folders.

@param VideoPathA				Path to the first video file or image-sequence folder. Becomes the default primary camera for MHA processing.
@param VideoPathB				Path to the second video file or image-sequence folder. Must be the same type as the first video (both files, or both folders). Becomes the secondary view, resolved automatically.
@param AudioFilePath				Optional. Path to a dedicated audio file. Leave empty if there is no separate audio.
@param CalibrationFilePath		Optional. Path to a calibration file (.json). Format (OpenCV or Unreal) is auto-detected from JSON structure. Leave empty if not available.
@param Slate						Optional. Slate name for the imported take. Derived from the first video's filename if empty.
@param TakeNumber				Optional. Take number. Defaults to 1 if less than 1.
@param Params					Conversion settings (pixel format, rotation, output formats).
@param OnSuccess					Called on the game thread when the import completes successfully.
@param OnFailure					Called on the game thread if the import fails.
```

<a id="sym-858813"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFaceSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 242 · prototype

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFaceSync(const FString & TakeDirectoryPath,const FCaptureManagerConversionParams & Params,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858797)

Комментарий исходника

```
Import a LiveLink Face capture. Supports both the current .cptake format and the pre-5.6 LiveLink Face format.

@param TakeDirectoryPath		Path to the take directory containing the LiveLink Face capture data.
@param Params				Conversion settings (pixel format, rotation, output formats).
@param OutErrorMessage		Set on failure; describes what went wrong.
```

<a id="sym-858814"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFace

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 257 · prototype

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestLiveLinkFace(FString TakeDirectoryPath,FCaptureManagerConversionParams Params,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858798)

Комментарий исходника

```
Import a LiveLink Face capture asynchronously. Supports both the current .cptake format and the pre-5.6 LiveLink Face format.

@param TakeDirectoryPath		Path to the take directory containing the LiveLink Face capture data.
@param Params				Conversion settings (pixel format, rotation, output formats).
@param OnSuccess				Called on the game thread when the import completes successfully.
@param OnFailure				Called on the game thread if the import fails.
```

<a id="sym-858815"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestCalibrationSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 274 · prototype

```
UFootageCaptureData * UCaptureManagerIngestBlueprintLibrary::IngestCalibrationSync(const FString & CalibrationFilePath,const FString & CalibrationName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0859.md#sym-858800)

Комментарий исходника

```
Import a standalone calibration file (.json). Format (OpenCV or Unreal) is auto-detected.
Creates a FootageCaptureData asset with no footage and one CameraCalibration entry.
Access the calibration via FootageCaptureData->CameraCalibrations[0].

@param CalibrationFilePath		Path to a calibration JSON file.
@param CalibrationName			Name for the calibration asset. Must be unique per import - determines the output asset path. If multiple calibration files share the same filename (e.g. calib.json), consider using the parent folder name to distinguish them.
@param OutErrorMessage			Set on failure; describes what went wrong.
```

<a id="sym-858816"></a>

## UCaptureManagerIngestBlueprintLibrary::IngestCalibration

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 289 · prototype

```
int32 UCaptureManagerIngestBlueprintLibrary::IngestCalibration(FString CalibrationFilePath,FString CalibrationName,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858801)

Комментарий исходника

```
Import a standalone calibration file (.json) asynchronously. Format (OpenCV or Unreal) is auto-detected.

@param CalibrationFilePath		Path to a calibration JSON file.
@param CalibrationName			Name for the calibration asset. Must be unique per import - determines the output asset path. If multiple calibration files share the same filename (e.g. calib.json), consider using the parent folder name to distinguish them.
@param OnSuccess					Called on the game thread when the import completes successfully.
@param OnFailure					Called on the game thread if the import fails.
```

<a id="sym-858817"></a>

## UCaptureManagerIngestBlueprintLibrary::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 308 · prototype

```
bool UCaptureManagerIngestBlueprintLibrary::CancelIngest(int32 IngestId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858803)

Комментарий исходника

```
Cancel a queued or running ingest by its ID.

Queued ingests are removed immediately and their OnFailure delegate fires with a
cancellation message. Running ingests are signaled to stop - conversion nodes bail
at their next cancellation check and the partial working directory is cleaned up.

@param IngestId	The ID returned by an async ingest function.
@return				True if the IngestId was found and cancellation was initiated.
					False if it was already completed, already canceled, or invalid.
```

<a id="sym-858818"></a>

## UCaptureManagerIngestBlueprintLibrary::FindTakeDirectories

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintLibrary.h, строка 325 · prototype

```
TArray<FCaptureManagerTakeDirectoryInfo> UCaptureManagerIngestBlueprintLibrary::FindTakeDirectories(const FString & SearchDirectory,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0859.md#sym-858804)

Комментарий исходника

```
Scans a directory for capture-related content and returns an inventory of what was found.

Returns one entry per directory that contains at least one recognized capture artifact
(video, image sequence, audio, calibration, or .cptake archive).

File arrays are populated by filesystem scan only, not by parsing .cptake metadata.
When bIsTakeArchive is true, the file arrays are empty - the .cptake manifest is
the authoritative inventory. Pass the directory path to IngestTakeArchive directly.

@param SearchDirectory		Root directory to search.
@param bRecursive			If true, recurse into subdirectories. Recursion stops
							at directories that contain capture artifacts.
```

<a id="sym-858819"></a>

## FCaptureManagerIngestBlueprintModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintModule.cpp, строка 8 · function

```
void FCaptureManagerIngestBlueprintModule::StartupModule()
```

AST · строки 8–11

```
10 Записывает в Dispatcher значение MakeUnique<UE::CaptureManager::FCaptureManagerIngestDispatcher>()
```

<a id="sym-858820"></a>

## FCaptureManagerIngestBlueprintModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintModule.cpp, строка 13 · function

```
void FCaptureManagerIngestBlueprintModule::ShutdownModule()
```

AST · строки 13–20

```
15 Если (Dispatcher)
17   Вызывает Dispatcher->Shutdown()
19 Вызывает Dispatcher.Reset()
```

<a id="sym-858821"></a>

## FCaptureManagerIngestBlueprintModule::GetDispatcher

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintModule.cpp, строка 22 · function

```
UE::CaptureManager::FCaptureManagerIngestDispatcher & FCaptureManagerIngestBlueprintModule::GetDispatcher()
```

Границы Ctags · строки 22–25

```
24 Возвращает *Dispatcher
```

<a id="sym-858822"></a>

## FCaptureManagerIngestBlueprintModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintModule.h, строка 16 · prototype

```
void FCaptureManagerIngestBlueprintModule::StartupModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858819)

<a id="sym-858823"></a>

## FCaptureManagerIngestBlueprintModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintModule.h, строка 17 · prototype

```
void FCaptureManagerIngestBlueprintModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858820)

<a id="sym-858824"></a>

## FCaptureManagerIngestBlueprintModule::GetDispatcher

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestBlueprintModule.h, строка 19 · prototype

```
UE::CaptureManager::FCaptureManagerIngestDispatcher & FCaptureManagerIngestBlueprintModule::GetDispatcher()
```

[Разбор связанной реализации](symbols-0859.md#sym-858821)

<a id="sym-858825"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::Shutdown

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 16 · function

```
void UE::CaptureManager::FCaptureManagerIngestDispatcher::Shutdown()
```

AST · строки 16–42

```
18 Объявляет — TArray<UE::Tasks::FTask> TasksToWait;
21 Объявляет — FScopeLock ScopeLock(&Lock);
22 Записывает в bShuttingDown значение true
24 Перебор — for (TPair<int32, TSharedPtr<FStopRequester>>& Pair : ActiveRequesters)
26   Вызывает Pair.Value->RequestStop()
29 Вызывает Queue.Empty()
31 Вызывает TasksToWait.Reserve(ActiveTasks.Num())
32 Перебор — for (TPair<int32, UE::Tasks::FTask>& Pair : ActiveTasks)
34   Вызывает TasksToWait.Add(Pair.Value)
38 Перебор — for (UE::Tasks::FTask& Task : TasksToWait)
40   Вызывает Task.Wait()
```

<a id="sym-858826"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::Enqueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 44 · function

```
int32 UE::CaptureManager::FCaptureManagerIngestDispatcher::Enqueue(ECaptureManagerIngestType IngestType,TFunction<UFootageCaptureData * (FText &,int32,const FStopToken &)> SyncIngestFn,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 44–68

```
51 Объявляет — FScopeLock ScopeLock(&Lock);
53 Если (bShuttingDown)
55   Возвращает INDEX_NONE
57 Объявляет — const int32 Id = NextIngestId++;
58 Объявляет — FPendingIngest Pending;
59 Записывает в Pending.IngestId значение Id
60 Записывает в Pending.IngestType значение IngestType
61 Записывает в Pending.SyncIngestFn значение MoveTemp(SyncIngestFn)
62 Записывает в Pending.OnSuccess значение MoveTemp(OnSuccess)
63 Записывает в Pending.OnFailure значение MoveTemp(OnFailure)
64 Записывает в Pending.StopRequester значение MakeShared<FStopRequester>()
65 Вызывает Queue.Add(MoveTemp(Pending))
66 Вызывает TryLaunchNext()
67 Возвращает Id
```

<a id="sym-858827"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 70 · function

```
bool UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest(int32 InIngestId)
```

AST · строки 70–121

```
72 Объявляет — FPendingIngest CanceledIngest;
73 Объявляет — bool bFoundInQueue = false;
74 Объявляет — bool bCanceled = false;
77 Объявляет — FScopeLock ScopeLock(&Lock);
79 Объявляет — const int32 QueueIndex = Queue.IndexOfByPredicate( [InIngestId](const FPendingIngest& P) { return P.IngestId == InIngestId; });
82 Если (QueueIndex != INDEX_NONE)
84   Записывает в CanceledIngest значение MoveTemp(Queue[QueueIndex])
85   Вызывает Queue.RemoveAt(QueueIndex, EAllowShrinking::No)
86   Записывает в bFoundInQueue значение true
87   Записывает в bCanceled значение true
89 Иначе
89   Если (TSharedPtr<FStopRequester>* Requester = ActiveRequesters.Find(InIngestId))
91     Вызывает (*Requester)->RequestStop()
92     Записывает в bCanceled значение true
96 Если (bFoundInQueue)
98   Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingest canceled from queue (IngestId=%d, %s)"), CanceledIngest.IngestId, *UEnum::GetValueAsString(CanceledIngest.IngestType))
101   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [OnFailure = MoveTemp(CanceledIngest.OnFailure), IngestId = CanceledIngest.IngestId, IngestType = CanceledIngest.IngestType](float) { check(IsInGameThread()); OnFailure.ExecuteIfBound(IngestId, IngestType, LOCTEXT("IngestCanceledByUser", "Ingest was canceled")); return false; } ) )
115 Иначе
115   Если (bCanceled)
117     Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingest cancellation requested (IngestId=%d, running)"), InIngestId)
120 Возвращает bCanceled
```

<a id="sym-858828"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest::__anonc934924e0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 80 · function

```
UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest::__anonc934924e0102(const FPendingIngest& P)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [InIngestId]
80 Возвращает P.IngestId == InIngestId
```

<a id="sym-858829"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest::__anonc934924e0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 106 · function

```
UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest::__anonc934924e0202(float)
```

Лямбда AST · строки 106–111

```
103 Захват лямбды — [OnFailure = MoveTemp(CanceledIngest.OnFailure), IngestId = CanceledIngest.IngestId, IngestType = CanceledIngest.IngestType]
107 Вызывает check(IsInGameThread())
108 Вызывает OnFailure.ExecuteIfBound(IngestId, IngestType, LOCTEXT("IngestCanceledByUser", "Ingest was canceled"))
110 Возвращает false
```

<a id="sym-858830"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 123 · function

```
void UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext()
```

AST · строки 123–200

```
125 Объявляет — const UCaptureManagerEditorSettings* Settings = GetDefault<UCaptureManagerEditorSettings>();
126 Объявляет — const int32 MaxActive = Settings ? Settings->MaxConcurrentIngests : 1;
128 Цикл с условием — while (ActiveCount < MaxActive && !Queue.IsEmpty())
130   Объявляет — FPendingIngest Pending = MoveTemp(Queue[0]);
131   Вызывает Queue.RemoveAt(0, EAllowShrinking::No)
132   Операция — ++ActiveCount
134   Вызывает ActiveRequesters.Add(Pending.IngestId, Pending.StopRequester)
136   Объявляет — const int32 LaunchedIngestId = Pending.IngestId;
138   Объявляет — UE::Tasks::FTask Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Pending = MoveTemp(Pending)]() mutable { const FStopToken Token = Pending.StopRequester->CreateToken(); FText ErrorMessage; const ECaptureManagerIngestType IngestType = Pending.IngestType; TStrongObjectPtr<UFootageCaptureData> FootageCaptureData(Pending.SyncIngestFn(ErrorMessage, Pending.IngestId, Token)); if (FootageCaptureData) { UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingest complete (IngestId=%d, %s): Success"), Pending.IngestId, *UEnum::GetValueAsString(IngestType)); } else { UE_LOG(LogCaptureManagerIngest, Error, TEXT("Ingest failed (IngestId=%d, %s): %s"), Pending.IngestId, *UEnum::GetValueAsString(IngestType), *ErrorMessage.ToString()); } // Dispatch the callback via the core ticker rather than // CallOnGameThread (task graph). The ticker fires during // FEngineLoop::Tick before world tick / task graph processing, // so the Blueprint handler runs in a clean game-thread context // where synchronous waits (e.g. Interchange ImportSync for DNA // import) can pump the task queue without re-entrancy deadlock. FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [FootageCaptureData = MoveTemp(FootageCaptureData), OnSuccess = MoveTemp(Pending.OnSuccess), OnFailure = MoveTemp(Pending.OnFailure), ErrorMessage = MoveTemp(ErrorMessage), IngestId = Pending.IngestId, IngestType](float) { check(IsInGameThread()); if (FootageCaptureData) { OnSuccess.ExecuteIfBound(IngestId, IngestType, FootageCaptureData.Get()); } else { OnFailure.ExecuteIfBound(IngestId, IngestType, ErrorMessage); } return false; } ) ); FScopeLock ScopeLock(&Lock); ActiveRequesters.Remove(Pending.IngestId); ActiveTasks.Remove(Pending.IngestId); --ActiveCount; TryLaunchNext(); }, UE::Tasks::ETaskPriority::BackgroundNormal );
198   Вызывает ActiveTasks.Add(LaunchedIngestId, MoveTemp(Task))
```

<a id="sym-858831"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext::__anonc934924e0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 140 · function

```
UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext::__anonc934924e0302()
```

Лямбда AST · строки 140–194

```
139 Захват лямбды — [this, Pending = MoveTemp(Pending)]
141 Объявляет — const FStopToken Token = Pending.StopRequester->CreateToken();
143 Объявляет — FText ErrorMessage;
144 Объявляет — const ECaptureManagerIngestType IngestType = Pending.IngestType;
145 Объявляет — TStrongObjectPtr<UFootageCaptureData> FootageCaptureData(Pending.SyncIngestFn(ErrorMessage, Pending.IngestId, Token));
147 Если (FootageCaptureData)
149   Вызывает UE_LOG(LogCaptureManagerIngest, Display, TEXT("Ingest complete (IngestId=%d, %s): Success"), Pending.IngestId, *UEnum::GetValueAsString(IngestType))
152 Иначе
154   Вызывает UE_LOG(LogCaptureManagerIngest, Error, TEXT("Ingest failed (IngestId=%d, %s): %s"), Pending.IngestId, *UEnum::GetValueAsString(IngestType), *ErrorMessage.ToString())
164 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [FootageCaptureData = MoveTemp(FootageCaptureData), OnSuccess = MoveTemp(Pending.OnSuccess), OnFailure = MoveTemp(Pending.OnFailure), ErrorMessage = MoveTemp(ErrorMessage), IngestId = Pending.IngestId, IngestType](float) { check(IsInGameThread()); if (FootageCaptureData) { OnSuccess.ExecuteIfBound(IngestId, IngestType, FootageCaptureData.Get()); } else { OnFailure.ExecuteIfBound(IngestId, IngestType, ErrorMessage); } return false; } ) )
189 Объявляет — FScopeLock ScopeLock(&Lock);
190 Вызывает ActiveRequesters.Remove(Pending.IngestId)
191 Вызывает ActiveTasks.Remove(Pending.IngestId)
192 Операция — --ActiveCount
193 Вызывает TryLaunchNext()
```

<a id="sym-858832"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext::__anonc934924e0302::__anonc934924e0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.cpp, строка 172 · function

```
UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext::__anonc934924e0302::__anonc934924e0402(float)
```

Лямбда AST · строки 172–185

```
166 Захват лямбды — [FootageCaptureData = MoveTemp(FootageCaptureData), OnSuccess = MoveTemp(Pending.OnSuccess), OnFailure = MoveTemp(Pending.OnFailure), ErrorMessage = MoveTemp(ErrorMessage), IngestId = Pending.IngestId, IngestType]
173 Вызывает check(IsInGameThread())
175 Если (FootageCaptureData)
177   Вызывает OnSuccess.ExecuteIfBound(IngestId, IngestType, FootageCaptureData.Get())
179 Иначе
181   Вызывает OnFailure.ExecuteIfBound(IngestId, IngestType, ErrorMessage)
184 Возвращает false
```

<a id="sym-858833"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::Shutdown

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.h, строка 33 · prototype

```
void UE::CaptureManager::FCaptureManagerIngestDispatcher::Shutdown()
```

[Разбор связанной реализации](symbols-0859.md#sym-858825)

Комментарий исходника

```
Drain active tasks and reject future work. Signals all running ingests
to stop via their FStopToken, discards queued items, then blocks until
every in-flight task has completed. Called from ShutdownModule on the
game thread.
```

<a id="sym-858834"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::Enqueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.h, строка 35 · prototype

```
int32 UE::CaptureManager::FCaptureManagerIngestDispatcher::Enqueue(ECaptureManagerIngestType IngestType,TFunction<UFootageCaptureData * (FText &,int32,const FStopToken &)> SyncIngestFn,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858826)

<a id="sym-858835"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.h, строка 52 · prototype

```
bool UE::CaptureManager::FCaptureManagerIngestDispatcher::CancelIngest(int32 InIngestId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858827)

Комментарий исходника

```
Cancel a queued or running ingest.

Queued ingests are removed from the queue and their OnFailure delegate is
fired on the game thread with a "canceled" message. Running ingests are
signaled via FStopToken - conversion nodes will bail at their next check.

@return true if the IngestId was found (queued or running), false if it
        was already completed, already canceled, or never existed.
```

<a id="sym-858836"></a>

## UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestDispatcher.h, строка 66 · prototype

```
void UE::CaptureManager::FCaptureManagerIngestDispatcher::TryLaunchNext()
```

[Разбор связанной реализации](symbols-0859.md#sym-858830)

Комментарий исходника

```
Must be called under Lock.
```

<a id="sym-858837"></a>

## UE::CaptureManager::Ingest::Private::ToFormatExtension

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 28 · function

```
FStringView UE::CaptureManager::Ingest::Private::ToFormatExtension(ECaptureManagerImageFormat InFormat)
```

AST · строки 28–36

```
30 Выбор ветви — switch (InFormat)
32   Ветка ECaptureManagerImageFormat::Jpg
32     Возвращает TEXTVIEW("jpg")
33   Ветка ECaptureManagerImageFormat::Png
34   Ветка default
34     Возвращает TEXTVIEW("png")
```

<a id="sym-858838"></a>

## UE::CaptureManager::Ingest::Private::ToFormatExtension

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 38 · function

```
FStringView UE::CaptureManager::Ingest::Private::ToFormatExtension(ECaptureManagerAudioFormat InFormat)
```

AST · строки 38–45

```
40 Выбор ветви — switch (InFormat)
42   Ветка ECaptureManagerAudioFormat::Wav
43   Ветка default
43     Возвращает TEXTVIEW("wav")
```

<a id="sym-858839"></a>

## ResolveEncoderCommandPattern

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 52 · function

```
FString ResolveEncoderCommandPattern(const FString & InCustomArgs,FStringView InDefaultArgs,FStringView InTokenNamespace)
```

AST · строки 52–81

```
57 Объявляет — FString CommandPattern = InCustomArgs.IsEmpty() ? FString(InDefaultArgs) : InCustomArgs;
61 Объявляет — FNamingTokenFilterArgs FilterArgs;
62 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(FString(InTokenNamespace))
63 Записывает в FilterArgs.bNativeOnly значение true
67 Вызывает UE::CaptureManager::CallOnGameThread( [&CommandPattern, &FilterArgs]() { if (GEngine) { if (UNamingTokensEngineSubsystem* Sub = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()) { CommandPattern = Sub->EvaluateTokenString(CommandPattern, FilterArgs).EvaluatedText.ToString(); } } } )
80 Возвращает CommandPattern
```

<a id="sym-858840"></a>

## ResolveEncoderCommandPattern::__anonef6cd7fc0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 69 · function

```
ResolveEncoderCommandPattern::__anonef6cd7fc0102()
```

Лямбда AST · строки 69–77

```
68 Захват лямбды — [&CommandPattern, &FilterArgs]
70 Если (GEngine)
72   Если (UNamingTokensEngineSubsystem* Sub = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>())
74     Записывает в CommandPattern значение Sub->EvaluateTokenString(CommandPattern, FilterArgs).EvaluatedText.ToString()
```

<a id="sym-858841"></a>

## UE::CaptureManager::IngestFromMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 86 · function

```
UFootageCaptureData * UE::CaptureManager::IngestFromMetadata(const FTakeMetadata & InMetadata,const FString & InTakeOriginDirectory,const FCaptureManagerConversionParams & InParams,const FIngestPipelineOptions & InOptions,FText & OutErrorMessage,TOptional<FStopToken> InStopToken)
```

AST с фрагментами · строки 86–292

```
95 Объявляет — UFootageCaptureData* FootageCaptureData = nullptr;
97 Объявляет — const FString& TakeConversionDirectory = InOptions.WorkingDirectory;
99 Если (IFileManager::Get().DirectoryExists(*TakeConversionDirectory))
101   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("DirectoryAlreadyExists", "Output directory already exists: {0}"), FText::FromString(TakeConversionDirectory) )
105   Возвращает FootageCaptureData
108 Если (!IFileManager::Get().MakeDirectory(*TakeConversionDirectory, true))
110   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("FailedToCreateDirectory", "Failed to create output directory: {0}"), FText::FromString(TakeConversionDirectory) )
114   Возвращает FootageCaptureData
119 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT { if (!FootageCaptureData) {
123 Объявляет — constexpr bool bRequireExists = false;
124 Объявляет — constexpr bool bRecursive = true;
125 Вызывает IFileManager::Get().DeleteDirectory(*TakeConversionDirectory, bRequireExists, bRecursive)
```

<a id="sym-858842"></a>

## UE::CaptureManager::IngestFromMetadata::__anonef6cd7fc0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 200 · function

```
UE::CaptureManager::IngestFromMetadata::__anonef6cd7fc0202(const double)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Пустое тело функции.
```

<a id="sym-858843"></a>

## UE::CaptureManager::IngestFromMetadata::__anonef6cd7fc0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 225 · function

```
UE::CaptureManager::IngestFromMetadata::__anonef6cd7fc0302()
```

Лямбда AST · строки 225–283

```
224 Захват лямбды — [&FootageCaptureData, &IngestCaptureDataParseResult, &ConverterParams, bAutoSaveAssets, &OutErrorMessage]
226 Вызывает check(IsInGameThread())
228 Объявляет — FIngestCaptureData IngestCaptureData = IngestCaptureDataParseResult.StealValue();
229 Объявляет — FAssetNamingStrategy AssetNamingStrategy(IngestCaptureData);
231 Вызывает IngestCaptureData.MakePathsAbsolute(ConverterParams.TakeOutputDirectory)
232 Объявляет — FCreateAssetsData CreateAssetsData = BuildAssetData(IngestCaptureData, AssetNamingStrategy);
234 Если (!CreateAssetsData.PackagePath.IsEmpty())
236   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
237   Объявляет — TArray<FAssetData> ExistingAssets;
238   Вызывает AssetRegistry.GetAssetsByPath(*CreateAssetsData.PackagePath, ExistingAssets)
240   Если (!ExistingAssets.IsEmpty())
242     Записывает в OutErrorMessage значение FText::Format( LOCTEXT("AssetsAlreadyExist", "Assets already exist at '{0}'."), FText::FromString(CreateAssetsData.PackagePath) )
246     Завершает вызов без значения
251 Объявляет — TArray<FCreateAssetsData> DataObjects;
252 Вызывает DataObjects.Add(CreateAssetsData)
254 Объявляет — TOptional<FText> AssetCreationErrorMessage;
255 Объявляет — FIngestAssetCreator::FPerTakeCallback Callback = FIngestAssetCreator::FPerTakeCallback( FIngestAssetCreator::FPerTakeCallback::Type::CreateLambda([&AssetCreationErrorMessage](TPair<int32, FIngestAssetCreator::FAssetCreationResult> InResult) { if (InResult.Value.HasError()) { FAssetCreationError Error = InResult.Value.StealError(); if (Error.GetError() != EAssetCreationError::Warning) { AssetCreationErrorMessage = Error.GetMessage(); } } }), EDelegateExecutionThread::InternalThread);
268 Объявляет — FIngestAssetCreator IngestAssetCreator;
269 Объявляет — TArray<FCaptureDataAssetInfo> CaptureDataAssetInfos = IngestAssetCreator.CreateAssets_GameThread(DataObjects, MoveTemp(Callback));
271 Если (CaptureDataAssetInfos.IsEmpty())
273   Записывает в OutErrorMessage значение AssetCreationErrorMessage.Get( LOCTEXT("AssetCreationFailed", "Failed to create capture data asset"))
275   Завершает вызов без значения
279 Объявляет — const FString AssetPath = CreateAssetsData.PackagePath;
280 Объявляет — FCaptureDataTakeInfo TakeInfo = BuildTakeInfo(CreateAssetsData, IngestCaptureData);
281 Записывает в FootageCaptureData значение CreateFootageCaptureDataAsset_GameThread(AssetPath, CaptureDataAssetInfos[0], TakeInfo, bAutoSaveAssets)
```

<a id="sym-858844"></a>

## UE::CaptureManager::IngestFromMetadata::__anonef6cd7fc0302::__anonef6cd7fc0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.cpp, строка 257 · function

```
UE::CaptureManager::IngestFromMetadata::__anonef6cd7fc0302::__anonef6cd7fc0402(TPair<int32, FIngestAssetCreator::FAssetCreationResult> InResult)
```

Лямбда AST · строки 257–266

```
256 Захват лямбды — [&AssetCreationErrorMessage]
258 Если (InResult.Value.HasError())
260   Объявляет — FAssetCreationError Error = InResult.Value.StealError();
261   Если (Error.GetError() != EAssetCreationError::Warning)
263     Записывает в AssetCreationErrorMessage значение Error.GetMessage()
```

<a id="sym-858845"></a>

## UE::CaptureManager::IngestFromMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestFromMetadata.h, строка 43 · prototype

```
UFootageCaptureData * UE::CaptureManager::IngestFromMetadata(const FTakeMetadata & InMetadata,const FString & InTakeOriginDirectory,const FCaptureManagerConversionParams & InParams,const FIngestPipelineOptions & InOptions,FText & OutErrorMessage,TOptional<FStopToken> InStopToken={} )
```

[Разбор связанной реализации](symbols-0859.md#sym-858841)

Комментарий исходника

```
Shared ingest pipeline: working directory creation, conversion, intermediate-file parsing,
and game-thread asset creation. Called by every per-device Blueprint ingest function after
metadata extraction.

@param InMetadata             Extracted take metadata (device-agnostic).
@param InTakeOriginDirectory  Absolute path to the directory that contains the source media files.
@param InParams               Conversion output format options.
@param InOptions              Pipeline configuration sourced from editor settings by the caller.
@param OutErrorMessage        Populated on failure.
@return                       The created asset, or nullptr on failure.
```

<a id="sym-858846"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerIngestLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCaptureManagerIngest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-858847"></a>

## UE::CaptureManager::RunIngestAsync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerRunIngestAsync.cpp, строка 12 · function

```
int32 UE::CaptureManager::RunIngestAsync(ECaptureManagerIngestType IngestType,TFunction<UFootageCaptureData * (FText &,int32,const FStopToken &)> SyncIngestFn,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

AST · строки 12–26

```
19 Объявляет — FCaptureManagerIngestBlueprintModule& Module = FModuleManager::GetModuleChecked<FCaptureManagerIngestBlueprintModule>("CaptureManagerIngestBlueprint");
20 Возвращает Module.GetDispatcher().Enqueue( IngestType, MoveTemp(SyncIngestFn), MoveTemp(OnSuccess), MoveTemp(OnFailure) )
```

<a id="sym-858848"></a>

## UE::CaptureManager::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerRunIngestAsync.cpp, строка 28 · function

```
bool UE::CaptureManager::CancelIngest(int32 InIngestId)
```

AST · строки 28–32

```
30 Объявляет — FCaptureManagerIngestBlueprintModule& Module = FModuleManager::GetModuleChecked<FCaptureManagerIngestBlueprintModule>("CaptureManagerIngestBlueprint");
31 Возвращает Module.GetDispatcher().CancelIngest(InIngestId)
```

<a id="sym-858849"></a>

## UE::CaptureManager::RunIngestAsync

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerRunIngestAsync.h, строка 19 · prototype

```
int32 UE::CaptureManager::RunIngestAsync(ECaptureManagerIngestType IngestType,TFunction<UFootageCaptureData * (FText &,int32,const FStopToken &)> SyncIngestFn,FCaptureManagerIngestSuccess OnSuccess,FCaptureManagerIngestFailed OnFailure)
```

[Разбор связанной реализации](symbols-0859.md#sym-858847)

Комментарий исходника

```
Generic async wrapper for all per-device Blueprint ingest functions.
Enqueues SyncIngestFn via the ingest dispatcher and marshals the result back to the
game thread, firing OnSuccess or OnFailure accordingly.
```

<a id="sym-858850"></a>

## UE::CaptureManager::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/Private/CaptureManagerRunIngestAsync.h, строка 30 · prototype

```
bool UE::CaptureManager::CancelIngest(int32 InIngestId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858848)

Комментарий исходника

```
Cancel a queued or running ingest by its ID.
@return true if the IngestId was found and cancellation was initiated.
```

<a id="sym-858851"></a>

## UE::CaptureManager::Private::GetTokenSubsystem

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 26 · function

```
UNamingTokensEngineSubsystem * UE::CaptureManager::Private::GetTokenSubsystem()
```

AST · строки 26–29

```
28 Возвращает GEngine ? GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>() : nullptr
```

<a id="sym-858852"></a>

## UE::CaptureManager::Private::MakeBaseTokenArgs

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 31 · function

```
FNamingTokenFilterArgs UE::CaptureManager::Private::MakeBaseTokenArgs(const UCaptureManagerEditorSettings * InSettings)
```

AST · строки 31–39

```
33 Объявляет — FNamingTokenFilterArgs Args;
34 Если (const UCaptureManagerIngestNamingTokens* Tokens = InSettings->GetGeneralNamingTokens())
36   Вызывает Args.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
38 Возвращает Args
```

<a id="sym-858853"></a>

## UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 45 · function

```
UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy(const FIngestCaptureData & InIngestCaptureData)
```

AST · строки 45–48

```
45 Инициализирует — : FAssetNamingStrategy(InIngestCaptureData, TEXT(""), TEXT(""))
47 Пустое тело функции.
```

<a id="sym-858854"></a>

## UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 50 · function

```
UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy(const FIngestCaptureData & InIngestCaptureData,FString InImportID,FString InDeviceName)
```

AST · строки 50–64

```
52 Вызывает check(IsInGameThread())
54 Если (const UCaptureManagerEditorSettings* Settings = GetDefault<UCaptureManagerEditorSettings>())
56   Если (const UCaptureManagerIngestNamingTokens* Tokens = Settings->GetGeneralNamingTokens())
58     Вызывает ImportNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::IdKey)).Name, InImportID)
59     Вызывает ImportNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::DeviceKey)).Name, InDeviceName)
60     Вызывает ImportNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::SlateKey)).Name, InIngestCaptureData.Slate)
61     Вызывает ImportNamedArgs.Add(Tokens->GetToken(FString(GeneralTokens::TakeKey)).Name, FString::FromInt(InIngestCaptureData.TakeNumber))
```

<a id="sym-858855"></a>

## UE::CaptureManager::FAssetNamingStrategy::ResolveTemplate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 66 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::ResolveTemplate(const FString & InTemplate,const FNamingTokenFilterArgs & InTokenArgs,TConstArrayView<const FStringFormatNamedArguments * > InFormatArgSets,FSanitizeFunc InSanitize) const
```

AST · строки 66–91

```
72 Вызывает check(IsInGameThread())
74 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = Private::GetTokenSubsystem();
75 Если (!NamingTokensSubsystem)
77   Возвращает {}
80 Объявляет — FString Result = InTemplate;
81 Перебор — for (const FStringFormatNamedArguments* ArgSet : InFormatArgSets)
83   Записывает в Result значение FString::Format(*Result, *ArgSet)
86 Объявляет — FNamingTokenResultData TokenResult = NamingTokensSubsystem->EvaluateTokenString(Result, InTokenArgs);
87 Записывает в Result значение TokenResult.EvaluatedText.ToString()
88 Вызывает InSanitize(Result, TEXT('_'))
90 Возвращает Result
```

<a id="sym-858856"></a>

## UE::CaptureManager::FAssetNamingStrategy::BuildVideoNamedArgs

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 93 · function

```
FStringFormatNamedArguments UE::CaptureManager::FAssetNamingStrategy::BuildVideoNamedArgs(const UCaptureManagerEditorSettings * InSettings,const FIngestCaptureData::FVideo & InVideo,const FFrameRate & InFrameRate)
```

AST · строки 93–105

```
98 Объявляет — FStringFormatNamedArguments Args;
99 Если (const UCaptureManagerVideoNamingTokens* Tokens = InSettings->GetVideoNamingTokens())
101   Вызывает Args.Add(Tokens->GetToken(FString(VideoTokens::NameKey)).Name, InVideo.Name)
102   Вызывает Args.Add(Tokens->GetToken(FString(VideoTokens::FrameRateKey)).Name, FString::Printf(TEXT("%.2f"), InFrameRate.AsDecimal()))
104 Возвращает Args
```

<a id="sym-858857"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetImportFolder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 107 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetImportFolder() const
```

AST · строки 107–119

```
109 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
110 Если (!Settings)
112   Возвращает {}
115 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
117 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &ImportNamedArgs };
118 Возвращает ResolveTemplate(Settings->GetVerifiedImportDirectory(), TokenArgs, ArgSets, &SanitizePackagePath)
```

<a id="sym-858858"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetCaptureDataAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 121 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetCaptureDataAssetName() const
```

AST · строки 121–133

```
123 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
124 Если (!Settings)
126   Возвращает {}
129 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
131 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &ImportNamedArgs };
132 Возвращает ResolveTemplate(Settings->CaptureDataAssetName, TokenArgs, ArgSets, &SanitizeAssetName)
```

<a id="sym-858859"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetImageSequenceAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 135 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetImageSequenceAssetName(const FIngestCaptureData::FVideo & InVideo,const FFrameRate & InFrameRate) const
```

AST · строки 135–153

```
137 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
138 Если (!Settings)
140   Возвращает {}
143 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
144 Если (const TObjectPtr<const UCaptureManagerVideoNamingTokens> Tokens = Settings->GetVideoNamingTokens())
146   Вызывает TokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
149 Объявляет — FStringFormatNamedArguments VideoArgs = BuildVideoNamedArgs(Settings, InVideo, InFrameRate);
151 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &VideoArgs, &ImportNamedArgs };
152 Возвращает ResolveTemplate(Settings->ImageSequenceAssetName, TokenArgs, ArgSets, &SanitizeAssetName)
```

<a id="sym-858860"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetDepthSequenceAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 155 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetDepthSequenceAssetName(const FIngestCaptureData::FVideo & InVideo,const FFrameRate & InFrameRate) const
```

AST · строки 155–173

```
157 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
158 Если (!Settings)
160   Возвращает {}
163 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
164 Если (const TObjectPtr<const UCaptureManagerVideoNamingTokens> Tokens = Settings->GetVideoNamingTokens())
166   Вызывает TokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
169 Объявляет — FStringFormatNamedArguments DepthArgs = BuildVideoNamedArgs(Settings, InVideo, InFrameRate);
171 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &DepthArgs, &ImportNamedArgs };
172 Возвращает ResolveTemplate(Settings->DepthSequenceAssetName, TokenArgs, ArgSets, &SanitizeAssetName)
```

<a id="sym-858861"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetAudioAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 175 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetAudioAssetName(const FIngestCaptureData::FAudio & InAudio) const
```

AST · строки 175–193

```
177 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
178 Если (!Settings)
180   Возвращает {}
183 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
184 Объявляет — FStringFormatNamedArguments AudioArgs;
185 Если (const UCaptureManagerAudioNamingTokens* Tokens = Settings->GetAudioNamingTokens())
187   Вызывает TokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
188   Вызывает AudioArgs.Add(Tokens->GetToken(FString(AudioTokens::NameKey)).Name, InAudio.Name)
191 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &AudioArgs, &ImportNamedArgs };
192 Возвращает ResolveTemplate(Settings->SoundwaveAssetName, TokenArgs, ArgSets, &SanitizeAssetName)
```

<a id="sym-858862"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetCalibrationAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 195 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetCalibrationAssetName(const FIngestCaptureData::FCalibration & InCalibration) const
```

AST · строки 195–213

```
197 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
198 Если (!Settings)
200   Возвращает {}
203 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
204 Объявляет — FStringFormatNamedArguments CalibArgs;
205 Если (const UCaptureManagerCalibrationNamingTokens* Tokens = Settings->GetCalibrationNamingTokens())
207   Вызывает TokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
208   Вызывает CalibArgs.Add(Tokens->GetToken(FString(CalibTokens::NameKey)).Name, InCalibration.Name)
211 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &CalibArgs, &ImportNamedArgs };
212 Возвращает ResolveTemplate(Settings->CalibrationAssetName, TokenArgs, ArgSets, &SanitizeAssetName)
```

<a id="sym-858863"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetLensFileAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 215 · function

```
FString UE::CaptureManager::FAssetNamingStrategy::GetLensFileAssetName(const FIngestCaptureData::FCalibration & InCalibration,const FCameraCalibration & InCameraCalibration) const
```

AST · строки 215–239

```
217 Объявляет — UCaptureManagerEditorSettings* Settings = GetMutableDefault<UCaptureManagerEditorSettings>();
218 Если (!Settings)
220   Возвращает {}
223 Объявляет — FNamingTokenFilterArgs TokenArgs = Private::MakeBaseTokenArgs(Settings);
224 Объявляет — FStringFormatNamedArguments CalibArgs;
225 Если (const UCaptureManagerCalibrationNamingTokens* CalibNamingTokens = Settings->GetCalibrationNamingTokens())
227   Вызывает TokenArgs.AdditionalNamespacesToInclude.Add(CalibNamingTokens->GetNamespace())
228   Вызывает CalibArgs.Add(CalibNamingTokens->GetToken(FString(CalibTokens::NameKey)).Name, InCalibration.Name)
231 Объявляет — FStringFormatNamedArguments LensFileArgs;
232 Если (const UCaptureManagerLensFileNamingTokens* LensTokens = Settings->GetLensFileNamingTokens())
234   Вызывает LensFileArgs.Add(LensTokens->GetToken(FString(LensFileTokens::CameraNameKey)).Name, InCameraCalibration.CameraId)
237 Объявляет — const FStringFormatNamedArguments* ArgSets[] = { &LensFileArgs, &CalibArgs, &ImportNamedArgs };
238 Возвращает ResolveTemplate(Settings->LensFileAssetName, TokenArgs, ArgSets, &SanitizeAssetName)
```

<a id="sym-858864"></a>

## UE::CaptureManager::BuildAssetData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 241 · function

```
FCreateAssetsData UE::CaptureManager::BuildAssetData(const FIngestCaptureData & InIngestCaptureData,const FAssetNamingStrategy & InNamingStrategy)
```

AST · строки 241–326

```
243 Вызывает check(IsInGameThread())
245 Объявляет — FCreateAssetsData CreateAssetData;
247 Записывает в CreateAssetData.PackagePath значение InNamingStrategy.GetImportFolder()
248 Записывает в CreateAssetData.CaptureDataAssetName значение InNamingStrategy.GetCaptureDataAssetName()
250 Перебор — for (const FIngestCaptureData::FVideo& Video : InIngestCaptureData.Video)
252   Объявляет — const FFrameRate FrameRate = Video.FrameRate.IsSet() ? ParseFrameRate(Video.FrameRate.GetValue()) : FFrameRate();
254   Объявляет — FCreateAssetsData::FImageSequenceData ImageSequenceData;
255   Записывает в ImageSequenceData.AssetName значение InNamingStrategy.GetImageSequenceAssetName(Video, FrameRate)
256   Записывает в ImageSequenceData.FrameRate значение FrameRate
257   Записывает в ImageSequenceData.Name значение Video.Name
258   Записывает в ImageSequenceData.SequenceDirectory значение Video.Path
259   Записывает в ImageSequenceData.bTimecodePresent значение Video.TimecodeStart.IsSet()
260   Записывает в ImageSequenceData.Timecode значение Video.TimecodeStart.IsSet() ? ParseTimecode(Video.TimecodeStart.GetValue()) : FTimecode()
261   Записывает в ImageSequenceData.TimecodeRate значение ImageSequenceData.FrameRate
263   Вызывает CreateAssetData.ImageSequences.Add(ImageSequenceData)
266 Перебор — for (const FIngestCaptureData::FVideo& Depth : InIngestCaptureData.Depth)
268   Объявляет — const FFrameRate FrameRate = Depth.FrameRate.IsSet() ? ParseFrameRate(Depth.FrameRate.GetValue()) : FFrameRate();
270   Объявляет — FCreateAssetsData::FImageSequenceData DepthSequenceData;
271   Записывает в DepthSequenceData.AssetName значение InNamingStrategy.GetDepthSequenceAssetName(Depth, FrameRate)
272   Записывает в DepthSequenceData.FrameRate значение FrameRate
273   Записывает в DepthSequenceData.Name значение Depth.Name
274   Записывает в DepthSequenceData.SequenceDirectory значение Depth.Path
275   Записывает в DepthSequenceData.bTimecodePresent значение Depth.TimecodeStart.IsSet()
276   Записывает в DepthSequenceData.Timecode значение Depth.TimecodeStart.IsSet() ? ParseTimecode(Depth.TimecodeStart.GetValue()) : FTimecode()
277   Записывает в DepthSequenceData.TimecodeRate значение DepthSequenceData.FrameRate
278   Вызывает CreateAssetData.DepthSequences.Add(DepthSequenceData)
281 Перебор — for (const FIngestCaptureData::FAudio& Audio : InIngestCaptureData.Audio)
283   Объявляет — FCreateAssetsData::FAudioData AudioData;
284   Записывает в AudioData.AssetName значение InNamingStrategy.GetAudioAssetName(Audio)
285   Записывает в AudioData.Name значение Audio.Name
286   Записывает в AudioData.WAVFile значение Audio.Path
287   Записывает в AudioData.bTimecodePresent значение Audio.TimecodeStart.IsSet()
288   Записывает в AudioData.Timecode значение Audio.TimecodeStart.IsSet() ? ParseTimecode(Audio.TimecodeStart.GetValue()) : FTimecode()
289   Записывает в AudioData.TimecodeRate значение Audio.TimecodeRate.IsSet() ? ParseFrameRate(Audio.TimecodeRate.GetValue()) : FFrameRate()
291   Вызывает CreateAssetData.AudioClips.Add(AudioData)
294 Перебор — for (const FIngestCaptureData::FCalibration& Calibration : InIngestCaptureData.Calibration)
296   Объявляет — FCreateAssetsData::FCalibrationData CalibrationData;
297   Записывает в CalibrationData.AssetName значение InNamingStrategy.GetCalibrationAssetName(Calibration)
299   Объявляет — FUnrealCalibrationParser::FParseResult Result = FUnrealCalibrationParser::Parse(Calibration.Path);
301   Если (Result.HasValue())
303     Записывает в CalibrationData.CameraCalibrations значение Result.StealValue()
305     Перебор — for (const FCameraCalibration& CamCalib : CalibrationData.CameraCalibrations)
307       Вызывает CalibrationData.LensFileAssetNames.Add(CamCalib.CameraId, InNamingStrategy.GetLensFileAssetName(Calibration, CamCalib))
311   Вызывает CreateAssetData.Calibrations.Add(MoveTemp(CalibrationData))
314 Если (!InIngestCaptureData.Video.IsEmpty())
316   Объявляет — TArray<FFrameNumber> DroppedFrameNumbers;
317   Вызывает DroppedFrameNumbers.Reserve(InIngestCaptureData.Video[0].DroppedFrames.Num())
318   Перебор — for (const uint32 DroppedFrameIndex : InIngestCaptureData.Video[0].DroppedFrames)
320     Вызывает DroppedFrameNumbers.Add(FFrameNumber(static_cast<int32>(DroppedFrameIndex)))
322   Записывает в CreateAssetData.CaptureExcludedFrames значение PackIntoFrameRanges(MoveTemp(DroppedFrameNumbers))
325 Возвращает CreateAssetData
```

<a id="sym-858865"></a>

## UE::CaptureManager::BuildTakeInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 328 · function

```
FCaptureDataTakeInfo UE::CaptureManager::BuildTakeInfo(const FCreateAssetsData & InAssetsData,const FIngestCaptureData & InIngestCaptureData)
```

AST · строки 328–345

```
330 Объявляет — FCaptureDataTakeInfo TakeInfo;
331 Записывает в TakeInfo.Name значение InAssetsData.CaptureDataAssetName
332 Записывает в TakeInfo.DeviceModel значение InIngestCaptureData.DeviceModel
334 Если (!InIngestCaptureData.Video.IsEmpty())
336   Объявляет — const FIngestCaptureData::FVideo& FirstVideo = InIngestCaptureData.Video[0];
338   Если (FirstVideo.FrameRate.IsSet())
340     Записывает в TakeInfo.FrameRate значение FirstVideo.FrameRate.GetValue()
344 Возвращает TakeInfo
```

<a id="sym-858866"></a>

## UE::CaptureManager::CreateFootageCaptureDataAsset_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.cpp, строка 347 · function

```
UFootageCaptureData * UE::CaptureManager::CreateFootageCaptureDataAsset_GameThread(const FString & InAssetPath,const FCaptureDataAssetInfo & InResult,const FCaptureDataTakeInfo & InTakeInfo,bool bShouldSave)
```

AST · строки 347–417

```
349 Вызывает check(IsInGameThread())
351 Объявляет — FString CaptureDataName = InTakeInfo.Name;
352 Вызывает CaptureDataName.TrimStartAndEndInline()
353 Вызывает CaptureDataName.ReplaceCharInline(' ', '_')
355 Если (FIngestAssetCreator::GetAssetIfExists<UFootageCaptureData>(InAssetPath, CaptureDataName))
357   Возвращает nullptr
360 Объявляет — UFootageCaptureData* CaptureData = FIngestAssetCreator::CreateAsset<UFootageCaptureData>(InAssetPath, CaptureDataName);
361 Если (CaptureData)
363   Вызывает CaptureData->ImageSequences.Reset()
364   Вызывает CaptureData->DepthSequences.Reset()
365   Вызывает CaptureData->CameraCalibrations.Reset()
366   Вызывает CaptureData->AudioTracks.Reset()
368   Перебор — for (const FCaptureDataAssetInfo::FImageSequence& ImageSequence : InResult.ImageSequences)
370     Вызывает CaptureData->ImageSequences.Add(ImageSequence.Asset)
373   Перебор — for (const FCaptureDataAssetInfo::FImageSequence& DepthSequence : InResult.DepthSequences)
375     Вызывает CaptureData->DepthSequences.Add(DepthSequence.Asset)
378   Перебор — for (const FCaptureDataAssetInfo::FAudio& Audio : InResult.Audios)
380     Вызывает CaptureData->AudioTracks.Add(Audio.Asset)
383   Перебор — for (const FCaptureDataAssetInfo::FCalibration& Calibration : InResult.Calibrations)
385     Вызывает CaptureData->CameraCalibrations.Add(Calibration.Asset)
388   Записывает в CaptureData->Metadata.FrameRate значение InTakeInfo.FrameRate
389   Записывает в CaptureData->Metadata.DeviceModelName значение InTakeInfo.DeviceModel
390   Вызывает CaptureData->Metadata.SetDeviceClass(InTakeInfo.DeviceModel)
391   Записывает в CaptureData->CaptureExcludedFrames значение InResult.CaptureExcludedFrames
393   Если (bShouldSave)
395     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
397     Объявляет — TArray<FAssetData> AssetsData;
398     Вызывает AssetRegistry.GetAssetsByPath(FName{ *InAssetPath }, AssetsData, true, false)
400     Объявляет — TArray<UPackage*> Packages;
401     Перебор — for (const FAssetData& AssetData : AssetsData)
403       Если (UObject* Asset = AssetData.GetAsset())
405         Вызывает Packages.AddUnique(Asset->GetPackage())
409     Если (!Packages.IsEmpty())
411       Вызывает UEditorLoadingAndSavingUtils::SavePackages(Packages, true)
416 Возвращает CaptureData
```

<a id="sym-858867"></a>

## UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 29 · prototype

```
UE_API UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy(const FIngestCaptureData & InIngestCaptureData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858853)

<a id="sym-858868"></a>

## UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 30 · prototype

```
UE_API UE::CaptureManager::FAssetNamingStrategy::FAssetNamingStrategy(const FIngestCaptureData & InIngestCaptureData,FString InImportID,FString InDeviceName)
```

[Разбор связанной реализации](symbols-0859.md#sym-858854)

<a id="sym-858869"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetImportFolder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 32 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetImportFolder() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858857)

<a id="sym-858870"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetCaptureDataAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 33 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetCaptureDataAssetName() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858858)

<a id="sym-858871"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetImageSequenceAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 34 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetImageSequenceAssetName(const FIngestCaptureData::FVideo & InVideo,const FFrameRate & InFrameRate) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858859)

<a id="sym-858872"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetDepthSequenceAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 35 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetDepthSequenceAssetName(const FIngestCaptureData::FVideo & InVideo,const FFrameRate & InFrameRate) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858860)

<a id="sym-858873"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetAudioAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 36 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetAudioAssetName(const FIngestCaptureData::FAudio & InAudio) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858861)

<a id="sym-858874"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetCalibrationAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 37 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetCalibrationAssetName(const FIngestCaptureData::FCalibration & InCalibration) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858862)

<a id="sym-858875"></a>

## UE::CaptureManager::FAssetNamingStrategy::GetLensFileAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 38 · prototype

```
UE_API FString UE::CaptureManager::FAssetNamingStrategy::GetLensFileAssetName(const FIngestCaptureData::FCalibration & InCalibration,const FCameraCalibration & InCameraCalibration) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858863)

<a id="sym-858876"></a>

## UE::CaptureManager::FAssetNamingStrategy::ResolveTemplate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 43 · prototype

```
FString UE::CaptureManager::FAssetNamingStrategy::ResolveTemplate(const FString & InTemplate,const FNamingTokenFilterArgs & InTokenArgs,TConstArrayView<const FStringFormatNamedArguments * > InFormatArgSets,FSanitizeFunc InSanitize) const
```

[Разбор связанной реализации](symbols-0859.md#sym-858855)

<a id="sym-858877"></a>

## UE::CaptureManager::FAssetNamingStrategy::BuildVideoNamedArgs

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 49 · prototype

```
FStringFormatNamedArguments UE::CaptureManager::FAssetNamingStrategy::BuildVideoNamedArgs(const UCaptureManagerEditorSettings * InSettings,const FIngestCaptureData::FVideo & InVideo,const FFrameRate & InFrameRate)
```

[Разбор связанной реализации](symbols-0859.md#sym-858856)

<a id="sym-858878"></a>

## UE::CaptureManager::BuildAssetData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 57 · prototype

```
UE_API FCreateAssetsData UE::CaptureManager::BuildAssetData(const FIngestCaptureData & InIngestCaptureData,const FAssetNamingStrategy & InNamingStrategy)
```

[Разбор связанной реализации](symbols-0859.md#sym-858864)

<a id="sym-858879"></a>

## UE::CaptureManager::BuildTakeInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 60 · prototype

```
UE_API FCaptureDataTakeInfo UE::CaptureManager::BuildTakeInfo(const FCreateAssetsData & InAssetsData,const FIngestCaptureData & InIngestCaptureData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858865)

Комментарий исходника

```
Populates a FCaptureDataTakeInfo from the asset name, device model, and first video entry of the ingest data.
```

<a id="sym-858880"></a>

## UE::CaptureManager::CreateFootageCaptureDataAsset_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Internal/CaptureManagerIngestPreparation.h, строка 63 · prototype

```
UE_API UFootageCaptureData * UE::CaptureManager::CreateFootageCaptureDataAsset_GameThread(const FString & InAssetPath,const FCaptureDataAssetInfo & InResult,const FCaptureDataTakeInfo & InTakeInfo,bool bShouldSave=true)
```

[Разбор связанной реализации](symbols-0859.md#sym-858866)

Комментарий исходника

```
Creates a UFootageCaptureData asset from prepared asset info and take metadata. Returns nullptr if the asset already exists.
```

<a id="sym-858881"></a>

## FDataIngestCoreEditorModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/DataIngestCoreEditorModule.cpp, строка 9 · function

```
void FDataIngestCoreEditorModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-858882"></a>

## FDataIngestCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/DataIngestCoreEditorModule.cpp, строка 13 · function

```
void FDataIngestCoreEditorModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-858883"></a>

## FAssetCreationError::FAssetCreationError

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/DataIngestCoreError.cpp, строка 5 · function

```
FAssetCreationError::FAssetCreationError(FText InMessage,EAssetCreationError InError)
```

AST · строки 5–9

```
6 Инициализирует — : Message(MoveTemp(InMessage)) , Error(InError)
8 Пустое тело функции.
```

<a id="sym-858884"></a>

## FAssetCreationError::GetMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/DataIngestCoreError.cpp, строка 11 · function

```
const FText & FAssetCreationError::GetMessage() const
```

Границы Ctags · строки 11–14

```
13 Возвращает Message
```

<a id="sym-858885"></a>

## FAssetCreationError::GetError

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/DataIngestCoreError.cpp, строка 16 · function

```
EAssetCreationError FAssetCreationError::GetError() const
```

AST · строки 16–19

```
18 Возвращает Error
```

<a id="sym-858886"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIngestAssetCreator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858887"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAssets_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 30 · function

```
TArray<FCaptureDataAssetInfo> UE::CaptureManager::FIngestAssetCreator::CreateAssets_GameThread(const TArray<FCreateAssetsData> & InOutCreateAssetDataList,FPerTakeCallback InPerTakeCallback)
```

AST · строки 30–53

```
33 Объявляет — TArray<int32> TakesToRemove;
35 Объявляет — auto PerTakesLambda = FPerTakeCallback([PerTakeCallback = MoveTemp(InPerTakeCallback), &TakesToRemove](FPerTakeResult InResult) mutable { if (InResult.Value.HasError() && InResult.Value.GetError().GetError() != EAssetCreationError::Warning) { TakesToRemove.Add(InResult.Key); } PerTakeCallback(MoveTemp(InResult)); }, EDelegateExecutionThread::InternalThread);
45 Объявляет — TArray<FCaptureDataAssetInfo> Takes;
46 Вызывает CreateTakeAssets_GameThread(InOutCreateAssetDataList, PerTakesLambda, Takes)
47 Вызывает RemoveTakes(MoveTemp(TakesToRemove), Takes)
49 Вызывает VerifyIngestedData_GameThread(InOutCreateAssetDataList, Takes, PerTakesLambda)
50 Вызывает RemoveTakes(MoveTemp(TakesToRemove), Takes)
52 Возвращает Takes
```

<a id="sym-858888"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAssets_GameThread::__anon07d9136e0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 36 · function

```
UE::CaptureManager::FIngestAssetCreator::CreateAssets_GameThread::__anon07d9136e0102(FPerTakeResult InResult)
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [PerTakeCallback = MoveTemp(InPerTakeCallback), &TakesToRemove]
37 Если (InResult.Value.HasError() && InResult.Value.GetError().GetError() != EAssetCreationError::Warning)
39   Вызывает TakesToRemove.Add(InResult.Key)
42 Вызывает PerTakeCallback(MoveTemp(InResult))
```

<a id="sym-858889"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateTakeAssets_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 55 · function

```
void UE::CaptureManager::FIngestAssetCreator::CreateTakeAssets_GameThread(const TArray<FCreateAssetsData> & InOutCreateAssetsData,const FPerTakeCallback & InPerTakeCallback,TArray<FCaptureDataAssetInfo> & OutTakes)
```

AST · строки 55–237

```
59 Операция — struct FTakeAssetImportTaskInfo { // The index in the current OutTakes array that this import task info refers to int32 TakeEntryIndex = INDEX_NONE; // The index of the audio clip to import for the given FMetaHumanTake int32 AudioClipIndex = INDEX_NONE; }
68 Объявляет — FScopedSlowTask CreateAssetsProgress(InOutCreateAssetsData.Num(), LOCTEXT("CreateAssetsTask", "Creating assets for ingested takes"));
69 Вызывает CreateAssetsProgress.MakeDialog()
72 Объявляет — TMap<TStrongObjectPtr<UAssetImportTask>, FTakeAssetImportTaskInfo> ImportTasksMap;
74 Цикл — for (int32 Index = 0; Index < InOutCreateAssetsData.Num(); ++Index)
76   Объявляет — const FCreateAssetsData& CreateAssetData = InOutCreateAssetsData[Index];
78   Объявляет — FCaptureDataAssetInfo& Take = OutTakes.AddDefaulted_GetRef();
79   Записывает в Take.TakeId значение CreateAssetData.TakeId
81   Вызывает CreateAssetsProgress.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("CreateAssetsForTakeMessage", "Creating assets ({0} of {1}) for {2}"), Index + 1, InOutCreateAssetsData.Num(), FText::FromString(CreateAssetData.PackagePath)))
84   Объявляет — TValueOrError<void, FText> CreateTakeAssetsResult = CreateTakeAssetViews_GameThread(CreateAssetData, Take);
85   Если (CreateTakeAssetsResult.HasError())
87     Объявляет — FPerTakeResult TakeResult = FPerTakeResult(CreateAssetData.TakeId, MakeError(FAssetCreationError(CreateTakeAssetsResult.StealError())));
88     Вызывает InPerTakeCallback(MoveTemp(TakeResult))
90     Переходит к следующей итерации — continue;
93   Цикл — for (int32 AudioClipIndex = 0; AudioClipIndex < CreateAssetData.AudioClips.Num(); ++AudioClipIndex)
95     Объявляет — const FCreateAssetsData::FAudioData& Audio = CreateAssetData.AudioClips[AudioClipIndex];
97     Объявляет — TObjectPtr<USoundWave> AudioAsset = GetAssetIfExists<USoundWave>(CreateAssetData.PackagePath, Audio.AssetName);
99     Если (AudioAsset == nullptr)
102       Если (FApp::CanEverRenderAudio())
105         Объявляет — TStrongObjectPtr<UAssetImportTask> ImportTask(NewObject<UAssetImportTask>());
106         Записывает в ImportTask->bAutomated значение true
107         Записывает в ImportTask->bReplaceExisting значение true
108         Записывает в ImportTask->bSave значение false
109         Записывает в ImportTask->DestinationPath значение CreateAssetData.PackagePath
110         Записывает в ImportTask->DestinationName значение Audio.AssetName
111         Записывает в ImportTask->Filename значение Audio.WAVFile
113         Объявляет — FTakeAssetImportTaskInfo ImportTaskInfo;
114         Записывает в ImportTaskInfo.TakeEntryIndex значение Index
115         Записывает в ImportTaskInfo.AudioClipIndex значение AudioClipIndex
116         Вызывает ImportTasksMap.Emplace(MoveTemp(ImportTask), MoveTemp(ImportTaskInfo))
118       Иначе
120         Объявляет — FText ErrorText = FText::Format(LOCTEXT("IngestAssetCreatorError_AudioDisabled", "Failed to create USoundWave '{0}' at package path '{1}'.\nAudio is disabled in UE. If this is not intentional, please check command line arguments for \"-nosound\"."), FText::FromString(Audio.AssetName), FText::FromString(CreateAssetData.PackagePath));
121         Объявляет — FPerTakeResult AudioResult = FPerTakeResult(CreateAssetData.TakeId, MakeError(FAssetCreationError(ErrorText)));
122         Вызывает InPerTakeCallback(MoveTemp(AudioResult))
125     Иначе
127       Объявляет — FText ErrorText = FText::Format(LOCTEXT("IngestAssetCreatorError_SoundWaveAlreadyExists", "Failed to create USoundWave '{0}'. Asset with name '{1}' already exists at package path '{2}'"), FText::FromString(Audio.AssetName), FText::FromString(Audio.AssetName), FText::FromString(CreateAssetData.PackagePath));
128       Объявляет — FPerTakeResult AudioResult = FPerTakeResult(CreateAssetData.TakeId, MakeError(FAssetCreationError(ErrorText)));
129       Вызывает InPerTakeCallback(MoveTemp(AudioResult))
133   Перебор — for (const FCreateAssetsData::FCalibrationData& Calibration : CreateAssetData.Calibrations)
135     Объявляет — TObjectPtr<UCameraCalibration> CalibrationAsset = GetAssetIfExists<UCameraCalibration>(CreateAssetData.PackagePath, Calibration.AssetName);
136     Если (CalibrationAsset)
138       Объявляет — FText ErrorText = FText::Format(LOCTEXT("IngestAssetCreatorError_CamreaCalibrationAlreadyExists", "Failed to create UCameraCalibration '{0}'. Asset with name '{1}' already exists at package path '{2}'"), FText::FromString(Calibration.AssetName), FText::FromString(Calibration.AssetName), FText::FromString(CreateAssetData.PackagePath));
139       Объявляет — FPerTakeResult CalibResult = FPerTakeResult(CreateAssetData.TakeId, MakeError(FAssetCreationError(ErrorText)));
140       Вызывает InPerTakeCallback(MoveTemp(CalibResult))
141       Переходит к следующей итерации — continue;
144     Записывает в CalibrationAsset значение CreateAsset<UCameraCalibration>(CreateAssetData.PackagePath, Calibration.AssetName)
145     Вызывает CalibrationAsset->CameraCalibrations.Reset()
146     Вызывает CalibrationAsset->StereoPairs.Reset()
148     Объявляет — TArray<FCameraCalibration> CameraCalibrations = Calibration.CameraCalibrations;
149     Вызывает CalibrationAsset->ConvertFromTrackerNodeCameraModels(CameraCalibrations, Calibration.LensFileAssetNames, true)
151     Объявляет — FCaptureDataAssetInfo::FCalibration CalibrationAssetInfo;
152     Записывает в CalibrationAssetInfo.Asset значение MoveTemp(CalibrationAsset)
154     Вызывает Take.Calibrations.Add(MoveTemp(CalibrationAssetInfo))
157   Записывает в Take.CaptureExcludedFrames значение CreateAssetData.CaptureExcludedFrames
161 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
165 Объявляет — TArray<UAssetImportTask*> ImportTasks;
166 Вызывает ImportTasks.Reserve(ImportTasksMap.Num())
168 Перебор — for (const TPair<TStrongObjectPtr<UAssetImportTask>, FTakeAssetImportTaskInfo>& ImportTasksEntry : ImportTasksMap)
170   Вызывает ImportTasks.Add(ImportTasksEntry.Key.Get())
173 Вызывает AssetTools.ImportAssetTasks(ImportTasks)
177 Цикл — for (int32 Index = 0; Index < OutTakes.Num(); ++Index)
179   Объявляет — TMap<UAssetImportTask*, FTakeAssetImportTaskInfo> TakeTasks;
181   Перебор — for (const TPair<TStrongObjectPtr<UAssetImportTask>, FTakeAssetImportTaskInfo>& ImportTasksEntry : ImportTasksMap)
183     Если (ImportTasksEntry.Value.TakeEntryIndex == Index)
185       Вызывает TakeTasks.Emplace(ImportTasksEntry.Key.Get(), ImportTasksEntry.Value)
189   Объявляет — FCaptureDataAssetInfo& Take = OutTakes[Index];
191   Если (TakeTasks.IsEmpty())
193     Объявляет — FAssetCreationResult Result = CheckTakeAssets(Take);
195     Если (Result.HasError())
197       Объявляет — FPerTakeResult TakeResult = FPerTakeResult(Take.TakeId, MoveTemp(Result));
198       Вызывает InPerTakeCallback(MoveTemp(TakeResult))
201     Переходит к следующей итерации — continue;
204   Объявляет — TArray<FAssetCreationResult> TakeResults;
205   Вызывает TakeResults.Reserve(TakeTasks.Num())
207   Перебор — for (const TPair<UAssetImportTask*, FTakeAssetImportTaskInfo>& TakeImportTask : TakeTasks)
209     Объявляет — const FTakeAssetImportTaskInfo& ImportTaskInfo = TakeImportTask.Value;
210     Объявляет — const TObjectPtr<UAssetImportTask> ImportTask = TakeImportTask.Key;
211     Объявляет — const FCreateAssetsData& CreateAssetData = InOutCreateAssetsData[ImportTaskInfo.TakeEntryIndex];
213     Если (ImportTaskInfo.AudioClipIndex != INDEX_NONE)
215       Объявляет — const FCreateAssetsData::FAudioData& AudioClipData = CreateAssetData.AudioClips[ImportTaskInfo.AudioClipIndex];
216       Вызывает TakeResults.Add(AssignAudioAsset(AudioClipData, ImportTask, Take))
218       Объявляет — FString AudioAssetName = AudioClipData.Name;
219       Если (USoundWave* Asset = GetAssetIfExists<USoundWave>(CreateAssetData.PackagePath, AudioAssetName); Asset != nullptr)
221         Вызывает UE_LOGF(LogIngestAssetCreator, Display, "SoundWave asset created successfully")
226   Перебор — for (FAssetCreationResult& Result : TakeResults)
228     Если (Result.HasError())
230       Объявляет — FPerTakeResult TakeResult = FPerTakeResult(Take.TakeId, MoveTemp(Result));
231       Вызывает InPerTakeCallback(MoveTemp(TakeResult))
233       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-858890"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateTakeAssetViews_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 239 · function

```
TValueOrError<void,FText> UE::CaptureManager::FIngestAssetCreator::CreateTakeAssetViews_GameThread(const FCreateAssetsData & InCreateAssetData,FCaptureDataAssetInfo & OutTake)
```

AST · строки 239–288

```
242 Объявляет — TArray<FText> ErrorMessages;
243 Перебор — for (const FCreateAssetsData::FImageSequenceData& ImageSequence : InCreateAssetData.ImageSequences)
246   Объявляет — TValueOrError<TObjectPtr<UImgMediaSource>, FText> VideoAssetResult = CreateImageSequenceAsset(InCreateAssetData.PackagePath, ImageSequence);
247   Если (VideoAssetResult.HasError())
249     Вызывает ErrorMessages.Add(VideoAssetResult.GetError())
250     Вызывает UE_LOGF(LogIngestAssetCreator, Error, "Failed to create UImgMediaSource asset for image sequence '%ls'", *(ImageSequence.Name))
251     Переходит к следующей итерации — continue;
254   Объявляет — FCaptureDataAssetInfo::FImageSequence Sequence;
255   Записывает в Sequence.Asset значение MoveTemp(VideoAssetResult.GetValue())
256   Записывает в Sequence.Timecode значение ImageSequence.Timecode
257   Записывает в Sequence.TimecodeRate значение ImageSequence.TimecodeRate
259   Вызывает OutTake.ImageSequences.Add(MoveTemp(Sequence))
262 Перебор — for (const FCreateAssetsData::FImageSequenceData& DepthSequence : InCreateAssetData.DepthSequences)
264   Объявляет — TValueOrError<TObjectPtr<UImgMediaSource>, FText> DepthAssetResult = CreateImageSequenceAsset(InCreateAssetData.PackagePath, DepthSequence);
265   Если (DepthAssetResult.HasError())
267     Вызывает ErrorMessages.Add(DepthAssetResult.GetError())
268     Вызывает UE_LOGF(LogIngestAssetCreator, Error, "Failed to create UImgMediaSource asset for depth sequence '%ls'", *(DepthSequence.Name))
269     Переходит к следующей итерации — continue;
272   Объявляет — FCaptureDataAssetInfo::FImageSequence Sequence;
273   Записывает в Sequence.Asset значение MoveTemp(DepthAssetResult.GetValue())
274   Записывает в Sequence.Timecode значение DepthSequence.Timecode
275   Записывает в Sequence.TimecodeRate значение DepthSequence.TimecodeRate
277   Вызывает OutTake.DepthSequences.Add(MoveTemp(Sequence))
280 Если (!ErrorMessages.IsEmpty())
283   Объявляет — FText CombinedErrors = FText::Join(FText::FromString(TEXT("\n")), ErrorMessages);
284   Возвращает MakeError(MoveTemp(CombinedErrors))
287 Возвращает MakeValue()
```

<a id="sym-858891"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateImageSequenceAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 290 · function

```
TValueOrError<TObjectPtr<UImgMediaSource>,FText> UE::CaptureManager::FIngestAssetCreator::CreateImageSequenceAsset(const FString & InPackagePath,const FCreateAssetsData::FImageSequenceData & InImageSequenceData)
```

AST · строки 290–319

```
293 Если (TObjectPtr<UImgMediaSource> ExistingImageSequenceAsset = GetAssetIfExists<UImgMediaSource>(InPackagePath, InImageSequenceData.AssetName))
295   Объявляет — FText ErrorText = FText::Format(LOCTEXT("IngestAssetCreatorError_ImgMediaAlreadyExists", "Failed to create UImgMediaSource '{0}'. Asset with name '{1}' already exists at package path '{2}'"), FText::FromString(InImageSequenceData.AssetName), FText::FromString(InImageSequenceData.AssetName), FText::FromString(InPackagePath));
296   Вызывает UE_LOGF(LogIngestAssetCreator, Error, "%ls", *ErrorText.ToString())
297   Возвращает MakeError(MoveTemp(ErrorText))
300 Объявляет — TObjectPtr<UImgMediaSource> ImageSequenceAsset = CreateAsset<UImgMediaSource>(InPackagePath, InImageSequenceData.AssetName);
301 Если (!ImageSequenceAsset)
303   Объявляет — FText ErrorText = FText::Format(LOCTEXT("IngestAssetCreatorError_FailedToCreateImgMedia", "Failed to create UImgMediaSource '{0}'"), FText::FromString(InImageSequenceData.AssetName));
304   Вызывает UE_LOGF(LogIngestAssetCreator, Error, "%ls", *ErrorText.ToString())
305   Возвращает MakeError(MoveTemp(ErrorText))
308 Вызывает ImageSequenceAsset->SetTokenizedSequencePath(InImageSequenceData.SequenceDirectory)
309 Записывает в ImageSequenceAsset->FrameRateOverride значение InImageSequenceData.FrameRate
310 Записывает в ImageSequenceAsset->StartTimecode значение InImageSequenceData.Timecode
313 Если (UPackage* AssetPackage = ImageSequenceAsset->GetPackage())
315   Вызывает AssetPackage->GetMetaData().SetValue(ImageSequenceAsset, TEXT("CameraId"), *InImageSequenceData.Name)
318 Возвращает MakeValue(MoveTemp(ImageSequenceAsset))
```

<a id="sym-858892"></a>

## UE::CaptureManager::FIngestAssetCreator::AssignAudioAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 321 · function

```
FIngestAssetCreator::FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::AssignAudioAsset(const FCreateAssetsData::FAudioData & AudioClip,const TObjectPtr<UAssetImportTask> & InAssetImportTask,FCaptureDataAssetInfo & OutTake)
```

AST · строки 321–343

```
325 Если (InAssetImportTask->GetObjects().IsEmpty())
327   Объявляет — FText Message = LOCTEXT("IngestError_AudioImport", "Error importing audio clip");
328   Возвращает MakeError(FAssetCreationError(MoveTemp(Message)))
331 Объявляет — FCaptureDataAssetInfo::FAudio Audio;
333 Записывает в Audio.Asset значение Cast<USoundWave>(InAssetImportTask->GetObjects()[0])
335 Если (ensure(IsValid(Audio.Asset)))
337   Вызывает PrepareSoundWave(AudioClip, InAssetImportTask, Audio.Asset)
340 Вызывает OutTake.Audios.Add(MoveTemp(Audio))
342 Возвращает MakeValue()
```

<a id="sym-858893"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateTimecodeString

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 345 · function

```
FString UE::CaptureManager::FIngestAssetCreator::CreateTimecodeString(FTimecode InTimecode,FFrameRate InFrameRate)
```

AST · строки 345–348

```
347 Возвращает FString::Printf(TEXT("%s %s @ %.2f fps"), *InTimecode.ToString(), InTimecode.bDropFrameFormat ? TEXT("DF") : TEXT("ND"), InFrameRate.AsDecimal())
```

<a id="sym-858894"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAssetPathString

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 350 · function

```
FString UE::CaptureManager::FIngestAssetCreator::CreateAssetPathString(const UAssetImportTask * InAssetImportTask)
```

AST · строки 350–353

```
352 Возвращает FString::Printf(TEXT("%s (Created from %s)"), *InAssetImportTask->DestinationPath, *InAssetImportTask->Filename)
```

<a id="sym-858895"></a>

## UE::CaptureManager::FIngestAssetCreator::StampWithTakeMetadataTimecode

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 355 · function

```
void UE::CaptureManager::FIngestAssetCreator::StampWithTakeMetadataTimecode(const FCreateAssetsData::FAudioData & InAudioClip,const UAssetImportTask * InAssetImportTask,USoundWave * OutSoundWave)
```

AST · строки 355–402

```
357 Объявляет — const uint32 SampleRate = OutSoundWave->GetSampleRateForCurrentPlatform();
361 Объявляет — const bool bIsValidSampleRate = SampleRate > 0;
362 Вызывает check(bIsValidSampleRate)
364 Если (bIsValidSampleRate)
366   Объявляет — const bool bIsValidTimecodeRate = InAudioClip.TimecodeRate != FFrameRate();
367   Вызывает check(bIsValidTimecodeRate)
369   Если (bIsValidTimecodeRate)
371     Объявляет — const FTimespan AudioTimespan = InAudioClip.Timecode.ToTimespan(InAudioClip.TimecodeRate);
373     Объявляет — FSoundWaveTimecodeInfo NewSoundWaveTimecodeInfo;
374     Записывает в NewSoundWaveTimecodeInfo.NumSamplesPerSecond значение SampleRate
375     Записывает в NewSoundWaveTimecodeInfo.TimecodeRate значение InAudioClip.TimecodeRate
376     Записывает в NewSoundWaveTimecodeInfo.NumSamplesSinceMidnight значение AudioTimespan.GetTotalSeconds() * SampleRate
377     Записывает в NewSoundWaveTimecodeInfo.bTimecodeIsDropFrame значение InAudioClip.Timecode.bDropFrameFormat
379     Вызывает OutSoundWave->SetTimecodeInfo(NewSoundWaveTimecodeInfo)
381   Иначе
383     Вызывает UE_LOGF( LogIngestAssetCreator, Error, "Audio timecode rate is invalid (%.2f): %ls", InAudioClip.TimecodeRate.AsDecimal(), *CreateAssetPathString(InAssetImportTask) )
392 Иначе
394   Вызывает UE_LOGF( LogIngestAssetCreator, Error, "Audio sample rate is invalid (%d Hz): %ls", SampleRate, *CreateAssetPathString(InAssetImportTask) )
```

<a id="sym-858896"></a>

## UE::CaptureManager::FIngestAssetCreator::IsValidAudioTimecodeRate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 404 · function

```
bool UE::CaptureManager::FIngestAssetCreator::IsValidAudioTimecodeRate(FFrameRate InTimecodeRate,uint32 InNumSamplesPerSecond)
```

AST · строки 404–417

```
408 Объявляет — const bool bIsMissingXmlChunk = InTimecodeRate == FFrameRate(InNumSamplesPerSecond, 1);
409 Объявляет — const bool bTimecodeRateIsDefaulted = InTimecodeRate == FFrameRate();
411 Если (bIsMissingXmlChunk)
413   Вызывает UE_LOGF(LogIngestAssetCreator, Warning, "Timecode rate in the imported audio is %.2f fps, perhaps a missing iXML chunk?", InTimecodeRate.AsDecimal())
416 Возвращает !(bIsMissingXmlChunk || bTimecodeRateIsDefaulted)
```

<a id="sym-858897"></a>

## UE::CaptureManager::FIngestAssetCreator::PrepareSoundWave

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 419 · function

```
void UE::CaptureManager::FIngestAssetCreator::PrepareSoundWave(const FCreateAssetsData::FAudioData & InAudioClip,const UAssetImportTask * InAssetImportTask,USoundWave * OutSoundWave)
```

AST · строки 419–500

```
421 Вызывает OutSoundWave->SetSoundAssetCompressionType(ESoundAssetCompressionType::BinkAudio)
423 Объявляет — const TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo = OutSoundWave->GetTimecodeInfo();
425 Если (SoundWaveTimecodeInfo)
427   Объявляет — const bool bIsValidTimecodeRate = IsValidAudioTimecodeRate(SoundWaveTimecodeInfo->TimecodeRate, SoundWaveTimecodeInfo->NumSamplesPerSecond);
428   Объявляет — constexpr bool bRollover = true;
429   Объявляет — const FTimecode SoundWaveTimecode(SoundWaveTimecodeInfo->GetNumSecondsSinceMidnight(), SoundWaveTimecodeInfo->TimecodeRate, bRollover);
432   Если (!bIsValidTimecodeRate)
434     Если (InAudioClip.bTimecodePresent)
436       Вызывает UE_LOGF( LogIngestAssetCreator, Warning, "Timecode is present in the audio file, but we could not determine a valid timecode rate (%ls). Falling back to the value extracted from the take metadata (%ls): %ls", *CreateTimecodeString(SoundWaveTimecode, SoundWaveTimecodeInfo->TimecodeRate), *CreateTimecodeString(InAudioClip.Timecode, InAudioClip.TimecodeRate), *CreateAssetPathString(InAssetImportTask) )
445       Вызывает StampWithTakeMetadataTimecode(InAudioClip, InAssetImportTask, OutSoundWave)
447     Иначе
449       Вызывает UE_LOGF( LogIngestAssetCreator, Warning, "Timecode is present in the audio file, but we could not determine a valid timecode rate (%ls). This will need to be fixed manually", *CreateTimecodeString(SoundWaveTimecode, SoundWaveTimecodeInfo->TimecodeRate) )
457   Иначе
459     Если (InAudioClip.bTimecodePresent)
464       Вызывает UE_LOGF( LogIngestAssetCreator, Warning, "Ignoring the timecode extracted from the take metadata (%ls), the audio already has timecode (%ls): %ls", *CreateTimecodeString(InAudioClip.Timecode, InAudioClip.TimecodeRate), *CreateTimecodeString(SoundWaveTimecode, SoundWaveTimecodeInfo->TimecodeRate), *CreateAssetPathString(InAssetImportTask) )
475 Иначе
475   Если (InAudioClip.bTimecodePresent)
479     Вызывает UE_LOGF( LogIngestAssetCreator, Display, "Imported audio does not have timecode, using the timecode extracted from the take metadata (%ls): %ls", *CreateTimecodeString(InAudioClip.Timecode, InAudioClip.TimecodeRate), *CreateAssetPathString(InAssetImportTask) )
487     Вызывает StampWithTakeMetadataTimecode(InAudioClip, InAssetImportTask, OutSoundWave)
490 Если (!OutSoundWave->GetTimecodeInfo())
493   Вызывает UE_LOGF( LogIngestAssetCreator, Warning, "No audio timecode in sound wave asset: %ls", *CreateAssetPathString(InAssetImportTask) )
```

<a id="sym-858898"></a>

## UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 507 · function

```
void UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread(const TArray<FCreateAssetsData> & InCreateAssetsData,const TArray<FCaptureDataAssetInfo> & InCreatedTakes,const FPerTakeCallback & InPerTakeCallback)
```

AST · строки 507–586

```
511 Объявляет — IFileManager& FileManager = IFileManager::Get();
512 Перебор — for (const FCreateAssetsData& AssetsData : InCreateAssetsData)
514   Объявляет — const FCaptureDataAssetInfo* FoundTake = InCreatedTakes.FindByPredicate([TakeId = AssetsData.TakeId](const FCaptureDataAssetInfo& InElem) { return InElem.TakeId == TakeId; });
519   Если (!FoundTake)
521     Переходит к следующей итерации — continue;
524   Объявляет — FAssetCreationResult Result = CheckCreatedTakeAssets_GameThread(AssetsData);
526   Если (Result.HasError())
528     Объявляет — FText Message = LOCTEXT("IngestError_Validation_IngestedFiles", "Validation of ingested files failed");
530     Объявляет — FPerTakeResult TakeResult = FPerTakeResult(AssetsData.TakeId, MakeError(FAssetCreationError(MoveTemp(Message))));
531     Вызывает InPerTakeCallback(MoveTemp(TakeResult))
533     Переходит к следующей итерации — continue;
536   Записывает в Result значение CheckCreatedTakeStruct_GameThread(*FoundTake)
538   Если (Result.HasError())
540     Объявляет — FText Message = LOCTEXT("IngestError_Validation_TakeStructure", "Validation of created Take structure failed");
542     Объявляет — FPerTakeResult TakeResult = FPerTakeResult(AssetsData.TakeId, MakeError(FAssetCreationError(MoveTemp(Message))));
543     Вызывает InPerTakeCallback(MoveTemp(TakeResult))
545     Переходит к следующей итерации — continue;
554   Если (!AssetsData.Calibrations.IsEmpty() && !AssetsData.ImageSequences.IsEmpty())
556     Объявляет — TArray<FString> ImageSequenceNames;
557     Перебор — for (const FCreateAssetsData::FImageSequenceData& ImageSequenceInfo : AssetsData.ImageSequences)
559       Вызывает ImageSequenceNames.Emplace(ImageSequenceInfo.Name)
561     Объявляет — FString ImageSequenceNamesString = FString::Join(ImageSequenceNames, TEXT(", "));
563     Перебор — for (const FCreateAssetsData::FCalibrationData& CalibAssetData : AssetsData.Calibrations)
565       Перебор — for (const FCameraCalibration& Calib : CalibAssetData.CameraCalibrations)
568         Объявляет — bool bHasCorrespondence = AssetsData.ImageSequences.ContainsByPredicate([&](const FCreateAssetsData::FImageSequenceData& item) { return item.Name == Calib.CameraId; } );
574         Если (!bHasCorrespondence)
576           Вызывает UE_LOGF(LogIngestAssetCreator, Warning, "The ingested Camera Calibration contains a CameraId \"%ls\" which does not correspond to any of the ingested Image Sequences.\n" "Expected: \"%ls\", Found: \"%ls\"", *Calib.CameraId, *Calib.CameraId, *ImageSequenceNamesString)
583   Объявляет — FPerTakeResult TakeResult = FPerTakeResult(AssetsData.TakeId, Result);
584   Вызывает InPerTakeCallback(MoveTemp(TakeResult))
```

<a id="sym-858899"></a>

## UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread::__anon07d9136e0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 515 · function

```
UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread::__anon07d9136e0202(const FCaptureDataAssetInfo& InElem)
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — [TakeId = AssetsData.TakeId]
516 Возвращает InElem.TakeId == TakeId
```

<a id="sym-858900"></a>

## UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread::__anon07d9136e0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 569 · function

```
UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread::__anon07d9136e0302(const FCreateAssetsData::FImageSequenceData& item)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — [&]
570 Возвращает item.Name == Calib.CameraId
```

<a id="sym-858901"></a>

## UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeAssets_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 588 · function

```
FIngestAssetCreator::FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeAssets_GameThread(const FCreateAssetsData & InCreateAssetsData)
```

AST · строки 588–635

```
590 Объявляет — IFileManager& FileManager = IFileManager::Get();
592 Перебор — for (const FCreateAssetsData::FImageSequenceData& ImageSequenceData : InCreateAssetsData.ImageSequences)
594   Объявляет — UImgMediaSource* ImageSequence = GetAssetIfExists<UImgMediaSource>(InCreateAssetsData.PackagePath, ImageSequenceData.AssetName);
595   Вызывает CHECK_UOBJECT_RET(ImageSequence, ImageSequenceData.AssetName)
597   Объявляет — FString ImageSequencePath = ImageSequence->GetFullPath();
599   Вызывает CHECK_RET(FPaths::DirectoryExists(ImageSequencePath), LOCTEXT("CheckCreatedTakeAssets_ImageDirNotFound", "Image Sequence directory doesn't exist"))
601   Объявляет — TArray<FString> ImageSequenceFiles;
602   Вызывает CHECK_RET(FImageSequenceUtils::GetImageSequenceFilesFromPath(*ImageSequencePath, ImageSequenceFiles), LOCTEXT("CheckCreatedTakeAssets_MissingImageFiles", "No supported image files could be found"))
605 Перебор — for (const FCreateAssetsData::FImageSequenceData& DepthSequenceData : InCreateAssetsData.DepthSequences)
607   Объявляет — UImgMediaSource* DepthSequence = GetAssetIfExists<UImgMediaSource>(InCreateAssetsData.PackagePath, DepthSequenceData.AssetName);
608   Вызывает CHECK_UOBJECT_RET(DepthSequence, DepthSequenceData.AssetName)
610   Объявляет — FString DepthSequencePath = DepthSequence->GetFullPath();
611   Вызывает CHECK_RET(FPaths::DirectoryExists(DepthSequencePath), LOCTEXT("CheckCreatedTakeAssets_DepthDirNotFound", "Depth Sequence directory doesn't exist"))
613   Объявляет — TArray<FString> DepthSequenceFiles;
614   Вызывает CHECK_RET(FImageSequenceUtils::GetImageSequenceFilesFromPath(*DepthSequencePath, DepthSequenceFiles), LOCTEXT("CheckCreatedTakeAssets_MissingDepthFiles", "No supported depth files could be found"))
617 Перебор — for (const FCreateAssetsData::FAudioData& AudioData : InCreateAssetsData.AudioClips)
619   Объявляет — UObject* SoundWave = GetAssetIfExists(InCreateAssetsData.PackagePath, AudioData.AssetName);
620   Вызывает CHECK_UOBJECT_RET(SoundWave, AudioData.AssetName)
623 Перебор — for (const FCreateAssetsData::FCalibrationData& Calibration : InCreateAssetsData.Calibrations)
625   Объявляет — UCameraCalibration* CalibrationAsset = GetAssetIfExists<UCameraCalibration>(InCreateAssetsData.PackagePath, Calibration.AssetName);
626   Вызывает CHECK_UOBJECT_RET(CalibrationAsset, Calibration.AssetName)
628   Перебор — for (const FExtendedLensFile& ExtendedLensFile : CalibrationAsset->CameraCalibrations)
630     Вызывает CHECK_UOBJECT_RET(ExtendedLensFile.LensFile, TEXT("LensFile"))
634 Возвращает MakeValue()
```

<a id="sym-858902"></a>

## UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeStruct_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 637 · function

```
FIngestAssetCreator::FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeStruct_GameThread(const FCaptureDataAssetInfo & InCreatedTakeStruct)
```

AST · строки 637–660

```
639 Перебор — for (const FCaptureDataAssetInfo::FImageSequence& ImageSequence : InCreatedTakeStruct.ImageSequences)
641   Вызывает CHECK_RET(ImageSequence.Asset, LOCTEXT("AssetCreationError_ImageSequenceNotLinked", "Image Sequence asset not linked to the take"))
644 Перебор — for (const FCaptureDataAssetInfo::FImageSequence& DepthSequence : InCreatedTakeStruct.DepthSequences)
646   Вызывает CHECK_WARN(DepthSequence.Asset, LOCTEXT("AssetCreationError_DepthSequenceNotLinked", "Depth Sequence asset not linked to the take"))
649 Перебор — for (const FCaptureDataAssetInfo::FAudio& Audio : InCreatedTakeStruct.Audios)
651   Вызывает CHECK_RET(Audio.Asset, LOCTEXT("AssetCreationError_SoundWaveNotLinked", "Sound Wave asset not linked to the take"))
654 Перебор — for (const FCaptureDataAssetInfo::FCalibration& Calibration : InCreatedTakeStruct.Calibrations)
656   Вызывает CHECK_RET(Calibration.Asset, LOCTEXT("AssetCreationError_CameraCalibrationNotLinked", "Camera Calibration asset not linked to the take"))
659 Возвращает MakeValue()
```

<a id="sym-858903"></a>

## UE::CaptureManager::FindArrayIndexByTakeId

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 663 · function

```
int32 UE::CaptureManager::FindArrayIndexByTakeId(const TArray<ArrayElement> & InArray,int32 InTakeId)
```

AST · строки 663–672

```
665 Операция — static_assert(TIsClass<ArrayElement>::Value, "Array element must be a struct/class");
666 Операция — static_assert(TIsIntegral<decltype(ArrayElement::TakeId)>::Value, "Array element must contain TakeId member");
668 Возвращает InArray.IndexOfByPredicate([InTakeId](const ArrayElement& InElem) { return InElem.TakeId == InTakeId; })
```

<a id="sym-858904"></a>

## UE::CaptureManager::FindArrayIndexByTakeId::__anon07d9136e0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 669 · function

```
UE::CaptureManager::FindArrayIndexByTakeId::__anon07d9136e0402(const ArrayElement& InElem)
```

Лямбда AST · строки 669–671

```
668 Захват лямбды — [InTakeId]
670 Возвращает InElem.TakeId == InTakeId
```

<a id="sym-858905"></a>

## UE::CaptureManager::FIngestAssetCreator::RemoveTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 674 · function

```
void UE::CaptureManager::FIngestAssetCreator::RemoveTakes(TArray<int32> InTakesToRemove,TArray<FCaptureDataAssetInfo> & OutTakeList)
```

AST · строки 674–686

```
677 Перебор — for (int32 TakeId : InTakesToRemove)
679   Объявляет — const int32 ItemIndex = FindArrayIndexByTakeId(OutTakeList, TakeId);
681   Если (ItemIndex != INDEX_NONE)
683     Вызывает OutTakeList.RemoveAt(ItemIndex)
```

<a id="sym-858906"></a>

## UE::CaptureManager::FIngestAssetCreator::CheckTakeAssets

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 688 · function

```
FIngestAssetCreator::FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::CheckTakeAssets(const FCaptureDataAssetInfo & InTake)
```

AST · строки 688–702

```
690 Объявляет — TArray<FText> Messages;
692 Перебор — for (const FCaptureDataAssetInfo::FAudio& Audio : InTake.Audios)
694   Если (!Audio.Asset)
696     Объявляет — FText Message = LOCTEXT("AssetCreationError_ImportingAudioAssetsFailed", "Error importing audio assets");
697     Возвращает MakeError(FAssetCreationError(MoveTemp(Message)))
701 Возвращает MakeValue()
```

<a id="sym-858907"></a>

## UE::CaptureManager::FIngestAssetCreator::RemoveAssetsByPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 704 · function

```
bool UE::CaptureManager::FIngestAssetCreator::RemoveAssetsByPath(const FString & InPackagePath)
```

AST · строки 704–726

```
706 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
708 Объявляет — TArray<FAssetData> AssetData;
709 Вызывает AssetRegistry.GetAssetsByPath(*(InPackagePath), AssetData)
711 Если (AssetData.IsEmpty())
713   Возвращает true
716 Объявляет — const int32 DeletedCount = ObjectTools::DeleteAssets(AssetData, false);
717 Если (DeletedCount != AssetData.Num())
719   Вызывает UE_LOGF(LogIngestAssetCreator, Warning, "RemoveAssetsByPath: deleted %d of %d assets at '%ls'", DeletedCount, AssetData.Num(), *InPackagePath )
722   Возвращает false
725 Возвращает true
```

<a id="sym-858908"></a>

## UE::CaptureManager::FIngestAssetCreator::GetAssetIfExists

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 728 · function

```
UObject * UE::CaptureManager::FIngestAssetCreator::GetAssetIfExists(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 728–736

```
730 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
732 Объявляет — TArray<FAssetData> AssetData;
733 Вызывает AssetRegistry.GetAssetsByPackageName(*(InTargetPackagePath / InAssetName), AssetData)
735 Возвращает !AssetData.IsEmpty() ? AssetData[0].GetAsset() : nullptr
```

<a id="sym-858909"></a>

## UE::CaptureManager::FIngestAssetCreator::GetOrCreateAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 738 · function

```
UObject * UE::CaptureManager::FIngestAssetCreator::GetOrCreateAsset(const FString & InTargetPackagePath,const FString & InAssetName,UClass * InClass)
```

AST · строки 738–748

```
740 Если (UObject* FoundAsset = GetAssetIfExists(InTargetPackagePath, InAssetName))
742   Возвращает FoundAsset
744 Иначе
746   Возвращает CreateAsset(InTargetPackagePath, InAssetName, InClass)
```

<a id="sym-858910"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Private/IngestAssetCreator.cpp, строка 750 · function

```
UObject * UE::CaptureManager::FIngestAssetCreator::CreateAsset(const FString & InTargetPackagePath,const FString & InAssetName,UClass * InClass)
```

AST · строки 750–754

```
752 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
753 Возвращает AssetTools.CreateAsset(InAssetName, InTargetPackagePath, InClass, nullptr)
```

<a id="sym-858911"></a>

## FAssetCreationError::FAssetCreationError

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/DataIngestCoreError.h, строка 25 · prototype

```
UE_API FAssetCreationError::FAssetCreationError(FText InMessage,EAssetCreationError InError=EAssetCreationError::InternalError)
```

[Разбор связанной реализации](symbols-0859.md#sym-858883)

<a id="sym-858912"></a>

## FAssetCreationError::GetMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/DataIngestCoreError.h, строка 28 · prototype

```
UE_API const FText & FAssetCreationError::GetMessage() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858884)

Комментарий исходника

```
Get the error message.
```

<a id="sym-858913"></a>

## FAssetCreationError::GetError

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/DataIngestCoreError.h, строка 31 · prototype

```
UE_API EAssetCreationError FAssetCreationError::GetError() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858885)

Комментарий исходника

```
Get the error type.
```

<a id="sym-858914"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAssets_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 126 · prototype

```
UE_API TArray<FCaptureDataAssetInfo> UE::CaptureManager::FIngestAssetCreator::CreateAssets_GameThread(const TArray<FCreateAssetsData> & InOutCreateAssetDataList,FPerTakeCallback InPerTakeCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858887)

Комментарий исходника

```
Creates assets from asset data.
```

<a id="sym-858915"></a>

## UE::CaptureManager::FIngestAssetCreator::GetAssetIfExists

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 130 · prototype

```
UE_API UObject * UE::CaptureManager::FIngestAssetCreator::GetAssetIfExists(const FString & InTargetPackagePath,const FString & InAssetName)
```

[Разбор связанной реализации](symbols-0859.md#sym-858908)

Комментарий исходника

```
Gets an asset if it exists.
```

<a id="sym-858916"></a>

## UE::CaptureManager::FIngestAssetCreator::GetAssetIfExists

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 133 · function

```
TReturnType * UE::CaptureManager::FIngestAssetCreator::GetAssetIfExists(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 133–136

```
135 Возвращает Cast<TReturnType>(GetAssetIfExists(InTargetPackagePath, InAssetName))
```

<a id="sym-858917"></a>

## UE::CaptureManager::FIngestAssetCreator::GetOrCreateAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 140 · function

```
TReturnType * UE::CaptureManager::FIngestAssetCreator::GetOrCreateAsset(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 140–143

```
142 Возвращает Cast<TReturnType>(GetOrCreateAsset(InTargetPackagePath, InAssetName, TReturnType::StaticClass()))
```

<a id="sym-858918"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 147 · function

```
TReturnType * UE::CaptureManager::FIngestAssetCreator::CreateAsset(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 147–150

```
149 Возвращает Cast<TReturnType>(CreateAsset(InTargetPackagePath, InAssetName, TReturnType::StaticClass()))
```

<a id="sym-858919"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateTakeAssets_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 153 · prototype

```
UE_API void UE::CaptureManager::FIngestAssetCreator::CreateTakeAssets_GameThread(const TArray<FCreateAssetsData> & InOutCreateAssetsData,const FPerTakeCallback & InPerTakeCallback,TArray<FCaptureDataAssetInfo> & OutTakes)
```

[Разбор связанной реализации](symbols-0859.md#sym-858889)

<a id="sym-858920"></a>

## UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 157 · prototype

```
UE_API void UE::CaptureManager::FIngestAssetCreator::VerifyIngestedData_GameThread(const TArray<FCreateAssetsData> & InCreateAssetsData,const TArray<FCaptureDataAssetInfo> & InCreatedTakes,const FPerTakeCallback & InPerTakeCallback)
```

[Разбор связанной реализации](symbols-0859.md#sym-858898)

<a id="sym-858921"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateTakeAssetViews_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 161 · prototype

```
UE_API TValueOrError<void,FText> UE::CaptureManager::FIngestAssetCreator::CreateTakeAssetViews_GameThread(const FCreateAssetsData & InCreateAssetDate,FCaptureDataAssetInfo & OutTake)
```

[Разбор связанной реализации](symbols-0859.md#sym-858890)

<a id="sym-858922"></a>

## UE::CaptureManager::FIngestAssetCreator::AssignAudioAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 165 · prototype

```
UE_API FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::AssignAudioAsset(const FCreateAssetsData::FAudioData & AudioClip,const TObjectPtr<UAssetImportTask> & InAssetImportTask,FCaptureDataAssetInfo & OutTake)
```

[Разбор связанной реализации](symbols-0859.md#sym-858892)

Комментарий исходника

```
Adds audio asset to capture data asset info.
```

<a id="sym-858923"></a>

## UE::CaptureManager::FIngestAssetCreator::RemoveAssetsByPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 171 · prototype

```
UE_API bool UE::CaptureManager::FIngestAssetCreator::RemoveAssetsByPath(const FString & InPackagePath)
```

[Разбор связанной реализации](symbols-0859.md#sym-858907)

Комментарий исходника

```
Deletes all assets at the specified package path.
 Returns true if all assets were deleted (or none existed), false if any deletion failed.
```

<a id="sym-858924"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateTimecodeString

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 174 · prototype

```
UE_API FString UE::CaptureManager::FIngestAssetCreator::CreateTimecodeString(FTimecode InTimecode,FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0859.md#sym-858893)

Комментарий исходника

```
Converts timecode to string.
```

<a id="sym-858925"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAssetPathString

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 177 · prototype

```
UE_API FString UE::CaptureManager::FIngestAssetCreator::CreateAssetPathString(const UAssetImportTask * InAssetImportTask)
```

[Разбор связанной реализации](symbols-0859.md#sym-858894)

Комментарий исходника

```
Creates asset path from import task.
```

<a id="sym-858926"></a>

## UE::CaptureManager::FIngestAssetCreator::StampWithTakeMetadataTimecode

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 180 · prototype

```
UE_API void UE::CaptureManager::FIngestAssetCreator::StampWithTakeMetadataTimecode(const FCreateAssetsData::FAudioData & InAudioClip,const UAssetImportTask * InAssetImportTask,USoundWave * OutSoundWave)
```

[Разбор связанной реализации](symbols-0859.md#sym-858895)

Комментарий исходника

```
Adds timecode to soundwave asset.
```

<a id="sym-858927"></a>

## UE::CaptureManager::FIngestAssetCreator::IsValidAudioTimecodeRate

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 183 · prototype

```
UE_API bool UE::CaptureManager::FIngestAssetCreator::IsValidAudioTimecodeRate(FFrameRate InTimecodeRate,uint32 InNumSamplesPerSecond)
```

[Разбор связанной реализации](symbols-0859.md#sym-858896)

Комментарий исходника

```
Checks whether timecode rate is valid.
```

<a id="sym-858928"></a>

## UE::CaptureManager::FIngestAssetCreator::PrepareSoundWave

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 186 · prototype

```
UE_API void UE::CaptureManager::FIngestAssetCreator::PrepareSoundWave(const FCreateAssetsData::FAudioData & InAudioClip,const UAssetImportTask * InAssetImportTask,USoundWave * OutSoundWave)
```

[Разбор связанной реализации](symbols-0859.md#sym-858897)

Комментарий исходника

```
Creates sound wave asset.
```

<a id="sym-858929"></a>

## UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeAssets_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 189 · prototype

```
UE_API FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeAssets_GameThread(const FCreateAssetsData & InCreateAssetsData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858901)

<a id="sym-858930"></a>

## UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeStruct_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 190 · prototype

```
UE_API FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::CheckCreatedTakeStruct_GameThread(const FCaptureDataAssetInfo & InCreatedTakeStruct)
```

[Разбор связанной реализации](symbols-0859.md#sym-858902)

<a id="sym-858931"></a>

## UE::CaptureManager::FIngestAssetCreator::RemoveTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 193 · prototype

```
UE_API void UE::CaptureManager::FIngestAssetCreator::RemoveTakes(TArray<int32> InTakesToRemove,TArray<FCaptureDataAssetInfo> & OutTakeList)
```

[Разбор связанной реализации](symbols-0859.md#sym-858905)

Комментарий исходника

```
Deletes specified takes from take list.
```

<a id="sym-858932"></a>

## UE::CaptureManager::FIngestAssetCreator::CheckTakeAssets

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 197 · prototype

```
UE_API FAssetCreationResult UE::CaptureManager::FIngestAssetCreator::CheckTakeAssets(const FCaptureDataAssetInfo & InTake)
```

[Разбор связанной реализации](symbols-0859.md#sym-858906)

Комментарий исходника

```
Checks validity of assets in the take.
```

<a id="sym-858933"></a>

## UE::CaptureManager::FIngestAssetCreator::GetOrCreateAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 199 · prototype

```
UE_API UObject * UE::CaptureManager::FIngestAssetCreator::GetOrCreateAsset(const FString & InTargetPackagePath,const FString & InAssetName,UClass * InClass)
```

[Разбор связанной реализации](symbols-0859.md#sym-858909)

<a id="sym-858934"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 200 · prototype

```
UE_API UObject * UE::CaptureManager::FIngestAssetCreator::CreateAsset(const FString & InTargetPackagePath,const FString & InAssetName,UClass * InClass)
```

[Разбор связанной реализации](symbols-0859.md#sym-858910)

<a id="sym-858935"></a>

## UE::CaptureManager::FIngestAssetCreator::CreateImageSequenceAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/Public/IngestAssetCreator.h, строка 202 · prototype

```
UE_API TValueOrError<TObjectPtr<class UImgMediaSource>,FText> UE::CaptureManager::FIngestAssetCreator::CreateImageSequenceAsset(const FString & InPackagePath,const FCreateAssetsData::FImageSequenceData & InImageSequenceData)
```

[Разбор связанной реализации](symbols-0859.md#sym-858891)

<a id="sym-858936"></a>

## UE::CaptureManager::Private::GetExportServerErrorMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 18 · function

```
FString UE::CaptureManager::Private::GetExportServerErrorMessage(const FLiveLinkHubExportServer::EServerError InServerError)
```

AST · строки 18–37

```
20 Операция — using EServerError = FLiveLinkHubExportServer::EServerError;
22 Выбор ветви — switch (InServerError)
24   Ветка EServerError::NotRunning
25     Возвращает TEXT("Server not running")
27   Ветка EServerError::InvalidIPAddress
28     Возвращает TEXT("Invalid IP address")
30   Ветка EServerError::InvalidPort
31     Возвращает TEXT("Invalid port")
33   Ветка default
34     Вызывает check(false)
35     Возвращает TEXT("Unknown error")
```

<a id="sym-858937"></a>

## UE::CaptureManager::FDiscoveryResponder::GetExportServerInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 43 · function

```
TValueOrError<FLiveLinkHubExportServer::FServerInfo,FLiveLinkHubExportServer::EServerError> UE::CaptureManager::FDiscoveryResponder::GetExportServerInfo()
```

AST · строки 43–47

```
45 Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
46 Возвращает LiveLinkHubExportServerModule.GetExportServerInfo()
```

<a id="sym-858938"></a>

## UE::CaptureManager::FDiscoveryResponder::GetWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 49 · function

```
TSharedRef<FLiveLinkHubWorkerManager> UE::CaptureManager::FDiscoveryResponder::GetWorkerManager()
```

AST · строки 49–53

```
51 Объявляет — FLiveLinkHubWorkerManagerModule& LiveLinkHubWorkerManagerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubWorkerManagerModule>("LiveLinkHubWorkerManager");
52 Возвращает LiveLinkHubWorkerManagerModule.GetManager()
```

<a id="sym-858939"></a>

## UE::CaptureManager::FDiscoveryResponder::FDiscoveryResponder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 56 · function

```
UE::CaptureManager::FDiscoveryResponder::FDiscoveryResponder()
```

AST · строки 56–72

```
57 Инициализирует — : Manager(GetWorkerManager()) , bStarted(false)
60 Операция — using FServerInfo = FLiveLinkHubExportServer::FServerInfo;
61 Операция — using EServerError = FLiveLinkHubExportServer::EServerError;
63 Записывает в HostName значение GetLocalHostNameChecked()
64 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("DiscoveryResponder") .Handling<FDiscoveryRequest>(this, &FDiscoveryResponder::HandleDiscoveryRequest) .ReceivingOnAnyThread()
69 Вызывает MessageEndpoint->Subscribe<FDiscoveryRequest>()
71 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDiscoveryResponder::StartDiscoveryResponder)
```

<a id="sym-858940"></a>

## UE::CaptureManager::FDiscoveryResponder::~FDiscoveryResponder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 74 · function

```
UE::CaptureManager::FDiscoveryResponder::~FDiscoveryResponder()
```

AST · строки 74–79

```
76 Вызывает MessageEndpoint->Unsubscribe()
78 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
```

<a id="sym-858941"></a>

## UE::CaptureManager::FDiscoveryResponder::HandleDiscoveryRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 81 · function

```
void UE::CaptureManager::FDiscoveryResponder::HandleDiscoveryRequest(const FDiscoveryRequest & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 81–119

```
86 Если (!bStarted)
88   Завершает вызов без значения
91 Если (InRequest.MessageVersion != 1)
93   Завершает вызов без значения
96 Операция — using FServerInfo = FLiveLinkHubExportServer::FServerInfo;
97 Операция — using EServerError = FLiveLinkHubExportServer::EServerError;
99 Если (!CachedServerInfo.IsSet())
101   Объявляет — TValueOrError<FServerInfo, EServerError> Info = GetExportServerInfo();
102   Если (Info.HasError())
104     Вызывает CachedServerInfo.Reset()
105     Завершает вызов без значения
108   Записывает в CachedServerInfo значение Info.StealValue()
111 Объявляет — FDiscoveryResponse* Response = FMessageEndpoint::MakeMessage<FDiscoveryResponse>();
112 Записывает в Response->ExportPort значение CachedServerInfo.GetValue().Port
113 Записывает в Response->IPAddress значение CachedServerInfo.GetValue().IPAddress
114 Записывает в Response->HostName значение HostName
116 Вызывает Manager->SendDiscoveryResponse(Response, InContext->GetSender())
118 Вызывает UE_LOGF(LogLiveLinkHubDiscoveryEditor, Verbose, "Discovery request from %ls with endpoint ID: %ls", *InRequest.HostName, *InContext->GetSender().ToString())
```

<a id="sym-858942"></a>

## UE::CaptureManager::FDiscoveryResponder::StartDiscoveryResponder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.cpp, строка 121 · function

```
void UE::CaptureManager::FDiscoveryResponder::StartDiscoveryResponder()
```

AST · строки 121–133

```
123 Записывает в bStarted значение true
125 Объявляет — TValueOrError<FLiveLinkHubExportServer::FServerInfo, FLiveLinkHubExportServer::EServerError> Info = GetExportServerInfo();
126 Если (Info.HasError())
128   Вызывает CachedServerInfo.Reset()
129   Завершает вызов без значения
132 Записывает в CachedServerInfo значение Info.StealValue()
```

<a id="sym-858943"></a>

## UE::CaptureManager::FDiscoveryResponder::FDiscoveryResponder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.h, строка 21 · prototype

```
UE::CaptureManager::FDiscoveryResponder::FDiscoveryResponder()
```

[Разбор связанной реализации](symbols-0859.md#sym-858939)

<a id="sym-858944"></a>

## UE::CaptureManager::FDiscoveryResponder::~FDiscoveryResponder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.h, строка 22 · prototype

```
UE::CaptureManager::FDiscoveryResponder::~FDiscoveryResponder()
```

[Разбор связанной реализации](symbols-0859.md#sym-858940)

<a id="sym-858945"></a>

## UE::CaptureManager::FDiscoveryResponder::GetExportServerInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.h, строка 26 · prototype

```
TValueOrError<FLiveLinkHubExportServer::FServerInfo,FLiveLinkHubExportServer::EServerError> UE::CaptureManager::FDiscoveryResponder::GetExportServerInfo()
```

[Разбор связанной реализации](symbols-0859.md#sym-858937)

<a id="sym-858946"></a>

## UE::CaptureManager::FDiscoveryResponder::GetWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.h, строка 27 · prototype

```
TSharedRef<FLiveLinkHubWorkerManager> UE::CaptureManager::FDiscoveryResponder::GetWorkerManager()
```

[Разбор связанной реализации](symbols-0859.md#sym-858938)

<a id="sym-858947"></a>

## UE::CaptureManager::FDiscoveryResponder::HandleDiscoveryRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.h, строка 29 · prototype

```
void UE::CaptureManager::FDiscoveryResponder::HandleDiscoveryRequest(const FDiscoveryRequest & InRequest,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0859.md#sym-858941)

<a id="sym-858948"></a>

## UE::CaptureManager::FDiscoveryResponder::StartDiscoveryResponder

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/DiscoveryResponder.h, строка 34 · prototype

```
void UE::CaptureManager::FDiscoveryResponder::StartDiscoveryResponder()
```

[Разбор связанной реализации](symbols-0859.md#sym-858942)

<a id="sym-858949"></a>

## FLiveLinkHubDiscoveryEditor::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/LiveLinkHubDiscoveryEditorModule.cpp, строка 7 · function

```
void FLiveLinkHubDiscoveryEditor::StartupModule()
```

AST · строки 7–10

```
9 Записывает в DiscoveryResponder значение MakeUnique<UE::CaptureManager::FDiscoveryResponder>()
```

<a id="sym-858950"></a>

## FLiveLinkHubDiscoveryEditor::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/LiveLinkHubDiscoveryEditorModule.cpp, строка 11 · function

```
void FLiveLinkHubDiscoveryEditor::ShutdownModule()
```

Передаёт управление DiscoveryResponder.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает DiscoveryResponder.Reset()
```

<a id="sym-858951"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/LiveLinkHubDiscoveryEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FLiveLinkHubDiscoveryEditor,LiveLinkHubDiscoveryEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-858952"></a>

## FLiveLinkHubDiscoveryEditor::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/LiveLinkHubDiscoveryEditorModule.h, строка 15 · prototype

```
void FLiveLinkHubDiscoveryEditor::StartupModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858949)

<a id="sym-858953"></a>

## FLiveLinkHubDiscoveryEditor::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/Private/LiveLinkHubDiscoveryEditorModule.h, строка 16 · prototype

```
void FLiveLinkHubDiscoveryEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858950)

<a id="sym-858954"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkHubExportServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-858955"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::FLiveLinkHubClientExportRunner

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 21 · prototype

```
FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::FLiveLinkHubClientExportRunner(FLiveLinkHubExportServer & InExportServer,TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient)
```

[Разбор связанной реализации](symbols-0859.md#sym-858969)

<a id="sym-858956"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 26 · prototype

```
uint32 FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run()
```

[Разбор связанной реализации](symbols-0859.md#sym-858970)

<a id="sym-858957"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 27 · prototype

```
void FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Stop()
```

[Разбор связанной реализации](symbols-0859.md#sym-858973)

<a id="sym-858958"></a>

## FLiveLinkHubExportServer::FLiveLinkHubExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 34 · function

```
FLiveLinkHubExportServer::FLiveLinkHubExportServer()
```

AST · строки 34–38

```
35 Инициализирует — : TcpServer(MakeShared<UE::CaptureManager::FTcpServer>(UE::CaptureManager::Private::MaxNumberOfClients))
37 Вызывает TcpServer->SetConnectionHandler(UE::CaptureManager::FTcpServer::FConnectionHandler::CreateRaw(this, &FLiveLinkHubExportServer::OnConnectionChanged))
```

<a id="sym-858959"></a>

## FLiveLinkHubExportServer::~FLiveLinkHubExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 40 · prototype

```
FLiveLinkHubExportServer::~FLiveLinkHubExportServer()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-858960"></a>

## FLiveLinkHubExportServer::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 42 · function

```
bool FLiveLinkHubExportServer::Start()
```

Возвращает результат Start с аргументами UE::CaptureManager::Private::DefaultExportServerPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Start(UE::CaptureManager::Private::DefaultExportServerPort)
```

<a id="sym-858961"></a>

## FLiveLinkHubExportServer::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 47 · function

```
bool FLiveLinkHubExportServer::Start(uint16 InPort)
```

AST · строки 47–59

```
49 Объявляет — using namespace UE::CaptureManager;
51 Объявляет — TProtocolResult<uint16> SuccessPort = TcpServer->Start(InPort);
53 Если (SuccessPort.HasValue())
55   Вызывает UE_LOGF(LogLiveLinkHubExportServer, Display, "LiveLink Hub ingest server running on port %d", SuccessPort.GetValue())
58 Возвращает SuccessPort.HasValue()
```

<a id="sym-858962"></a>

## FLiveLinkHubExportServer::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 61 · function

```
bool FLiveLinkHubExportServer::Stop()
```

AST · строки 61–73

```
63 Объявляет — using namespace UE::CaptureManager;
65 Объявляет — TProtocolResult<void> StopResult = TcpServer->Stop();
67 Если (StopResult.HasValue())
69   Вызывает UE_LOGF(LogLiveLinkHubExportServer, Display, "LiveLink Hub ingest server stopped")
72 Возвращает StopResult.HasValue()
```

<a id="sym-858963"></a>

## FLiveLinkHubExportServer::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 75 · function

```
bool FLiveLinkHubExportServer::IsRunning() const
```

AST · строки 75–78

```
77 Возвращает (TcpServer && TcpServer->IsRunning())
```

<a id="sym-858964"></a>

## FLiveLinkHubExportServer::GetServerInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 80 · function

```
TValueOrError<FLiveLinkHubExportServer::FServerInfo,FLiveLinkHubExportServer::EServerError> FLiveLinkHubExportServer::GetServerInfo() const
```

AST · строки 80–111

```
82 Если (!(TcpServer && TcpServer->IsRunning()))
84   Возвращает MakeError(EServerError::NotRunning)
87 Объявляет — const int32 PortNumberSigned = TcpServer->GetPort();
88 Объявляет — const bool bPortIsInRange = PortNumberSigned >= TNumericLimits<uint16>::Min() && PortNumberSigned <= TNumericLimits<uint16>::Max();
90 Если (!ensure(bPortIsInRange))
92   Возвращает MakeError(EServerError::InvalidPort)
95 Объявляет — const uint16 PortNumber = static_cast<uint16>(PortNumberSigned);
97 Объявляет — TOptional<FString> LocalIPAddress = UE::CaptureManager::GetLocalIpAddress();
99 Если (!LocalIPAddress)
101   Возвращает MakeError(EServerError::InvalidIPAddress)
104 Объявляет — FServerInfo ServerInfo { .IPAddress = MoveTemp(*LocalIPAddress), .Port = PortNumber };
110 Возвращает MakeValue(MoveTemp(ServerInfo))
```

<a id="sym-858965"></a>

## FLiveLinkHubExportServer::RegisterFileDownloadHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 113 · function

```
void FLiveLinkHubExportServer::RegisterFileDownloadHandler(FString InClientId,FFileDataHandler InFileDataHandler)
```

AST · строки 113–118

```
115 Объявляет — FScopeLock Lock(&HandlersMutex);
117 Вызывает Handlers.Add(MoveTemp(InClientId), MoveTemp(InFileDataHandler))
```

<a id="sym-858966"></a>

## FLiveLinkHubExportServer::UnregisterFileDownloadHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 120 · function

```
void FLiveLinkHubExportServer::UnregisterFileDownloadHandler(FString InClientId)
```

AST · строки 120–128

```
122 Объявляет — FScopeLock Lock(&HandlersMutex);
124 Если (Handlers.Contains(InClientId))
126   Вызывает Handlers.Remove(InClientId)
```

<a id="sym-858967"></a>

## FLiveLinkHubExportServer::OnConnectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 130 · function

```
void FLiveLinkHubExportServer::OnConnectionChanged(TWeakPtr<UE::CaptureManager::FTcpClientHandler> InClient,bool bIsConnected)
```

AST · строки 130–158

```
132 Объявляет — using namespace UE::CaptureManager;
134 Объявляет — FScopeLock Lock(&Mutex);
136 Объявляет — TSharedPtr<FTcpClientHandler> Client = InClient.Pin();
138 Объявляет — const FString& Endpoint = Client->GetEndpoint();
139 Если (bIsConnected)
141   Объявляет — TUniquePtr<FLiveLinkHubClientExportRunner>& Runner = Runners.Add(Endpoint, MakeUnique<FLiveLinkHubClientExportRunner>(*this, Client));
143   Объявляет — TUniquePtr<FRunnableThread> Thread;
144   Вызывает Thread.Reset(FRunnableThread::Create(Runner.Get(), TEXT("Upload Data Runner"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
146   Вызывает Threads.Add(Endpoint, MoveTemp(Thread))
148 Иначе
150   Вызывает checkf(Threads.Contains(Endpoint), TEXT("Client can't be disconnected as it doesn't exist."))
152   Объявляет — TUniquePtr<FRunnableThread>& Thread = Threads[Endpoint];
153   Вызывает Thread->Kill(true)
155   Вызывает Threads.Remove(Endpoint)
156   Вызывает Runners.Remove(Endpoint)
```

<a id="sym-858968"></a>

## FLiveLinkHubExportServer::HandleFileData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 160 · function

```
bool FLiveLinkHubExportServer::HandleFileData(TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient,FUploadDataHeader Header)
```

AST · строки 160–179

```
162 Объявляет — FString ClientId = Header.ClientId.ToString();
164 Объявляет — FFileDataHandler Handler;
167 Объявляет — FScopeLock Lock(&HandlersMutex);
168 Объявляет — FFileDataHandler* FoundHandler = Handlers.Find(ClientId);
170 Если (!FoundHandler)
172   Возвращает false
175 Записывает в Handler значение *FoundHandler
178 Возвращает Handler.Execute(MoveTemp(Header), MoveTemp(InClient))
```

<a id="sym-858969"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::FLiveLinkHubClientExportRunner

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 181 · function

```
FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::FLiveLinkHubClientExportRunner(FLiveLinkHubExportServer & InExportServer,TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient)
```

Границы Ctags · строки 181–187

```
186 Пустое тело функции.
```

<a id="sym-858970"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 189 · function

```
uint32 FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run()
```

Границы Ctags · строки 189–236

```
191 Объявляет — using namespace UE::CaptureManager;
193 Вызывает check(Client)
194 Вызывает check(ExportServer.TcpServer)
196 Объявляет — bool bLocalRunning = true;
198 Вызывает bIsRunning.store(bLocalRunning)
200 Цикл с условием — while (bLocalRunning)
202   Объявляет — FTcpConnectionReader Reader(*Client);
203   Объявляет — FUploadResult<FUploadDataHeader> HeaderResult = FUploadDataMessage::DeserializeHeader(Reader);
204   Если (HeaderResult.HasError())
206     Вызывает Async(EAsyncExecution::LargeThreadPool, [Server = ExportServer.TcpServer, Endpoint = Client->GetEndpoint()]() { Server->DisconnectClient(Endpoint); } )
212     Выходит из ближайшего цикла или switch — break;
215   Объявляет — FUploadDataHeader Header = HeaderResult.StealValue();
218   Объявляет — const bool bFileDataHandled = ExportServer.HandleFileData(Client, MoveTemp(Header));
220   Если (!bFileDataHandled)
222     Вызывает Async(EAsyncExecution::LargeThreadPool, [Server = ExportServer.TcpServer, Endpoint = Client->GetEndpoint()]() { Server->DisconnectClient(Endpoint); } )
228     Выходит из ближайшего цикла или switch — break;
231   Записывает в bLocalRunning значение bIsRunning.load()
234 Вызывает Stop()
235 Возвращает 0
```

<a id="sym-858971"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run::__anon71ea936c0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 208 · function

```
FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run::__anon71ea936c0102()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [Server = ExportServer.TcpServer, Endpoint = Client->GetEndpoint()]
209 Вызывает Server->DisconnectClient(Endpoint)
```

<a id="sym-858972"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run::__anon71ea936c0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 224 · function

```
FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Run::__anon71ea936c0202()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [Server = ExportServer.TcpServer, Endpoint = Client->GetEndpoint()]
225 Вызывает Server->DisconnectClient(Endpoint)
```

<a id="sym-858973"></a>

## FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServer.cpp, строка 238 · function

```
void FLiveLinkHubExportServer::FLiveLinkHubClientExportRunner::Stop()
```

Передаёт управление bIsRunning.store с аргументами false. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 238–241

```
240 Вызывает bIsRunning.store(false)
```

<a id="sym-858974"></a>

## FLiveLinkHubExportServerModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 5 · function

```
void FLiveLinkHubExportServerModule::StartupModule()
```

AST · строки 5–8

```
7 Записывает в ExportServer значение MakeShared<FLiveLinkHubExportServer>()
```

<a id="sym-858975"></a>

## FLiveLinkHubExportServerModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 10 · function

```
void FLiveLinkHubExportServerModule::ShutdownModule()
```

AST · строки 10–14

```
12 Вызывает StopExportServer()
13 Записывает в ExportServer значение nullptr
```

<a id="sym-858976"></a>

## FLiveLinkHubExportServerModule::StartExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 16 · function

```
bool FLiveLinkHubExportServerModule::StartExportServer(uint16 InPort)
```

Возвращает результат ExportServer->Start с аргументами InPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает ExportServer->Start(InPort)
```

<a id="sym-858977"></a>

## FLiveLinkHubExportServerModule::StopExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 21 · function

```
bool FLiveLinkHubExportServerModule::StopExportServer()
```

Возвращает результат ExportServer->Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ExportServer->Stop()
```

<a id="sym-858978"></a>

## FLiveLinkHubExportServerModule::IsExportServerRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 26 · function

```
bool FLiveLinkHubExportServerModule::IsExportServerRunning() const
```

Возвращает результат ExportServer->IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает ExportServer->IsRunning()
```

<a id="sym-858979"></a>

## FLiveLinkHubExportServerModule::GetExportServerInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 31 · function

```
TValueOrError<FLiveLinkHubExportServer::FServerInfo,FLiveLinkHubExportServer::EServerError> FLiveLinkHubExportServerModule::GetExportServerInfo() const
```

Возвращает результат ExportServer->GetServerInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ExportServer->GetServerInfo()
```

<a id="sym-858980"></a>

## FLiveLinkHubExportServerModule::RegisterExportServerHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 36 · function

```
void FLiveLinkHubExportServerModule::RegisterExportServerHandler(FString InClientId,FLiveLinkHubExportServer::FFileDataHandler InFileDataHandler)
```

AST · строки 36–40

```
39 Вызывает ExportServer->RegisterFileDownloadHandler(MoveTemp(InClientId), MoveTemp(InFileDataHandler))
```

<a id="sym-858981"></a>

## FLiveLinkHubExportServerModule::UnregisterExportServerHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Private/LiveLinkHubExportServerModule.cpp, строка 42 · function

```
void FLiveLinkHubExportServerModule::UnregisterExportServerHandler(FString InClientId)
```

AST · строки 42–45

```
44 Вызывает ExportServer->UnregisterFileDownloadHandler(MoveTemp(InClientId))
```

<a id="sym-858982"></a>

## FLiveLinkHubExportServer::FLiveLinkHubExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 34 · prototype

```
UE_API FLiveLinkHubExportServer::FLiveLinkHubExportServer()
```

[Разбор связанной реализации](symbols-0859.md#sym-858958)

<a id="sym-858983"></a>

## FLiveLinkHubExportServer::~FLiveLinkHubExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 35 · prototype

```
UE_API FLiveLinkHubExportServer::~FLiveLinkHubExportServer()
```

[Разбор связанной реализации](symbols-0859.md#sym-858959)

<a id="sym-858984"></a>

## FLiveLinkHubExportServer::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 37 · prototype

```
UE_API bool FLiveLinkHubExportServer::Start()
```

[Разбор связанной реализации](symbols-0859.md#sym-858960)

<a id="sym-858985"></a>

## FLiveLinkHubExportServer::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 38 · prototype

```
UE_API bool FLiveLinkHubExportServer::Start(uint16 InPort)
```

[Разбор связанной реализации](symbols-0859.md#sym-858961)

<a id="sym-858986"></a>

## FLiveLinkHubExportServer::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 39 · prototype

```
UE_API bool FLiveLinkHubExportServer::Stop()
```

[Разбор связанной реализации](symbols-0859.md#sym-858962)

<a id="sym-858987"></a>

## FLiveLinkHubExportServer::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 41 · prototype

```
UE_API bool FLiveLinkHubExportServer::IsRunning() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858963)

<a id="sym-858988"></a>

## FLiveLinkHubExportServer::GetServerInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 43 · prototype

```
UE_API TValueOrError<FServerInfo,EServerError> FLiveLinkHubExportServer::GetServerInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-858989"></a>

## FLiveLinkHubExportServer::RegisterFileDownloadHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 45 · prototype

```
UE_API void FLiveLinkHubExportServer::RegisterFileDownloadHandler(FString InClientId,FFileDataHandler InFileDataHandler)
```

[Разбор связанной реализации](symbols-0859.md#sym-858965)

<a id="sym-858990"></a>

## FLiveLinkHubExportServer::UnregisterFileDownloadHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 46 · prototype

```
UE_API void FLiveLinkHubExportServer::UnregisterFileDownloadHandler(FString InClientId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858966)

<a id="sym-858991"></a>

## FLiveLinkHubExportServer::OnConnectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 52 · prototype

```
UE_API void FLiveLinkHubExportServer::OnConnectionChanged(TWeakPtr<UE::CaptureManager::FTcpClientHandler> InClient,bool bIsConnected)
```

[Разбор связанной реализации](symbols-0859.md#sym-858967)

<a id="sym-858992"></a>

## FLiveLinkHubExportServer::HandleFileData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServer.h, строка 53 · prototype

```
UE_API bool FLiveLinkHubExportServer::HandleFileData(TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient,FUploadDataHeader Header)
```

[Разбор связанной реализации](symbols-0859.md#sym-858968)

<a id="sym-858993"></a>

## FLiveLinkHubExportServerModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 16 · prototype

```
UE_API void FLiveLinkHubExportServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858974)

<a id="sym-858994"></a>

## FLiveLinkHubExportServerModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 17 · prototype

```
UE_API void FLiveLinkHubExportServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0859.md#sym-858975)

<a id="sym-858995"></a>

## FLiveLinkHubExportServerModule::StartExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 19 · prototype

```
UE_API bool FLiveLinkHubExportServerModule::StartExportServer(uint16 InPort)
```

[Разбор связанной реализации](symbols-0859.md#sym-858976)

<a id="sym-858996"></a>

## FLiveLinkHubExportServerModule::StopExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 20 · prototype

```
UE_API bool FLiveLinkHubExportServerModule::StopExportServer()
```

[Разбор связанной реализации](symbols-0859.md#sym-858977)

<a id="sym-858997"></a>

## FLiveLinkHubExportServerModule::IsExportServerRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 21 · prototype

```
UE_API bool FLiveLinkHubExportServerModule::IsExportServerRunning() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858978)

<a id="sym-858998"></a>

## FLiveLinkHubExportServerModule::GetExportServerInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 23 · prototype

```
UE_API TValueOrError<FLiveLinkHubExportServer::FServerInfo,FLiveLinkHubExportServer::EServerError> FLiveLinkHubExportServerModule::GetExportServerInfo() const
```

[Разбор связанной реализации](symbols-0859.md#sym-858979)

<a id="sym-858999"></a>

## FLiveLinkHubExportServerModule::RegisterExportServerHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 25 · prototype

```
UE_API void FLiveLinkHubExportServerModule::RegisterExportServerHandler(FString InClientId,FLiveLinkHubExportServer::FFileDataHandler InFileDataHandler)
```

[Разбор связанной реализации](symbols-0859.md#sym-858980)

<a id="sym-859000"></a>

## FLiveLinkHubExportServerModule::UnregisterExportServerHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/Public/LiveLinkHubExportServerModule.h, строка 26 · prototype

```
UE_API void FLiveLinkHubExportServerModule::UnregisterExportServerHandler(FString InClientId)
```

[Разбор связанной реализации](symbols-0859.md#sym-858981)

