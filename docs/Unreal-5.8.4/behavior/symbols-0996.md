# Записи 995001–996000

[По модулям](README.md) · [Предыдущий том](symbols-0995.md) · [Следующий том](symbols-0997.md)

<a id="sym-995001"></a>

## UE::Zen::ReceieveHttpUpgradeResponse

Source/Developer/Zen/Private/ZenClient.cpp, строка 73 · function

```
bool UE::Zen::ReceieveHttpUpgradeResponse(FSocket & Socket,FAnsiStringBuilderBase & Response)
```

AST · строки 73–106

```
75 Объявляет — static constexpr int32 MaxLineSize = 1024;
76 Объявляет — uint8 Buffer[MaxLineSize];
78 Цикл — for(;;)
80   Объявляет — int32 BytesRead = 0;
81   Вызывает Socket.Recv(Buffer, MaxLineSize, BytesRead, ESocketReceiveFlags::Peek)
83   Объявляет — FAnsiStringView BufferView(reinterpret_cast<const ANSICHAR*>(Buffer), BytesRead);
85   Объявляет — int32 LineEndIndex = 0;
86   Если (BufferView.FindChar('\n', LineEndIndex) && BytesRead > LineEndIndex)
88     Вызывает check(BufferView[LineEndIndex - 1] == '\r')
90     Если (Socket.Recv(Buffer, LineEndIndex + 1, BytesRead, ESocketReceiveFlags::None) == false)
92       Возвращает false
95     Вызывает check(BytesRead == LineEndIndex + 1)
97     Объявляет — FAnsiStringView Line = BufferView.Left(LineEndIndex - 1);
98     Если (Line.Len() == 0)
100       Возвращает true
103     Операция — Response << Line << ANSITEXTVIEW("\n")
```

<a id="sym-995002"></a>

## UE::Zen::ValidateHandshake

Source/Developer/Zen/Private/ZenClient.cpp, строка 108 · function

```
bool UE::Zen::ValidateHandshake(FAnsiStringView UpgradeResponse,FString & OutReason)
```

AST · строки 108–128

```
110 Объявляет — int32 NewLineIndex = 0;
111 Если (UpgradeResponse.FindChar('\n', NewLineIndex))
113   Объявляет — FAnsiStringView StatusLine = UpgradeResponse.Left(NewLineIndex);
114   Вызывает UpgradeResponse.RightChopInline(NewLineIndex + 1)
116   Если (StatusLine != ANSITEXTVIEW("HTTP/1.1 101 Switching Protocols"))
118     Объявляет — FUTF8ToTCHAR Str(StatusLine.GetData(), StatusLine.Len());
119     Записывает в OutReason значение Str.Get()
121     Возвращает false
127 Возвращает true
```

<a id="sym-995003"></a>

## UE::Zen::FZenWebSocketMessage::FZenWebSocketMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 162 · prototype

```
UE::Zen::FZenWebSocketMessage::FZenWebSocketMessage()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995004"></a>

## UE::Zen::FZenWebSocketMessage::MessageType

Source/Developer/Zen/Private/ZenClient.cpp, строка 164 · function

```
EZenWebSocketMessageType UE::Zen::FZenWebSocketMessage::MessageType() const
```

AST · строки 164–164

```
164 Возвращает MessageHeader.MessageType
```

<a id="sym-995005"></a>

## UE::Zen::FZenWebSocketMessage::SetMessageType

Source/Developer/Zen/Private/ZenClient.cpp, строка 165 · function

```
void UE::Zen::FZenWebSocketMessage::SetMessageType(EZenWebSocketMessageType InType)
```

Выполняет присваивание MessageHeader.MessageType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в MessageHeader.MessageType значение InType
```

<a id="sym-995006"></a>

## UE::Zen::FZenWebSocketMessage::MessageSize

Source/Developer/Zen/Private/ZenClient.cpp, строка 167 · function

```
uint64 UE::Zen::FZenWebSocketMessage::MessageSize() const
```

AST · строки 167–167

```
167 Возвращает MessageHeader.MessageSize
```

<a id="sym-995007"></a>

## UE::Zen::FZenWebSocketMessage::TotalSize

Source/Developer/Zen/Private/ZenClient.cpp, строка 168 · function

```
uint64 UE::Zen::FZenWebSocketMessage::TotalSize() const
```

AST · строки 168–168

```
168 Возвращает HeaderSize + MessageHeader.MessageSize
```

<a id="sym-995008"></a>

## UE::Zen::FZenWebSocketMessage::CorrelationId

Source/Developer/Zen/Private/ZenClient.cpp, строка 170 · function

```
uint32 UE::Zen::FZenWebSocketMessage::CorrelationId() const
```

AST · строки 170–170

```
170 Возвращает MessageHeader.CorrelationId
```

<a id="sym-995009"></a>

## UE::Zen::FZenWebSocketMessage::SetCorrelationId

Source/Developer/Zen/Private/ZenClient.cpp, строка 171 · function

```
void UE::Zen::FZenWebSocketMessage::SetCorrelationId(uint32 Id)
```

Выполняет присваивание MessageHeader.CorrelationId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–171

```
171 Записывает в MessageHeader.CorrelationId значение Id
```

<a id="sym-995010"></a>

## UE::Zen::FZenWebSocketMessage::Body

Source/Developer/Zen/Private/ZenClient.cpp, строка 173 · function

```
FCbPackage & UE::Zen::FZenWebSocketMessage::Body()
```

Границы Ctags · строки 173–173

```
173 Возвращает MessageBody
```

<a id="sym-995011"></a>

## UE::Zen::FZenWebSocketMessage::ConsumeBody

Source/Developer/Zen/Private/ZenClient.cpp, строка 174 · function

```
FCbPackage && UE::Zen::FZenWebSocketMessage::ConsumeBody()
```

Возвращает результат MoveTemp с аргументами MessageBody. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–174

```
174 Возвращает MoveTemp(MessageBody)
```

<a id="sym-995012"></a>

## UE::Zen::FZenWebSocketMessage::SetBody

Source/Developer/Zen/Private/ZenClient.cpp, строка 175 · function

```
void UE::Zen::FZenWebSocketMessage::SetBody(FCbPackage && Body)
```

AST · строки 175–175

```
175 Записывает в MessageBody значение MoveTemp(Body)
```

<a id="sym-995013"></a>

## UE::Zen::FZenWebSocketMessage::TryLoadHeader

Source/Developer/Zen/Private/ZenClient.cpp, строка 177 · prototype

```
bool UE::Zen::FZenWebSocketMessage::TryLoadHeader(FMemoryView HeaderView)
```

[Разбор связанной реализации](symbols-0996.md#sym-995016)

<a id="sym-995014"></a>

## UE::Zen::FZenWebSocketMessage::Save

Source/Developer/Zen/Private/ZenClient.cpp, строка 178 · prototype

```
void UE::Zen::FZenWebSocketMessage::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0996.md#sym-995017)

<a id="sym-995015"></a>

## UE::Zen::FZenWebSocketMessage::GenerateCorrelationId

Source/Developer/Zen/Private/ZenClient.cpp, строка 180 · function

```
uint32 UE::Zen::FZenWebSocketMessage::GenerateCorrelationId()
```

Возвращает результат NextCorrelationId.IncrementExchange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает NextCorrelationId.IncrementExchange()
```

<a id="sym-995016"></a>

## UE::Zen::FZenWebSocketMessage::TryLoadHeader

Source/Developer/Zen/Private/ZenClient.cpp, строка 192 · function

```
bool UE::Zen::FZenWebSocketMessage::TryLoadHeader(FMemoryView HeaderView)
```

AST · строки 192–208

```
194 Если (HeaderView.GetSize() < HeaderSize)
196   Возвращает false
199 Вызывает FMemory::Memcpy(&MessageHeader, HeaderView.GetData(), HeaderSize)
201 Объявляет — const bool bIsValidHeader = MessageHeader.Magic == FHeader::ExpectedMagic && MessageHeader.StatusCode > 0 && static_cast<uint8>(MessageHeader.MessageType) > static_cast<uint8>(EZenWebSocketMessageType::Invalid) && static_cast<uint8>(MessageHeader.MessageType) < static_cast<uint8>(EZenWebSocketMessageType::Count);
207 Возвращает bIsValidHeader
```

<a id="sym-995017"></a>

## UE::Zen::FZenWebSocketMessage::Save

Source/Developer/Zen/Private/ZenClient.cpp, строка 210 · function

```
void UE::Zen::FZenWebSocketMessage::Save(FArchive & Ar)
```

AST · строки 210–223

```
212 Вызывает Ar.Serialize(&MessageHeader, FZenWebSocketMessage::HeaderSize)
213 Вызывает MessageBody.Save(Ar)
215 Объявляет — const int64 End = Ar.Tell();
217 Записывает в MessageHeader.MessageSize значение End - int64(FZenWebSocketMessage::HeaderSize)
218 Записывает в MessageHeader.StatusCode значение 200
220 Вызывает Ar.Seek(0)
221 Вызывает Ar.Serialize(&MessageHeader, FZenWebSocketMessage::HeaderSize)
222 Вызывает Ar.Seek(End)
```

<a id="sym-995018"></a>

## UE::Zen::FZenMessageParser::FZenMessageParser

Source/Developer/Zen/Private/ZenClient.cpp, строка 238 · prototype

```
UE::Zen::FZenMessageParser::FZenMessageParser()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995019"></a>

## UE::Zen::FZenMessageParser::ParseMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 240 · prototype

```
EParseMessageStatus UE::Zen::FZenMessageParser::ParseMessage(FMemoryView MessageData,uint64 & OutBytesParsed,FString & OutReason)
```

[Разбор связанной реализации](symbols-0996.md#sym-995023)

<a id="sym-995020"></a>

## UE::Zen::FZenMessageParser::Reset

Source/Developer/Zen/Private/ZenClient.cpp, строка 241 · prototype

```
void UE::Zen::FZenMessageParser::Reset()
```

[Разбор связанной реализации](symbols-0996.md#sym-995022)

<a id="sym-995021"></a>

## UE::Zen::FZenMessageParser::ConsumeMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 242 · function

```
FZenWebSocketMessage && UE::Zen::FZenMessageParser::ConsumeMessage()
```

Возвращает результат MoveTemp с аргументами Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–242

```
242 Возвращает MoveTemp(Message)
```

<a id="sym-995022"></a>

## UE::Zen::FZenMessageParser::Reset

Source/Developer/Zen/Private/ZenClient.cpp, строка 249 · function

```
void UE::Zen::FZenMessageParser::Reset()
```

AST · строки 249–253

```
251 Вызывает Ar.Seek(0)
252 Записывает в Message значение FZenWebSocketMessage()
```

<a id="sym-995023"></a>

## UE::Zen::FZenMessageParser::ParseMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 255 · function

```
EParseMessageStatus UE::Zen::FZenMessageParser::ParseMessage(FMemoryView MessageData,uint64 & OutBytesParsed,FString & OutReason)
```

AST · строки 255–327

```
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FZenMessageParser::ParseMessage)
259 Объявляет — const uint64 PrevPos = Ar.Tell();
261 Если (Ar.Tell() < FZenWebSocketMessage::HeaderSize)
263   Объявляет — FMemoryView HeaderView = MessageData.Left(FZenWebSocketMessage::HeaderSize - Ar.Tell());
265   Вызывает Ar.Serialize(const_cast<void*>(HeaderView.GetData()), HeaderView.GetSize())
266   Записывает в OutBytesParsed значение Ar.Tell() - PrevPos
268   Вызывает MessageData.RightChopInline(HeaderView.GetSize())
270   Если (Ar.Tell() < FZenWebSocketMessage::HeaderSize)
272     Возвращает EParseMessageStatus::Continue
275   Если (Message.TryLoadHeader(Ar.GetView()) == false)
277     Записывает в OutReason значение TEXT("Invalid websocket header")
279     Возвращает EParseMessageStatus::Error
282   Если (Message.MessageSize() == 0)
284     Возвращает EParseMessageStatus::Done
290 Если (MessageData.IsEmpty() == false)
292   Объявляет — const uint64 RemainingMessageSize = Message.MessageSize() - (Ar.Tell() - FZenWebSocketMessage::HeaderSize);
293   Объявляет — FMemoryView BodyView = MessageData.Left(RemainingMessageSize);
295   Вызывает Ar.Serialize(const_cast<void*>(BodyView.GetData()), BodyView.GetSize())
296   Записывает в OutBytesParsed значение Ar.Tell() - PrevPos
299 Объявляет — EParseMessageStatus Status = EParseMessageStatus::Continue;
301 Если (Ar.Tell() == FZenWebSocketMessage::HeaderSize + Message.MessageSize())
303   Записывает в Status значение EParseMessageStatus::Done
305   Объявляет — FMemoryView BodyView = Ar.GetView();
306   Вызывает BodyView.RightChopInline(FZenWebSocketMessage::HeaderSize)
307   Объявляет — FMemoryReaderView BodyAr(BodyView);
309   Объявляет — FCbPackage Body;
311   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CbPackage::TryLoad)
313   Если (Body.TryLoad(BodyAr))
315     Вызывает Message.SetBody(MoveTemp(Body))
317   Иначе
319     Записывает в OutReason значение TEXT("Invalid CbPackage")
321     Записывает в Status значение EParseMessageStatus::Error
326 Возвращает Status
```

<a id="sym-995024"></a>

## UE::Zen::FZenClient::FZenClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 333 · prototype

```
UE::Zen::FZenClient::FZenClient()
```

[Разбор связанной реализации](symbols-0996.md#sym-995045)

<a id="sym-995025"></a>

## UE::Zen::FZenClient::~FZenClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 334 · prototype

```
UE::Zen::FZenClient::~FZenClient()
```

[Разбор связанной реализации](symbols-0996.md#sym-995046)

<a id="sym-995026"></a>

## UE::Zen::FZenClient::Connect

Source/Developer/Zen/Private/ZenClient.cpp, строка 336 · prototype

```
bool UE::Zen::FZenClient::Connect(FStringView Host,int32 Port)
```

[Разбор связанной реализации](symbols-0996.md#sym-995047)

<a id="sym-995027"></a>

## UE::Zen::FZenClient::Disconnect

Source/Developer/Zen/Private/ZenClient.cpp, строка 337 · prototype

```
void UE::Zen::FZenClient::Disconnect()
```

[Разбор связанной реализации](symbols-0996.md#sym-995049)

<a id="sym-995028"></a>

## UE::Zen::FZenClient::IsConnected

Source/Developer/Zen/Private/ZenClient.cpp, строка 338 · function

```
bool UE::Zen::FZenClient::IsConnected() const
```

AST · строки 338–338

```
338 Возвращает bConnected
```

<a id="sym-995029"></a>

## UE::Zen::FZenClient::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 340 · prototype

```
bool UE::Zen::FZenClient::SendRequest(FCbPackage && Request,FOnStreamResponse && OnResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995051)

<a id="sym-995030"></a>

## UE::Zen::FZenClient::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 341 · prototype

```
bool UE::Zen::FZenClient::SendRequest(FCbObject && Request,FOnStreamResponse && OnResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995052)

<a id="sym-995031"></a>

## UE::Zen::FZenClient::SendStreamRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 342 · prototype

```
bool UE::Zen::FZenClient::SendStreamRequest(FCbObject && Request,FOnStreamResponse && OnStreamResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995053)

<a id="sym-995032"></a>

## UE::Zen::FZenClient::SendRequestMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 345 · prototype

```
bool UE::Zen::FZenClient::SendRequestMessage(FZenWebSocketMessage && Request,FOnStreamResponse && OnResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995050)

<a id="sym-995033"></a>

## UE::Zen::FZenClient::ReadMessageThreadEntry

Source/Developer/Zen/Private/ZenClient.cpp, строка 346 · prototype

```
void UE::Zen::FZenClient::ReadMessageThreadEntry()
```

[Разбор связанной реализации](symbols-0996.md#sym-995054)

<a id="sym-995034"></a>

## UE::Zen::FZenClient::HandleMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 347 · prototype

```
bool UE::Zen::FZenClient::HandleMessage(FMemoryView MessageData,FString & OutReason)
```

[Разбор связанной реализации](symbols-0996.md#sym-995055)

<a id="sym-995035"></a>

## UE::Zen::FZenClient::DispatchMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 348 · prototype

```
void UE::Zen::FZenClient::DispatchMessage(FZenWebSocketMessage && Message)
```

[Разбор связанной реализации](symbols-0996.md#sym-995056)

<a id="sym-995036"></a>

## UE::Zen::FZenClient::CloseConnection

Source/Developer/Zen/Private/ZenClient.cpp, строка 349 · prototype

```
void UE::Zen::FZenClient::CloseConnection(FStringView Reason)
```

[Разбор связанной реализации](symbols-0996.md#sym-995057)

<a id="sym-995037"></a>

## UE::Zen::FZenClient::FPendingRequest::FPendingRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 353 · function

```
UE::Zen::FZenClient::FPendingRequest::FPendingRequest(FOnStreamResponse && Callback)
```

AST · строки 353–355

```
354 Инициализирует — : OnStreamResponse(MoveTemp(Callback)) , StartTime(FPlatformTime::Seconds())
355 Пустое тело функции.
```

<a id="sym-995038"></a>

## UE::Zen::FZenClient::FPendingRequest::FPendingRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 357 · prototype

```
UE::Zen::FZenClient::FPendingRequest::FPendingRequest(const FPendingRequest &)
```

Явное объявление · строки 357–357

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995039"></a>

## UE::Zen::FZenClient::FPendingRequest::operator =

Source/Developer/Zen/Private/ZenClient.cpp, строка 358 · prototype

```
FPendingRequest & UE::Zen::FZenClient::FPendingRequest::operator =(const FPendingRequest &)
```

Явное объявление · строки 358–358

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-995040"></a>

## UE::Zen::FZenClient::FDispatchStreamResponseTask::FDispatchStreamResponseTask

Source/Developer/Zen/Private/ZenClient.cpp, строка 367 · function

```
UE::Zen::FZenClient::FDispatchStreamResponseTask::FDispatchStreamResponseTask(TSharedPtr<FPendingRequest> InRequest,FCbPackage && InResponse,bool bInComplete)
```

AST · строки 367–371

```
368 Инициализирует — : Request(InRequest), Response(MoveTemp(InResponse)), bComplete(bInComplete)
370 Вызывает check(InRequest)
```

<a id="sym-995041"></a>

## UE::Zen::FZenClient::FDispatchStreamResponseTask::GetStatId

Source/Developer/Zen/Private/ZenClient.cpp, строка 373 · function

```
TStatId UE::Zen::FZenClient::FDispatchStreamResponseTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает TStatId()
```

<a id="sym-995042"></a>

## UE::Zen::FZenClient::FDispatchStreamResponseTask::GetDesiredThread

Source/Developer/Zen/Private/ZenClient.cpp, строка 375 · function

```
ENamedThreads::Type UE::Zen::FZenClient::FDispatchStreamResponseTask::GetDesiredThread()
```

AST · строки 375–375

```
375 Возвращает ENamedThreads::AnyBackgroundHiPriTask
```

<a id="sym-995043"></a>

## UE::Zen::FZenClient::FDispatchStreamResponseTask::GetSubsequentsMode

Source/Developer/Zen/Private/ZenClient.cpp, строка 377 · function

```
ESubsequentsMode::Type UE::Zen::FZenClient::FDispatchStreamResponseTask::GetSubsequentsMode()
```

AST · строки 377–377

```
377 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-995044"></a>

## UE::Zen::FZenClient::FDispatchStreamResponseTask::DoTask

Source/Developer/Zen/Private/ZenClient.cpp, строка 379 · function

```
void UE::Zen::FZenClient::FDispatchStreamResponseTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & CompletionGraphEvent)
```

AST · строки 379–382

```
381 Вызывает Request->OnStreamResponse({ MoveTemp(Response), bComplete ? EZenStreamStatus::Completed : EZenStreamStatus::Ok })
```

<a id="sym-995045"></a>

## UE::Zen::FZenClient::FZenClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 402 · function

```
UE::Zen::FZenClient::FZenClient()
```

AST · строки 402–408

```
404 Объявляет — const int32 ReadBufferSize = 256 << 10;
406 Записывает в Parser значение MakeUnique<FZenMessageParser>()
407 Вызывает ReadBuffer.SetNum(ReadBufferSize)
```

<a id="sym-995046"></a>

## UE::Zen::FZenClient::~FZenClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 410 · function

```
UE::Zen::FZenClient::~FZenClient()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает Disconnect()
```

<a id="sym-995047"></a>

## UE::Zen::FZenClient::Connect

Source/Developer/Zen/Private/ZenClient.cpp, строка 415 · function

```
bool UE::Zen::FZenClient::Connect(FStringView Host,int32 Port)
```

AST · строки 415–484

```
417 Объявляет — ISocketSubsystem& SocketSubsystem = *ISocketSubsystem::Get();
419 Объявляет — TSharedPtr<FInternetAddr> Addr = SocketSubsystem.GetAddressFromString(FString(Host));
420 Вызывает Addr->SetPort(Port)
422 Вызывает Socket.Reset(SocketSubsystem.CreateSocket(NAME_Stream, TEXT("ZenClient"), Addr->GetProtocolType()))
424 Если (Socket.IsValid() == false)
426   Вызывает UE_LOGF(LogZenClient, Error, "connect to server FAILED, reason 'failed to create socket'")
428   Возвращает false
431 Объявляет — int32 NewReadBufferSize = 0;
432 Если (Socket->SetReceiveBufferSize(ReadBuffer.Num(), NewReadBufferSize))
434   Вызывает UE_LOGF(LogZenClient, Log, "read buffer size set to %dB", NewReadBufferSize)
436   Вызывает ReadBuffer.SetNum(NewReadBufferSize)
440 Вызывает Socket->SetNoDelay(true)
442 Если (Socket->Connect(*Addr) == false)
444   Вызывает UE_LOGF(LogZenClient, Error, "connect to server FAILED")
446   Возвращает false
449 Записывает в HostAddr значение Addr
451 Объявляет — TArray<FString> Protocols;
452 Объявляет — TAnsiStringBuilder<1024> UpgradeRequest;
453 Вызывает CreateHttpUpgradeRequest(Protocols, UpgradeRequest)
455 Если (SendData(*Socket, FMemoryView(UpgradeRequest.GetData(), UpgradeRequest.Len())) == false)
457   Вызывает UE_LOGF(LogZenClient, Error, "connect to server FAILED, reason 'failed to send handshake request'")
459   Возвращает false
462 Объявляет — TAnsiStringBuilder<1024> UpgradeResponse;
463 Если (ReceieveHttpUpgradeResponse(*Socket, UpgradeResponse) == false)
465   Вызывает UE_LOGF(LogZenClient, Error, "connect to server FAILED, reason 'failed to receive handshake request'")
467   Возвращает false
470 Объявляет — FString Reason;
471 Если (ValidateHandshake(UpgradeResponse.ToView(), Reason) == false)
473   Вызывает UE_LOGF(LogZenClient, Error, "connect to server FAILED, reason '%ls'", *Reason)
475   Возвращает false
478 Объявляет — const uint32 StackSize = 0;
479 Записывает в ReadMessageThread значение AsyncThread([this] { return ReadMessageThreadEntry(); }, StackSize, TPri_AboveNormal)
481 Записывает в bConnected значение true
483 Возвращает true
```

<a id="sym-995048"></a>

## UE::Zen::FZenClient::Connect::__anon5eaf35bd0102

Source/Developer/Zen/Private/ZenClient.cpp, строка 479 · function

```
UE::Zen::FZenClient::Connect::__anon5eaf35bd0102
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [this]
479 Возвращает ReadMessageThreadEntry()
```

<a id="sym-995049"></a>

## UE::Zen::FZenClient::Disconnect

Source/Developer/Zen/Private/ZenClient.cpp, строка 486 · function

```
void UE::Zen::FZenClient::Disconnect()
```

AST · строки 486–489

```
488 Вызывает CloseConnection(TEXTVIEW(""))
```

<a id="sym-995050"></a>

## UE::Zen::FZenClient::SendRequestMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 491 · function

```
bool UE::Zen::FZenClient::SendRequestMessage(FZenWebSocketMessage && RequestMessage,FOnStreamResponse && OnResponse)
```

AST · строки 491–504

```
493 Объявляет — FLargeMemoryWriter Ar;
494 Вызывает RequestMessage.Save(Ar)
496 Объявляет — TSharedPtr<FPendingRequest> PendingRequest = MakeShared<FPendingRequest>(MoveTemp(OnResponse));
499 Объявляет — FScopeLock _(&RequestsCriticalSection);
500 Вызывает PendingRequests.Emplace(RequestMessage.CorrelationId(), MoveTemp(PendingRequest))
503 Возвращает SendData(*Socket, Ar.GetView())
```

<a id="sym-995051"></a>

## UE::Zen::FZenClient::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 506 · function

```
bool UE::Zen::FZenClient::SendRequest(FCbPackage && Request,FOnStreamResponse && OnResponse)
```

AST · строки 506–515

```
508 Объявляет — FZenWebSocketMessage RequestMessage;
510 Вызывает RequestMessage.SetMessageType(EZenWebSocketMessageType::Request)
511 Вызывает RequestMessage.SetCorrelationId(FZenWebSocketMessage::GenerateCorrelationId())
512 Вызывает RequestMessage.SetBody(MoveTemp(Request))
514 Возвращает SendRequestMessage(MoveTemp(RequestMessage), MoveTemp(OnResponse))
```

<a id="sym-995052"></a>

## UE::Zen::FZenClient::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 517 · function

```
bool UE::Zen::FZenClient::SendRequest(FCbObject && Request,FOnStreamResponse && OnResponse)
```

AST · строки 517–523

```
519 Объявляет — FCbPackage Pkg;
520 Вызывает Pkg.SetObject(MoveTemp(Request))
522 Возвращает SendRequest(MoveTemp(Pkg), MoveTemp(OnResponse))
```

<a id="sym-995053"></a>

## UE::Zen::FZenClient::SendStreamRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 525 · function

```
bool UE::Zen::FZenClient::SendStreamRequest(FCbObject && Request,FOnStreamResponse && OnStreamResponse)
```

AST · строки 525–534

```
527 Объявляет — FZenWebSocketMessage StreamRequestMessage;
529 Вызывает StreamRequestMessage.SetMessageType(EZenWebSocketMessageType::StreamRequest)
530 Вызывает StreamRequestMessage.SetCorrelationId(FZenWebSocketMessage::GenerateCorrelationId())
531 Вызывает StreamRequestMessage.SetBody(FCbPackage(MoveTemp(Request)))
533 Возвращает SendRequestMessage(MoveTemp(StreamRequestMessage), MoveTemp(OnStreamResponse))
```

<a id="sym-995054"></a>

## UE::Zen::FZenClient::ReadMessageThreadEntry

Source/Developer/Zen/Private/ZenClient.cpp, строка 536 · function

```
void UE::Zen::FZenClient::ReadMessageThreadEntry()
```

AST · строки 536–561

```
538 Объявляет — FString Reason;
540 Цикл с условием — while(bStopRequested == false)
542   Объявляет — int32 BytesRead = 0;
544   Если (Socket->Recv(ReadBuffer.GetData(), ReadBuffer.Num(), BytesRead) == false)
546     Записывает в Reason значение TEXT("receive message FAILED")
547     Выходит из ближайшего цикла или switch — break;
551   Если (HandleMessage(FMemoryView(ReadBuffer.GetData(), BytesRead), Reason) == false)
553     Выходит из ближайшего цикла или switch — break;
557 Если (bStopRequested == false)
559   Вызывает CloseConnection(Reason)
```

<a id="sym-995055"></a>

## UE::Zen::FZenClient::HandleMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 563 · function

```
bool UE::Zen::FZenClient::HandleMessage(FMemoryView MessageData,FString & OutReason)
```

AST · строки 563–592

```
565 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenClient::HandleMessage)
567 Цикл с условием — while (MessageData.IsEmpty() == false)
569   Объявляет — uint64 BytesParsed = 0;
570   Объявляет — const EParseMessageStatus Status = Parser->ParseMessage(MessageData, BytesParsed, OutReason);
572   Вызывает MessageData.RightChopInline(BytesParsed)
574   Если (Status == EParseMessageStatus::Continue)
576     Вызывает check(MessageData.IsEmpty())
578     Возвращает true
581   Если (Status == EParseMessageStatus::Error)
583     Возвращает false
586   Вызывает DispatchMessage(Parser->ConsumeMessage())
588   Вызывает Parser->Reset()
591 Возвращает true
```

<a id="sym-995056"></a>

## UE::Zen::FZenClient::DispatchMessage

Source/Developer/Zen/Private/ZenClient.cpp, строка 594 · function

```
void UE::Zen::FZenClient::DispatchMessage(FZenWebSocketMessage && Message)
```

AST · строки 594–652

```
596 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenClient::DispatchMessage)
598 Объявляет — const uint64 TotalMessageSize = Message.TotalSize();
600 Выбор ветви — switch(Message.MessageType())
602   Ветка EZenWebSocketMessageType::Notification
604     Вызывает check(false)
605     Выходит из ближайшего цикла или switch — break;
607   Ветка EZenWebSocketMessageType::Response
608   Ветка EZenWebSocketMessageType::StreamResponse
609   Ветка EZenWebSocketMessageType::StreamCompleteResponse
611     Объявляет — const bool bIsStreamComplete = Message.MessageType() == EZenWebSocketMessageType::StreamCompleteResponse || Message.MessageType() == EZenWebSocketMessageType::Response;
615     Объявляет — TGraphTask<FDispatchStreamResponseTask>* Task = nullptr;
616     Объявляет — double StartTime = 0.0;
619     Объявляет — FScopeLock _(&RequestsCriticalSection);
620     Объявляет — TSharedPtr<FPendingRequest> PendingRequest = PendingRequests.FindChecked(Message.CorrelationId());
622     Если (bIsStreamComplete)
624       Вызывает PendingRequests.Remove(Message.CorrelationId())
625       Записывает в StartTime значение PendingRequest->StartTime
628     Объявляет — FGraphEventArray CompletionEvents;
629     Если (PendingRequest->LastCompletionEvent.IsValid())
631       Вызывает CompletionEvents.Add(PendingRequest->LastCompletionEvent)
634     Записывает в Task значение TGraphTask<FDispatchStreamResponseTask>::CreateTask(&CompletionEvents).ConstructAndHold(PendingRequest, Message.ConsumeBody(), bIsStreamComplete)
635     Записывает в PendingRequest->LastCompletionEvent значение Task->GetCompletionEvent()
638     Вызывает Task->Unlock()
640     Если (bIsStreamComplete)
642       Вызывает TRACE_COUNTER_ADD(ZenClient_StreamedBytes, TotalMessageSize)
643       Вызывает TRACE_COUNTER_ADD(ZenClient_StreamedSeconds, FPlatformTime::Seconds() - StartTime)
646     Выходит из ближайшего цикла или switch — break;
648   Ветка default
649     Вызывает UE_LOGF(LogZenClient, Warning, "dispatch message FAILED, reason 'invalid message type (%d)'", int(Message.MessageType()))
650     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-995057"></a>

## UE::Zen::FZenClient::CloseConnection

Source/Developer/Zen/Private/ZenClient.cpp, строка 654 · function

```
void UE::Zen::FZenClient::CloseConnection(FStringView Reason)
```

AST · строки 654–672

```
656 Если (bConnected.Exchange(false) == true)
658   Вызывает UE_CLOGF(Reason.IsEmpty() == false, LogZenClient, Warning, "closing connection, reason '%ls'", *FString(Reason))
660   Вызывает check(PendingRequests.Num() == 0)
662   Записывает в bStopRequested значение true
664   Если (Socket)
666     Вызывает Socket->Close()
669   Вызывает ReadMessageThread.Wait()
670   Вызывает Socket.Reset()
```

<a id="sym-995058"></a>

## UE::Zen::IZenClient::Create

Source/Developer/Zen/Private/ZenClient.cpp, строка 674 · function

```
TUniquePtr<IZenClient> UE::Zen::IZenClient::Create()
```

AST · строки 674–677

```
676 Возвращает MakeUnique<FZenClient>()
```

<a id="sym-995059"></a>

## UE::Zen::FZenClientPool::FZenClientPool

Source/Developer/Zen/Private/ZenClient.cpp, строка 683 · prototype

```
UE::Zen::FZenClientPool::FZenClientPool()
```

Явное объявление · строки 683–683

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995060"></a>

## UE::Zen::FZenClientPool::~FZenClientPool

Source/Developer/Zen/Private/ZenClient.cpp, строка 684 · prototype

```
UE::Zen::FZenClientPool::~FZenClientPool()
```

[Разбор связанной реализации](symbols-0996.md#sym-995069)

<a id="sym-995061"></a>

## UE::Zen::FZenClientPool::Connect

Source/Developer/Zen/Private/ZenClient.cpp, строка 686 · prototype

```
bool UE::Zen::FZenClientPool::Connect(FStringView Host,int32 Port,int32 PoolSize=8)
```

[Разбор связанной реализации](symbols-0996.md#sym-995070)

<a id="sym-995062"></a>

## UE::Zen::FZenClientPool::Disconnect

Source/Developer/Zen/Private/ZenClient.cpp, строка 687 · prototype

```
void UE::Zen::FZenClientPool::Disconnect()
```

[Разбор связанной реализации](symbols-0996.md#sym-995071)

<a id="sym-995063"></a>

## UE::Zen::FZenClientPool::IsConnected

Source/Developer/Zen/Private/ZenClient.cpp, строка 689 · function

```
bool UE::Zen::FZenClientPool::IsConnected() const
```

AST · строки 689–689

```
689 Возвращает bConnected
```

<a id="sym-995064"></a>

## UE::Zen::FZenClientPool::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 691 · prototype

```
bool UE::Zen::FZenClientPool::SendRequest(FCbPackage && Request,FOnStreamResponse && OnResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995072)

<a id="sym-995065"></a>

## UE::Zen::FZenClientPool::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 692 · prototype

```
bool UE::Zen::FZenClientPool::SendRequest(FCbObject && Request,FOnStreamResponse && OnResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995073)

<a id="sym-995066"></a>

## UE::Zen::FZenClientPool::SendStreamRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 693 · prototype

```
bool UE::Zen::FZenClientPool::SendStreamRequest(FCbObject && Request,FOnStreamResponse && OnStreamResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995074)

<a id="sym-995067"></a>

## UE::Zen::FZenClientPool::GetClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 715 · prototype

```
FPoolEntry * UE::Zen::FZenClientPool::GetClient()
```

[Разбор связанной реализации](symbols-0996.md#sym-995075)

<a id="sym-995068"></a>

## UE::Zen::FZenClientPool::ReleaseClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 716 · prototype

```
void UE::Zen::FZenClientPool::ReleaseClient(FPoolEntry * Entry)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 794](symbols-0996.md#sym-995072) · [строка 816](symbols-0996.md#sym-995074)

<a id="sym-995069"></a>

## UE::Zen::FZenClientPool::~FZenClientPool

Source/Developer/Zen/Private/ZenClient.cpp, строка 730 · function

```
UE::Zen::FZenClientPool::~FZenClientPool()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает Disconnect()
```

<a id="sym-995070"></a>

## UE::Zen::FZenClientPool::Connect

Source/Developer/Zen/Private/ZenClient.cpp, строка 735 · function

```
bool UE::Zen::FZenClientPool::Connect(FStringView Host,int32 Port,int32 PoolSize)
```

AST · строки 735–768

```
737 Вызывает check(bConnected == false)
739 Вызывает Pool.SetNum(PoolSize)
741 Перебор — for (FPoolEntry& Entry : Pool)
743   Если (Entry.Client.Connect(Host, Port) == false)
745     Возвращает false
749 Записывает в bConnected значение true
751 Ветка препроцессора — #if UE_WITH_ZEN_NON_BLOCKING_POOL
752   Перебор — for (FPoolEntry& Entry : Pool)
754     Записывает в Entry.bAllocated значение 0u
756   Ветка препроцессора — #else
757     Записывает в PoolHead значение PoolTail = &Pool[0]
759     Цикл — for (int32 Index = 1; Index < PoolSize; ++Index)
761       Записывает в Pool[Index].Next значение PoolTail
762       Записывает в PoolTail значение &Pool[Index]
767 Возвращает bConnected
```

<a id="sym-995071"></a>

## UE::Zen::FZenClientPool::Disconnect

Source/Developer/Zen/Private/ZenClient.cpp, строка 770 · function

```
void UE::Zen::FZenClientPool::Disconnect()
```

AST · строки 770–782

```
772 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenClientPool::Disconnect)
774 Если (bConnected.Exchange(false) == true)
776   Перебор — for (FPoolEntry& Entry : Pool)
778     Вызывает Entry.Client.Disconnect()
780   Вызывает Pool.Empty()
```

<a id="sym-995072"></a>

## UE::Zen::FZenClientPool::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 784 · function

```
bool UE::Zen::FZenClientPool::SendRequest(FCbPackage && Request,FOnStreamResponse && OnResponse)
```

AST · строки 784–798

```
786 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenClientPool::SendRequest)
788 Объявляет — bool bResult = false;
790 Если (FPoolEntry* Entry = GetClient())
792   Записывает в bResult значение Entry->Client.SendRequest(MoveTemp(Request), MoveTemp(OnResponse))
794   Вызывает ReleaseClient(Entry)
797 Возвращает bResult
```

<a id="sym-995073"></a>

## UE::Zen::FZenClientPool::SendRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 800 · function

```
bool UE::Zen::FZenClientPool::SendRequest(FCbObject && Request,FOnStreamResponse && OnResponse)
```

AST · строки 800–806

```
802 Объявляет — FCbPackage Pkg;
803 Вызывает Pkg.SetObject(MoveTemp(Request))
805 Возвращает SendRequest(MoveTemp(Pkg), MoveTemp(OnResponse))
```

<a id="sym-995074"></a>

## UE::Zen::FZenClientPool::SendStreamRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 808 · function

```
bool UE::Zen::FZenClientPool::SendStreamRequest(FCbObject && Request,FOnStreamResponse && OnStreamResponse)
```

AST · строки 808–820

```
810 Объявляет — bool bResult = false;
812 Если (FPoolEntry* Entry = GetClient())
814   Записывает в bResult значение Entry->Client.SendStreamRequest(MoveTemp(Request), MoveTemp(OnStreamResponse))
816   Вызывает ReleaseClient(Entry)
819 Возвращает bResult
```

<a id="sym-995075"></a>

## UE::Zen::FZenClientPool::GetClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 822 · function

```
FZenClientPool::FPoolEntry * UE::Zen::FZenClientPool::GetClient()
```

AST · строки 822–878

```
824 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenClientPool::WaitForConnection)
826 Ветка препроцессора — #if UE_WITH_ZEN_NON_BLOCKING_POOL
828   Объявляет — const int32 PoolSize = Pool.Num();
829   Объявляет — int32 EntryIndex = PoolEntryStartIndex.IncrementExchange() % PoolSize;
830   Объявляет — int32 SpinCount = 0;
832   Цикл — for (;;)
834     Объявляет — FPoolEntry& Entry = Pool[EntryIndex];
836     Если (Entry.bAllocated.load(std::memory_order_relaxed) == false)
838       Объявляет — uint8 Expected = 0u;
839       Если (Entry.bAllocated.compare_exchange_strong(Expected, 1u))
841         Возвращает &Entry
845     Записывает в EntryIndex значение (EntryIndex + 1) % PoolSize
847     Если (++SpinCount >= PoolSize * 2)
849       Записывает в SpinCount значение 0
850       Вызывает FPlatformProcess::Sleep(0.01f)
853   Ветка препроцессора — #else
854     Цикл — for(;;)
857       Объявляет — FScopeLock _(&PoolCS);
859       Если (FPoolEntry* Entry = PoolHead)
861         Если (Entry->Next)
863           Записывает в PoolHead значение Entry->Next
865         Иначе
867           Записывает в PoolHead значение PoolTail = nullptr
870         Записывает в Entry->Next значение nullptr
871         Возвращает Entry
875       Вызывает PoolAvailable->Wait()
```

<a id="sym-995076"></a>

## UE::Zen::FZenClientPool::ReleaseClient

Source/Developer/Zen/Private/ZenClient.cpp, строка 880 · function

```
void UE::Zen::FZenClientPool::ReleaseClient(FZenClientPool::FPoolEntry * Entry)
```

AST · строки 880–906

```
882 Ветка препроцессора — #if UE_WITH_ZEN_NON_BLOCKING_POOL
883   Объявляет — uint8 Expected = 1u;
884   Вызывает Entry->bAllocated.compare_exchange_strong(Expected, 0u)
885   Ветка препроцессора — #else
886     Вызывает check(Entry->Next == nullptr)
889     Объявляет — FScopeLock _(&PoolCS);
891     Если (PoolTail)
893       Вызывает check(PoolTail->Next == nullptr)
894       Записывает в PoolTail->Next значение Entry
896     Иначе
898       Записывает в PoolHead значение Entry
901     Записывает в PoolTail значение Entry
904     Вызывает PoolAvailable->Trigger()
```

<a id="sym-995077"></a>

## UE::Zen::IZenClientPool::Create

Source/Developer/Zen/Private/ZenClient.cpp, строка 908 · function

```
TUniquePtr<IZenClientPool> UE::Zen::IZenClientPool::Create()
```

AST · строки 908–911

```
910 Возвращает MakeUnique<FZenClientPool>()
```

<a id="sym-995078"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/ZenModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995079"></a>

## FZenModule::StartupModule

Source/Developer/Zen/Private/ZenModule.cpp, строка 13 · function

```
void FZenModule::StartupModule()
```

AST · строки 13–21

```
15 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("Sockets"))
16 Объявляет — CURLcode InitResult = (CURLcode)UE::Curl::ConditionalInitialize(InitializeData);
17 Если (InitResult != CURLE_OK)
19   Вызывает UE_LOGF(LogZenModule, Warning, "FZenModule could not initialize libcurl (result=%d).", (int32)InitResult)
```

<a id="sym-995080"></a>

## FZenModule::ShutdownModule

Source/Developer/Zen/Private/ZenModule.cpp, строка 22 · function

```
void FZenModule::ShutdownModule()
```

Передаёт управление UE::Curl::ConditionalShutdown с аргументами InitializeData. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UE::Curl::ConditionalShutdown(InitializeData)
```

<a id="sym-995081"></a>

## UE::Zen::FZenProjectStoreWriter::FZenProjectStoreWriter

Source/Developer/Zen/Private/ZenProjectStoreWriter.cpp, строка 19 · function

```
UE::Zen::FZenProjectStoreWriter::FZenProjectStoreWriter(const TCHAR * TargetFileName)
```

AST · строки 19–22

```
20 Инициализирует — : OplogMarker(IFileManager::Get().CreateFileWriter(TargetFileName))
21 Пустое тело функции.
```

<a id="sym-995082"></a>

## UE::Zen::FZenProjectStoreWriter::Write

Source/Developer/Zen/Private/ZenProjectStoreWriter.cpp, строка 24 · function

```
bool UE::Zen::FZenProjectStoreWriter::Write(FStringView ServiceHostName,uint16 ServicePort,const FString & HostAuthJson,bool bIsRunningLocally,FStringView ProjectId,FStringView OplogId,FName TargetPlatformName)
```

AST · строки 24–121

```
26 Если (!OplogMarker)
28   Возвращает false
31 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR, TPrettyJsonPrintPolicy<UTF8CHAR>>> Writer = TJsonWriterFactory<UTF8CHAR, TPrettyJsonPrintPolicy<UTF8CHAR>>::Create(OplogMarker.Get());
32 Вызывает Writer->WriteObjectStart()
33 Вызывает Writer->WriteObjectStart(TEXT("zenserver"))
34 Вызывает Writer->WriteValue(TEXT("islocalhost"), bIsRunningLocally)
35 Вызывает Writer->WriteValue(TEXT("hostname"), ServiceHostName)
36 Если (bIsRunningLocally)
38   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
39   Если (SocketSubsystem != nullptr)
41     Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
42     Если (SocketSubsystem->GetLocalAdapterAddresses(Addresses))
44       Вызывает Writer->WriteArrayStart("remotehostnames")
45       Перебор — for (const TSharedPtr<FInternetAddr>& Address : Addresses)
47         Вызывает Writer->WriteValue(Address->ToString(false))
49       Объявляет — FString MachineHostName;
50       Если (SocketSubsystem->GetHostName(MachineHostName))
53         Объявляет — FAddressInfoResult GAIRequest = SocketSubsystem->GetAddressInfo(*MachineHostName, nullptr, EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::OnlyUsableAddresses | EAddressInfoFlags::AllResults | EAddressInfoFlags::FQDomainName, NAME_None);
54         Если (GAIRequest.ReturnCode == SE_NO_ERROR && !GAIRequest.CanonicalNameResult.IsEmpty())
56           Записывает в MachineHostName значение GAIRequest.CanonicalNameResult
59         Вызывает Writer->WriteValue(TEXT("hostname://") + MachineHostName)
61       Ветка препроцессора — #if PLATFORM_MAC
65         Объявляет — bool bAppleTarget = TargetPlatformName == TEXT("IOS") || TargetPlatformName == TEXT("TVOS");
66         Если (bAppleTarget)
68           Объявляет — FString MacBonjourName = FPlatformMisc::GetBonjourName();
71           Если (MacBonjourName.IsEmpty())
73             Записывает в MacBonjourName значение FPlatformProcess::ComputerName()
76           Если (!MacBonjourName.IsEmpty())
78             Вызывает Writer->WriteValue(TEXT("macserver://") + MacBonjourName)
82       Вызывает Writer->WriteArrayEnd()
86 Вызывает Writer->WriteValue(TEXT("hostport"), ServicePort)
87 Если (!HostAuthJson.IsEmpty())
89   Объявляет — TSharedPtr<FJsonObject> AuthObject;
90   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(HostAuthJson);
91   Если (FJsonSerializer::Deserialize(Reader, AuthObject) && AuthObject.IsValid())
93     Вызывает Writer->WriteObjectStart(TEXT("hostauth"))
94     Перебор — for (const auto& Pair : AuthObject->Values)
96       Объявляет — FString Key(Pair.Key);
97       Если (Pair.Value->Type == EJson::String)
99         Вызывает Writer->WriteValue(Key, Pair.Value->AsString())
101       Иначе
101         Если (Pair.Value->Type == EJson::Boolean)
103           Вызывает Writer->WriteValue(Key, Pair.Value->AsBool())
105         Иначе
105           Если (Pair.Value->Type == EJson::Number)
107             Вызывает Writer->WriteValue(Key, Pair.Value->AsNumber())
110     Вызывает Writer->WriteObjectEnd()
113 Вызывает Writer->WriteValue(TEXT("projectid"), ProjectId)
114 Вызывает Writer->WriteValue(TEXT("oplogid"), OplogId)
115 Вызывает Writer->WriteObjectEnd()
116 Вызывает Writer->WriteObjectEnd()
117 Вызывает Writer->Close()
119 Вызывает OplogMarker.Reset()
120 Возвращает true
```

<a id="sym-995083"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenSerialization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995084"></a>

## UE::Zen::OpLog::SaveCbAttachment

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 25 · function

```
void UE::Zen::OpLog::SaveCbAttachment(const FCbAttachment & Attachment,FCbWriter & Writer)
```

AST · строки 25–41

```
27 Если (Attachment.IsCompressedBinary())
29   Вызывает Writer.AddBinary(Attachment.AsCompressedBinary().GetCompressed())
30   Вызывает Writer.AddBinaryAttachment(Attachment.GetHash())
32 Иначе
32   Если (Attachment.IsNull())
34     Вызывает Writer.AddBinary(FMemoryView())
36   Иначе
39     Вызывает checkNoEntry()
```

<a id="sym-995085"></a>

## UE::Zen::OpLog::SaveCbPackage

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 43 · function

```
void UE::Zen::OpLog::SaveCbPackage(const FCbPackage & Package,FCbWriter & Writer)
```

AST · строки 43–55

```
45 Если (const FCbObject& RootObject = Package.GetObject())
47   Вызывает Writer.AddObject(RootObject)
48   Вызывает Writer.AddObjectAttachment(Package.GetObjectHash())
50 Перебор — for (const FCbAttachment& Attachment : Package.GetAttachments())
52   Вызывает SaveCbAttachment(Attachment, Writer)
54 Вызывает Writer.AddNull()
```

<a id="sym-995086"></a>

## UE::Zen::OpLog::SaveCbPackage

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 57 · function

```
void UE::Zen::OpLog::SaveCbPackage(const FCbPackage & Package,FArchive & Ar)
```

AST · строки 57–62

```
59 Объявляет — FCbWriter Writer;
60 Вызывает SaveCbPackage(Package, Writer)
61 Вызывает Writer.Save(Ar)
```

<a id="sym-995087"></a>

## UE::Zen::OpLog::TryLoadCbPackage

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 64 · function

```
bool UE::Zen::OpLog::TryLoadCbPackage(FCbPackage & Package,FArchive & Ar,FCbBufferAllocator Allocator)
```

AST · строки 64–134

```
66 Объявляет — uint8 StackBuffer[64];
67 Объявляет — const auto StackAllocator = [&Allocator, &StackBuffer](uint64 Size) -> FUniqueBuffer { return Size <= sizeof(StackBuffer) ? FUniqueBuffer::MakeView(StackBuffer, Size) : Allocator(Size); };
72 Записывает в Package значение FCbPackage()
73 Цикл — for (;;)
75   Объявляет — FCbField ValueField = LoadCompactBinary(Ar, StackAllocator);
76   Если (!ValueField)
78     Вызывает UE_LOGF(LogZenSerialization, Warning, "Package is malformed, can't read compact binary data")
79     Вызывает Ar.SetError()
80     Возвращает false
82   Если (ValueField.IsNull())
84     Возвращает true
86   Иначе
86     Если (ValueField.IsBinary())
88       Объявляет — const FMemoryView View = ValueField.AsBinaryView();
89       Если (View.GetSize() > 0)
91         Объявляет — FSharedBuffer Buffer = FSharedBuffer::MakeView(View, ValueField.GetOuterBuffer()).MakeOwned();
92         Объявляет — FCbField HashField = LoadCompactBinary(Ar, StackAllocator);
93         Объявляет — const FIoHash& Hash = HashField.AsAttachment();
94         Если (HashField.HasError() || FIoHash::HashBuffer(Buffer) != Hash)
96           Вызывает UE_LOGF(LogZenSerialization, Warning, "Package attachment has malformed/invalid attachment hash field")
97           Вызывает Ar.SetError()
98           Возвращает false
100         Если (HashField.IsObjectAttachment())
102           Вызывает Package.AddAttachment(FCbAttachment(FCbObject(MoveTemp(Buffer)), Hash))
104         Иначе
106           Вызывает Package.AddAttachment(FCbAttachment(FCompositeBuffer(MoveTemp(Buffer)), Hash))
110     Иначе
112       Объявляет — FCbObject Object = ValueField.AsObject();
113       Если (ValueField.HasError())
115         Вызывает UE_LOGF(LogZenSerialization, Warning, "Package attachment has malformed/invalid object field")
116         Вызывает Ar.SetError()
117         Возвращает false
120       Если (Object)
122         Объявляет — FCbField HashField = LoadCompactBinary(Ar, StackAllocator);
123         Объявляет — FIoHash ObjectHash = HashField.AsObjectAttachment();
124         Если (HashField.HasError() || Object.GetHash() != ObjectHash)
126           Вызывает UE_LOGF(LogZenSerialization, Warning, "Package attachment has malformed/invalid object hash field")
127           Вызывает Ar.SetError()
128           Возвращает false
130         Вызывает Package.SetObject(Object, ObjectHash)
```

<a id="sym-995088"></a>

## UE::Zen::OpLog::TryLoadCbPackage::__anonb939b3fc0102

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 68 · function

```
FUniqueBuffer UE::Zen::OpLog::TryLoadCbPackage::__anonb939b3fc0102(uint64 Size)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [&Allocator, &StackBuffer]
69 Возвращает Size <= sizeof(StackBuffer) ? FUniqueBuffer::MakeView(StackBuffer, Size) : Allocator(Size)
```

<a id="sym-995089"></a>

## UE::Zen::Http::SaveCbPackage

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 174 · function

```
void UE::Zen::Http::SaveCbPackage(const FCbPackage & Package,FArchive & Ar)
```

AST · строки 174–266

```
176 Объявляет — TConstArrayView<FCbAttachment> Attachments = Package.GetAttachments();
177 Объявляет — const FCbObject& Object = Package.GetObject();
178 Объявляет — FCompressedBuffer ObjectBuffer = FCompressedBuffer::Compress(Object.GetBuffer(), FOodleDataCompression::ECompressor::NotSet, FOodleDataCompression::ECompressionLevel::None);
180 Объявляет — CbPackageHeader Hdr;
181 Записывает в Hdr.HeaderMagic значение kCbPkgMagic
182 Записывает в Hdr.AttachmentCount значение Attachments.Num()
183 Записывает в Hdr.Reserved1 значение 0
184 Записывает в Hdr.Reserved2 значение 0
186 Вызывает Ar.Serialize(&Hdr, sizeof Hdr)
191 Объявляет — CbAttachmentEntry Entry;
192 Записывает в Entry.AttachmentHash значение ObjectBuffer.GetRawHash()
193 Записывает в Entry.AttachmentSize значение ObjectBuffer.GetCompressedSize()
194 Записывает в Entry.Flags значение CbAttachmentEntry::IsObject | CbAttachmentEntry::IsCompressed
196 Вызывает Ar.Serialize(&Entry, sizeof Entry)
201 Перебор — for (const FCbAttachment& Attachment : Attachments)
203   Объявляет — CbAttachmentEntry Entry;
204   Записывает в Entry.AttachmentHash значение Attachment.GetHash()
205   Записывает в Entry.Flags значение 0
207   Если (Attachment.IsCompressedBinary())
209     Записывает в Entry.AttachmentSize значение Attachment.AsCompressedBinary().GetCompressedSize()
210     Обновляет Entry.Flags операцией |= с CbAttachmentEntry::IsCompressed
212   Иначе
212     Если (Attachment.IsBinary())
214       Записывает в Entry.AttachmentSize значение Attachment.AsCompositeBinary().GetSize()
216     Иначе
216       Если (Attachment.IsNull())
218         Вызывает checkNoEntry()
220       Иначе
220         Если (Attachment.IsObject())
222           Записывает в Entry.AttachmentSize значение Attachment.AsObject().GetSize()
223           Обновляет Entry.Flags операцией |= с CbAttachmentEntry::IsObject
225         Иначе
227           Вызывает checkNoEntry()
230   Вызывает Ar.Serialize(&Entry, sizeof Entry)
235 Операция — Ar << ObjectBuffer
239 Перебор — for (const FCbAttachment& Attachment : Attachments)
241   Если (Attachment.IsCompressedBinary())
243     Объявляет — FCompressedBuffer Payload = Attachment.AsCompressedBinary();
244     Операция — Ar << Payload
246   Иначе
246     Если (Attachment.IsBinary())
248       Объявляет — const FCompositeBuffer& Buffer = Attachment.AsCompositeBinary();
249       Объявляет — FSharedBuffer SharedBuffer = Buffer.ToShared();
251       Вызывает Ar.Serialize((void*)SharedBuffer.GetData(), SharedBuffer.GetSize())
253     Иначе
253       Если (Attachment.IsNull())
255         Вызывает checkNoEntry()
257       Иначе
257         Если (Attachment.IsObject())
259           Вызывает checkNoEntry()
261         Иначе
263           Вызывает checkNoEntry()
```

<a id="sym-995090"></a>

## UE::Zen::Http::TrySetPackageObject

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 268 · function

```
bool UE::Zen::Http::TrySetPackageObject(FCbPackage & Package,FSharedBuffer ObjectBuffer,const FIoHash & ExpectedHash)
```

AST с фрагментами · строки 268–296

```
270 Если (!ObjectBuffer)
272   Вызывает UE_LOGF(LogZenSerialization, Warning, "Package root object is empty or could not be decompressed.")
273   Возвращает false
276 Объявляет — const FIoHash ObjectHash = FIoHash::HashBuffer(ObjectBuffer);
277 Если (!ExpectedHash.IsZero() && ObjectHash != ExpectedHash)
279   Вызывает UE_LOGF(LogZenSerialization, Warning, "Package root object is corrupt, computed hash %ls when expected hash %ls.", *WriteToString<48>(ObjectHash), *WriteToString<48>(ExpectedHash))
282   Возвращает false
285 Если (const ECbValidateError Error = ValidateCompactBinary(ObjectBuffer, ECbValidateMode::Default); Error != ECbValidateError::None)
288   Вызывает UE_LOGF(LogZenSerialization, Warning, "Package root object is malformed and cannot be read safely, validation error 0x%08x in %" UINT64_FMT " bytes.", uint32(Error), ObjectBuffer.GetSize())
291   Возвращает false
294 Вызывает Package.SetObject(FCbObject(MoveTemp(ObjectBuffer)), ObjectHash)
295 Возвращает true
```

<a id="sym-995091"></a>

## UE::Zen::Http::TryLoadCbPackage

Source/Developer/Zen/Private/ZenSerialization.cpp, строка 298 · function

```
bool UE::Zen::Http::TryLoadCbPackage(FCbPackage & Package,FArchive & Ar,FCbBufferAllocator Allocator)
```

AST с фрагментами · строки 298–485

```
300 Объявляет — CbPackageHeader Hdr;
301 Вызывает Ar.Serialize(&Hdr, sizeof Hdr)
302 Если (Ar.IsError())
304   Возвращает false
307 Если (Hdr.HeaderMagic != kCbPkgMagic)
309   Возвращает false
312 Объявляет — TArray<CbAttachmentEntry> AttachmentEntries;
313 Вызывает AttachmentEntries.SetNum(Hdr.AttachmentCount + 1)
315 Вызывает Ar.Serialize(AttachmentEntries.GetData(), (Hdr.AttachmentCount + 1) * sizeof(CbAttachmentEntry))
316 Если (Ar.IsError())
318   Вызывает UE_LOG(LogZenSerialization, Warning, TEXT("Package invalid, unable to read %" UINT64_FMT " bytes for attachment header entries"), (Hdr.AttachmentCount + 1) * sizeof(CbAttachmentEntry))
319   Возвращает false
322 Объявляет — int Index = 0;
324 Перебор — for (const CbAttachmentEntry& Entry : AttachmentEntries)
326   Объявляет — FUniqueBuffer AttachmentData = FUniqueBuffer::Alloc(Entry.AttachmentSize);
327   Вызывает Ar.Serialize(AttachmentData.GetData(), AttachmentData.GetSize())
328   Если (Ar.IsError())
330     Вызывает UE_LOG(LogZenSerialization, Warning, TEXT("Package invalid, unable to read %" UINT64_FMT " bytes of attachment data"), Entry.AttachmentSize)
331     Возвращает false
334   Если (Entry.Flags & CbAttachmentEntry::kIsLocalRef)
338     Если (AttachmentData.GetSize() < sizeof(CbAttachmentReferenceHeader))
341       Вызывает UE_LOG(LogZenSerialization, Warning, TEXT("Package payload is not large enough while trying to read local ref header, need %" UINT64_FMT " bytes, but only %" UINT64_FMT " available."), sizeof(CbAttachmentReferenceHeader), AttachmentData.GetSize())
342       Вызывает Ar.SetError()
343       Возвращает false
346     Если (!(Entry.Flags & CbAttachmentEntry::IsCompressed))
349       Вызывает UE_LOGF(LogZenSerialization, Error, "Attachment data is not compressed")
350       Вызывает Ar.SetError()
351       Возвращает false
354     Объявляет — const CbAttachmentReferenceHeader* AttachRefHdr = reinterpret_cast<CbAttachmentReferenceHeader*>(AttachmentData.GetData());
355     Объявляет — const UTF8CHAR* PathPointer = reinterpret_cast<const UTF8CHAR*>(AttachRefHdr + 1);
357     Объявляет — const uint64 ExpectedHeaderSize = sizeof(CbAttachmentReferenceHeader) + AttachRefHdr->AbsolutePathLength;
358     Если (AttachmentData.GetSize() < ExpectedHeaderSize)
361       Вызывает UE_LOG(LogZenSerialization, Warning, TEXT("Package payload is not large enough while trying to read local ref path, need %" UINT64_FMT " bytes, but only %" UINT64_FMT " available."), ExpectedHeaderSize, AttachmentData.GetSize())
362       Вызывает Ar.SetError()
363       Возвращает false
366     Объявляет — FCompressedBuffer CompBuf;
367     Объявляет — FString Path(FUtf8StringView(PathPointer, static_cast<uint32_t>(AttachRefHdr->AbsolutePathLength)));
369     Объявляет — const FStringView HandlePrefix(TEXT(":?#:"));
370     Если (Path.StartsWith(HandlePrefix))
372       Ветка препроцессора — #if PLATFORM_WINDOWS
373         Объявляет — FString HandleString(Path.RightChop(HandlePrefix.Len()));
375         Объявляет — uint64 HandleNum = 0;
376         Вызывает LexFromString(HandleNum, *HandleString)
377         Если (HandleNum != 0)
379           Объявляет — HANDLE Handle = reinterpret_cast<HANDLE>(HandleNum);
380           Операция — ON_SCOPE_EXIT{ CloseHandle(Handle); }
381           Объявляет — LARGE_INTEGER FileSize;
382           Объявляет — BOOL OK = GetFileSizeEx(Handle, &FileSize);
383           Если (!OK)
385             Вызывает UE_LOG(LogZenSerialization, Warning, TEXT("Unable to read local file via handle '%" UINT64_FMT "', treating it as a missing attachment"), HandleNum)
386             Операция — ++Index
387             Переходит к следующей итерации — continue;
389           Объявляет — FUniqueBuffer MemBuffer = Allocator(FileSize.QuadPart);
391           Объявляет — LONGLONG Offset = 0;
392           Цикл с условием — while (Offset < FileSize.QuadPart)
394             Объявляет — DWORD Length = static_cast<DWORD>(FMath::Min<LONGLONG>(0xffff'ffffu, FileSize.QuadPart - Offset));
395             Объявляет — DWORD dwNumberOfBytesRead = 0;
396             Объявляет — OVERLAPPED Ovl{};
397             Записывает в Ovl.Offset значение DWORD(Offset & 0xffff'ffffu)
398             Записывает в Ovl.OffsetHigh значение DWORD(Offset >> 32)
399             Объявляет — BOOL Success = ::ReadFile(Handle, (void*)MemBuffer.GetView().Mid(Offset, Length).GetData(), Length, &dwNumberOfBytesRead, &Ovl);
400             Если (!Success)
402               Объявляет — DWORD LastError = GetLastError();
403               Вызывает UE_LOG(LogZenSerialization, Warning, TEXT("Unable to read local file via handle '%" UINT64_FMT "', error: %u, treating it as a missing attachment"), HandleNum, LastError)
404               Выходит из ближайшего цикла или switch — break;
406             Обновляет Offset операцией += с Length
408           Если (Offset != FileSize.QuadPart)
410             Операция — ++Index
411             Переходит к следующей итерации — continue;
413           Записывает в CompBuf значение FCompressedBuffer::FromCompressed(MemBuffer.MoveToShared())
415         Ветка препроцессора — #else // PLATFORM_WINDOWS
418           Вызывает checkf(false, TEXT("Passing file handles is not supported on this platform"))
421     Иначе
423       Объявляет — TUniquePtr<FArchive> ChunkReader(IFileManager::Get().CreateFileReader(*Path, FILEREAD_Silent));
424       Если (!ChunkReader)
427         Вызывает UE_LOGF(LogZenSerialization, Warning, "Unable to read local file '%ls', treating it as a missing attachment", *Path)
428         Операция — ++Index
429         Переходит к следующей итерации — continue;
431       Записывает в CompBuf значение FCompressedBuffer::Load(*ChunkReader)
434     Если (!CompBuf)
437       Вызывает UE_LOGF(LogZenSerialization, Error, "Local file '%ls' format is not compressed", *Path)
438       Вызывает Ar.SetError()
439       Возвращает false
441     Объявляет — FCbAttachment Attachment(MoveTemp(CompBuf), Entry.AttachmentHash);
442     Вызывает Package.AddAttachment(Attachment)
444   Иначе
444     Если (Entry.Flags & CbAttachmentEntry::IsObject)
446       Если (Index != 0)
448         Вызывает UE_LOGF(LogZenSerialization, Warning, "Package has an object attachment at index %d, which is not supported", Index)
449         Вызывает Ar.SetError()
450         Возвращает false
453       Объявляет — FSharedBuffer ObjectBuffer;
454       Если (Entry.Flags & CbAttachmentEntry::IsCompressed)
456         Объявляет — FCompressedBuffer CompBuf(FCompressedBuffer::FromCompressed(AttachmentData.MoveToShared()));
457         Записывает в ObjectBuffer значение CompBuf.Decompress()
459       Иначе
461         Записывает в ObjectBuffer значение AttachmentData.MoveToShared()
464       Если (!TrySetPackageObject(Package, MoveTemp(ObjectBuffer), Entry.AttachmentHash))
466         Вызывает Ar.SetError()
467         Возвращает false
470     Иначе
470       Если (Entry.Flags & CbAttachmentEntry::IsCompressed)
472         Объявляет — FCompressedBuffer CompBuf(FCompressedBuffer::FromCompressed(AttachmentData.MoveToShared()));
473         Объявляет — FCbAttachment Attachment(MoveTemp(CompBuf), Entry.AttachmentHash);
474         Вызывает Package.AddAttachment(Attachment)
476       Иначе
478         Объявляет — FCbAttachment Attachment(AttachmentData.MoveToShared(), Entry.AttachmentHash);
479         Вызывает Package.AddAttachment(Attachment)
482   Операция — ++Index
484 Возвращает true
```

<a id="sym-995092"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenHttp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995093"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticDebugCallback

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 51 · prototype

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticDebugCallback(CURL * Handle,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize,void * UserData)
```

[Разбор связанной реализации](symbols-0996.md#sym-995127)

<a id="sym-995094"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticReadFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 52 · prototype

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticReadFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-0996.md#sym-995128)

<a id="sym-995095"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticWriteHeaderFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 53 · prototype

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticWriteHeaderFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-0996.md#sym-995129)

<a id="sym-995096"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticWriteBodyFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 54 · prototype

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticWriteBodyFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-0996.md#sym-995130)

<a id="sym-995097"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticSeekFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 55 · prototype

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticSeekFn(void * UserData,curl_off_t Offset,int Origin)
```

[Разбор связанной реализации](symbols-0996.md#sym-995131)

<a id="sym-995098"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticSockoptFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 57 · prototype

```
int UE::Zen::FZenHttpRequest::FStatics::StaticSockoptFn(void * UserData,curl_socket_t CurlFd,curlsocktype Purpose)
```

[Разбор связанной реализации](symbols-0996.md#sym-995132)

<a id="sym-995099"></a>

## UE::Zen::FZenHttpRequest::FZenHttpRequest

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 61 · function

```
UE::Zen::FZenHttpRequest::FZenHttpRequest(const FZenServiceEndpoint & InEndpoint,bool bInLogErrors,uint32 InConnectTimeoutMS,uint32 InTimeoutMS)
```

AST · строки 61–70

```
62 Инициализирует — : bLogErrors(bInLogErrors) , ConnectTimeoutMS(InConnectTimeoutMS) , TimeoutMS(InTimeoutMS) , Domain(InEndpoint.GetURL()) , Endpoint(InEndpoint)
68 Записывает в Curl значение curl_easy_init()
69 Вызывает Reset()
```

<a id="sym-995100"></a>

## UE::Zen::FZenHttpRequest::~FZenHttpRequest

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 72 · function

```
UE::Zen::FZenHttpRequest::~FZenHttpRequest()
```

Передаёт управление curl_easy_cleanup с аргументами Curl. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает curl_easy_cleanup(Curl)
```

<a id="sym-995101"></a>

## UE::Zen::FZenHttpRequest::Reset

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 77 · function

```
void UE::Zen::FZenHttpRequest::Reset()
```

AST · строки 77–129

```
79 Вызывает Headers.Reset()
80 Вызывает ResponseHeader.Reset()
81 Вызывает ResponseBuffer.Reset()
82 Записывает в ResponseCode значение 0
83 Записывает в bResponseFormatValid значение true
84 Записывает в ReadDataView значение nullptr
85 Записывает в WriteDataBufferPtr значение nullptr
86 Записывает в WriteHeaderBufferPtr значение nullptr
87 Записывает в BytesSent значение 0
88 Записывает в BytesReceived значение 0
89 Записывает в CurlResult значение CURL_LAST
91 Вызывает curl_easy_reset(Curl)
94 Вызывает curl_easy_setopt(Curl, CURLOPT_CONNECTTIMEOUT_MS, ConnectTimeoutMS > 0 ? ConnectTimeoutMS : 5000L)
95 Если (TimeoutMS > 0)
97   Вызывает curl_easy_setopt(Curl, CURLOPT_TIMEOUT_MS, TimeoutMS)
99 Вызывает curl_easy_setopt(Curl, CURLOPT_EXPECT_100_TIMEOUT_MS, 0)
100 Вызывает curl_easy_setopt(Curl, CURLOPT_NOSIGNAL, 1L)
101 Вызывает curl_easy_setopt(Curl, CURLOPT_DNS_CACHE_TIMEOUT, -1L)
102 Вызывает curl_easy_setopt(Curl, CURLOPT_BUFFERSIZE, 256 * 1024L)
103 Вызывает curl_easy_setopt(Curl, CURLOPT_NOPROXY, "*")
104 Вызывает curl_easy_setopt(Curl, CURLOPT_UPLOAD_BUFFERSIZE, 2 * 1024L * 1024L)
106 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, this)
107 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERFUNCTION, &FZenHttpRequest::FStatics::StaticWriteHeaderFn)
108 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEDATA, this)
109 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEFUNCTION, &FZenHttpRequest::FStatics::StaticWriteBodyFn)
111 Вызывает curl_easy_setopt(Curl, CURLOPT_SEEKDATA, this)
112 Вызывает curl_easy_setopt(Curl, CURLOPT_SEEKFUNCTION, &FZenHttpRequest::FStatics::StaticSeekFn)
113 Ветка препроцессора — #if PLATFORM_WINDOWS
114   Вызывает curl_easy_setopt(Curl, CURLOPT_SOCKOPTFUNCTION, &FZenHttpRequest::FStatics::StaticSockoptFn)
117 Ветка препроцессора — #if UE_ZENDDC_HTTP_DEBUG
118   Вызывает curl_easy_setopt(Curl, CURLOPT_DEBUGDATA, this)
119   Вызывает curl_easy_setopt(Curl, CURLOPT_DEBUGFUNCTION, &FZenHttpRequest::FStatics::StaticDebugCallback)
120   Вызывает curl_easy_setopt(Curl, CURLOPT_VERBOSE, 1L)
123 Если (Endpoint.GetSocketType() == FZenServiceEndpoint::ESocketType::Unix)
125   Объявляет — TAnsiStringBuilder<256> AsUtf8;
126   Операция — AsUtf8 << Endpoint.GetName()
127   Вызывает curl_easy_setopt(Curl, CURLOPT_UNIX_SOCKET_PATH, AsUtf8.ToString())
```

<a id="sym-995102"></a>

## UE::Zen::FZenHttpRequest::Initialize

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 131 · function

```
void UE::Zen::FZenHttpRequest::Initialize(bool bInLogErrors)
```

Выполняет присваивание bLogErrors из bInLogErrors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в bLogErrors значение bInLogErrors
```

<a id="sym-995103"></a>

## UE::Zen::FZenHttpRequest::GetError

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 136 · function

```
FAnsiStringView UE::Zen::FZenHttpRequest::GetError() const
```

AST · строки 136–143

```
138 Если (CurlResult != CURLE_OK)
140   Возвращает curl_easy_strerror((CURLcode)CurlResult)
142 Возвращает {}
```

<a id="sym-995104"></a>

## UE::Zen::FZenHttpRequest::AddHeader

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 145 · function

```
void UE::Zen::FZenHttpRequest::AddHeader(FStringView Header,FStringView Value)
```

AST · строки 145–150

```
147 Объявляет — TStringBuilder<128> Sb;
148 Операция — Sb << Header << TEXTVIEW(": ") << Value
149 Вызывает Headers.Emplace(Sb)
```

<a id="sym-995105"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPut

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 152 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingPut(const TCHAR * Uri,const FCompositeBuffer & Buffer,EContentType ContentType)
```

AST · строки 152–167

```
154 Объявляет — uint64 ContentLength = 0u;
156 Записывает в ContentLength значение Buffer.GetSize()
157 Вызывает curl_easy_setopt(Curl, CURLOPT_UPLOAD, 1L)
158 Вызывает curl_easy_setopt(Curl, CURLOPT_INFILESIZE, ContentLength)
159 Вызывает curl_easy_setopt(Curl, CURLOPT_READDATA, this)
160 Вызывает curl_easy_setopt(Curl, CURLOPT_READFUNCTION, &FZenHttpRequest::FStatics::StaticReadFn)
162 Вызывает AddHeader(TEXTVIEW("Content-Type"), GetMimeType(ContentType))
164 Записывает в ReadDataView значение &Buffer
166 Возвращает PerformBlocking(Uri, RequestVerb::Put, ContentLength)
```

<a id="sym-995106"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPost

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 169 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingPost(FStringView Uri,FCbObjectView Obj,EContentType AcceptType)
```

AST · строки 169–176

```
172 Объявляет — FLargeMemoryWriter Out;
173 Вызывает Obj.CopyTo(Out)
175 Возвращает PerformBlockingPost(Uri, Out.GetView(), EContentType::CbObject, AcceptType)
```

<a id="sym-995107"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPostPackage

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 178 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingPostPackage(FStringView Uri,const FCbPackage & Package,EContentType AcceptType)
```

AST · строки 178–184

```
180 Объявляет — FLargeMemoryWriter Out;
181 Вызывает Http::SaveCbPackage(Package, Out)
183 Возвращает PerformBlockingPost(Uri, Out.GetView(), EContentType::CbPackage, AcceptType)
```

<a id="sym-995108"></a>

## UE::Zen::FZenHttpRequest::PerformRpc

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 186 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformRpc(FStringView Uri,FCbObjectView Request,FCbPackage & OutResponse)
```

AST · строки 186–190

```
188 Возвращает ParseRpcResponse( PerformBlockingPost(Uri, Request, EContentType::CbPackage), OutResponse)
```

<a id="sym-995109"></a>

## UE::Zen::FZenHttpRequest::PerformRpc

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 192 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformRpc(FStringView Uri,const FCbPackage & Request,FCbPackage & OutResponse)
```

AST · строки 192–196

```
194 Возвращает ParseRpcResponse( PerformBlockingPostPackage(Uri, Request, EContentType::CbPackage), OutResponse)
```

<a id="sym-995110"></a>

## UE::Zen::FZenHttpRequest::ParseRpcResponse

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 198 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::ParseRpcResponse(FZenHttpRequest::Result ResultFromPost,FCbPackage & OutResponse)
```

AST · строки 198–222

```
200 Если (ResultFromPost != Result::Success || !IsSuccessCode(ResponseCode))
202   Возвращает Result::Failed
205 Если (ResponseBuffer.Num())
208   Объявляет — FLargeMemoryReader Ar(ResponseBuffer.GetData(), ResponseBuffer.Num());
209   Если (Http::TryLoadCbPackage(OutResponse, Ar))
211     Возвращает Result::Success
214   Объявляет — FLargeMemoryReader Ar(ResponseBuffer.GetData(), ResponseBuffer.Num());
215   Если (!OutResponse.TryLoad(Ar))
217     Возвращает Result::Failed
221 Возвращает Result::Success
```

<a id="sym-995111"></a>

## UE::Zen::FZenHttpRequest::GetResponseAsPackage

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 224 · function

```
FCbPackage UE::Zen::FZenHttpRequest::GetResponseAsPackage() const
```

AST · строки 224–236

```
226 Объявляет — const TArray64<uint8>& Response = GetResponseBuffer();
227 Объявляет — FLargeMemoryReader Reader(Response.GetData(), Response.Num());
229 Объявляет — FCbPackage Package;
230 Если (!Http::TryLoadCbPackage(Package, Reader))
232   Возвращает {}
235 Возвращает Package
```

<a id="sym-995112"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPost

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 238 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingPost(FStringView Uri,FMemoryView Payload,EContentType ContentType,EContentType AcceptType)
```

AST · строки 238–260

```
241 Объявляет — uint64 ContentLength = 0u;
243 Вызывает curl_easy_setopt(Curl, CURLOPT_POST, 1L)
244 Вызывает curl_easy_setopt(Curl, CURLOPT_POSTFIELDSIZE, Payload.GetSize())
245 Вызывает curl_easy_setopt(Curl, CURLOPT_READDATA, this)
246 Вызывает curl_easy_setopt(Curl, CURLOPT_READFUNCTION, &FZenHttpRequest::FStatics::StaticReadFn)
248 Вызывает AddHeader(TEXTVIEW("Content-Type"), GetMimeType(ContentType))
249 Если (AcceptType != EContentType::UnknownContentType)
251   Вызывает AddHeader(TEXTVIEW("Accept"), GetMimeType(EContentType::CbPackage))
254 Записывает в ContentLength значение Payload.GetSize()
256 Объявляет — FCompositeBuffer Buffer(FSharedBuffer::MakeView(Payload));
257 Записывает в ReadDataView значение &Buffer
259 Возвращает PerformBlocking(Uri, RequestVerb::Post, ContentLength)
```

<a id="sym-995113"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingDownload

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 262 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingDownload(FStringView Uri,TArray64<uint8> * Buffer,EContentType AcceptType)
```

AST · строки 262–270

```
264 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPGET, 1L)
265 Записывает в WriteDataBufferPtr значение Buffer
267 Вызывает AddHeader(TEXTVIEW("Accept"), GetMimeType(AcceptType))
269 Возвращает PerformBlocking(Uri, RequestVerb::Get, 0u)
```

<a id="sym-995114"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingDownload

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 272 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingDownload(const TCHAR * Uri,FCbPackage & OutPackage)
```

AST · строки 272–289

```
274 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPGET, 1L)
275 Вызывает OutPackage.Reset()
277 Вызывает AddHeader(TEXTVIEW("Accept"), GetMimeType(EContentType::CbPackage))
280 Объявляет — TArray64<uint8> PackageBytes;
281 Записывает в WriteDataBufferPtr значение &PackageBytes
282 Объявляет — Result LocalResult = PerformBlocking(Uri, RequestVerb::Get, 0u);
283 Если (IsSuccessCode(ResponseCode))
285   Объявляет — FLargeMemoryReader Ar(PackageBytes.GetData(), PackageBytes.Num());
286   Записывает в bResponseFormatValid значение OutPackage.TryLoad(Ar)
288 Возвращает LocalResult
```

<a id="sym-995115"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingHead

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 291 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingHead(FStringView Uri,EContentType AcceptType)
```

AST · строки 291–298

```
293 Вызывает curl_easy_setopt(Curl, CURLOPT_NOBODY, 1L)
295 Вызывает AddHeader(TEXTVIEW("Accept"), GetMimeType(AcceptType))
297 Возвращает PerformBlocking(Uri, RequestVerb::Head, 0u)
```

<a id="sym-995116"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingDelete

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 300 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlockingDelete(const FStringView Uri)
```

AST · строки 300–305

```
302 Вызывает curl_easy_setopt(Curl, CURLOPT_CUSTOMREQUEST, "DELETE")
304 Возвращает PerformBlocking(Uri, RequestVerb::Delete, 0u)
```

<a id="sym-995117"></a>

## UE::Zen::GetSessionIdHeader

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 307 · function

```
const char * UE::Zen::GetSessionIdHeader()
```

AST · строки 307–316

```
308 Объявляет — static FCbObjectId SessionId = FApp::GetSessionObjectId();
309 Объявляет — static const char* HeaderString = [&] { static TAnsiStringBuilder<64> SessionIdHeader; SessionIdHeader << "UE-Session: " << SessionId; return SessionIdHeader.GetData(); }();
315 Возвращает HeaderString
```

<a id="sym-995118"></a>

## UE::Zen::GetSessionIdHeader::__anon1e23b0f50102

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 309 · function

```
UE::Zen::GetSessionIdHeader::__anon1e23b0f50102
```

Лямбда AST · строки 309–313

```
309 Захват лямбды — [&]
310 Объявляет — static TAnsiStringBuilder<64> SessionIdHeader;
311 Операция — SessionIdHeader << "UE-Session: " << SessionId
312 Возвращает SessionIdHeader.GetData()
```

<a id="sym-995119"></a>

## UE::Zen::FZenHttpRequest::PerformBlocking

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 320 · function

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::PerformBlocking(FStringView Uri,RequestVerb Verb,uint64 ContentLength)
```

AST с фрагментами · строки 320–388

```
322 Вызывает LLM_SCOPE_BYTAG(ZenDDC)
324 Цикл с условием — while (Uri.StartsWith(TEXT('/')))
326   Вызывает Uri.RightChopInline(1)
329 Объявляет — TAnsiStringBuilder<32> RequestIdHeader;
330 Операция — RequestIdHeader << "UE-Request: " << RequestId++
332 Объявляет — const char* CommonHeaders[] = { GetSessionIdHeader(), RequestIdHeader.GetData(), // Strip any Expect: 100-Continue header since this just introduces latency "Expect:", nullptr };
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenHttp_CurlPerform)
343 Объявляет — FString Url = FString::Printf(TEXT("%s/%s"), *Domain, *FString(Uri));
344 Вызывает curl_easy_setopt(Curl, CURLOPT_URL, TCHAR_TO_ANSI(*Url))
347 Записывает в WriteHeaderBufferPtr значение &ResponseHeader
348 Если (WriteDataBufferPtr == nullptr)
350   Записывает в WriteDataBufferPtr значение &ResponseBuffer
353 Если ((Verb != RequestVerb::Delete) && (Verb != RequestVerb::Get))
355   Вызывает Headers.Add(FString::Printf(TEXT("Content-Length: %" UINT64_FMT), ContentLength))
359 Объявляет — curl_slist* CurlHeaders = nullptr;
361 Цикл — for (uint8 i = 0; CommonHeaders[i] != nullptr; ++i)
363   Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, CommonHeaders[i])
366 Перебор — for (const FString& Header : Headers)
368   Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, TCHAR_TO_ANSI(*Header))
370 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPHEADER, CurlHeaders)
373 Записывает в CurlResult значение curl_easy_perform(Curl)
376 Объявляет — bool bRedirected = false;
377 Если (CURLE_OK == curl_easy_getinfo(Curl, CURLINFO_RESPONSE_CODE, &ResponseCode))
379   Записывает в bRedirected значение (ResponseCode >= 300 && ResponseCode < 400)
382 Вызывает LogResult(CurlResult, *FString(Uri), Verb)
385 Вызывает curl_slist_free_all(CurlHeaders)
387 Возвращает CurlResult == CURLE_OK ? Result::Success : Result::Failed
```

<a id="sym-995120"></a>

## UE::Zen::FZenHttpRequest::GetHeader

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 393 · function

```
bool UE::Zen::FZenHttpRequest::GetHeader(const ANSICHAR * Header,FString & OutValue) const
```

AST · строки 393–411

```
395 Вызывает check(CurlResult != CURL_LAST)
397 Объявляет — const ANSICHAR* HeadersBuffer = (const ANSICHAR*)ResponseHeader.GetData();
398 Объявляет — size_t HeaderLen = strlen(Header);
401 Если (const ANSICHAR* Found = strstr(HeadersBuffer, Header))
403   Объявляет — const ANSICHAR* Linebreak = strchr(Found, '\r');
404   Объявляет — const ANSICHAR* ValueStart = Found + HeaderLen + 2;
405   Объявляет — const size_t ValueSize = Linebreak - ValueStart;
406   Объявляет — FUTF8ToTCHAR TCHARData(ValueStart, ValueSize);
407   Записывает в OutValue значение FString::ConstructFromPtrSize(TCHARData.Get(), TCHARData.Length())
408   Возвращает true
410 Возвращает false
```

<a id="sym-995121"></a>

## UE::Zen::FZenHttpRequest::LexResponseCodeToString

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 413 · function

```
FAnsiStringView UE::Zen::FZenHttpRequest::LexResponseCodeToString(int HttpCode)
```

AST · строки 413–485

```
415 Выбор ветви — switch (HttpCode)
418   Ветка 100
418     Возвращает "Continue"
419   Ветка 101
419     Возвращает "Switching Protocols"
422   Ветка 200
422     Возвращает "OK"
423   Ветка 201
423     Возвращает "Created"
424   Ветка 202
424     Возвращает "Accepted"
425   Ветка 204
425     Возвращает "No Content"
426   Ветка 205
426     Возвращает "Reset Content"
427   Ветка 206
427     Возвращает "Partial Content"
430   Ветка 300
430     Возвращает "Multiple Choices"
431   Ветка 301
431     Возвращает "Moved Permanently"
432   Ветка 302
432     Возвращает "Found"
433   Ветка 303
433     Возвращает "See Other"
434   Ветка 304
434     Возвращает "Not Modified"
435   Ветка 305
435     Возвращает "Use Proxy"
436   Ветка 306
436     Возвращает "Switch Proxy"
437   Ветка 307
437     Возвращает "Temporary Redirect"
438   Ветка 308
438     Возвращает "Permanent Redirect"
441   Ветка 400
441     Возвращает "Bad Request"
442   Ветка 401
442     Возвращает "Unauthorized"
443   Ветка 402
443     Возвращает "Payment Required"
444   Ветка 403
444     Возвращает "Forbidden"
445   Ветка 404
445     Возвращает "Not Found"
446   Ветка 405
446     Возвращает "Method Not Allowed"
447   Ветка 406
447     Возвращает "Not Acceptable"
448   Ветка 407
448     Возвращает "Proxy Authentication Required"
449   Ветка 408
449     Возвращает "Request Timeout"
450   Ветка 409
450     Возвращает "Conflict"
451   Ветка 410
451     Возвращает "Gone"
452   Ветка 411
452     Возвращает "Length Required"
453   Ветка 412
453     Возвращает "Precondition Failed"
454   Ветка 413
454     Возвращает "Payload Too Large"
455   Ветка 414
455     Возвращает "URI Too Long"
456   Ветка 415
456     Возвращает "Unsupported Media Type"
457   Ветка 416
457     Возвращает "Range Not Satisfiable"
458   Ветка 417
458     Возвращает "Expectation Failed"
459   Ветка 418
459     Возвращает "I'm a teapot"
460   Ветка 421
460     Возвращает "Misdirected Request"
461   Ветка 422
461     Возвращает "Unprocessable Entity"
462   Ветка 423
462     Возвращает "Locked"
463   Ветка 424
463     Возвращает "Failed Dependency"
464   Ветка 425
464     Возвращает "Too Early"
465   Ветка 426
465     Возвращает "Upgrade Required"
466   Ветка 428
466     Возвращает "Precondition Required"
467   Ветка 429
467     Возвращает "Too Many Requests"
468   Ветка 431
468     Возвращает "Request Header Fields Too Large"
471   Ветка 500
471     Возвращает "Internal Server Error"
472   Ветка 501
472     Возвращает "Not Implemented"
473   Ветка 502
473     Возвращает "Bad Gateway"
474   Ветка 503
474     Возвращает "Service Unavailable"
475   Ветка 504
475     Возвращает "Gateway Timeout"
476   Ветка 505
476     Возвращает "HTTP Version Not Supported"
477   Ветка 506
477     Возвращает "Variant Also Negotiates"
478   Ветка 507
478     Возвращает "Insufficient Storage"
479   Ветка 508
479     Возвращает "Loop Detected"
480   Ветка 510
480     Возвращает "Not Extended"
481   Ветка 511
481     Возвращает "Network Authentication Required"
483   Ветка default
483     Возвращает "Unknown Result"
```

<a id="sym-995122"></a>

## UE::Zen::FZenHttpRequest::LogResult

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 488 · function

```
void UE::Zen::FZenHttpRequest::LogResult(long InResult,const TCHAR * Uri,RequestVerb Verb) const
```

AST · строки 488–565

```
490 Объявляет — CURLcode Result = (CURLcode)InResult;
491 Если (Result == CURLE_OK)
493   Объявляет — bool bSuccess = false;
494   Объявляет — const TCHAR* VerbStr = nullptr;
495   Объявляет — FString AdditionalInfo;
497   Объявляет — const bool Is404 = (ResponseCode == 404);
498   Объявляет — const bool Is2xx = (ResponseCode >= 200) && (ResponseCode <= 299);
500   Выбор ветви — switch (Verb)
502     Ветка RequestVerb::Head
503       Записывает в bSuccess значение Is2xx || Is404
504       Записывает в VerbStr значение TEXT("querying")
505       Выходит из ближайшего цикла или switch — break;
506     Ветка RequestVerb::Get
507       Записывает в bSuccess значение Is2xx || Is404
508       Записывает в VerbStr значение TEXT("fetching")
509       Записывает в AdditionalInfo значение FString::Printf(TEXT("Received: %zu bytes."), BytesReceived)
510       Выходит из ближайшего цикла или switch — break;
511     Ветка RequestVerb::Put
512       Записывает в bSuccess значение Is2xx
513       Записывает в VerbStr значение TEXT("updating")
514       Записывает в AdditionalInfo значение FString::Printf(TEXT("Sent: %zu bytes."), BytesSent)
515       Выходит из ближайшего цикла или switch — break;
516     Ветка RequestVerb::Post
517       Записывает в bSuccess значение Is2xx || Is404
518       Записывает в VerbStr значение TEXT("posting")
519       Выходит из ближайшего цикла или switch — break;
520     Ветка RequestVerb::Delete
521       Записывает в bSuccess значение Is2xx || Is404
522       Записывает в VerbStr значение TEXT("deleting")
523       Выходит из ближайшего цикла или switch — break;
526   Если (bSuccess)
528     Вызывает UE_LOGF( LogZenHttp, Verbose, "Finished %ls zen data (response %ld) from %ls. %ls", VerbStr, ResponseCode, Uri, *AdditionalInfo )
538   Иначе
538     Если (bLogErrors)
541       Объявляет — FString Response = GetAnsiBufferAsString(ResponseBuffer.Num() > 0 ? ResponseBuffer : ResponseHeader);
542       Вызывает Response.ReplaceCharInline(TEXT('\n'), TEXT(' '))
543       Вызывает Response.ReplaceCharInline(TEXT('\r'), TEXT(' '))
544       Вызывает UE_LOGF( LogZenHttp, Error, "Failed %ls zen data (response %ld) from %ls. Response: %ls", VerbStr, ResponseCode, Uri, *Response )
555 Иначе
555   Если (bLogErrors)
557     Вызывает UE_LOGF( LogZenHttp, Error, "Error while connecting to %ls: %ls", *Domain, ANSI_TO_TCHAR(curl_easy_strerror(Result)) )
```

<a id="sym-995123"></a>

## UE::Zen::FZenHttpRequest::GetAnsiBufferAsString

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 567 · function

```
FString UE::Zen::FZenHttpRequest::GetAnsiBufferAsString(const TArray64<uint8> & Buffer)
```

AST · строки 567–572

```
570 Объявляет — FUTF8ToTCHAR TCHARData(reinterpret_cast<const ANSICHAR*>(Buffer.GetData()), IntCastChecked<int32>(Buffer.Num()));
571 Возвращает FString::ConstructFromPtrSize(TCHARData.Get(), TCHARData.Length())
```

<a id="sym-995124"></a>

## UE::Zen::FZenHttpRequest::GetResponseAsString

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 574 · function

```
FString UE::Zen::FZenHttpRequest::GetResponseAsString() const
```

Возвращает результат GetAnsiBufferAsString с аргументами ResponseBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает GetAnsiBufferAsString(ResponseBuffer)
```

<a id="sym-995125"></a>

## UE::Zen::FZenHttpRequest::GetDetailedResultString

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 579 · function

```
FString UE::Zen::FZenHttpRequest::GetDetailedResultString(FStringView Uri) const
```

AST · строки 579–604

```
581 Объявляет — TStringBuilder<256> SB;
582 Если (CurlResult != CURLE_OK)
584   Операция — SB << TEXTVIEW("Failed: ") << GetError()
585   Операция — SB << TEXTVIEW(" (") << CurlResult << TEXTVIEW(") ")
587 Операция — SB << TEXTVIEW("Url: ") << Uri
589 Если (ResponseCode != 0)
591   Операция — SB << TEXTVIEW(" Response: ") << LexResponseCodeToString(ResponseCode) << TEXTVIEW(" (") << ResponseCode << TEXTVIEW(")")
594 Объявляет — FString ResponseString = GetResponseAsString();
595 Если (!ResponseString.IsEmpty())
597   Операция — SB << TEXTVIEW(" \"") << ResponseString << TEXTVIEW("\"")
599 Иначе
599   Если (int64 PayloadSize = ResponseBuffer.Num(); PayloadSize > 0)
601     Операция — SB << TEXTVIEW(" ") << PayloadSize << TEXTVIEW(" bytes")
603 Возвращает SB.ToString()
```

<a id="sym-995126"></a>

## UE::Zen::FZenHttpRequest::GetResponseAsObject

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 606 · function

```
FCbObjectView UE::Zen::FZenHttpRequest::GetResponseAsObject() const
```

AST · строки 606–609

```
608 Возвращает FCbObjectView(ResponseBuffer.GetData())
```

<a id="sym-995127"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticDebugCallback

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 611 · function

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticDebugCallback(CURL * Handle,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize,void * UserData)
```

Границы Ctags · строки 611–663

```
613 Объявляет — FZenHttpRequest* Request = static_cast<FZenHttpRequest*>(UserData);
615 Выбор ветви — switch (DebugInfoType)
617   Ветка CURLINFO_TEXT
621     Записывает в DebugInfoSize значение FMath::Min(DebugInfoSize, (size_t)1023)
624     Объявляет — char* FoundNulPtr = (char*)memchr(DebugInfo, 0, DebugInfoSize);
625     Объявляет — int CalculatedSize = FoundNulPtr != nullptr ? FoundNulPtr - DebugInfo : DebugInfoSize;
627     Объявляет — auto ConvertedString = StringCast<TCHAR>(static_cast<const ANSICHAR*>(DebugInfo), CalculatedSize);
628     Объявляет — FString DebugText = FString::ConstructFromPtrSize(ConvertedString.Get(), ConvertedString.Length());
629     Вызывает DebugText.ReplaceInline(TEXT("\n"), TEXT(""), ESearchCase::CaseSensitive)
630     Вызывает DebugText.ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
631     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: '%ls'", Request, *DebugText)
633     Выходит из ближайшего цикла или switch — break;
635   Ветка CURLINFO_HEADER_IN
636     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: Received header (%zd bytes)", Request, DebugInfoSize)
637     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL HEADER <<< %*s", uint32(DebugInfoSize), DebugInfo)
638     Выходит из ближайшего цикла или switch — break;
640   Ветка CURLINFO_HEADER_OUT
641     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: Send header (%zd bytes)", Request, DebugInfoSize)
642     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL HEADER >>> %*s", uint32(DebugInfoSize), DebugInfo)
643     Выходит из ближайшего цикла или switch — break;
645   Ветка CURLINFO_DATA_IN
646     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: Received data (%zd bytes)", Request, DebugInfoSize)
647     Выходит из ближайшего цикла или switch — break;
649   Ветка CURLINFO_DATA_OUT
650     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: Sent data (%zd bytes)", Request, DebugInfoSize)
651     Выходит из ближайшего цикла или switch — break;
653   Ветка CURLINFO_SSL_DATA_IN
654     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: Received SSL data (%zd bytes)", Request, DebugInfoSize)
655     Выходит из ближайшего цикла или switch — break;
657   Ветка CURLINFO_SSL_DATA_OUT
658     Вызывает UE_LOGF(LogZenHttp, VeryVerbose, "CURL %p: Sent SSL data (%zd bytes)", Request, DebugInfoSize)
659     Выходит из ближайшего цикла или switch — break;
662 Возвращает 0
```

<a id="sym-995128"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticReadFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 665 · function

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticReadFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

Границы Ctags · строки 665–678

```
667 Объявляет — FZenHttpRequest* Request = static_cast<FZenHttpRequest*>(UserData);
668 Вызывает check(Request->ReadDataView)
669 Объявляет — const FCompositeBuffer& ReadDataView = *Request->ReadDataView;
671 Объявляет — const size_t Offset = Request->BytesSent;
672 Объявляет — const size_t ReadSize = FMath::Min((size_t)ReadDataView.GetSize() - Offset, SizeInBlocks * BlockSizeInBytes);
673 Вызывает check(ReadDataView.GetSize() >= Offset + ReadSize)
675 Вызывает Memcpy(Ptr, ReadDataView, Offset, ReadSize)
676 Обновляет Request->BytesSent операцией += с ReadSize
677 Возвращает ReadSize
```

<a id="sym-995129"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticWriteHeaderFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 680 · function

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticWriteHeaderFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

Границы Ctags · строки 680–700

```
682 Объявляет — FZenHttpRequest* Request = static_cast<FZenHttpRequest*>(UserData);
683 Объявляет — const size_t WriteSize = SizeInBlocks * BlockSizeInBytes;
684 Объявляет — TArray64<uint8>* WriteHeaderBufferPtr = Request->WriteHeaderBufferPtr;
685 Если (WriteHeaderBufferPtr && WriteSize > 0)
687   Объявляет — const size_t CurrentBufferLength = WriteHeaderBufferPtr->Num();
688   Если (CurrentBufferLength > 0)
691     Записывает в (*WriteHeaderBufferPtr)[CurrentBufferLength - 1] значение ' '
695   Вызывает WriteHeaderBufferPtr->Append((const uint8*)Ptr, WriteSize + 1)
696   Записывает в (*WriteHeaderBufferPtr)[WriteHeaderBufferPtr->Num() - 1] значение 0
697   Возвращает WriteSize
699 Возвращает 0
```

<a id="sym-995130"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticWriteBodyFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 702 · function

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticWriteBodyFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

Границы Ctags · строки 702–734

```
704 Объявляет — FZenHttpRequest* Request = static_cast<FZenHttpRequest*>(UserData);
705 Объявляет — const int64 WriteSize = IntCastChecked<int64>(SizeInBlocks * BlockSizeInBytes);
706 Объявляет — TArray64<uint8>* WriteDataBufferPtr = Request->WriteDataBufferPtr;
708 Если (WriteDataBufferPtr && WriteSize > 0)
712   Если (Request->BytesReceived == 0 && Request->WriteHeaderBufferPtr)
714     Объявляет — static const ANSICHAR* ContentLengthHeaderStr = "Content-Length: ";
715     Объявляет — const ANSICHAR* Header = (const ANSICHAR*)Request->WriteHeaderBufferPtr->GetData();
717     Если (const ANSICHAR* ContentLengthHeader = FCStringAnsi::Strstr(Header, ContentLengthHeaderStr))
719       Объявляет — int64 ContentLength = FCStringAnsi::Atoi64(ContentLengthHeader + strlen(ContentLengthHeaderStr));
720       Если (ContentLength > 0)
722         Вызывает WriteDataBufferPtr->Reserve(ContentLength)
728   Вызывает WriteDataBufferPtr->Append((const uint8*)Ptr, WriteSize)
729   Обновляет Request->BytesReceived операцией += с WriteSize
730   Возвращает WriteSize
733 Возвращает 0
```

<a id="sym-995131"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticSeekFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 736 · function

```
size_t UE::Zen::FZenHttpRequest::FStatics::StaticSeekFn(void * UserData,curl_off_t Offset,int Origin)
```

Границы Ctags · строки 736–764

```
738 Объявляет — FZenHttpRequest* Request = static_cast<FZenHttpRequest*>(UserData);
739 Объявляет — size_t NewPosition = 0;
740 Объявляет — uint64 ReadDataSize = Request->ReadDataView ? Request->ReadDataView->GetSize() : 0;
742 Выбор ветви — switch (Origin)
744   Ветка SEEK_SET
745     Записывает в NewPosition значение Offset
746     Выходит из ближайшего цикла или switch — break;
747   Ветка SEEK_CUR
748     Записывает в NewPosition значение Request->BytesSent + Offset
749     Выходит из ближайшего цикла или switch — break;
750   Ветка SEEK_END
751     Записывает в NewPosition значение ReadDataSize + Offset
752     Выходит из ближайшего цикла или switch — break;
756 Если (NewPosition < 0 || NewPosition >= ReadDataSize)
758   Возвращает CURL_SEEKFUNC_FAIL
762 Записывает в Request->BytesSent значение NewPosition
763 Возвращает CURL_SEEKFUNC_OK
```

<a id="sym-995132"></a>

## UE::Zen::FZenHttpRequest::FStatics::StaticSockoptFn

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 767 · function

```
int UE::Zen::FZenHttpRequest::FStatics::StaticSockoptFn(void * UserData,curl_socket_t CurlFd,curlsocktype Purpose)
```

Границы Ctags · строки 767–777

```
773 Объявляет — int LoopbackOptionValue = 1;
774 Объявляет — DWORD OptionNumberOfBytesReturned = 0;
775 Вызывает WSAIoctl(CurlFd, SIO_LOOPBACK_FAST_PATH, &LoopbackOptionValue, sizeof(LoopbackOptionValue), NULL, 0, &OptionNumberOfBytesReturned, 0, 0)
776 Возвращает CURL_SOCKOPT_OK
```

<a id="sym-995133"></a>

## UE::Zen::FZenHttpRequestPool::FZenHttpRequestPool

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 782 · function

```
UE::Zen::FZenHttpRequestPool::FZenHttpRequestPool(const FZenServiceEndpoint & Endpoint,uint32 PoolEntryCount)
```

AST · строки 782–791

```
784 Вызывает Pool.SetNum(PoolEntryCount)
786 Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
788   Записывает в Pool[i].IsAllocated значение 0u
789   Записывает в Pool[i].Request значение new FZenHttpRequest(Endpoint, true /* bLogErrors */)
```

<a id="sym-995134"></a>

## UE::Zen::FZenHttpRequestPool::~FZenHttpRequestPool

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 793 · function

```
UE::Zen::FZenHttpRequestPool::~FZenHttpRequestPool()
```

AST · строки 793–802

```
795 Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
798   Вызывает check(Pool[i].IsAllocated.load(std::memory_order_relaxed) == 0u)
800   Операция — delete Pool[i].Request
```

<a id="sym-995135"></a>

## UE::Zen::FZenHttpRequestPool::WaitForFreeRequest

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 811 · function

```
FZenHttpRequest * UE::Zen::FZenHttpRequestPool::WaitForFreeRequest()
```

AST · строки 811–832

```
813 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenHttp_WaitForConnPool)
815 Цикл с условием — while (true)
817   Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
819     Если (!Pool[i].IsAllocated.load(std::memory_order_relaxed))
821       Объявляет — uint8 Expected = 0u;
822       Если (Pool[i].IsAllocated.compare_exchange_strong(Expected, 1u))
824         Возвращает Pool[i].Request
830   Вызывает FPlatformProcess::Sleep(UE_ZENDDC_BACKEND_WAIT_INTERVAL)
```

<a id="sym-995136"></a>

## UE::Zen::FZenHttpRequestPool::ReleaseRequestToPool

Source/Developer/Zen/Private/ZenServerHttp.cpp, строка 838 · function

```
void UE::Zen::FZenHttpRequestPool::ReleaseRequestToPool(FZenHttpRequest * Request)
```

AST · строки 838–851

```
840 Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
842   Если (Pool[i].Request == Request)
844     Вызывает Request->Reset()
845     Объявляет — uint8 Expected = 1u;
846     Вызывает Pool[i].IsAllocated.compare_exchange_strong(Expected, 0u)
847     Завершает вызов без значения
850 Вызывает check(false)
```

<a id="sym-995137"></a>

## UE::Zen::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 59 · prototype

```
UE::Zen::DEFINE_LOG_CATEGORY_STATIC(LogZenServiceInstance,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995138"></a>

## UE::Zen::FZenServiceEndpoint::FZenServiceEndpoint

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 61 · function

```
UE::Zen::FZenServiceEndpoint::FZenServiceEndpoint(FStringView InName,uint16 InPort)
```

AST · строки 61–70

```
62 Инициализирует — : Name(InName) , Port(InPort)
65 Если (InName.EndsWith(TEXT(".sock")))
67   Вызывает checkf(Port == 0, TEXT("Host name appears to be a Unix socket path (contains slashes) and therefore port should be 0"))
68   Записывает в SocketType значение ESocketType::Unix
```

<a id="sym-995139"></a>

## UE::Zen::FZenServiceEndpoint::GetHostName

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 72 · function

```
FStringView UE::Zen::FZenServiceEndpoint::GetHostName() const
```

AST · строки 72–75

```
74 Возвращает (GetSocketType() == ESocketType::Tcp) ? Name : TEXTVIEW("localhost")
```

<a id="sym-995140"></a>

## UE::Zen::FZenServiceEndpoint::GetURL

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 77 · function

```
FString UE::Zen::FZenServiceEndpoint::GetURL() const
```

AST · строки 77–87

```
79 Объявляет — TStringBuilder<128> Builder;
80 Операция — Builder << TEXTVIEW("http://")
81 Операция — Builder << GetHostName()
82 Если (Port > 0)
84   Операция — Builder << TEXT(":") << Port
86 Возвращает FString(Builder)
```

<a id="sym-995141"></a>

## UE::Zen::FZenServiceLink::operator bool

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 95 · function

```
UE::Zen::FZenServiceLink::operator bool() const
```

Границы Ctags · строки 95–98

```
97 Возвращает !ServicePath.IsEmpty() && !UtilityPath.IsEmpty() && Version
```

<a id="sym-995142"></a>

## UE::Zen::FZenServiceLink::Read

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 100 · function

```
FZenServiceLink UE::Zen::FZenServiceLink::Read(const FString & Filename)
```

AST · строки 100–131

```
102 Объявляет — FString JsonText;
103 Если (FFileHelper::LoadFileToString(JsonText, *Filename))
105   Объявляет — TSharedPtr<FJsonObject> JsonObject;
106   Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonText);
107   Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
109     Объявляет — FString ServicePath = JsonObject->GetFieldUntyped(TEXT("ServicePath"))->AsString();
110     Объявляет — FString UtilityPath = JsonObject->GetFieldUntyped(TEXT("UtilityPath"))->AsString();
111     Объявляет — auto VersionObject = JsonObject->GetFieldUntyped(TEXT("Version"))->AsObject();
112     Если (VersionObject)
114       Объявляет — uint32_t MajorVersion = static_cast<uint32_t>(VersionObject->TryGetField(TEXT("Major"))->AsNumber());
115       Объявляет — uint32_t MinorVersion = static_cast<uint32_t>(VersionObject->TryGetField(TEXT("Minor"))->AsNumber());
116       Объявляет — uint32_t PatchVersion = static_cast<uint32_t>(VersionObject->TryGetField(TEXT("Patch"))->AsNumber());
117       Объявляет — FString Details = VersionObject->TryGetField(TEXT("Details"))->AsString();
118       Возвращает FZenServiceLink{ .ServicePath = ServicePath, .UtilityPath = UtilityPath, .Version = FZenVersion{ .MajorVersion = MajorVersion, .MinorVersion = MinorVersion, .PatchVersion = PatchVersion, .Details = Details} }
130 Возвращает {}
```

<a id="sym-995143"></a>

## UE::Zen::FZenServiceLink::Write

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 133 · function

```
bool UE::Zen::FZenServiceLink::Write(const FZenServiceLink & Link,const FString & Filename)
```

AST · строки 133–158

```
135 Объявляет — FString JsonTcharText;
136 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonTcharText);
137 Вызывает Writer->WriteObjectStart()
139 Вызывает Writer->WriteValue(TEXT("ServicePath"), Link.ServicePath)
140 Вызывает Writer->WriteValue(TEXT("UtilityPath"), Link.UtilityPath)
142 Вызывает Writer->WriteObjectStart(TEXT("Version"))
143 Вызывает Writer->WriteValue(TEXT("Major"), Link.Version.MajorVersion)
144 Вызывает Writer->WriteValue(TEXT("Minor"), Link.Version.MinorVersion)
145 Вызывает Writer->WriteValue(TEXT("Patch"), Link.Version.PatchVersion)
146 Вызывает Writer->WriteValue(TEXT("Details"), Link.Version.Details)
147 Вызывает Writer->WriteObjectEnd()
149 Вызывает Writer->WriteObjectEnd()
150 Вызывает Writer->Close()
152 Если (!FFileHelper::SaveStringToFile(JsonTcharText, *Filename))
154   Возвращает false
157 Возвращает true
```

<a id="sym-995144"></a>

## UE::Zen::GetLocalZenRootPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 162 · function

```
FString UE::Zen::GetLocalZenRootPath()
```

AST · строки 162–165

```
164 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("Common")) + TEXT("/"))
```

<a id="sym-995145"></a>

## UE::Zen::GetServiceExecutableName

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 168 · function

```
FString UE::Zen::GetServiceExecutableName()
```

AST с фрагментами · строки 168–177

```
170 Фрагмент с неоднозначным синтаксисом — return
171 Ветка препроцессора — #if PLATFORM_WINDOWS
172   Вызывает TEXT("zenserver.exe")
173   Ветка препроцессора — #else
174     Вызывает TEXT("zenserver")
176 Операция — ;
```

<a id="sym-995146"></a>

## UE::Zen::GetUtilityExecutableName

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 180 · function

```
FString UE::Zen::GetUtilityExecutableName()
```

AST с фрагментами · строки 180–189

```
182 Фрагмент с неоднозначным синтаксисом — return
183 Ветка препроцессора — #if PLATFORM_WINDOWS
184   Вызывает TEXT("zen.exe")
185   Ветка препроцессора — #else
186     Вызывает TEXT("zen")
188 Операция — ;
```

<a id="sym-995147"></a>

## UE::Zen::GetOidcTokenExecutableName

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 192 · function

```
FString UE::Zen::GetOidcTokenExecutableName()
```

AST с фрагментами · строки 192–201

```
194 Фрагмент с неоднозначным синтаксисом — return
195 Ветка препроцессора — #if PLATFORM_WINDOWS
196   Вызывает TEXT("OidcToken.exe")
197   Ветка препроцессора — #else
198     Вызывает TEXT("OidcToken")
200 Операция — ;
```

<a id="sym-995148"></a>

## UE::Zen::GetSystemInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 204 · function

```
FString UE::Zen::GetSystemInstallPath(const FSystemServiceSettings & InSettings)
```

AST · строки 204–208

```
206 Объявляет — FString InstallPath = InSettings.InstallPath.IsEmpty() ? FPaths::Combine(FPlatformProcess::ApplicationSettingsDir(), TEXT("Zen/")) : InSettings.InstallPath;
207 Возвращает FPaths::ConvertRelativePathToFull(InstallPath)
```

<a id="sym-995149"></a>

## UE::Zen::GetSystemServiceInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 211 · function

```
FString UE::Zen::GetSystemServiceInstallPath(const FSystemServiceSettings & InSettings)
```

AST · строки 211–214

```
213 Возвращает FPaths::ConvertRelativePathToFull(GetSystemInstallPath(InSettings), GetServiceExecutableName())
```

<a id="sym-995150"></a>

## UE::Zen::GetSystemUtilityInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 217 · function

```
FString UE::Zen::GetSystemUtilityInstallPath(const FSystemServiceSettings & InSettings)
```

AST · строки 217–220

```
219 Возвращает FPaths::ConvertRelativePathToFull(GetSystemInstallPath(InSettings), GetUtilityExecutableName())
```

<a id="sym-995151"></a>

## UE::Zen::GetSystemServiceVersionCachePath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 223 · function

```
FString UE::Zen::GetSystemServiceVersionCachePath(const FSystemServiceSettings & InSettings)
```

AST · строки 223–228

```
225 Объявляет — FString InstallUtilityPath = GetSystemUtilityInstallPath(InSettings);
226 Объявляет — FString InstallVersionCache = FPaths::SetExtension(InstallUtilityPath, TEXT("version"));
227 Возвращает InstallVersionCache
```

<a id="sym-995152"></a>

## UE::Zen::Private::SetLocalInstallPathOverride

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 236 · function

```
void UE::Zen::Private::SetLocalInstallPathOverride(const FString & Path)
```

AST · строки 236–241

```
238 Вызывает checkf(LocalInstallPathOverride.IsEmpty() || Path.IsEmpty(), TEXT("Local Zen install path override already set to %s"), *LocalInstallPathOverride)
239 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Setting local install path override to %ls", *Path)
240 Записывает в LocalInstallPathOverride значение Path
```

<a id="sym-995153"></a>

## UE::Zen::Private::GetLocalInstallPathOverride

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 244 · function

```
FString UE::Zen::Private::GetLocalInstallPathOverride()
```

AST · строки 244–247

```
246 Возвращает LocalInstallPathOverride
```

<a id="sym-995154"></a>

## UE::Zen::GetLocalInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 252 · function

```
FString UE::Zen::GetLocalInstallPath()
```

AST · строки 252–255

```
254 Возвращает Private::GetLocalInstallPathOverride().IsEmpty() ? FPaths::ConvertRelativePathToFull(FPaths::Combine(GetLocalZenRootPath(), TEXT("Zen\\Install"))) : Private::GetLocalInstallPathOverride()
```

<a id="sym-995155"></a>

## UE::Zen::GetServiceLinkPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 258 · function

```
FString UE::Zen::GetServiceLinkPath()
```

AST · строки 258–261

```
260 Возвращает FPaths::Combine(GetLocalInstallPath(), TEXT("zen.link"))
```

<a id="sym-995156"></a>

## UE::Zen::GetServicePluginsConfigPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 264 · function

```
FString UE::Zen::GetServicePluginsConfigPath()
```

AST · строки 264–268

```
266 Объявляет — const int PluginsConfigVersion = 1;
267 Возвращает FPaths::Combine(GetLocalInstallPath(), FString::Printf(TEXT("zen_plugins_v%d.json"), PluginsConfigVersion))
```

<a id="sym-995157"></a>

## UE::Zen::GetServicePluginsVersionInfoPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 271 · function

```
FString UE::Zen::GetServicePluginsVersionInfoPath()
```

AST · строки 271–274

```
273 Возвращает FPaths::Combine(GetLocalInstallPath(), TEXT("zen_plugin_versions.json"))
```

<a id="sym-995158"></a>

## UE::Zen::CleanOutOfDateServicePluginConfigs

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 277 · function

```
void UE::Zen::CleanOutOfDateServicePluginConfigs()
```

AST · строки 277–294

```
279 Вызывает IFileManager::Get().IterateDirectory(*GetLocalInstallPath(), [](const TCHAR* Pathname, bool bIsDirectory) { if (!bIsDirectory) { FString Path = Pathname; FString FileName = FPaths::GetCleanFilename(Path); if (FileName.EndsWith(TEXT(".json")) && FileName.StartsWith("zen_plugins") && FileName != FPaths::GetCleanFilename(GetServicePluginsConfigPath())) { IFileManager::Get().Delete(Pathname, false /*RequireExists*/, false /*EvenReadOnly*/, true /*Quiet*/); } } return true; })
```

<a id="sym-995159"></a>

## UE::Zen::CleanOutOfDateServicePluginConfigs::__anon4cbdaaa60102

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 280 · function

```
UE::Zen::CleanOutOfDateServicePluginConfigs::__anon4cbdaaa60102(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 280–293

```
279 Захват лямбды — []
281 Если (!bIsDirectory)
283   Объявляет — FString Path = Pathname;
284   Объявляет — FString FileName = FPaths::GetCleanFilename(Path);
286   Если (FileName.EndsWith(TEXT(".json")) && FileName.StartsWith("zen_plugins") && FileName != FPaths::GetCleanFilename(GetServicePluginsConfigPath()))
289     Вызывает IFileManager::Get().Delete(Pathname, false /*RequireExists*/, false /*EvenReadOnly*/, true /*Quiet*/)
292 Возвращает true
```

<a id="sym-995160"></a>

## UE::Zen::GetSecurityConfigPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 297 · function

```
FString UE::Zen::GetSecurityConfigPath(const FString & InstallPath)
```

AST · строки 297–300

```
299 Возвращает FPaths::Combine(InstallPath, TEXT("security-config.json"))
```

<a id="sym-995161"></a>

## UE::Zen::BuildSecurityConfigJson

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 303 · function

```
FString UE::Zen::BuildSecurityConfigJson(const TSharedPtr<FJsonObject> & AuthObject)
```

AST · строки 303–336

```
305 Объявляет — FString Json;
306 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Json);
307 Вызывает Writer->WriteObjectStart()
308 Вызывает Writer->WriteObjectStart(TEXT("http"))
309 Вызывает Writer->WriteObjectStart(TEXT("root"))
310 Вызывает Writer->WriteObjectStart(TEXT("filter"))
312 Объявляет — FString AuthType;
313 Если (AuthObject->TryGetStringField(TEXT("type"), AuthType) && AuthType == TEXT("password"))
315   Объявляет — FString Username;
316   Объявляет — FString Password;
317   Вызывает AuthObject->TryGetStringField(TEXT("username"), Username)
318   Вызывает AuthObject->TryGetStringField(TEXT("password"), Password)
320   Вызывает Writer->WriteValue(TEXT("type"), TEXT("password"))
321   Вызывает Writer->WriteObjectStart(TEXT("config"))
322   Вызывает Writer->WriteObjectStart(TEXT("basic"))
323   Вызывает Writer->WriteValue(TEXT("username"), Username)
324   Вызывает Writer->WriteValue(TEXT("password"), Password)
325   Вызывает Writer->WriteObjectEnd()
326   Вызывает Writer->WriteValue(TEXT("protect-machine-local-requests"), false)
327   Вызывает Writer->WriteObjectEnd()
330 Вызывает Writer->WriteObjectEnd()
331 Вызывает Writer->WriteObjectEnd()
332 Вызывает Writer->WriteObjectEnd()
333 Вызывает Writer->WriteObjectEnd()
334 Вызывает Writer->Close()
335 Возвращает Json
```

<a id="sym-995162"></a>

## UE::Zen::GetLocalServiceHostAuth

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 339 · function

```
bool UE::Zen::GetLocalServiceHostAuth(FString & OutAuthJson)
```

AST · строки 339–343

```
341 Возвращает FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("Zen"), TEXT("HostAuth"), OutAuthJson) && !OutAuthJson.IsEmpty()
```

<a id="sym-995163"></a>

## UE::Zen::SetLocalServiceHostAuth

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 346 · function

```
void UE::Zen::SetLocalServiceHostAuth(const FString & AuthJson)
```

AST · строки 346–349

```
348 Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("Zen"), TEXT("HostAuth"), AuthJson)
```

<a id="sym-995164"></a>

## UE::Zen::ClearLocalServiceHostAuth

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 352 · function

```
void UE::Zen::ClearLocalServiceHostAuth()
```

AST · строки 352–355

```
354 Вызывает FPlatformMisc::DeleteStoredValue(TEXT("Epic Games"), TEXT("Zen"), TEXT("HostAuth"))
```

<a id="sym-995165"></a>

## UE::Zen::GetGeneratedStaticKey

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 358 · function

```
bool UE::Zen::GetGeneratedStaticKey(FString & OutKey)
```

AST · строки 358–362

```
360 Возвращает FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("Zen"), TEXT("GeneratedStaticKey"), OutKey) && !OutKey.IsEmpty()
```

<a id="sym-995166"></a>

## UE::Zen::SetGeneratedStaticKey

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 365 · function

```
void UE::Zen::SetGeneratedStaticKey(const FString & Key)
```

AST · строки 365–368

```
367 Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("Zen"), TEXT("GeneratedStaticKey"), Key)
```

<a id="sym-995167"></a>

## UE::Zen::ConditionalUpdateSecurityConfig

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 374 · function

```
bool UE::Zen::ConditionalUpdateSecurityConfig(ERemoteNetworkService RemoteNetworkService,const FString & InstallPath)
```

AST · строки 374–442

```
376 Объявляет — const bool bEnabled = (RemoteNetworkService == ERemoteNetworkService::GeneratedStaticKey);
377 Объявляет — const FString SecurityConfigPath = GetSecurityConfigPath(InstallPath);
378 Объявляет — const bool bFileExists = IFileManager::Get().FileExists(*SecurityConfigPath);
380 Если (!bEnabled)
385   Вызывает ClearLocalServiceHostAuth()
387   Если (bFileExists)
389     Вызывает IFileManager::Get().Delete(*SecurityConfigPath, false /*RequireExists*/, false /*EvenReadOnly*/, true /*Quiet*/)
390     Возвращает true
392   Возвращает false
397 Объявляет — FString GeneratedStaticKey;
398 Если (!GetGeneratedStaticKey(GeneratedStaticKey))
400   Объявляет — FString NewKey = FGuid::NewGuid().ToString(EGuidFormats::Digits);
401   Вызывает SetGeneratedStaticKey(NewKey)
402   Записывает в GeneratedStaticKey значение NewKey
405 Объявляет — FString NewAuthJson;
406 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&NewAuthJson);
407 Вызывает Writer->WriteObjectStart()
408 Вызывает Writer->WriteValue(TEXT("type"), TEXT("password"))
409 Вызывает Writer->WriteValue(TEXT("username"), TEXT("ue"))
410 Вызывает Writer->WriteValue(TEXT("password"), GeneratedStaticKey)
411 Вызывает Writer->WriteObjectEnd()
412 Вызывает Writer->Close()
414 Объявляет — FString AuthJson;
415 Если (!GetLocalServiceHostAuth(AuthJson) || AuthJson != NewAuthJson)
418   Вызывает SetLocalServiceHostAuth(NewAuthJson)
419   Записывает в AuthJson значение NewAuthJson
422 Объявляет — TSharedPtr<FJsonObject> AuthObject;
423 Объявляет — TSharedRef<TJsonReader<>> AuthReader = TJsonReaderFactory<>::Create(AuthJson);
424 Если (!FJsonSerializer::Deserialize(AuthReader, AuthObject) || !AuthObject.IsValid())
426   Возвращает false
429 Объявляет — FString ExpectedJson = BuildSecurityConfigJson(AuthObject);
430 Объявляет — FString ExistingJson;
431 Если (FFileHelper::LoadFileToString(ExistingJson, *SecurityConfigPath) && ExistingJson == ExpectedJson)
433   Возвращает false
436 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Writing security configuration to '%ls'", *SecurityConfigPath)
437 Если (!FFileHelper::SaveStringToFile(ExpectedJson, *SecurityConfigPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
439   Вызывает UE_LOGF(LogZenServiceInstance, Error, "Failed to write security configuration to '%ls'", *SecurityConfigPath)
441 Возвращает true
```

<a id="sym-995168"></a>

## UE::Zen::GetServiceCopyInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 445 · function

```
FString UE::Zen::GetServiceCopyInstallPath()
```

AST · строки 445–448

```
447 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(GetLocalInstallPath(), GetServiceExecutableName()))
```

<a id="sym-995169"></a>

## UE::Zen::GetUtilityCopyInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 451 · function

```
FString UE::Zen::GetUtilityCopyInstallPath()
```

AST · строки 451–454

```
453 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(GetLocalInstallPath(), GetUtilityExecutableName()))
```

<a id="sym-995170"></a>

## UE::Zen::GetInstallVersionCachePath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 457 · function

```
FString UE::Zen::GetInstallVersionCachePath()
```

AST · строки 457–462

```
459 Объявляет — FString InstallUtilityPath = GetUtilityCopyInstallPath();
460 Объявляет — FString InstallVersionCache = FPaths::SetExtension(InstallUtilityPath, TEXT("version"));
461 Возвращает InstallVersionCache
```

<a id="sym-995171"></a>

## UE::Zen::GetInTreeVersionCache

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 465 · function

```
FString UE::Zen::GetInTreeVersionCache()
```

AST · строки 465–468

```
467 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), TEXT("Zen"), TEXT("zen.version")))
```

<a id="sym-995172"></a>

## UE::Zen::GetServiceRunContextPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 471 · function

```
FString UE::Zen::GetServiceRunContextPath()
```

AST · строки 471–474

```
473 Возвращает FPaths::SetExtension(GetServiceCopyInstallPath(), TEXT(".runcontext"))
```

<a id="sym-995173"></a>

## UE::Zen::GetInTreeUtilityPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 477 · function

```
FString UE::Zen::GetInTreeUtilityPath()
```

AST · строки 477–480

```
479 Возвращает FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("zen"), EBuildConfiguration::Development))
```

<a id="sym-995174"></a>

## UE::Zen::GetInTreeServicePath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 483 · function

```
FString UE::Zen::GetInTreeServicePath()
```

AST · строки 483–486

```
485 Возвращает FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("zenserver"), EBuildConfiguration::Development))
```

<a id="sym-995175"></a>

## UE::Zen::GetInTreeCrashpadHandlerFilePath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 489 · function

```
FString UE::Zen::GetInTreeCrashpadHandlerFilePath()
```

AST · строки 489–492

```
491 Возвращает FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("crashpad_handler"), EBuildConfiguration::Development))
```

<a id="sym-995176"></a>

## UE::Zen::GetInstallCrashpadHandlerFilePath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 495 · function

```
FString UE::Zen::GetInstallCrashpadHandlerFilePath(const FString & InTreePath)
```

AST · строки 495–498

```
497 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(GetLocalInstallPath(), FString(FPathViews::GetCleanFilename(InTreePath))))
```

<a id="sym-995177"></a>

## UE::Zen::GetInTreeOidcTokenPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 501 · function

```
FString UE::Zen::GetInTreeOidcTokenPath()
```

AST с фрагментами · строки 501–514

```
503 Фрагмент с неоднозначным синтаксисом — const FString PlatformDir =
504 Ветка препроцессора — #if PLATFORM_WINDOWS
505   Вызывает TEXT("win-x64")
506   Ветка препроцессора — #elif PLATFORM_MAC
507     Вызывает TEXT("osx-x64")
508     Ветка препроцессора — #else
509       Вызывает TEXT("linux-x64")
511 Операция — ;
513 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), TEXT("DotNet"), TEXT("OidcToken"), PlatformDir, GetOidcTokenExecutableName()))
```

<a id="sym-995178"></a>

## UE::Zen::GetInstallOidcTokenPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 517 · function

```
FString UE::Zen::GetInstallOidcTokenPath()
```

AST · строки 517–520

```
519 Возвращает FPaths::ConvertRelativePathToFull(FPaths::Combine(GetLocalInstallPath(), GetOidcTokenExecutableName()))
```

<a id="sym-995179"></a>

## UE::Zen::WriteMiniDump

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 524 · function

```
FString UE::Zen::WriteMiniDump(HANDLE ProcessHandle,const FString & ExeName,const FString & OutputFolderPath)
```

AST · строки 524–545

```
526 Объявляет — const FDateTime Now = FDateTime::Now();
527 Объявляет — const FString Timestamp = Now.ToString(TEXT("%Y%m%d_%H%M%S"));
528 Объявляет — FString FileName = FString::Printf(TEXT("%s_Dump_%s.dmp"), *ExeName, *Timestamp);
530 Объявляет — FString DumpPath = FPaths::Combine(OutputFolderPath, FileName);
532 Объявляет — HANDLE FileHandle = ::CreateFile(*DumpPath, GENERIC_WRITE, FILE_SHARE_WRITE, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
533 Если (FileHandle != INVALID_HANDLE_VALUE)
535   Объявляет — MINIDUMP_TYPE MinidumpType = (MINIDUMP_TYPE)(MiniDumpWithFullMemory | MiniDumpWithFullMemoryInfo | MiniDumpWithHandleData | MiniDumpWithThreadInfo);
537   Объявляет — const BOOL Result = MiniDumpWriteDump(ProcessHandle, GetProcessId(ProcessHandle), FileHandle, MinidumpType, NULL, NULL, NULL);
538   Вызывает CloseHandle(FileHandle)
539   Если (Result)
541     Возвращает DumpPath
544 Возвращает FString{}
```

<a id="sym-995180"></a>

## UE::Zen::RunZenUtility

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 549 · function

```
bool UE::Zen::RunZenUtility(const FString & UtilityPath,const FString & CommandLine,FString & Output,int & ReturnCode)
```

AST · строки 549–672

```
551 Объявляет — FString AbsoluteUtilityPath = UtilityPath;
556 Если (AbsoluteUtilityPath.StartsWith(TEXT("zen")))
558   Записывает в AbsoluteUtilityPath значение FPaths::ConvertRelativePathToFull(UtilityPath)
559   Вызывает FPaths::MakePlatformFilename(AbsoluteUtilityPath)
562 Объявляет — bool bLaunchDetached = true;
563 Объявляет — bool bLaunchHidden = true;
564 Объявляет — bool bLaunchReallyHidden = true;
565 Объявляет — uint32* OutProcessID = nullptr;
566 Объявляет — int32 PriorityModifier = 0;
567 Объявляет — void* PipeWriteChild = nullptr;
568 Объявляет — void* PipeReadChild = nullptr;
570 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Launching zen utility '%ls %ls'.", *AbsoluteUtilityPath, *CommandLine)
572 Если (!FPlatformProcess::CreatePipe(PipeReadChild, PipeWriteChild))
574   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to create pipes for Zen child process - output may be incomplete")
577 Объявляет — FProcHandle ZenUtilProc = FPlatformProcess::CreateProc( *AbsoluteUtilityPath, *CommandLine, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, nullptr, PipeWriteChild);
588 Если (!ZenUtilProc.IsValid())
590   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to launch zen utility '%ls %ls'", *AbsoluteUtilityPath, *CommandLine)
591   Возвращает false
594 Объявляет — bool DumpWritten = false;
596 Объявляет — double MaxWaitDuration = FApp::IsUnattended() ? 25.0 : 8.0;
598 Ветка препроцессора — #if PLATFORM_LINUX
601   Записывает в MaxWaitDuration значение (UtilityPath.StartsWith("zen") ? MaxWaitDuration : 30.0)
604 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
605 Цикл с условием — while (FPlatformProcess::IsProcRunning(ZenUtilProc))
607   Объявляет — double Duration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
608   Если (Duration >= 2.0)
610     Если (Duration > 15.0)
612       Ветка препроцессора — #if PLATFORM_WINDOWS
613         Если (!DumpWritten)
615           Объявляет — const FString ZenExeName = FPaths::GetBaseFilename(UtilityPath);
616           Объявляет — const FString AutomationToolSavedDir = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), TEXT("Programs"), TEXT("AutomationTool"), TEXT("Saved"), TEXT("Logs"));
617           Объявляет — const FString DumpPath = WriteMiniDump(ZenUtilProc.Get(), ZenExeName, AutomationToolSavedDir);
618           Если (DumpPath.IsEmpty())
620             Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Zen utility process has been running for %.1lf seconds without completing, failed to write minidump for zen utility to %ls", Duration, *AutomationToolSavedDir)
622           Иначе
624             Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Zen utility process has been running for %.1lf seconds without completing, wrote minidump for zen utility to %ls", Duration, *DumpPath)
626           Записывает в DumpWritten значение true
631     Если (Duration >= MaxWaitDuration)
633       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Zen utility process has been running for %.1lf seconds without completing, aborting.", Duration)
634       Вызывает FPlatformProcess::TerminateProc(ZenUtilProc)
635       Вызывает FPlatformProcess::CloseProc(ZenUtilProc)
636       Возвращает false
638     Вызывает UE_LOGF(LogZenServiceInstance, Display, "Zen utility process has been running for %.1lf seconds without completing, still waiting...", Duration)
639     Вызывает FPlatformProcess::Sleep(1.0f)
641   Иначе
641     Если (Duration >= 0.2f)
643       Вызывает FPlatformProcess::Sleep(0.1f)
645     Иначе
647       Вызывает FPlatformProcess::Sleep(0.05f)
651 Объявляет — double Duration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
653 Объявляет — bool GetReturnCodeSucceeded = FPlatformProcess::GetProcReturnCode(ZenUtilProc, &ReturnCode);
654 Записывает в Output значение FPlatformProcess::ReadPipe(PipeReadChild)
656 Если (Output.IsEmpty())
658   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Zen utility process completed after %.3lf seconds but no output was available", Duration)
661 Вызывает FPlatformProcess::CloseProc(ZenUtilProc)
663 Если (GetReturnCodeSucceeded)
665   Возвращает true
667 Иначе
669   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Zen utility process completed after %.3lf seconds but failed to fetch return code of process", Duration)
670   Возвращает false
```

<a id="sym-995181"></a>

## UE::Zen::RunZenUtilityElevated

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 674 · function

```
bool UE::Zen::RunZenUtilityElevated(const FString & UtilityPath,const FString & CommandLine,FString & Output,int & ReturnCode,const FString & PassthroughArgs=TEXT (""))
```

AST · строки 674–698

```
676 Объявляет — FString ElevatedCommandLine;
677 Объявляет — FString ElevatedUtilityPath;
679 Ветка препроцессора — #if PLATFORM_WINDOWS
680   Записывает в ElevatedUtilityPath значение UtilityPath
681   Записывает в ElevatedCommandLine значение CommandLine + TEXT(" --allow-elevation ")
683 Ветка препроцессора — #if PLATFORM_LINUX
684   Записывает в ElevatedCommandLine значение UtilityPath + TEXT(" ") + CommandLine
685   Записывает в ElevatedUtilityPath значение TEXT("pkexec")
687 Ветка препроцессора — #if PLATFORM_MAC
688   Записывает в ElevatedUtilityPath значение UtilityPath
689   Записывает в ElevatedCommandLine значение CommandLine
692 Если (PassthroughArgs != TEXT(""))
694   Обновляет ElevatedCommandLine операцией += с TEXT(" -- ") + PassthroughArgs
697 Возвращает RunZenUtility(ElevatedUtilityPath, ElevatedCommandLine, Output, ReturnCode)
```

<a id="sym-995182"></a>

## UE::Zen::GetZenVersion

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 700 · function

```
bool UE::Zen::GetZenVersion(const FString & UtilityPath,const FString & ServicePath,FZenVersion & OutVersion)
```

AST с фрагментами · строки 700–747

```
702 Объявляет — FString TempOutputFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("zenversion"));
703 Вызывает FPaths::MakePlatformFilename(TempOutputFilePath)
705 Операция — ON_SCOPE_EXIT { IFileManager& FileManager = IFileManager::Get()
708 Объявляет — bool DeleteResult = FileManager.Delete(*TempOutputFilePath, false, false, true);
```

<a id="sym-995183"></a>

## UE::Zen::GetZenVersion

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 750 · function

```
FZenVersion UE::Zen::GetZenVersion(const FString & UtilityPath,const FString & ServicePath,const FString & VersionCachePath)
```

AST · строки 750–798

```
752 Объявляет — IFileManager& FileManager = IFileManager::Get();
753 Объявляет — FDateTime UtilityExecutableModificationTime = FileManager.GetTimeStamp(*UtilityPath);
754 Объявляет — FDateTime ServiceExecutableModificationTime = FileManager.GetTimeStamp(*ServicePath);
756 Объявляет — FDateTime VersionCacheModificationTime = FileManager.GetTimeStamp(*VersionCachePath);
757 Объявляет — bool VersionCacheIsOlderThanUtilityExecutable = VersionCacheModificationTime < UtilityExecutableModificationTime;
758 Объявляет — bool VersionCacheIsOlderThanServerExecutable = VersionCacheModificationTime < ServiceExecutableModificationTime;
759 Объявляет — bool VersionCacheIsUpToDate = (!VersionCacheIsOlderThanUtilityExecutable) && (!VersionCacheIsOlderThanServerExecutable);
760 Если (VersionCacheIsUpToDate)
762   Объявляет — FString VersionFileContents;
763   Если (FFileHelper::LoadFileToString(VersionFileContents, *VersionCachePath))
765     Объявляет — FZenVersion CachedVersion;
766     Если (CachedVersion.TryParse(*VersionFileContents))
768       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Read zen version cache file from '%ls', version: '%ls'", *VersionCachePath, *VersionFileContents)
769       Возвращает CachedVersion
773 Объявляет — auto GetFallbackVersion = [UtilityExecutableModificationTime, ServiceExecutableModificationTime, &UtilityPath]() { FZenVersion FallbackVersion; if (UtilityExecutableModificationTime > ServiceExecutableModificationTime) { FallbackVersion.Details = UtilityExecutableModificationTime.ToString(); } else { FallbackVersion.Details = ServiceExecutableModificationTime.ToString(); } FString VersionString = FallbackVersion.ToString(); UE_LOGF(LogZenServiceInstance, Display, "Using legacy zen version for '%ls', version: '%ls'", *UtilityPath, *VersionString); return FallbackVersion; };
790 Объявляет — FZenVersion Version;
791 Если (!GetZenVersion(UtilityPath, ServicePath, Version))
793   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unable to determine version using zen utility executable path: '%ls'. Using legacy version check.", *UtilityPath)
794   Записывает в Version значение GetFallbackVersion()
796 Вызывает FFileHelper::SaveStringToFile(Version.ToString(), *VersionCachePath)
797 Возвращает Version
```

<a id="sym-995184"></a>

## UE::Zen::GetZenVersion::__anon4cbdaaa60202

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 774 · function

```
UE::Zen::GetZenVersion::__anon4cbdaaa60202()
```

Лямбда AST · строки 774–787

```
773 Захват лямбды — [UtilityExecutableModificationTime, ServiceExecutableModificationTime, &UtilityPath]
775 Объявляет — FZenVersion FallbackVersion;
776 Если (UtilityExecutableModificationTime > ServiceExecutableModificationTime)
778   Записывает в FallbackVersion.Details значение UtilityExecutableModificationTime.ToString()
780 Иначе
782   Записывает в FallbackVersion.Details значение ServiceExecutableModificationTime.ToString()
784 Объявляет — FString VersionString = FallbackVersion.ToString();
785 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Using legacy zen version for '%ls', version: '%ls'", *UtilityPath, *VersionString)
786 Возвращает FallbackVersion
```

<a id="sym-995185"></a>

## UE::Zen::PromptUserToSyncInTreeVersion

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 801 · function

```
void UE::Zen::PromptUserToSyncInTreeVersion(const FString & ServerFilePath)
```

AST с фрагментами · строки 801–816

```
803 Ветка препроцессора — #if !IS_PROGRAM
804   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
806     Объявляет — FText ZenSyncSourcePromptTitle = NSLOCTEXT("Zen", "Zen_SyncSourcePromptTitle", "Failed to launch");
807     Объявляет — FText ZenSyncSourcePromptText = FText::Format(NSLOCTEXT("Zen", "Zen_SyncSourcePromptText", "Unreal Zen Storage Server can not verify installation. Please make sure your source installation in properly synced at '{0}'"), FText::FromString(FPaths::GetPath(ServerFilePath)));
808     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenSyncSourcePromptText.ToString(), *ZenSyncSourcePromptTitle.ToString())
810   Фрагмент с неоднозначным синтаксисом — else
814 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Unreal Zen Storage Server can not verify installation. Please make sure your source installation in properly synced at '%ls'", *FPaths::GetPath(ServerFilePath))
```

<a id="sym-995186"></a>

## UE::Zen::IsInstallVersionOutOfDate

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 819 · function

```
bool UE::Zen::IsInstallVersionOutOfDate(const FString & InTreeUtilityPath,const FString & InstallUtilityPath,const FString & InTreeServicePath,const FString & InstallServicePath,const FString & InTreeVersionCache,const FString & InstallVersionCache,FZenVersion & OutWantedVersion)
```

AST · строки 819–855

```
821 Объявляет — IFileManager& FileManager = IFileManager::Get();
822 Если (!FileManager.FileExists(*InTreeUtilityPath) || !FileManager.FileExists(*InTreeServicePath))
824   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "InTree version at '%ls' is invalid", *InTreeServicePath)
825   Вызывает PromptUserToSyncInTreeVersion(InTreeServicePath)
826   Возвращает false
830 Объявляет — FZenVersion InTreeVersion = GetZenVersion(InTreeUtilityPath, InTreeServicePath, InTreeVersionCache);
831 Вызывает UE_LOGF(LogZenServiceInstance, Log, "InTree version at '%ls' is '%ls'", *InTreeServicePath, *InTreeVersion.ToString())
833 Если (!FileManager.FileExists(*InstallUtilityPath) || !FileManager.FileExists(*InstallServicePath))
835   Вызывает UE_LOGF(LogZenServiceInstance, Log, "No installation found at '%ls'", *InstallServicePath)
836   Записывает в OutWantedVersion значение InTreeVersion
837   Возвращает true
839 Объявляет — FZenVersion InstallVersion = GetZenVersion(InstallUtilityPath, InstallServicePath, InstallVersionCache);
840 Вызывает UE_LOGF(LogZenServiceInstance, Log, "Installed version at '%ls' is '%ls'", *InstallServicePath, *InstallVersion.ToString())
842 Если (InstallVersion < InTreeVersion)
844   Вызывает UE_LOGF(LogZenServiceInstance, Log, "Installed version at '%ls' (%ls) is older than '%ls' (%ls)", *InstallServicePath, *InstallVersion.ToString(), *InTreeServicePath, *InTreeVersion.ToString())
845   Записывает в OutWantedVersion значение InTreeVersion
846   Возвращает true
848 Если (FParse::Param(FCommandLine::Get(), TEXT("ForceZenInstall")))
850   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Forcing install from '%ls' (%ls) over '%ls' (%ls)", *InTreeServicePath, *InTreeVersion.ToString(), *InstallServicePath, *InstallVersion.ToString())
851   Записывает в OutWantedVersion значение InTreeVersion
852   Возвращает true
854 Возвращает false
```

<a id="sym-995187"></a>

## UE::Zen::AttemptFileCopyWithRetries

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 858 · function

```
bool UE::Zen::AttemptFileCopyWithRetries(const TCHAR * Dst,const TCHAR * Src,double RetryDurationSeconds)
```

AST · строки 858–882

```
860 Объявляет — IFileManager& FileManager = IFileManager::Get();
861 Объявляет — uint32 CopyResult = FileManager.Copy(Dst, Src, true, true, false);
862 Объявляет — uint64 CopyWaitStartTime = FPlatformTime::Cycles64();
863 Цикл с условием — while (CopyResult != COPY_OK)
865   Объявляет — double CopyWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - CopyWaitStartTime);
866   Если (CopyWaitDuration < RetryDurationSeconds)
868     Вызывает FPlatformProcess::Sleep(0.01f)
870   Иначе
872     Выходит из ближайшего цикла или switch — break;
874   Записывает в CopyResult значение FileManager.Copy(Dst, Src, true, true, false)
876 Если (CopyResult == COPY_OK)
878   Возвращает true
880 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "copy from '%ls' to '%ls', '%ls'", Src, Dst, CopyResult == COPY_Fail ? TEXT("Failed to copy file") : TEXT("Cancelled file copy"))
881 Возвращает false
```

<a id="sym-995188"></a>

## UE::Zen::AttemptFileDeleteWithRetries

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 885 · function

```
bool UE::Zen::AttemptFileDeleteWithRetries(const TCHAR * Path,double RetryDurationSeconds)
```

AST · строки 885–908

```
887 Объявляет — IFileManager& FileManager = IFileManager::Get();
888 Объявляет — bool DeleteResult = FileManager.Delete(Path, false, false, true);
889 Объявляет — uint64 DeleteWaitStartTime = FPlatformTime::Cycles64();
890 Цикл с условием — while (!DeleteResult)
892   Объявляет — double DeleteWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - DeleteWaitStartTime);
893   Если (DeleteWaitDuration < RetryDurationSeconds)
895     Вызывает FPlatformProcess::Sleep(0.01f)
897   Иначе
899     Выходит из ближайшего цикла или switch — break;
901   Записывает в DeleteResult значение FileManager.Delete(Path, false, false, true)
903 Если (DeleteResult)
905   Возвращает true
907 Возвращает false
```

<a id="sym-995189"></a>

## UE::Zen::EnsureEditorSettingsConfigLoaded

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 910 · function

```
void UE::Zen::EnsureEditorSettingsConfigLoaded()
```

AST · строки 910–920

```
912 Ветка препроцессора — #if !WITH_EDITOR
913   Если (GEditorSettingsIni.IsEmpty())
915     Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
916     Записывает в Context.GeneratedConfigDir значение FPaths::EngineEditorSettingsDir()
917     Вызывает Context.Load(TEXT("EditorSettings"), GEditorSettingsIni)
```

<a id="sym-995190"></a>

## UE::Zen::DetermineLocalDataCachePath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 923 · function

```
void UE::Zen::DetermineLocalDataCachePath(const TCHAR * ConfigSection,FString & DataPath)
```

AST · строки 923–982

```
925 Объявляет — FString DataPathEnvOverride;
926 Если (GConfig->GetString(ConfigSection, TEXT("LocalDataCachePathEnvOverride"), DataPathEnvOverride, GEngineIni))
928   Объявляет — FString DataPathEnvOverrideValue = FPlatformMisc::GetEnvironmentVariable(*DataPathEnvOverride);
929   Если (!DataPathEnvOverrideValue.IsEmpty())
931     Записывает в DataPath значение DataPathEnvOverrideValue
932     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found environment variable %ls=%ls", *DataPathEnvOverride, *DataPathEnvOverrideValue)
935   Если (FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), *DataPathEnvOverride, DataPathEnvOverrideValue))
937     Если (!DataPathEnvOverrideValue.IsEmpty())
939       Записывает в DataPath значение DataPathEnvOverrideValue
940       Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found registry key GlobalDataCachePath %ls=%ls", *DataPathEnvOverride, *DataPath)
945 Объявляет — FString DataPathCommandLineOverride;
946 Если (GConfig->GetString(ConfigSection, TEXT("LocalDataCachePathCommandLineOverride"), DataPathCommandLineOverride, GEngineIni))
948   Объявляет — FString DataPathCommandLineOverrideValue;
949   Если (FParse::Value(FCommandLine::Get(), *(DataPathCommandLineOverride + TEXT("=")), DataPathCommandLineOverrideValue))
951     Записывает в DataPath значение DataPathCommandLineOverrideValue
952     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found command line override %ls=%ls", *DataPathCommandLineOverride, *DataPath)
957 Если (DataPath.StartsWith(TEXT("?")) && !GConfig->GetString(TEXT("DerivedDataCacheSettings"), *DataPath + 1, DataPath, GEngineIni))
959   Вызывает DataPath.Empty()
962 Объявляет — FString DataPathEditorOverrideSetting;
963 Если (GConfig->GetString(ConfigSection, TEXT("LocalDataCachePathEditorOverrideSetting"), DataPathEditorOverrideSetting, GEngineIni))
965   Вызывает EnsureEditorSettingsConfigLoaded()
966   Объявляет — FString Setting = GConfig->GetStr(TEXT("/Script/UnrealEd.EditorSettings"), *DataPathEditorOverrideSetting, GEditorSettingsIni);
967   Если (!Setting.IsEmpty())
969     Объявляет — FString SettingPath;
970     Если (FParse::Value(*Setting, TEXT("Path="), SettingPath))
972       Вызывает SettingPath.TrimQuotesInline()
973       Вызывает SettingPath.ReplaceEscapedCharWithCharInline()
974       Если (!SettingPath.IsEmpty())
976         Записывает в DataPath значение SettingPath
977         Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found editor setting /Script/UnrealEd.EditorSettings.Path=%ls", *DataPath)
```

<a id="sym-995191"></a>

## UE::Zen::DetermineDataPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 985 · function

```
bool UE::Zen::DetermineDataPath(const TCHAR * ConfigSection,FString & DataPath,bool & bHasInvalidPathConfigurations,bool & bIsDefaultDataPath)
```

AST · строки 985–1105

```
987 Объявляет — auto ValidateDataPath = [](const FString& InDataPath) { if (InDataPath.IsEmpty()) { return FString{}; } IFileManager& FileManager = IFileManager::Get(); FString FinalPath = FPaths::ConvertRelativePathToFull(InDataPath); FPaths::NormalizeDirectoryName(FinalPath); FFileStatData StatData = FileManager.GetStatData(*InDataPath); if (StatData.bIsValid && StatData.bIsDirectory) { FString TestFilePath = FinalPath / FString::Printf(TEXT(".zen-startup-test-file-%d"), FPlatformProcess::GetCurrentProcessId()); FArchive* TestFile = FileManager.CreateFileWriter(*TestFilePath, FILEWRITE_Silent); if (!TestFile) { return FString{}; } TestFile->Close(); delete TestFile; FileManager.Delete(*TestFilePath); return FinalPath; } if (FileManager.MakeDirectory(*InDataPath, true)) { return FinalPath; } return FString{}; };
1018 Объявляет — FString CommandLineOverrideValue;
1019 Если (FParse::Value(FCommandLine::Get(), TEXT("ZenDataPath="), CommandLineOverrideValue) && !CommandLineOverrideValue.IsEmpty())
1021   Если (FString Path = ValidateDataPath(CommandLineOverrideValue); !Path.IsEmpty())
1023     Записывает в DataPath значение Path
1024     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found command line override ZenDataPath=%ls", *CommandLineOverrideValue)
1025     Возвращает true
1027   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Skipping command line override ZenDataPath=%ls due to an invalid path", *CommandLineOverrideValue)
1028   Записывает в bHasInvalidPathConfigurations значение true
1032 Если (FString SubprocessDataPathEnvOverrideValue = FPlatformMisc::GetEnvironmentVariable(TEXT("UE-ZenSubprocessDataPath")); !SubprocessDataPathEnvOverrideValue.IsEmpty())
1034   Если (FString Path = ValidateDataPath(SubprocessDataPathEnvOverrideValue); !Path.IsEmpty())
1036     Записывает в DataPath значение Path
1037     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found subprocess environment variable UE-ZenSubprocessDataPath=%ls", *SubprocessDataPathEnvOverrideValue)
1038     Возвращает true
1040   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Skipping subprocess environment variable UE-ZenSubprocessDataPath=%ls due to an invalid path", *SubprocessDataPathEnvOverrideValue)
1041   Записывает в bHasInvalidPathConfigurations значение true
1045 Объявляет — FString DataPathEnvOverrideValue;
1046 Если (FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("Zen"), TEXT("DataPath"), DataPathEnvOverrideValue) && !DataPathEnvOverrideValue.IsEmpty())
1048   Если (FString Path = ValidateDataPath(DataPathEnvOverrideValue); !Path.IsEmpty())
1050     Записывает в DataPath значение Path
1051     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found registry key Zen DataPath=%ls", *DataPathEnvOverrideValue)
1052     Возвращает true
1054   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Skipping registry key Zen DataPath=%ls due to an invalid path", *DataPathEnvOverrideValue)
1055   Записывает в bHasInvalidPathConfigurations значение true
1059 Если (FString ZenDataPathEnvOverrideValue = FPlatformMisc::GetEnvironmentVariable(TEXT("UE-ZenDataPath")); !ZenDataPathEnvOverrideValue.IsEmpty())
1061   Если (FString Path = ValidateDataPath(ZenDataPathEnvOverrideValue); !Path.IsEmpty())
1063     Записывает в DataPath значение Path
1064     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found environment variable UE-ZenDataPath=%ls", *ZenDataPathEnvOverrideValue)
1065     Возвращает true
1067   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Skipping environment variable UE-ZenDataPath=%ls due to an invalid path", *ZenDataPathEnvOverrideValue)
1068   Записывает в bHasInvalidPathConfigurations значение true
1072 Объявляет — FString LocalDataCachePath;
1073 Вызывает DetermineLocalDataCachePath(ConfigSection, LocalDataCachePath)
1074 Если (!LocalDataCachePath.IsEmpty() && (LocalDataCachePath != TEXT("None")) && !FPaths::IsUnderDirectory(LocalDataCachePath, FPaths::RootDir()))
1076   Объявляет — FString ZenLocalDataCachePath = FPaths::Combine(LocalDataCachePath, TEXT("Zen"));
1077   Если (FString Path = ValidateDataPath(ZenLocalDataCachePath); !Path.IsEmpty())
1079     Записывает в DataPath значение Path
1080     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found local data cache path=%ls", *LocalDataCachePath)
1081     Возвращает true
1083   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Skipping local data cache path=%ls due to an invalid path", *LocalDataCachePath)
1084   Записывает в bHasInvalidPathConfigurations значение true
1088 Объявляет — FString ConfigDefaultPath;
1089 Вызывает GConfig->GetString(ConfigSection, TEXT("DataPath"), ConfigDefaultPath, GEngineIni)
1090 Если (!ConfigDefaultPath.IsEmpty())
1092   Вызывает ConfigDefaultPath.ReplaceInline(TEXT("%ENGINEVERSIONAGNOSTICINSTALLEDUSERDIR%"), *GetLocalZenRootPath())
1093   Если (FString Path = ValidateDataPath(ConfigDefaultPath); !Path.IsEmpty())
1095     Записывает в DataPath значение Path
1096     Записывает в bIsDefaultDataPath значение true
1097     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found Zen config default=%ls", *ConfigDefaultPath)
1098     Возвращает true
1100   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Skipping Zen config default=%ls due to an invalid path", *ConfigDefaultPath)
1101   Записывает в bHasInvalidPathConfigurations значение true
1103 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unable to determine a valid Zen data path")
1104 Возвращает false
```

<a id="sym-995192"></a>

## UE::Zen::DetermineDataPath::__anon4cbdaaa60302

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 988 · function

```
UE::Zen::DetermineDataPath::__anon4cbdaaa60302(const FString& InDataPath)
```

Лямбда AST · строки 988–1015

```
987 Захват лямбды — []
989 Если (InDataPath.IsEmpty())
991   Возвращает FString{}
993 Объявляет — IFileManager& FileManager = IFileManager::Get();
994 Объявляет — FString FinalPath = FPaths::ConvertRelativePathToFull(InDataPath);
995 Вызывает FPaths::NormalizeDirectoryName(FinalPath)
996 Объявляет — FFileStatData StatData = FileManager.GetStatData(*InDataPath);
997 Если (StatData.bIsValid && StatData.bIsDirectory)
999   Объявляет — FString TestFilePath = FinalPath / FString::Printf(TEXT(".zen-startup-test-file-%d"), FPlatformProcess::GetCurrentProcessId());
1000   Объявляет — FArchive* TestFile = FileManager.CreateFileWriter(*TestFilePath, FILEWRITE_Silent);
1001   Если (!TestFile)
1003     Возвращает FString{}
1005   Вызывает TestFile->Close()
1006   Операция — delete TestFile
1007   Вызывает FileManager.Delete(*TestFilePath)
1008   Возвращает FinalPath
1010 Если (FileManager.MakeDirectory(*InDataPath, true))
1012   Возвращает FinalPath
1014 Возвращает FString{}
```

<a id="sym-995193"></a>

## UE::Zen::ReadUInt16FromConfig

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1108 · function

```
void UE::Zen::ReadUInt16FromConfig(const TCHAR * Section,const TCHAR * Key,uint16 & Value,const FString & ConfigFile)
```

AST · строки 1108–1113

```
1110 Объявляет — int32 ValueInt32 = Value;
1111 Вызывает GConfig->GetInt(Section, Key, ValueInt32, ConfigFile)
1112 Записывает в Value значение (uint16)ValueInt32
```

<a id="sym-995194"></a>

## UE::Zen::IsLocalHost

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1116 · function

```
bool UE::Zen::IsLocalHost(const FString & Host)
```

AST · строки 1116–1134

```
1118 Если (Host.Compare(FString(TEXT("localhost")), ESearchCase::IgnoreCase) == 0)
1120   Возвращает true
1123 Если (Host.Compare(FString(TEXT("127.0.0.1"))) == 0)
1125   Возвращает true
1128 Если (Host.Compare(FString(TEXT("[::1]"))) == 0)
1130   Возвращает true
1133 Возвращает false
```

<a id="sym-995195"></a>

## UE::Zen::ApplyProcessLifetimeOverride

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1137 · function

```
void UE::Zen::ApplyProcessLifetimeOverride(bool & bLimitProcessLifetime)
```

AST · строки 1137–1144

```
1139 Объявляет — FString LimitProcessLifetime = FPlatformMisc::GetEnvironmentVariable(TEXT("UE-ZenLimitProcessLifetime"));
1140 Если (!LimitProcessLifetime.IsEmpty())
1142   Записывает в bLimitProcessLifetime значение LimitProcessLifetime.ToBool()
```

<a id="sym-995196"></a>

## UE::Zen::PromptUserUnableToDetermineValidDataPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1147 · function

```
void UE::Zen::PromptUserUnableToDetermineValidDataPath()
```

AST с фрагментами · строки 1147–1163

```
1149 Ветка препроцессора — #if !IS_PROGRAM
1150   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
1152     Объявляет — FString LogDirPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
1153     Объявляет — FText ZenInvalidDataPathPromptTitle = NSLOCTEXT("Zen", "Zen_InvalidDataPathPromptTitle", "No Valid Data Path Configuration");
1154     Объявляет — FText ZenInvalidDataPathPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_InvalidDataPathPromptText", "Unreal Zen Storage Server can not determine a valid data path.\nPlease check the log in '{0}' for details.\nUpdate your configuration and restart."), FText::FromString(LogDirPath));
1155     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenInvalidDataPathPromptText.ToString(), *ZenInvalidDataPathPromptTitle.ToString())
1157   Фрагмент с неоднозначным синтаксисом — else
1161 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server is unable to determine a valid data path")
```

<a id="sym-995197"></a>

## UE::Zen::PromptUserInvalidSystemServiceDataPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1166 · function

```
void UE::Zen::PromptUserInvalidSystemServiceDataPath()
```

AST с фрагментами · строки 1166–1182

```
1168 Ветка препроцессора — #if !IS_PROGRAM
1169   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
1171     Объявляет — FString LogDirPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
1172     Объявляет — FText ZenInvalidDataPathPromptTitle = NSLOCTEXT("Zen", "Zen_InvalidDataPathPromptTitle", "No Valid Data Path Configuration");
1173     Объявляет — FText ZenInvalidDataPathPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_InvalidSystemServiceDataPathPromptText", "Unreal Zen Storage Server can not determine a valid data path.\nPlease check the log in '{0}' for details.\nFalling back to Zen AutoLaunch or ConnectExisting settings."), FText::FromString(LogDirPath));
1174     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenInvalidDataPathPromptText.ToString(), *ZenInvalidDataPathPromptTitle.ToString())
1176   Фрагмент с неоднозначным синтаксисом — else
1180 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server is unable to determine a valid data path for the system service.")
```

<a id="sym-995198"></a>

## UE::Zen::PromptUserAboutInvalidValidDataPathConfiguration

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1185 · function

```
void UE::Zen::PromptUserAboutInvalidValidDataPathConfiguration(const FString & UsedDataPath)
```

AST с фрагментами · строки 1185–1201

```
1187 Ветка препроцессора — #if !IS_PROGRAM
1188   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
1190     Объявляет — FString LogDirPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
1191     Объявляет — FText ZenInvalidValidDataPathConfigurationPromptTitle = NSLOCTEXT("Zen", "Zen_InvalidValidDataPathConfigurationPromptTitle", "Invalid Data Paths");
1192     Объявляет — FText ZenInvalidValidDataPathConfigurationPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_InvalidValidDataPathConfigurationPromptText", "Unreal Zen Storage Server has detected invalid data path configuration.\nPlease check the log in '{0}' for details.\n\nFalling back to using '{1}' as data path."), FText::FromString(LogDirPath), FText::FromString(UsedDataPath));
1193     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenInvalidValidDataPathConfigurationPromptText.ToString(), *ZenInvalidValidDataPathConfigurationPromptTitle.ToString())
1195   Фрагмент с неоднозначным синтаксисом — else
1199 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server has detected invalid data path configuration. Falling back to '%ls'", *UsedDataPath)
```

<a id="sym-995199"></a>

## UE::Zen::PromptUserIsUsingGoogleDriveAsDataPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1205 · function

```
void UE::Zen::PromptUserIsUsingGoogleDriveAsDataPath(const FString & BadDataPath)
```

AST с фрагментами · строки 1205–1221

```
1207 Ветка препроцессора — #if !IS_PROGRAM
1208   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
1210     Объявляет — FString LogDirPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
1211     Объявляет — FText ZenInvalidDataPathPromptTitle = NSLOCTEXT("Zen", "Zen_GoogleDriveDataPathPromptTitle", "Using Google Drive as a data path");
1212     Объявляет — FText ZenInvalidDataPathPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_GoogleDriveDataPathPromptText", "Unreal Zen Storage Server is configured to use Google Drive '{0}' as a data path, this is highly inadvisable.\nPlease use a data path on a local physical drive.\nCheck the log in '{1}' for details.\nUpdate your configuration and restart."), FText::FromString(BadDataPath), FText::FromString(LogDirPath));
1213     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenInvalidDataPathPromptText.ToString(), *ZenInvalidDataPathPromptTitle.ToString())
1215   Фрагмент с неоднозначным синтаксисом — else
1219 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server is configured to use Google Drive as a data path '%ls', this is highly inadvisable. Please use a path on a local physical drive.", *BadDataPath)
```

<a id="sym-995200"></a>

## UE::Zen::PromptUserIsUsingNetworkDriveAsDataPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1224 · function

```
void UE::Zen::PromptUserIsUsingNetworkDriveAsDataPath(const FString & BadDataPath)
```

AST с фрагментами · строки 1224–1240

```
1226 Ветка препроцессора — #if !IS_PROGRAM
1227   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
1229     Объявляет — FString LogDirPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
1230     Объявляет — FText ZenInvalidDataPathPromptTitle = NSLOCTEXT("Zen", "Zen_NetworkDriveDataPathPromptTitle", "Using Network Drive as a data path");
1231     Объявляет — FText ZenInvalidDataPathPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_NetworkDriveDataPathPromptText", "Unreal Zen Storage Server is configured to a network path '{0}' as a data path, this is highly inadvisable.\nPlease use a data path on a local physical drive.\nCheck the log in '{1}' for details.\nUpdate your configuration and restart."), FText::FromString(BadDataPath), FText::FromString(LogDirPath));
1232     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenInvalidDataPathPromptText.ToString(), *ZenInvalidDataPathPromptTitle.ToString())
1234   Фрагмент с неоднозначным синтаксисом — else
1238 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server is configured to use Network Drive as a data path '%ls', this is highly inadvisable. Please use a path on a local physical drive.", *BadDataPath)
```

<a id="sym-995201"></a>

## UE::Zen::ReadCbField

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1243 · function

```
void UE::Zen::ReadCbField(FCbFieldView Field,UE::Zen::FZenSizeStats & OutValue)
```

AST · строки 1243–1248

```
1245 Объявляет — FCbObjectView ObjectView = Field.AsObjectView();
1246 Записывает в OutValue.Disk значение ObjectView["disk"].AsDouble()
1247 Записывает в OutValue.Memory значение ObjectView["memory"].AsDouble()
```

<a id="sym-995202"></a>

## UE::Zen::ReadCbField

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1250 · function

```
void UE::Zen::ReadCbField(FCbFieldView Field,UE::Zen::FZenCIDSizeStats & OutValue)
```

AST · строки 1250–1257

```
1252 Объявляет — FCbObjectView ObjectView = Field.AsObjectView();
1253 Записывает в OutValue.Tiny значение ObjectView["tiny"].AsInt64()
1254 Записывает в OutValue.Small значение ObjectView["small"].AsInt64()
1255 Записывает в OutValue.Large значение ObjectView["large"].AsInt64()
1256 Записывает в OutValue.Total значение ObjectView["total"].AsInt64()
```

<a id="sym-995203"></a>

## UE::Zen::ReadCbField

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1259 · function

```
void UE::Zen::ReadCbField(FCbFieldView Field,UE::Zen::FZenCIDStats & OutValue)
```

AST · строки 1259–1263

```
1261 Объявляет — FCbObjectView ObjectView = Field.AsObjectView();
1262 Вызывает ReadCbField(ObjectView["size"], OutValue.Size)
```

<a id="sym-995204"></a>

## UE::Zen::ZenGetInstallModeFromString

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1265 · function

```
FServiceAutoLaunchSettings::EInstallMode UE::Zen::ZenGetInstallModeFromString(const FString & InstallMode)
```

AST · строки 1265–1284

```
1267 Если (InstallMode.IsEmpty() || FCString::Stricmp(*InstallMode, TEXT("auto")) == 0)
1269   Возвращает FApp::IsEngineInstalled() ? FServiceAutoLaunchSettings::EInstallMode::Link : FServiceAutoLaunchSettings::EInstallMode::Copy
1271 Иначе
1271   Если (FCString::Stricmp(*InstallMode, TEXT("copy")) == 0)
1273     Возвращает FServiceAutoLaunchSettings::EInstallMode::Copy
1275   Иначе
1275     Если (FCString::Stricmp(*InstallMode, TEXT("link")) == 0)
1277       Возвращает FServiceAutoLaunchSettings::EInstallMode::Link
1279     Иначе
1281       Вызывает checkf(false, TEXT("Invalid zenserver install mode: {%s}"), *InstallMode)
1282       Возвращает FServiceAutoLaunchSettings::EInstallMode::Copy
```

<a id="sym-995205"></a>

## UE::Zen::ZenGetInstallModeToString

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1286 · function

```
FString UE::Zen::ZenGetInstallModeToString(FServiceAutoLaunchSettings::EInstallMode InstallMode)
```

AST · строки 1286–1297

```
1288 Выбор ветви — switch (InstallMode)
1290   Ветка FServiceAutoLaunchSettings::EInstallMode::Copy
1291     Возвращает TEXT("copy")
1292   Ветка FServiceAutoLaunchSettings::EInstallMode::Link
1293     Возвращает TEXT("link")
1295 Вызывает checkf(false, TEXT("Invalid zenserver install mode: {%d}"), static_cast<int>(InstallMode))
1296 Возвращает ""
```

<a id="sym-995206"></a>

## UE::Zen::ZenGetRemoteNetworkServiceFromString

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1299 · function

```
ERemoteNetworkService UE::Zen::ZenGetRemoteNetworkServiceFromString(const FString & Value)
```

AST · строки 1299–1318

```
1301 Если (Value.IsEmpty() || FCString::Stricmp(*Value, TEXT("None")) == 0)
1303   Возвращает ERemoteNetworkService::None
1305 Иначе
1305   Если (FCString::Stricmp(*Value, TEXT("Unsecured")) == 0)
1307     Возвращает ERemoteNetworkService::Unsecured
1309   Иначе
1309     Если (FCString::Stricmp(*Value, TEXT("GeneratedStaticKey")) == 0)
1311       Возвращает ERemoteNetworkService::GeneratedStaticKey
1313     Иначе
1315       Вызывает checkf(false, TEXT("Unrecognized remote network service type: {%s}"), *Value)
1316       Возвращает ERemoteNetworkService::None
```

<a id="sym-995207"></a>

## UE::Zen::ZenGetRemoteNetworkServiceToString

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1320 · function

```
FString UE::Zen::ZenGetRemoteNetworkServiceToString(ERemoteNetworkService Value)
```

AST · строки 1320–1330

```
1322 Выбор ветви — switch (Value)
1324   Ветка ERemoteNetworkService::None
1324     Возвращает TEXT("None")
1325   Ветка ERemoteNetworkService::Unsecured
1325     Возвращает TEXT("Unsecured")
1326   Ветка ERemoteNetworkService::GeneratedStaticKey
1326     Возвращает TEXT("GeneratedStaticKey")
1328 Вызывает checkf(false, TEXT("Unrecognized remote network service type: %d"), static_cast<int>(Value))
1329 Возвращает TEXT("")
```

<a id="sym-995208"></a>

## UE::Zen::FServicePluginSettings::ReadFromConfig

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1332 · function

```
bool UE::Zen::FServicePluginSettings::ReadFromConfig(const FString & InPluginName)
```

AST · строки 1332–1375

```
1334 Объявляет — const FString PluginSectionName = FString::Format(TEXT("Zen.Plugin.{0}"), {*InPluginName});
1335 Объявляет — const FConfigSection* PluginSection = GConfig->GetSection(*PluginSectionName, false, GEngineIni);
1336 Если (!PluginSection)
1338   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unable to find config section '%ls'", *PluginSectionName)
1339   Возвращает false
1342 Объявляет — bool bHasName = false;
1343 Цикл — for (FConfigSection::TConstIterator It(*PluginSection); It; ++It)
1345   Если (It.Key() == TEXT("Name"))
1347     Записывает в Name значение It.Value().GetValue()
1349     Объявляет — FString AbsPathRoot = FPaths::ConvertRelativePathToFull(FPaths::Combine(*FPaths::RootDir(), *Name));
1350     Если (IFileManager::Get().FileExists(*AbsPathRoot))
1352       Записывает в AbsPath значение AbsPathRoot
1354     Иначе
1356       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Can't find file for plugin '%ls', tried '%ls'", *Name, *AbsPathRoot)
1357       Возвращает false
1360     Записывает в Name значение FPaths::GetBaseFilename(Name)
1361     Записывает в bHasName значение true
1363   Иначе
1365     Вызывает Options.Add(It.Key(), It.Value().GetValue())
1369 Если (!bHasName)
1371   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Settings for plugin defined in section '%ls' are missing 'Name' value", *PluginSectionName)
1374 Возвращает bHasName
```

<a id="sym-995209"></a>

## UE::Zen::FServicePluginSettings::ReadFromCompactBinary

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1377 · function

```
bool UE::Zen::FServicePluginSettings::ReadFromCompactBinary(FCbFieldView Field)
```

AST · строки 1377–1414

```
1379 Если (!Field.IsObject())
1381   Возвращает false
1384 Объявляет — bool bValid = true;
1386 Записывает в Name значение FString(Field["Name"].AsString())
1387 Обновляет bValid операцией &= с !Name.IsEmpty()
1389 Записывает в AbsPath значение FString(Field["AbsPath"].AsString())
1390 Обновляет bValid операцией &= с !AbsPath.IsEmpty()
1392 Если (FCbObjectView OptionsObject = Field["Options"].AsObjectView())
1394   Цикл — for (FCbFieldViewIterator It = OptionsObject.CreateViewIterator(); It;)
1396     Если (!It->IsString())
1398       Записывает в bValid значение false
1399       Выходит из ближайшего цикла или switch — break;
1401     Объявляет — FString OptionName = FString(It->AsString());
1402     Операция — ++It
1403     Если (!It->IsString())
1405       Записывает в bValid значение false
1406       Выходит из ближайшего цикла или switch — break;
1408     Объявляет — FString OptionValue = FString(It->AsString());
1409     Вызывает Options.Add(FName(OptionName), OptionValue)
1413 Возвращает bValid
```

<a id="sym-995210"></a>

## UE::Zen::FServicePluginSettings::WriteToCompactBinary

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1416 · function

```
void UE::Zen::FServicePluginSettings::WriteToCompactBinary(FCbWriter & Writer) const
```

AST · строки 1416–1431

```
1418 Вызывает Writer.BeginObject()
1419 Операция — Writer << "Name" << Name
1420 Операция — Writer << "AbsPath" << AbsPath
1421 Если (!Options.IsEmpty())
1423   Вызывает Writer.BeginObject("Options")
1424   Перебор — for (const TPair<FName, FString>& Option: Options)
1426     Операция — Writer << Option.Key << Option.Value
1428   Вызывает Writer.EndObject()
1430 Вызывает Writer.EndObject()
```

<a id="sym-995211"></a>

## UE::Zen::ReadSystemServiceSettingsFromConfig

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1433 · function

```
TOptional<FSystemServiceSettings> UE::Zen::ReadSystemServiceSettingsFromConfig()
```

AST · строки 1433–1461

```
1435 Объявляет — const TCHAR* SystemServiceConfigSection = TEXT("Zen.SystemService");
1436 Объявляет — FSystemServiceSettings SystemServiceSettings;
1437 Объявляет — bool bHasInvalidPathConfigurations = false;
1438 Объявляет — bool bIsDefaultDataPath = false;
1440 Если (!DetermineDataPath(SystemServiceConfigSection, SystemServiceSettings.DataPath, bHasInvalidPathConfigurations, bIsDefaultDataPath))
1442   Вызывает PromptUserInvalidSystemServiceDataPath()
1443   Возвращает {}
1445 Иначе
1445   Если (bHasInvalidPathConfigurations)
1447     Вызывает PromptUserAboutInvalidValidDataPathConfiguration(SystemServiceSettings.DataPath)
1450 Вызывает GConfig->GetString(SystemServiceConfigSection, TEXT("InstallPath"), SystemServiceSettings.InstallPath, GEngineIni)
1451 Вызывает GConfig->GetString(SystemServiceConfigSection, TEXT("ExtraArgs"), SystemServiceSettings.ExtraArgs, GEngineIni)
1452 Объявляет — FString RemoteNetworkServiceStr;
1453 Если (GConfig->GetString(SystemServiceConfigSection, TEXT("RemoteNetworkService"), RemoteNetworkServiceStr, GEngineIni))
1455   Записывает в SystemServiceSettings.RemoteNetworkService значение ZenGetRemoteNetworkServiceFromString(RemoteNetworkServiceStr)
1457 Вызывает EnsureEditorSettingsConfigLoaded()
1458 Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), SystemServiceSettings.bSendUnattendedBugReports, GEditorSettingsIni)
1460 Возвращает TOptional<FSystemServiceSettings>(SystemServiceSettings)
```

<a id="sym-995212"></a>

## UE::Zen::FServiceSettings::ReadFromConfig

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1464 · function

```
bool UE::Zen::FServiceSettings::ReadFromConfig()
```

AST · строки 1464–1587

```
1466 Вызывает check(GConfig && GConfig->IsReadyForUse())
1467 Объявляет — const TCHAR* ConfigSection = TEXT("Zen");
1468 Объявляет — bool bAutoLaunch = true;
1469 Вызывает GConfig->GetBool(ConfigSection, TEXT("AutoLaunch"), bAutoLaunch, GEngineIni)
1470 Вызывает GConfig->GetBool(ConfigSection, TEXT("SystemService"), bSystemService, GEngineIni)
1472 Если (bSystemService)
1474   Объявляет — TOptional<FSystemServiceSettings> Settings = ReadSystemServiceSettingsFromConfig();
1475   Если (Settings)
1477     Записывает в bSystemService значение true
1478     Записывает в SystemServiceSettings значение *Settings
1482 Если (bAutoLaunch)
1484   Если (!TryApplyAutoLaunchOverride())
1487     Объявляет — const TCHAR* AutoLaunchConfigSection = TEXT("Zen.AutoLaunch");
1488     Вызывает SettingsVariant.Emplace<FServiceAutoLaunchSettings>()
1489     Объявляет — FServiceAutoLaunchSettings& AutoLaunchSettings = SettingsVariant.Get<FServiceAutoLaunchSettings>();
1491     Объявляет — bool bHasInvalidPathConfigurations = false;
1492     Если (!DetermineDataPath(AutoLaunchConfigSection, AutoLaunchSettings.DataPath, bHasInvalidPathConfigurations, AutoLaunchSettings.bIsDefaultDataPath))
1494       Вызывает PromptUserUnableToDetermineValidDataPath()
1495       Возвращает false
1497     Иначе
1497       Если (bHasInvalidPathConfigurations)
1499         Вызывает PromptUserAboutInvalidValidDataPathConfiguration(AutoLaunchSettings.DataPath)
1502     Ветка препроцессора — #if PLATFORM_WINDOWS
1504       Объявляет — int32 DriveEnd = 0;
1505       Если (AutoLaunchSettings.DataPath.FindChar(':', DriveEnd))
1507         Объявляет — FString DrivePath = AutoLaunchSettings.DataPath.Left(DriveEnd + 2);
1509         Объявляет — UINT DriveType = GetDriveType(*DrivePath);
1510         Если (DriveType == DRIVE_REMOTE)
1512           Вызывает PromptUserIsUsingNetworkDriveAsDataPath(AutoLaunchSettings.DataPath)
1514         Иначе
1516           Объявляет — TCHAR VolumeName[128];
1518           Объявляет — BOOL OK = GetVolumeInformation( *DrivePath, VolumeName, 127, NULL, NULL, NULL, NULL, NULL);
1528           Если (OK)
1530             Записывает в VolumeName[127] значение 0
1531             Если (FString(VolumeName) == TEXT("Google Drive"))
1533               Вызывает PromptUserIsUsingGoogleDriveAsDataPath(AutoLaunchSettings.DataPath)
1538       Иначе
1538         Если (AutoLaunchSettings.DataPath.StartsWith("\\\\") || AutoLaunchSettings.DataPath.StartsWith("//"))
1540           Вызывает PromptUserIsUsingNetworkDriveAsDataPath(AutoLaunchSettings.DataPath)
1545     Вызывает GConfig->GetString(AutoLaunchConfigSection, TEXT("ExtraArgs"), AutoLaunchSettings.ExtraArgs, GEngineIni)
1547     Вызывает ReadUInt16FromConfig(AutoLaunchConfigSection, TEXT("DesiredPort"), AutoLaunchSettings.DesiredPort, GEngineIni)
1548     Вызывает AutoLaunchSettings.Plugins.Empty()
1549     Объявляет — TArray<FString> PluginNames;
1550     Вызывает GConfig->GetArray(AutoLaunchConfigSection, TEXT("Plugins"), PluginNames, GEngineIni)
1551     Перебор — for (FString PluginName : PluginNames)
1553       Объявляет — FServicePluginSettings PluginSettings = {};
1554       Если (PluginSettings.ReadFromConfig(PluginName))
1556         Вызывает AutoLaunchSettings.Plugins.Add(PluginSettings)
1559     Вызывает GConfig->GetBool(AutoLaunchConfigSection, TEXT("ShowConsole"), AutoLaunchSettings.bShowConsole, GEngineIni)
1560     Вызывает GConfig->GetBool(AutoLaunchConfigSection, TEXT("LimitProcessLifetime"), AutoLaunchSettings.bLimitProcessLifetime, GEngineIni)
1561     Вызывает ApplyProcessLifetimeOverride(AutoLaunchSettings.bLimitProcessLifetime)
1562     Объявляет — FString RemoteNetworkServiceStr;
1563     Если (GConfig->GetString(AutoLaunchConfigSection, TEXT("RemoteNetworkService"), RemoteNetworkServiceStr, GEngineIni))
1565       Записывает в AutoLaunchSettings.RemoteNetworkService значение ZenGetRemoteNetworkServiceFromString(RemoteNetworkServiceStr)
1567     Объявляет — FString InstallMode;
1568     Если (GConfig->GetString(AutoLaunchConfigSection, TEXT("InstallMode"), InstallMode, GEngineIni))
1570       Записывает в AutoLaunchSettings.InstallMode значение ZenGetInstallModeFromString(InstallMode)
1572     Вызывает EnsureEditorSettingsConfigLoaded()
1573     Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), AutoLaunchSettings.bSendUnattendedBugReports, GEditorSettingsIni)
1576 Иначе
1579   Объявляет — const TCHAR* ConnectExistingConfigSection = TEXT("Zen.ConnectExisting");
1580   Вызывает SettingsVariant.Emplace<FServiceConnectSettings>()
1581   Объявляет — FServiceConnectSettings& ConnectExistingSettings = SettingsVariant.Get<FServiceConnectSettings>();
1583   Вызывает GConfig->GetString(ConnectExistingConfigSection, TEXT("HostName"), ConnectExistingSettings.HostName, GEngineIni)
1584   Вызывает ReadUInt16FromConfig(ConnectExistingConfigSection, TEXT("Port"), ConnectExistingSettings.Port, GEngineIni)
1586 Возвращает true
```

<a id="sym-995213"></a>

## UE::Zen::FServiceSettings::ReadFromCompactBinary

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1590 · function

```
bool UE::Zen::FServiceSettings::ReadFromCompactBinary(FCbFieldView Field)
```

AST · строки 1590–1658

```
1592 Если (Field.IsObject())
1594   Если (bool bSystemServiceValue = Field["bSystemService"].AsBool())
1596     Записывает в bSystemService значение true
1598     Если (FCbObjectView SystemSettingsObject = Field["SystemServiceSettings"].AsObjectView())
1600       Записывает в SystemServiceSettings.DataPath значение FString(SystemSettingsObject["DataPath"].AsString())
1601       Записывает в SystemServiceSettings.ExtraArgs значение FString(SystemSettingsObject["ExtraArgs"].AsString())
1602       Записывает в SystemServiceSettings.DesiredPort значение SystemSettingsObject["DesiredPort"].AsInt16()
1603       Записывает в SystemServiceSettings.InstallPath значение FString(SystemSettingsObject["InstallPath"].AsString())
1604       Записывает в SystemServiceSettings.RemoteNetworkService значение ZenGetRemoteNetworkServiceFromString(FString(SystemSettingsObject["RemoteNetworkService"].AsString()))
1605       Записывает в SystemServiceSettings.bSendUnattendedBugReports значение SystemSettingsObject["SendUnattendedBugReports"].AsBool()
1609   Если (bool bAutoLaunchValue = Field["bAutoLaunch"].AsBool())
1611     Если (!TryApplyAutoLaunchOverride())
1613       Вызывает SettingsVariant.Emplace<FServiceAutoLaunchSettings>()
1614       Объявляет — FServiceAutoLaunchSettings& AutoLaunchSettings = SettingsVariant.Get<FServiceAutoLaunchSettings>();
1616       Если (FCbObjectView AutoLaunchSettingsObject = Field["AutoLaunchSettings"].AsObjectView())
1618         Записывает в AutoLaunchSettings.DataPath значение FString(AutoLaunchSettingsObject["DataPath"].AsString())
1619         Записывает в AutoLaunchSettings.ExtraArgs значение FString(AutoLaunchSettingsObject["ExtraArgs"].AsString())
1620         Записывает в AutoLaunchSettings.DesiredPort значение AutoLaunchSettingsObject["DesiredPort"].AsInt16()
1621         Если (FCbArrayView PluginsView = AutoLaunchSettingsObject["Plugins"].AsArrayView())
1623           Вызывает AutoLaunchSettings.Plugins.Empty()
1624           Перебор — for (FCbFieldView& PluginView : PluginsView)
1626             Объявляет — FServicePluginSettings PluginSettings = {};
1627             Если (PluginSettings.ReadFromCompactBinary(PluginView))
1629               Вызывает AutoLaunchSettings.Plugins.Add(PluginSettings)
1633         Записывает в AutoLaunchSettings.bShowConsole значение AutoLaunchSettingsObject["ShowConsole"].AsBool()
1634         Записывает в AutoLaunchSettings.bIsDefaultDataPath значение AutoLaunchSettingsObject["IsDefaultDataPath"].AsBool()
1635         Записывает в AutoLaunchSettings.bLimitProcessLifetime значение AutoLaunchSettingsObject["LimitProcessLifetime"].AsBool()
1636         Вызывает ApplyProcessLifetimeOverride(AutoLaunchSettings.bLimitProcessLifetime)
1637         Записывает в AutoLaunchSettings.RemoteNetworkService значение ZenGetRemoteNetworkServiceFromString(FString(AutoLaunchSettingsObject["RemoteNetworkService"].AsString()))
1638         Записывает в AutoLaunchSettings.bSendUnattendedBugReports значение AutoLaunchSettingsObject["SendUnattendedBugReports"].AsBool()
1639         Записывает в AutoLaunchSettings.bIsDefaultSharedRunContext значение AutoLaunchSettingsObject["IsDefaultSharedRunContext"].AsBool(AutoLaunchSettings.bIsDefaultSharedRunContext)
1640         Записывает в AutoLaunchSettings.InstallMode значение ZenGetInstallModeFromString(FString(AutoLaunchSettingsObject["InstallMode"].AsString()))
1644   Иначе
1646     Вызывает SettingsVariant.Emplace<FServiceConnectSettings>()
1647     Объявляет — FServiceConnectSettings& ConnectExistingSettings = SettingsVariant.Get<FServiceConnectSettings>();
1649     Если (FCbObjectView ConnectExistingSettingsObject = Field["ConnectExistingSettings"].AsObjectView())
1651       Записывает в ConnectExistingSettings.HostName значение FString(ConnectExistingSettingsObject["HostName"].AsString())
1652       Записывает в ConnectExistingSettings.Port значение ConnectExistingSettingsObject["Port"].AsInt16()
1655   Возвращает true
1657 Возвращает false
```

<a id="sym-995214"></a>

## UE::Zen::FServiceSettings::ReadFromURL

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1661 · function

```
bool UE::Zen::FServiceSettings::ReadFromURL(FStringView InstanceURL)
```

AST · строки 1661–1692

```
1663 Вызывает SettingsVariant.Emplace<FServiceConnectSettings>()
1664 Объявляет — FServiceConnectSettings& ConnectExistingSettings = SettingsVariant.Get<FServiceConnectSettings>();
1666 Если (InstanceURL.StartsWith(TEXT("http://")))
1668   Вызывает InstanceURL.RightChopInline(7)
1672 Если (InstanceURL.EndsWith(TEXT(".sock")))
1674   Записывает в ConnectExistingSettings.HostName значение InstanceURL
1675   Записывает в ConnectExistingSettings.Port значение 0
1676   Возвращает true
1679 Объявляет — int32 PortDelimIndex = INDEX_NONE;
1680 Вызывает InstanceURL.FindLastChar(TEXT(':'), PortDelimIndex)
1681 Если (PortDelimIndex != INDEX_NONE)
1683   Записывает в ConnectExistingSettings.HostName значение InstanceURL.Left(PortDelimIndex)
1684   Вызывает LexFromString(ConnectExistingSettings.Port, InstanceURL.RightChop(PortDelimIndex + 1))
1686 Иначе
1688   Записывает в ConnectExistingSettings.HostName значение InstanceURL
1689   Записывает в ConnectExistingSettings.Port значение 8558
1691 Возвращает true
```

<a id="sym-995215"></a>

## UE::Zen::FServiceSettings::WriteToCompactBinary

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1695 · function

```
void UE::Zen::FServiceSettings::WriteToCompactBinary(FCbWriter & Writer) const
```

AST · строки 1695–1747

```
1697 Объявляет — bool bAutoLaunch = IsAutoLaunch();
1698 Операция — Writer << "bAutoLaunch" << bAutoLaunch
1699 Операция — Writer << "bSystemService" << IsSystemService()
1701 Если (bSystemService)
1703   Вызывает Writer.BeginObject("SystemServiceSettings")
1704   Операция — Writer << "DataPath" << SystemServiceSettings.DataPath
1705   Операция — Writer << "ExtraArgs" << SystemServiceSettings.ExtraArgs
1706   Операция — Writer << "DesiredPort" << SystemServiceSettings.DesiredPort
1707   Операция — Writer << "InstallPath" << SystemServiceSettings.InstallPath
1708   Операция — Writer << "SendUnattendedBugReports" << SystemServiceSettings.bSendUnattendedBugReports
1709   Операция — Writer << "RemoteNetworkService" << ZenGetRemoteNetworkServiceToString(SystemServiceSettings.RemoteNetworkService)
1710   Вызывает Writer.EndObject()
1713 Если (bAutoLaunch)
1715   Объявляет — const FServiceAutoLaunchSettings& AutoLaunchSettings = SettingsVariant.Get<FServiceAutoLaunchSettings>();
1716   Вызывает Writer.BeginObject("AutoLaunchSettings")
1717   Операция — Writer << "DataPath" << AutoLaunchSettings.DataPath
1718   Операция — Writer << "ExtraArgs" <<AutoLaunchSettings.ExtraArgs
1719   Операция — Writer << "DesiredPort" << AutoLaunchSettings.DesiredPort
1721   Если (!AutoLaunchSettings.Plugins.IsEmpty())
1723     Вызывает Writer.BeginArray("Plugins")
1724     Перебор — for (const FServicePluginSettings& PluginSettings : AutoLaunchSettings.Plugins)
1726       Вызывает PluginSettings.WriteToCompactBinary(Writer)
1728     Вызывает Writer.EndArray()
1730   Операция — Writer << "ShowConsole" << AutoLaunchSettings.bShowConsole
1731   Операция — Writer << "IsDefaultDataPath" << AutoLaunchSettings.bIsDefaultDataPath
1732   Операция — Writer << "LimitProcessLifetime" << AutoLaunchSettings.bLimitProcessLifetime
1733   Операция — Writer << "RemoteNetworkService" << ZenGetRemoteNetworkServiceToString(AutoLaunchSettings.RemoteNetworkService)
1734   Операция — Writer << "SendUnattendedBugReports" << AutoLaunchSettings.bSendUnattendedBugReports
1735   Операция — Writer << "IsDefaultSharedRunContext" << AutoLaunchSettings.bIsDefaultSharedRunContext
1736   Операция — Writer << "InstallMode" << ZenGetInstallModeToString(AutoLaunchSettings.InstallMode)
1737   Вызывает Writer.EndObject()
1739 Иначе
1741   Объявляет — const FServiceConnectSettings& ConnectExistingSettings = SettingsVariant.Get<FServiceConnectSettings>();
1742   Вызывает Writer.BeginObject("ConnectExistingSettings")
1743   Операция — Writer << "HostName" << ConnectExistingSettings.HostName
1744   Операция — Writer << "Port" << ConnectExistingSettings.Port
1745   Вызывает Writer.EndObject()
```

<a id="sym-995216"></a>

## UE::Zen::FServiceSettings::TryApplyAutoLaunchOverride

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1750 · function

```
bool UE::Zen::FServiceSettings::TryApplyAutoLaunchOverride()
```

AST · строки 1750–1784

```
1752 Ветка препроцессора — #if ALLOW_SETTINGS_OVERRIDE_FROM_COMMANDLINE
1753   Если (FParse::Param(FCommandLine::Get(), TEXT("NoZenAutoLaunch")))
1755     Вызывает SettingsVariant.Emplace<FServiceConnectSettings>()
1756     Объявляет — FServiceConnectSettings& ConnectExistingSettings = SettingsVariant.Get<FServiceConnectSettings>();
1757     Записывает в ConnectExistingSettings.HostName значение TEXT("[::1]")
1758     Записывает в ConnectExistingSettings.Port значение 8558
1759     Возвращает true
1762   Объявляет — FString Host;
1763   Если (FParse::Value(FCommandLine::Get(), TEXT("-NoZenAutoLaunch="), Host))
1765     Вызывает SettingsVariant.Emplace<FServiceConnectSettings>()
1766     Объявляет — FServiceConnectSettings& ConnectExistingSettings = SettingsVariant.Get<FServiceConnectSettings>();
1768     Объявляет — int32 PortDelimIndex = INDEX_NONE;
1769     Если (Host.FindChar(TEXT(':'), PortDelimIndex))
1771       Записывает в ConnectExistingSettings.HostName значение Host.Left(PortDelimIndex)
1772       Вызывает LexFromString(ConnectExistingSettings.Port, Host.RightChop(PortDelimIndex + 1))
1774     Иначе
1776       Записывает в ConnectExistingSettings.HostName значение Host
1777       Записывает в ConnectExistingSettings.Port значение 8558
1780     Возвращает true
1783 Возвращает false
```

<a id="sym-995217"></a>

## UE::Zen::IsZenProcessUsingEffectivePort

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1792 · function

```
bool UE::Zen::IsZenProcessUsingEffectivePort(uint16 EffectiveListenPort)
```

AST · строки 1792–1796

```
1794 Объявляет — ZenSharedEvent ShutDownEvent(ZenSharedEvent::GetShutdownEventName(EffectiveListenPort));
1795 Возвращает ShutDownEvent.Exists()
```

<a id="sym-995218"></a>

## UE::Zen::RequestZenShutdownOnEffectivePort

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1799 · function

```
bool UE::Zen::RequestZenShutdownOnEffectivePort(uint16 EffectiveListenPort)
```

AST · строки 1799–1811

```
1801 Объявляет — ZenSharedEvent ShutDownEvent(ZenSharedEvent::GetShutdownEventName(EffectiveListenPort));
1802 Если (!ShutDownEvent.Open())
1804   Возвращает false
1806 Если (!ShutDownEvent.Set())
1808   Возвращает false
1810 Возвращает true
```

<a id="sym-995219"></a>

## UE::Zen::ShutdownZenServerProcess

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1813 · function

```
bool UE::Zen::ShutdownZenServerProcess(int Pid,double MaximumWaitDurationSeconds=25.0)
```

AST · строки 1813–1883

```
1815 Объявляет — const ZenServerState ServerState(/* ReadOnly */true);
1816 Объявляет — const ZenServerState::ZenServerEntry* Entry = ServerState.LookupByPid(Pid);
1817 Объявляет — uint64 ZenShutdownWaitStartTime = FPlatformTime::Cycles64();
1818 Если (Entry)
1820   Объявляет — uint16 EffectivePort = Entry->EffectiveListenPort.load(std::memory_order_relaxed);
1821   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Requesting shut down of zenserver process %d runnning on effective port %u", Pid, EffectivePort)
1822   Если (RequestZenShutdownOnEffectivePort(EffectivePort))
1824     Цикл с условием — while (ZenServerState::IsProcessRunning(Pid))
1826       Объявляет — double ZenShutdownWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenShutdownWaitStartTime);
1827       Если (ZenShutdownWaitDuration < MaximumWaitDurationSeconds)
1829         Вызывает FPlatformProcess::Sleep(0.01f)
1831       Иначе
1833         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Timed out waiting for shut down of running service with pid %d", Pid)
1834         Выходит из ближайшего цикла или switch — break;
1838   Если (!ZenServerState::IsProcessRunning(Pid))
1840     Вызывает UE_LOGF(LogZenServiceInstance, Display, "Successfully shut down zenserver process with pid %d", Pid)
1841     Возвращает true
1844 Иначе
1844   Если (!ZenServerState::IsProcessRunning(Pid))
1846     Вызывает UE_LOGF(LogZenServiceInstance, Display, "Found no active process with pid %d", Pid)
1847     Возвращает true
1852 Цикл с условием — while (ZenServerState::IsProcessRunning(Pid))
1854   Объявляет — double ZenShutdownWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenShutdownWaitStartTime);
1855   Если (ZenShutdownWaitDuration < MaximumWaitDurationSeconds)
1857     Вызывает FPlatformProcess::Sleep(0.01f)
1859   Иначе
1861     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Timed out waiting for shut down of running service with pid %d", Pid)
1862     Выходит из ближайшего цикла или switch — break;
1866 Если (ZenServerState::IsProcessRunning(Pid))
1868   Вызывает UE_LOGF(LogZenServiceInstance, Display, "After failed shut down request, attempting forced termination of process with pid %d", Pid)
1869   Если (ZenServerState::Terminate(Pid))
1871     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "After failed shut down request, forced to terminate process with pid %d", Pid)
1872     Возвращает true
1876 Если (ZenServerState::IsProcessRunning(Pid))
1878   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to forcefully terminate process with pid %d", Pid)
1879   Возвращает false
1881 Вызывает UE_LOGF(LogZenServiceInstance, Display, "No longer any active process with pid %d", Pid)
1882 Возвращает true
```

<a id="sym-995220"></a>

## UE::Zen::ShutDownZenServerProcessExecutable

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1885 · function

```
bool UE::Zen::ShutDownZenServerProcessExecutable(const FString & ExecutablePath,double MaximumWaitDurationSeconds=25.0)
```

AST · строки 1885–1904

```
1887 Объявляет — uint64 ZenShutdownWaitStartTime = FPlatformTime::Cycles64();
1888 Объявляет — uint32_t Pid = 0;
1889 Цикл с условием — while (ZenServerState::FindRunningProcessId(*ExecutablePath, &Pid))
1891   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Attempting to shut down zenserver executable '%ls' process with pid %d", *ExecutablePath, Pid)
1892   Объявляет — double ZenShutdownWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenShutdownWaitStartTime);
1893   Если (ShutdownZenServerProcess(Pid, MaximumWaitDurationSeconds - ZenShutdownWaitDuration))
1895     Возвращает true
1897   Иначе
1899     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to shut down zenserver executable '%ls' process with pid %d", *ExecutablePath, Pid)
1900     Возвращает false
1903 Возвращает true
```

<a id="sym-995221"></a>

## UE::Zen::ShutDownZenServerProcessLockingDataDir

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 1906 · function

```
bool UE::Zen::ShutDownZenServerProcessLockingDataDir(const FString & DataPath,double MaximumWaitDurationSeconds=25.0)
```

AST · строки 1906–2014

```
1908 Объявляет — const FString LockFilePath = FPaths::Combine(DataPath, TEXT(".lock"));
1910 Объявляет — uint64 ZenShutdownWaitStartTime = FPlatformTime::Cycles64();
1911 Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1913   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Lock file '%ls' is not active, nothing to do", *LockFilePath)
1914   Возвращает true
1916 Объявляет — ZenLockFileData LockFileState = ZenLockFileData::ReadCbLockFile(*LockFilePath);
1917 Если (!LockFileState.IsValid)
1919   Цикл с условием — while (true)
1921     Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1923       Возвращает true
1925     Объявляет — uint32_t Pid = 0;
1926     Если (!ZenServerState::FindRunningProcessId(*GetServiceExecutableName(), &Pid))
1928       Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1930         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Lock file '%ls' is no longer active, nothing to do", *LockFilePath)
1931         Возвращает true
1933       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to find zenserver process locking file '%ls'", *LockFilePath)
1934       Возвращает false
1936     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found locked but invalid lock file at '%ls', attempting shut down of zenserver process with pid %d", *LockFilePath, Pid)
1937     Объявляет — double ZenShutdownWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenShutdownWaitStartTime);
1938     Если (!ShutdownZenServerProcess(Pid, MaximumWaitDurationSeconds - ZenShutdownWaitDuration))
1940       Выходит из ближайшего цикла или switch — break;
1943   Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath))
1945     Вызывает UE_LOGF(LogZenServiceInstance, Display, "Successfully shut down zenserver using lock file '%ls'", *LockFilePath)
1946     Возвращает true
1948   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to shut down zenserver process locking file '%ls'", *LockFilePath)
1949   Возвращает false
1952 Объявляет — uint16 EffectivePort = LockFileState.EffectivePort;
1954 Объявляет — const ZenServerState ServerState(/* ReadOnly */true);
1955 Объявляет — const ZenServerState::ZenServerEntry* Entry = ServerState.LookupByEffectiveListenPort(EffectivePort);
1956 Если (Entry)
1958   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Requesting shut down of zenserver process using lock file '%ls' with effective port %d", *LockFilePath, EffectivePort)
1959   Если (RequestZenShutdownOnEffectivePort(EffectivePort))
1961     Цикл с условием — while (ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1963       Объявляет — double ZenShutdownWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenShutdownWaitStartTime);
1964       Если (ZenShutdownWaitDuration < MaximumWaitDurationSeconds)
1966         Вызывает FPlatformProcess::Sleep(0.01f)
1968       Иначе
1970         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Timed out waiting for shut down of zenserver process using lock file '%ls' with effective port %u", *LockFilePath, EffectivePort)
1971         Выходит из ближайшего цикла или switch — break;
1974     Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1976       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Successfully shut down zenserver process using lock file '%ls' with effective port %u", *LockFilePath, EffectivePort)
1977       Возвращает true
1982 Цикл с условием — while (true)
1984   Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1986     Возвращает true
1988   Объявляет — uint32_t Pid = 0;
1989   Если (!ZenServerState::FindRunningProcessId(LockFileState.ExecutablePath.IsEmpty() ? *GetServiceExecutableName() : *LockFileState.ExecutablePath, &Pid))
1991     Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
1993       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Lock file '%ls' is no longer active, nothing to do", *LockFilePath)
1994       Возвращает true
1996     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to find zenserver process locking file '%ls'", *LockFilePath)
1997     Возвращает false
1999   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found locked but invalid lock file at '%ls', attempting shut down of zenserver process with pid %d", *LockFilePath, Pid)
2000   Объявляет — double ZenShutdownWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenShutdownWaitStartTime);
2001   Если (!ShutdownZenServerProcess(Pid, MaximumWaitDurationSeconds - ZenShutdownWaitDuration))
2003     Выходит из ближайшего цикла или switch — break;
2007 Если (!ZenLockFileData::IsLockFileLocked(*LockFilePath))
2009   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Successfully shut down zenserver using lock file '%ls'", *LockFilePath)
2010   Возвращает true
2012 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to shut down zenserver process locking file '%ls'", *LockFilePath)
2013 Возвращает false
```

<a id="sym-995222"></a>

## UE::Zen::IsZenProcessUsingDataDir

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2017 · function

```
bool UE::Zen::IsZenProcessUsingDataDir(const TCHAR * LockFilePath,ZenLockFileData * OutLockFileData)
```

AST · строки 2017–2029

```
2019 Если (ZenLockFileData::IsLockFileLocked(LockFilePath, true))
2021   Если (OutLockFileData)
2024     Записывает в *OutLockFileData значение ZenLockFileData::ReadCbLockFile(LockFilePath)
2026   Возвращает true
2028 Возвращает false
```

<a id="sym-995223"></a>

## UE::Zen::DetermineCmdLineWithoutTransientComponents

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2032 · function

```
FString UE::Zen::DetermineCmdLineWithoutTransientComponents(const FString & DataPath,const FString & ExtraArgs,const TArray<FServicePluginSettings> & Plugins,bool bSendUnattendedBugReports,ERemoteNetworkService RemoteNetworkService,int16 OverrideDesiredPort,const FString & SecurityConfigPath)
```

AST · строки 2032–2105

```
2034 Объявляет — FString PlatformDataPath(DataPath);
2035 Вызывает FPaths::MakePlatformFilename(PlatformDataPath)
2037 Объявляет — int32 SpaceIndex = INDEX_NONE;
2038 Если (PlatformDataPath.FindChar(' ', SpaceIndex))
2040   Записывает в PlatformDataPath значение TEXT("\"") + PlatformDataPath + TEXT("\"")
2043 Объявляет — FString Parms;
2044 Вызывает Parms.Appendf(TEXT("--port %d --data-dir %s"), OverrideDesiredPort, *PlatformDataPath)
2048 Если (!ExtraArgs.IsEmpty())
2050   Вызывает Parms.AppendChar(TEXT(' '))
2051   Вызывает Parms.Append(ExtraArgs)
2054 Если (!Plugins.IsEmpty())
2056   Вызывает Parms.AppendChar(TEXT(' '))
2057   Вызывает Parms.Appendf(TEXT("--plugins-config \"%s\""), *GetServicePluginsConfigPath())
2061 Объявляет — FString LogCommandLineOverrideValue;
2062 Если (FParse::Value(FCommandLine::Get(), TEXT("ZenLogPath="), LogCommandLineOverrideValue))
2064   Если (!LogCommandLineOverrideValue.IsEmpty())
2066     Вызывает Parms.Appendf(TEXT(" --abslog \"%s\""), *FPaths::ConvertRelativePathToFull(LogCommandLineOverrideValue))
2071 Объявляет — FString CfgCommandLineOverrideValue;
2072 Если (FParse::Value(FCommandLine::Get(), TEXT("ZenCfgPath="), CfgCommandLineOverrideValue))
2074   Если (!CfgCommandLineOverrideValue.IsEmpty())
2076     Вызывает Parms.Appendf(TEXT(" --config \"%s\""), *FPaths::ConvertRelativePathToFull(CfgCommandLineOverrideValue))
2081 Если (!bSendUnattendedBugReports)
2083   Вызывает Parms.Append(TEXT(" --no-sentry"))
2086 Выбор ветви — switch (RemoteNetworkService)
2088   Ветка ERemoteNetworkService::None
2089     Вызывает Parms.Append(TEXT(" --http-forceloopback"))
2090     Выходит из ближайшего цикла или switch — break;
2091   Ветка ERemoteNetworkService::Unsecured
2092     Выходит из ближайшего цикла или switch — break;
2093   Ветка ERemoteNetworkService::GeneratedStaticKey
2094     Если (!SecurityConfigPath.IsEmpty())
2096       Вызывает Parms.Appendf(TEXT(" --security-config-path \"%s\""), *SecurityConfigPath)
2098     Выходит из ближайшего цикла или switch — break;
2099   Ветка default
2100     Вызывает checkf(false, TEXT("Unrecognized remote network service type: %d"), static_cast<int>(RemoteNetworkService))
2101     Выходит из ближайшего цикла или switch — break;
2104 Возвращает Parms
```

<a id="sym-995224"></a>

## UE::Zen::Private::IsLocalAutoLaunched

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2108 · function

```
bool UE::Zen::Private::IsLocalAutoLaunched(FStringView InstanceURL)
```

AST · строки 2108–2116

```
2110 Если (!InstanceURL.IsEmpty() && !InstanceURL.Equals(TEXT("<DefaultInstance>")))
2112   Объявляет — FString TempURL(InstanceURL);
2113   Возвращает IsLocalHost(TempURL)
2115 Возвращает true
```

<a id="sym-995225"></a>

## UE::Zen::Private::GetLocalDataCachePathOverride

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2119 · function

```
bool UE::Zen::Private::GetLocalDataCachePathOverride(FString & OutDataPath)
```

AST · строки 2119–2130

```
2121 Объявляет — const TCHAR* AutoLaunchConfigSection = TEXT("Zen.AutoLaunch");
2122 Объявляет — FString DataPath;
2123 Вызывает DetermineLocalDataCachePath(AutoLaunchConfigSection, DataPath)
2124 Если (DataPath.IsEmpty())
2126   Возвращает false
2128 Записывает в OutDataPath значение DataPath
2129 Возвращает true
```

<a id="sym-995226"></a>

## UE::Zen::TryGetLocalServiceRunContext

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2133 · function

```
bool UE::Zen::TryGetLocalServiceRunContext(FZenLocalServiceRunContext & OutContext)
```

AST · строки 2133–2136

```
2135 Возвращает OutContext.ReadFromJsonFile(*GetServiceRunContextPath())
```

<a id="sym-995227"></a>

## UE::Zen::FZenLocalServiceRunContext::ReadFromJson

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2139 · function

```
bool UE::Zen::FZenLocalServiceRunContext::ReadFromJson(FJsonObject & JsonObject)
```

AST · строки 2139–2151

```
2141 Записывает в Executable значение JsonObject.GetFieldUntyped(TEXT("Executable"))->AsString()
2142 Записывает в CommandlineArguments значение JsonObject.GetFieldUntyped(TEXT("CommandlineArguments"))->AsString()
2143 Записывает в WorkingDirectory значение JsonObject.GetFieldUntyped(TEXT("WorkingDirectory"))->AsString()
2144 Записывает в DataPath значение JsonObject.GetFieldUntyped(TEXT("DataPath"))->AsString()
2145 Записывает в bShowConsole значение JsonObject.GetFieldUntyped(TEXT("ShowConsole"))->AsBool()
2146 Если (!JsonObject.TryGetBoolField(UE::FSharedString(TEXT("LimitProcessLifetime")), bLimitProcessLifetime))
2148   Записывает в bLimitProcessLifetime значение false
2150 Возвращает true
```

<a id="sym-995228"></a>

## UE::Zen::FZenLocalServiceRunContext::WriteToJson

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2154 · function

```
void UE::Zen::FZenLocalServiceRunContext::WriteToJson(TJsonWriter<TCHAR,TPrettyJsonPrintPolicy<TCHAR>> & Writer) const
```

AST · строки 2154–2162

```
2156 Вызывает Writer.WriteValue(TEXT("Executable"), Executable)
2157 Вызывает Writer.WriteValue(TEXT("CommandlineArguments"), CommandlineArguments)
2158 Вызывает Writer.WriteValue(TEXT("WorkingDirectory"), WorkingDirectory)
2159 Вызывает Writer.WriteValue(TEXT("DataPath"), DataPath)
2160 Вызывает Writer.WriteValue(TEXT("ShowConsole"), bShowConsole)
2161 Вызывает Writer.WriteValue(TEXT("LimitProcessLifetime"), bLimitProcessLifetime)
```

<a id="sym-995229"></a>

## UE::Zen::FZenLocalServiceRunContext::ReadFromJsonFile

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2165 · function

```
bool UE::Zen::FZenLocalServiceRunContext::ReadFromJsonFile(const TCHAR * Filename)
```

AST · строки 2165–2181

```
2167 Объявляет — FString JsonText;
2168 Если (!FFileHelper::LoadFileToString(JsonText, Filename))
2170   Возвращает false
2173 Объявляет — TSharedPtr<FJsonObject> JsonObject;
2174 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonText);
2175 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
2177   Возвращает false
2180 Возвращает ReadFromJson(*JsonObject)
```

<a id="sym-995230"></a>

## UE::Zen::FZenLocalServiceRunContext::WriteToJsonFile

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2184 · function

```
bool UE::Zen::FZenLocalServiceRunContext::WriteToJsonFile(const TCHAR * Filename) const
```

AST · строки 2184–2199

```
2186 Объявляет — FString JsonTcharText;
2187 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonTcharText);
2188 Вызывает Writer->WriteObjectStart()
2189 Вызывает WriteToJson(*Writer)
2190 Вызывает Writer->WriteObjectEnd()
2191 Вызывает Writer->Close()
2193 Если (!FFileHelper::SaveStringToFile(JsonTcharText, Filename))
2195   Возвращает false
2198 Возвращает true
```

<a id="sym-995231"></a>

## UE::Zen::IsLocalServiceRunning

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2202 · function

```
bool UE::Zen::IsLocalServiceRunning(const TCHAR * DataPath,uint16 * OutEffectivePort)
```

AST · строки 2202–2215

```
2204 Объявляет — const FString LockFilePath = FPaths::Combine(DataPath, TEXT(".lock"));
2205 Объявляет — ZenLockFileData LockFileState;
2206 Если (IsZenProcessUsingDataDir(*LockFilePath, &LockFileState))
2208   Если (OutEffectivePort != nullptr && LockFileState.IsValid && LockFileState.IsReady)
2210     Записывает в *OutEffectivePort значение LockFileState.EffectivePort
2212   Возвращает true
2214 Возвращает false
```

<a id="sym-995232"></a>

## UE::Zen::StartLocalService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2218 · function

```
FProcHandle UE::Zen::StartLocalService(const FZenLocalServiceRunContext & Context,FStringView TransientArgs)
```

AST с фрагментами · строки 2218–2324

```
2220 Объявляет — FString Parms = Context.GetCommandlineArguments();
2221 Если (Context.GetLimitProcessLifetime())
2223   Вызывает Parms.Appendf(TEXT(" --owner-pid %d"), FPlatformProcess::GetCurrentProcessId())
2226 Если (!TransientArgs.IsEmpty())
2228   Вызывает Parms.Appendf(TEXT(" %.*s"), TransientArgs.Len(), TransientArgs.GetData())
2231 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Launching executable '%ls', working dir '%ls', data dir '%ls', args '%ls'", *Context.GetExecutable(), *Context.GetWorkingDirectory(), *Context.GetDataPath(), *Parms)
2233 Объявляет — FProcHandle Proc;
2234 Ветка препроцессора — #if PLATFORM_WINDOWS
2235   Объявляет — FString PlatformExecutable = Context.GetExecutable();
2236   Вызывает FPaths::MakePlatformFilename(PlatformExecutable)
2237   Объявляет — FString PlatformWorkingDirectory = Context.GetWorkingDirectory();
2238   Вызывает FPaths::MakePlatformFilename(PlatformWorkingDirectory)
2242   Объявляет — STARTUPINFO StartupInfo = { sizeof(STARTUPINFO), NULL, NULL, NULL, (::DWORD)CW_USEDEFAULT, (::DWORD)CW_USEDEFAULT, (::DWORD)CW_USEDEFAULT, (::DWORD)CW_USEDEFAULT, (::DWORD)0, (::DWORD)0, (::DWORD)0, (::DWORD)STARTF_USESHOWWINDOW, (::WORD)(Context.GetShowConsole() ? SW_SHOWMINNOACTIVE : SW_HIDE), 0, NULL, HANDLE(nullptr), HANDLE(nullptr), HANDLE(nullptr) };
2258   Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" %s"), *PlatformExecutable, *Parms);
2259   Объявляет — ::DWORD CreationFlagsArray[] = { NORMAL_PRIORITY_CLASS | DETACHED_PROCESS | CREATE_BREAKAWAY_FROM_JOB, // Try with the breakaway flag first NORMAL_PRIORITY_CLASS | DETACHED_PROCESS // If that fails (access denied), try without the breakaway flag next };
2264   Перебор — for (::DWORD CreationFlags : CreationFlagsArray)
2266     Объявляет — PROCESS_INFORMATION ProcInfo;
2267     Если (CreateProcess(NULL, CommandLine.GetCharArray().GetData(), nullptr, nullptr, false, CreationFlags, nullptr, PlatformWorkingDirectory.GetCharArray().GetData(), &StartupInfo, &ProcInfo))
2269       Вызывает ::CloseHandle(ProcInfo.hThread)
2270       Записывает в Proc значение FProcHandle(ProcInfo.hProcess)
2271       Выходит из ближайшего цикла или switch — break;
2275   Если (!Proc.IsValid())
2277     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed launching %ls status: %d.", *CommandLine, GetLastError())
2280   Ветка препроцессора — #else
2282     Объявляет — bool bLaunchDetached = true;
2283     Объявляет — bool bLaunchHidden = true;
2284     Объявляет — bool bLaunchReallyHidden = !Context.GetShowConsole();
2285     Объявляет — uint32* OutProcessID = nullptr;
2286     Объявляет — int32 PriorityModifier = 0;
2287     Объявляет — void* PipeWriteChild = nullptr;
2288     Объявляет — void* PipeReadChild = nullptr;
2289     Ветка препроцессора — #if PLATFORM_MAC
2290       Объявляет — int devnullfd = open("/dev/null", O_WRONLY);
2291       Объявляет — void* NullPipe = [[NSFileHandle alloc] initWithFileDescriptor: devnullfd]; PipeWriteChild = NullPipe;
2293       Операция — ON_SCOPE_EXIT { close([(NSFileHandle*)NullPipe fileDescriptor]); [(NSFileHandle*)NullPipe release]; close(devnullfd); }
2299       Ветка препроцессора — #elif PLATFORM_UNIX
2300         Объявляет — int devnullfd = open("/dev/null", O_WRONLY);
2301         Объявляет — void* NullPipe = new FPipeHandle(devnullfd, devnullfd);
2302         Записывает в PipeWriteChild значение NullPipe
2303         Операция — ON_SCOPE_EXIT { FPipeHandle * PipeHandle = reinterpret_cast< FPipeHandle* >(NullPipe)
2306         Операция — delete PipeHandle
2307         Вызывает close(devnullfd)
2308         Фрагмент с неоднозначным синтаксисом — }
2308         Операция — ;
2310     Записывает в Proc значение FPlatformProcess::CreateProc( *Context.GetExecutable(), *Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, *Context.GetWorkingDirectory(), PipeWriteChild, PipeReadChild)
2323 Возвращает Proc
```

<a id="sym-995233"></a>

## UE::Zen::StartLocalService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2327 · function

```
bool UE::Zen::StartLocalService(const FZenLocalServiceRunContext & Context)
```

AST с фрагментами · строки 2327–2430

```
2329 Объявляет — FString TransientParms;
2330 Объявляет — FString StartupEventName = ZenSharedEvent::GetStartupEventName();
2331 Объявляет — ZenSharedEvent StartupEvent(StartupEventName);
2332 Если (!StartupEvent.Create())
2334   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to create startup event when launcing executable '%ls'", *Context.GetExecutable())
2335   Возвращает false
2337 Вызывает TransientParms.Appendf(TEXT(" --child-id %s"), *StartupEventName)
2338 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_UNIX
2339   Вызывает TransientParms.Append(TEXT(" --detach"))
2342 Объявляет — FProcHandle Proc = StartLocalService(Context, TransientParms);
2343 Если (Proc.IsValid())
2345   Объявляет — bool ZenServerIsReady = false;
2346   Объявляет — FScopedSlowTask WaitForZenReadySlowTask(0, NSLOCTEXT("Zen", "Zen_WaitingForReady", "Waiting for ZenServer to be ready"));
2347   Объявляет — uint64 ZenWaitStartTime = FPlatformTime::Cycles64();
2349   Объявляет — enum class EWaitDurationPhase { Short, Medium, Long } DurationPhase = EWaitDurationPhase::Short;
2356   Цикл с условием — while (FPlatformProcess::IsProcRunning(Proc))
2358     Если (StartupEvent.Wait(5000))
2360       Записывает в ZenServerIsReady значение true
2361       Выходит из ближайшего цикла или switch — break;
2364     Объявляет — double ZenWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenWaitStartTime);
2365     Если (ZenWaitDuration >= 10.0)
2367       Если (DurationPhase == EWaitDurationPhase::Short)
2369         Если (!FPlatformProcess::IsProcRunning(Proc))
2371           Ветка препроцессора — #if !IS_PROGRAM
2372             Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
2374               Объявляет — FText ZenLaunchFailurePromptTitle = NSLOCTEXT("Zen", "Zen_LaunchFailurePromptTitle", "Failed to launch");
2376               Объявляет — FFormatNamedArguments FormatArguments;
2377               Объявляет — FString LogFilePath = FPaths::Combine(Context.GetDataPath(), TEXT("logs"), TEXT("zenserver.log"));
2378               Вызывает FPaths::MakePlatformFilename(LogFilePath)
2379               Вызывает FormatArguments.Add(TEXT("LogFilePath"), FText::FromString(LogFilePath))
2380               Объявляет — FText ZenLaunchFailurePromptText = FText::Format(NSLOCTEXT("Zen", "Zen_LaunchFailurePromptText", "Unreal Zen Storage Server failed to launch. Please check the ZenServer log file for details:\n{LogFilePath}"), FormatArguments);
2381               Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenLaunchFailurePromptText.ToString(), *ZenLaunchFailurePromptTitle.ToString())
2382               Выходит из ближайшего цикла или switch — break;
2384             Фрагмент с неоднозначным синтаксисом — else
2388           Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server did not launch in the expected duration")
2389           Выходит из ближайшего цикла или switch — break;
2395         Вызывает WaitForZenReadySlowTask.MakeDialog(true, false)
2396         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Waiting for ZenServer to be ready...")
2397         Записывает в DurationPhase значение EWaitDurationPhase::Medium
2399       Ветка препроцессора — #if !IS_PROGRAM
2400         Объявляет — else if (!(FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript) && ZenWaitDuration > 20.0 && (DurationPhase == EWaitDurationPhase::Medium))
2402         Объявляет — FText ZenLongWaitPromptTitle = NSLOCTEXT("Zen", "Zen_LongWaitPromptTitle", "Wait for ZenServer?");
2403         Объявляет — FText ZenLongWaitPromptText = NSLOCTEXT("Zen", "Zen_LongWaitPromptText", "Unreal Zen Storage Server is taking a long time to launch. It may be performing maintenance. Keep waiting?");
2404         Если (FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *ZenLongWaitPromptText.ToString(), *ZenLongWaitPromptTitle.ToString()) == EAppReturnType::No)
2406           Выходит из ближайшего цикла или switch — break;
2408         Записывает в DurationPhase значение EWaitDurationPhase::Long
2411       Если (WaitForZenReadySlowTask.ShouldCancel())
2413         Выходит из ближайшего цикла или switch — break;
2418   Если (!ZenServerIsReady)
2420     Если (FPlatformProcess::IsProcRunning(Proc))
2422       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Terminating unresponsive process for executable '%ls'", *Context.GetExecutable())
2423       Вызывает FPlatformProcess::TerminateProc(Proc, true)
2426   Вызывает FPlatformProcess::CloseProc(Proc)
2427   Возвращает ZenServerIsReady
2429 Возвращает false
```

<a id="sym-995234"></a>

## UE::Zen::StopLocalService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2433 · function

```
bool UE::Zen::StopLocalService(const TCHAR * DataPath,double MaximumWaitDurationSeconds)
```

AST · строки 2433–2442

```
2435 Объявляет — const FString LockFilePath = FPaths::Combine(DataPath, TEXT(".lock"));
2436 Объявляет — ZenLockFileData LockFileState;
2437 Если (ZenLockFileData::IsLockFileLocked(*LockFilePath, true))
2439   Возвращает ShutDownZenServerProcessLockingDataDir(DataPath, MaximumWaitDurationSeconds)
2441 Возвращает true
```

<a id="sym-995235"></a>

## UE::Zen::GetLocalServiceInstallPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2445 · function

```
FString UE::Zen::GetLocalServiceInstallPath()
```

AST · строки 2445–2455

```
2447 Если (FZenServiceLink Link = FZenServiceLink::Read(GetServiceLinkPath()); Link)
2449   Возвращает Link.ServicePath
2451 Иначе
2453   Возвращает GetServiceCopyInstallPath()
```

<a id="sym-995236"></a>

## UE::Zen::GetLocalInstallUtilityPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2458 · function

```
FString UE::Zen::GetLocalInstallUtilityPath()
```

AST · строки 2458–2468

```
2460 Если (FZenServiceLink Link = FZenServiceLink::Read(GetServiceLinkPath()); Link)
2462   Возвращает Link.UtilityPath
2464 Иначе
2466   Возвращает GetUtilityCopyInstallPath()
```

<a id="sym-995237"></a>

## UE::Zen::GetLocalServiceInstallVersion

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2471 · function

```
FString UE::Zen::GetLocalServiceInstallVersion(bool bDetailed)
```

AST · строки 2471–2494

```
2473 Объявляет — IFileManager& FileManager = IFileManager::Get();
2474 Если (FZenServiceLink Link = FZenServiceLink::Read(GetServiceLinkPath()); Link)
2476   Если (!FileManager.FileExists(*Link.ServicePath))
2478     Возвращает FZenVersion().ToString(bDetailed)
2480   Возвращает Link.Version.ToString(bDetailed)
2482 Иначе
2484   Объявляет — const FString ServicePath = GetServiceCopyInstallPath();
2486   Если (!FileManager.FileExists(*ServicePath))
2488     Возвращает FZenVersion().ToString(bDetailed)
2491   Объявляет — FZenVersion InstallVersion = GetZenVersion(GetUtilityCopyInstallPath(), ServicePath, GetInstallVersionCachePath());
2492   Возвращает InstallVersion.ToString(bDetailed)
```

<a id="sym-995238"></a>

## UE::Zen::GetDefaultServiceInstance

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2498 · function

```
FZenServiceInstance & UE::Zen::GetDefaultServiceInstance()
```

Границы Ctags · строки 2498–2503

```
2500 Объявляет — static FZenServiceInstance DefaultServiceInstance;
2501 Записывает в GIsDefaultServicePresent значение true
2502 Возвращает DefaultServiceInstance
```

<a id="sym-995239"></a>

## UE::Zen::IsDefaultServicePresent

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2505 · function

```
bool UE::Zen::IsDefaultServicePresent()
```

AST · строки 2505–2508

```
2507 Возвращает GIsDefaultServicePresent
```

<a id="sym-995240"></a>

## UE::Zen::FScopeZenService::FScopeZenService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2510 · function

```
UE::Zen::FScopeZenService::FScopeZenService()
```

AST · строки 2510–2513

```
2511 Инициализирует — : FScopeZenService(FStringView())
2512 Пустое тело функции.
```

<a id="sym-995241"></a>

## UE::Zen::FScopeZenService::FScopeZenService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2515 · function

```
UE::Zen::FScopeZenService::FScopeZenService(FStringView InstanceURL)
```

AST · строки 2515–2526

```
2517 Если (!InstanceURL.IsEmpty() && !InstanceURL.Equals(TEXT("<DefaultInstance>")))
2519   Записывает в UniqueNonDefaultInstance значение MakeUnique<FZenServiceInstance>(InstanceURL)
2520   Записывает в ServiceInstance значение UniqueNonDefaultInstance.Get()
2522 Иначе
2524   Записывает в ServiceInstance значение &GetDefaultServiceInstance()
```

<a id="sym-995242"></a>

## UE::Zen::FScopeZenService::FScopeZenService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2528 · function

```
UE::Zen::FScopeZenService::FScopeZenService(FServiceSettings && InSettings)
```

AST · строки 2528–2532

```
2530 Записывает в UniqueNonDefaultInstance значение MakeUnique<FZenServiceInstance>(MoveTemp(InSettings))
2531 Записывает в ServiceInstance значение UniqueNonDefaultInstance.Get()
```

<a id="sym-995243"></a>

## UE::Zen::FScopeZenService::~FScopeZenService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2534 · function

```
UE::Zen::FScopeZenService::~FScopeZenService()
```

AST · строки 2534–2535

```
2535 Пустое тело функции.
```

<a id="sym-995244"></a>

## UE::Zen::FZenServiceInstance::FZenServiceInstance

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2537 · function

```
UE::Zen::FZenServiceInstance::FZenServiceInstance()
```

AST · строки 2537–2540

```
2538 Инициализирует — : FZenServiceInstance(FStringView())
2539 Пустое тело функции.
```

<a id="sym-995245"></a>

## UE::Zen::FZenServiceInstance::FZenServiceInstance

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2542 · function

```
UE::Zen::FZenServiceInstance::FZenServiceInstance(FStringView InstanceURL)
```

AST · строки 2542–2559

```
2544 Если (InstanceURL.IsEmpty())
2546   Вызывает Settings.ReadFromConfig()
2547   Если (Settings.IsAutoLaunch())
2550     Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("UE-ZenSubprocessDataPath"), *Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>().DataPath)
2553 Иначе
2555   Вызывает Settings.ReadFromURL(InstanceURL)
2558 Вызывает Initialize()
```

<a id="sym-995246"></a>

## UE::Zen::FZenServiceInstance::FZenServiceInstance

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2561 · function

```
UE::Zen::FZenServiceInstance::FZenServiceInstance(FServiceSettings && InSettings)
```

AST · строки 2561–2565

```
2562 Инициализирует — : Settings(MoveTemp(InSettings))
2564 Вызывает Initialize()
```

<a id="sym-995247"></a>

## UE::Zen::FZenServiceInstance::~FZenServiceInstance

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2567 · function

```
UE::Zen::FZenServiceInstance::~FZenServiceInstance()
```

AST · строки 2567–2569

```
2568 Пустое тело функции.
```

<a id="sym-995248"></a>

## UE::Zen::FZenServiceInstance::GetPath

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2571 · function

```
const FString UE::Zen::FZenServiceInstance::GetPath() const
```

AST · строки 2571–2578

```
2573 Если (Settings.IsAutoLaunch())
2575   Возвращает Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>().DataPath
2577 Возвращает GetEndpoint().GetURL()
```

<a id="sym-995249"></a>

## UE::Zen::FZenServiceInstance::IsServiceRunning

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2581 · function

```
bool UE::Zen::FZenServiceInstance::IsServiceRunning()
```

AST · строки 2581–2584

```
2583 Возвращает !Settings.IsAutoLaunch() || bHasLaunchedLocal || bHasLaunchedSystemService
```

<a id="sym-995250"></a>

## UE::Zen::FZenServiceInstance::IsServiceReady

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2587 · function

```
bool UE::Zen::FZenServiceInstance::IsServiceReady()
```

Возвращает результат PingService с аргументами 2, /*Silent*/ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2587–2590

```
2589 Возвращает PingService(2, /*Silent*/ false)
```

<a id="sym-995251"></a>

## UE::Zen::FZenServiceInstance::PingService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2593 · function

```
bool UE::Zen::FZenServiceInstance::PingService(uint32_t AttemptCount,bool Silent)
```

AST · строки 2593–2636

```
2597 Объявляет — const uint32 DefaultPingOperationTimeoutMS = 600000;
2598 Объявляет — uint32 Attempt = 0;
2599 Цикл с условием — while (IsServiceRunning())
2601   Операция — Attempt++
2603   Объявляет — Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultPingOperationTimeoutMS);
2604   Объявляет — Zen::FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("health/ready"), nullptr, Zen::EContentType::Text);
2606   Если (Result == Zen::FZenHttpRequest::Result::Success && Zen::IsSuccessCode(Request.GetResponseCode()))
2608     Если (!Silent)
2610       Вызывает UE_LOGFMT(LogZenServiceInstance, Display, "Unreal Zen Storage Server HTTP service at {Domain} status: {Response}.", Endpoint.GetURL(), Request.GetResponseAsString())
2612     Возвращает true
2615   Если (IsServiceRunningLocally())
2617     Если (Attempt == AttemptCount)
2619       Если (!Silent)
2621         Вызывает UE_LOGFMT(LogZenServiceInstance, Display, "Unable to reach Local Unreal Zen Storage Server HTTP service at {Domain}: {Result}", Endpoint.GetURL(), Request.GetDetailedResultString(Endpoint.GetURL()))
2623       Выходит из ближайшего цикла или switch — break;
2626   Иначе
2628     Если (!Silent)
2630       Вызывает UE_LOGFMT(LogZenServiceInstance, Display, "Unable to reach Unreal Zen Storage Server HTTP service at {Domain}: {Result}", Endpoint.GetURL(), Request.GetDetailedResultString(Endpoint.GetURL()))
2632     Выходит из ближайшего цикла или switch — break;
2635 Возвращает false
```

<a id="sym-995252"></a>

## UE::Zen::FZenServiceInstance::TryRecovery

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2639 · function

```
bool UE::Zen::FZenServiceInstance::TryRecovery(ERecoveryMode RecoveryMode)
```

AST · строки 2639–2762

```
2641 Если (!bHasLaunchedLocal)
2643   Возвращает false
2646 Если (PingService(1, /*Silent*/ true))
2648   Вызывает UE_LOGF(LogZenServiceInstance, Verbose, "Local ZenServer status: Healthy. Skipping recovery")
2649   Возвращает true
2652 Объявляет — const FString ExecutablePath = GetLocalServiceInstallPath();
2653 Объявляет — const FString ExecutionContextFilePath = GetServiceRunContextPath();
2655 Объявляет — static std::atomic<int64> LastRecoveryTicks;
2656 Объявляет — static bool bLastRecoveryResult = false;
2657 Объявляет — const FTimespan MaximumWaitForHealth = FTimespan::FromSeconds(30);
2658 Объявляет — const FTimespan MinimumDurationSinceLastRecovery = FTimespan::FromMinutes(2);
2660 Объявляет — FTimespan TimespanSinceLastRecovery = FDateTime::UtcNow() - FDateTime(LastRecoveryTicks.load(std::memory_order_relaxed));
2662 Если (RecoveryMode == ERecoveryMode::Hard || (TimespanSinceLastRecovery > MinimumDurationSinceLastRecovery))
2664   Объявляет — const uint32_t MaxAttempts = RecoveryMode == ERecoveryMode::Hard ? 3 : 1;
2665   Объявляет — uint32_t Attempts = 0;
2666   Цикл — for(;;)
2668     Операция — Attempts++
2669     Объявляет — FSystemWideCriticalSection RecoveryCriticalSection(TEXT("ZenServerLaunch"), MaximumWaitForHealth);
2670     Если (!RecoveryCriticalSection.IsValid())
2673       Если (PingService(1, /*Silent*/ true))
2675         Возвращает true
2677       Если (Attempts == MaxAttempts)
2679         Вызывает UE_LOGF(LogZenServiceInstance, Verbose, "Waiting for other process to complete recovery failed, abandonding recovery attempt")
2680         Возвращает false
2682       Иначе
2684         Вызывает UE_LOGF(LogZenServiceInstance, Verbose, "Waiting for other process to complete recovery failed, retrying...")
2685         Переходит к следующей итерации — continue;
2690     Записывает в bLastRecoveryResult значение PingService(1, /*Silent*/ false)
2691     Если (!bLastRecoveryResult)
2693       Объявляет — const uint64_t RecoveryStartTime = FPlatformTime::Cycles64();
2696       Записывает в TimespanSinceLastRecovery значение FDateTime::UtcNow() - FDateTime(LastRecoveryTicks.load(std::memory_order_relaxed))
2697       Если (RecoveryMode == ERecoveryMode::Hard || (TimespanSinceLastRecovery > MinimumDurationSinceLastRecovery))
2699         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Local ZenServer is unreachable, initiating recovery...")
2701         Объявляет — uint16 Port = GetEndpoint().GetPort();
2703         Объявляет — bool bShutdownExistingInstance = true;
2705         Объявляет — const ZenServerState ServerState(/* ReadOnly */true);
2706         Объявляет — const ZenServerState::ZenServerEntry* Entry = ServerState.LookupByEffectiveListenPort(Port);
2707         Если (Entry)
2709           Если (Entry->Pid.load(std::memory_order_relaxed) != AutoLaunchedPid)
2712             Записывает в bShutdownExistingInstance значение false
2716         Если (bShutdownExistingInstance && !ShutdownZenServerProcess((int)AutoLaunchedPid))
2718           Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Local ZenServer recovery failed to shut down running instance with pid %d", AutoLaunchedPid)
2719           Возвращает false
2722         Вызывает AutoLaunch(Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>(), ExecutablePath, ExecutionContextFilePath, Endpoint)
2723         Записывает в Port значение GetEndpoint().GetPort()
2725         Объявляет — FDateTime StartedWaitingForHealth = FDateTime::UtcNow();
2726         Записывает в bLastRecoveryResult значение PingService(1, /*Silent*/ true)
2727         Цикл с условием — while (!bLastRecoveryResult)
2729           Объявляет — FTimespan WaitForHealth = FDateTime::UtcNow() - StartedWaitingForHealth;
2730           Если (WaitForHealth > MaximumWaitForHealth)
2732             Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Local ZenServer recovery timed out waiting for service to become healthy")
2733             Выходит из ближайшего цикла или switch — break;
2736           Вызывает FPlatformProcess::Sleep(0.5f)
2737           Если (!IsZenProcessUsingEffectivePort(Port))
2739             Вызывает AutoLaunch(Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>(), ExecutablePath, ExecutionContextFilePath, Endpoint)
2741           Записывает в bLastRecoveryResult значение PingService(1, /*Silent*/ false)
2744         Объявляет — double ZenRecoveryDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - RecoveryStartTime);
2745         Если (bLastRecoveryResult)
2747           Вызывает UE_LOGF(LogZenServiceInstance, Display, "Local ZenServer at %ls post recovery finished in %.3lf seconds, status: Healthy", *Endpoint.GetURL(), ZenRecoveryDuration)
2748           Вызывает LastRecoveryTicks.store(0, std::memory_order_relaxed)
2750         Иначе
2752           Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Local ZenServer at %ls post recovery finished in %.3lf seconds, status: NOT healthy", *Endpoint.GetURL(), ZenRecoveryDuration)
2753           Вызывает LastRecoveryTicks.store(FDateTime::UtcNow().GetTicks(), std::memory_order_relaxed)
2757     Выходит из ближайшего цикла или switch — break;
2761 Возвращает bLastRecoveryResult
```

<a id="sym-995253"></a>

## UE::Zen::FZenServiceInstance::AddSponsorProcessIDs

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2765 · function

```
bool UE::Zen::FZenServiceInstance::AddSponsorProcessIDs(TArrayView<uint32> SponsorProcessIDs)
```

AST · строки 2765–2783

```
2767 Объявляет — uint16 Port = GetEndpoint().GetPort();
2768 Объявляет — ZenServerState State(/*bReadOnly*/ false);
2769 Объявляет — ZenServerState::ZenServerEntry* Entry = State.LookupByEffectiveListenPort(Port);
2770 Если (Entry)
2772   Объявляет — bool bAllAdded = true;
2773   Перебор — for (uint32 SponsorProcessID : SponsorProcessIDs)
2775     Если (!Entry->AddSponsorProcess(SponsorProcessID))
2777       Записывает в bAllAdded значение false
2780   Возвращает bAllAdded
2782 Возвращает false
```

<a id="sym-995254"></a>

## UE::Zen::FZenServiceInstance::GetAutoLaunchedPort

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2786 · function

```
uint16 UE::Zen::FZenServiceInstance::GetAutoLaunchedPort()
```

AST · строки 2786–2789

```
2788 Возвращает AutoLaunchedPort
```

<a id="sym-995255"></a>

## UE::Zen::UninstallSystemService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2791 · prototype

```
bool UE::Zen::UninstallSystemService(FString UtilityPath)
```

[Разбор связанной реализации](symbols-0996.md#sym-995281)

<a id="sym-995256"></a>

## UE::Zen::PromptUserOfFailedSystemServiceUninstall

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2792 · prototype

```
void UE::Zen::PromptUserOfFailedSystemServiceUninstall()
```

[Разбор связанной реализации](symbols-0996.md#sym-995266)

<a id="sym-995257"></a>

## UE::Zen::IsDefaultInstanceSystemService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2794 · function

```
bool UE::Zen::IsDefaultInstanceSystemService()
```

AST · строки 2794–2802

```
2796 Вызывает check(GConfig && GConfig->IsReadyForUse())
2797 Объявляет — const TCHAR* ConfigSection = TEXT("Zen");
2798 Объявляет — bool bSystemService = false;
2799 Вызывает GConfig->GetBool(ConfigSection, TEXT("SystemService"), bSystemService, GEngineIni)
2801 Возвращает bSystemService
```

<a id="sym-995258"></a>

## UE::Zen::IsDefaultInstanceAutoLaunch

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2804 · function

```
bool UE::Zen::IsDefaultInstanceAutoLaunch()
```

AST · строки 2804–2812

```
2806 Вызывает check(GConfig && GConfig->IsReadyForUse())
2807 Объявляет — const TCHAR* ConfigSection = TEXT("Zen");
2808 Объявляет — bool bAutoLaunch = false;
2809 Вызывает GConfig->GetBool(ConfigSection, TEXT("AutoLaunch"), bAutoLaunch, GEngineIni)
2811 Возвращает bAutoLaunch
```

<a id="sym-995259"></a>

## UE::Zen::FZenServiceInstance::Initialize

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2815 · function

```
void UE::Zen::FZenServiceInstance::Initialize()
```

AST · строки 2815–2930

```
2817 Если (Settings.IsSystemService())
2819   Если (ConditionalUpdateSystemServiceInstall(Settings.SystemServiceSettings))
2821     Завершает вызов без значения
2824   Записывает в Settings.bSystemService значение false
2830 Объявляет — IFileManager& FileManager = IFileManager::Get();
2831 Вызывает FileManager.MakeDirectory(FPlatformProcess::ApplicationSettingsDir())
2833 Объявляет — static bool bFirstTime = true;
2834 Если (bFirstTime)
2836   Если (!IsDefaultInstanceSystemService() && IsDefaultInstanceAutoLaunch())
2838     Объявляет — FSystemWideCriticalSection InstallCriticalSection(TEXT("ZenServerInstall"), FTimespan::FromSeconds(FApp::IsUnattended() ? 30.0 : 10.0));
2839     Если (!InstallCriticalSection.IsValid())
2841       Вызывает PromptUserOfFailedSystemServiceUninstall()
2844     Если (!UninstallSystemService(GetInTreeUtilityPath()))
2846       Вызывает PromptUserOfFailedSystemServiceUninstall()
2849   Записывает в bFirstTime значение false
2852 Если (Settings.IsAutoLaunch())
2854   Объявляет — uint64 ZenAutoLaunchStartTime = FPlatformTime::Cycles64();
2855   Объявляет — const FServiceAutoLaunchSettings& AutoLaunchSettings = Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>();
2856   Объявляет — bool ServiceIsInstalled = ConditionalUpdateLocalInstall(AutoLaunchSettings.InstallMode);
2857   Если (ServiceIsInstalled)
2859     Объявляет — const FString ExecutablePath = GetLocalServiceInstallPath();
2860     Объявляет — const FString ExecutionContextFilePath = GetServiceRunContextPath();
2862     Объявляет — int LaunchAttempts = 0;
2863     Объявляет — const FTimespan MaximumWaitForHealth = FTimespan::FromSeconds(30);
2865     Объявляет — FDateTime StartedWaitingForHealth = FDateTime::UtcNow();
2866     Цикл с условием — while (true)
2869       Объявляет — FSystemWideCriticalSection RecoveryCriticalSection(TEXT("ZenServerLaunch"), FTimespan::FromSeconds(FApp::IsUnattended() ? 15.0 : 5.0));
2870       Если (!RecoveryCriticalSection.IsValid())
2872         Объявляет — FTimespan WaitForRecovery = FDateTime::UtcNow() - StartedWaitingForHealth;
2873         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Local ZenServer AutoLaunch initialization still waiting for other process to complete startup/recovery, waited %.3lf seconds", WaitForRecovery.GetTotalSeconds())
2875       Иначе
2877         Объявляет — bool bSecurityConfigChanged = ConditionalUpdateSecurityConfig(AutoLaunchSettings.RemoteNetworkService, GetLocalInstallPath());
2878         Если (bSecurityConfigChanged)
2880           Вызывает ShutDownZenServerProcessLockingDataDir(AutoLaunchSettings.DataPath)
2883         Объявляет — uint16 Port = GetEndpoint().GetPort();
2885         Записывает в bHasLaunchedLocal значение AutoLaunch(AutoLaunchSettings, ExecutablePath, ExecutionContextFilePath, Endpoint)
2886         Если (bHasLaunchedLocal)
2888           Объявляет — const ZenServerState State(/*ReadOnly*/true);
2889           Объявляет — const ZenServerState::ZenServerEntry* RunningEntry = State.LookupByEffectiveListenPort(Port);
2890           Если (RunningEntry != nullptr)
2892             Записывает в AutoLaunchedPid значение RunningEntry->Pid.load(std::memory_order_relaxed)
2894           Записывает в AutoLaunchedPort значение GetEndpoint().GetPort()
2895           Записывает в bIsRunningLocally значение true
2896           Если (IsServiceReady())
2898             Выходит из ближайшего цикла или switch — break;
2900           Иначе
2902             Вызывает UE_LOGF(LogZenServiceInstance, Display, "Local ZenServer AutoLaunch completed but unable to reach service at %ls", *Endpoint.GetURL())
2908       Операция — ++LaunchAttempts
2909       Объявляет — FTimespan WaitForHealth = FDateTime::UtcNow() - StartedWaitingForHealth;
2910       Если ((WaitForHealth > MaximumWaitForHealth) && (LaunchAttempts > 2))
2912         Записывает в bHasLaunchedLocal значение false
2913         Записывает в bIsRunningLocally значение false
2914         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Local ZenServer AutoLaunch initialization timed out waiting for service to become healthy, waited %.3lf seconds", WaitForHealth.GetTotalSeconds())
2915         Выходит из ближайшего цикла или switch — break;
2917       Вызывает UE_LOGF(LogZenServiceInstance, Log, "Awaiting ZenServer readiness, waited for %.3lf seconds", WaitForHealth.GetTotalSeconds())
2918       Вызывает FPlatformProcess::Sleep(0.5f)
2921   Объявляет — double ZenAutoLaunchDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenAutoLaunchStartTime);
2922   Вызывает UE_LOGF(LogZenServiceInstance, Log, "Local ZenServer AutoLaunch initialization completed in %.3lf seconds", ZenAutoLaunchDuration)
2924 Иначе
2926   Объявляет — const FServiceConnectSettings& ConnectExistingSettings = Settings.SettingsVariant.Get<FServiceConnectSettings>();
2927   Записывает в bIsRunningLocally значение IsLocalHost(ConnectExistingSettings.HostName)
2928   Записывает в Endpoint значение FZenServiceEndpoint(ConnectExistingSettings.HostName, ConnectExistingSettings.Port)
```

<a id="sym-995260"></a>

## UE::Zen::PromptUserNeedsElevatedPermissions

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2933 · function

```
void UE::Zen::PromptUserNeedsElevatedPermissions()
```

AST с фрагментами · строки 2933–2948

```
2935 Ветка препроцессора — #if !IS_PROGRAM
2936   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
2938     Объявляет — FText ZenPermissionsPromptTitle = NSLOCTEXT("Zen", "Zen_PermissionsPromptTitle", "Administrator permissions required");
2939     Объявляет — FText ZenPermissionsPromptText = NSLOCTEXT("Zen", "Zen_PermissionsPromptText", "Unable to update Unreal Zen Storage Server. Updating the installed system service requires administrator privileges.");
2940     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenPermissionsPromptText.ToString(), *ZenPermissionsPromptTitle.ToString())
2942   Фрагмент с неоднозначным синтаксисом — else
2946 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unable to update Unreal Zen Storage Server. Updating the installed system service requires administrator privileges.")
```

<a id="sym-995261"></a>

## UE::Zen::PromptUserToStopRunningServerInstanceForUpdate

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2951 · function

```
void UE::Zen::PromptUserToStopRunningServerInstanceForUpdate(const FString & ServerFilePath)
```

AST с фрагментами · строки 2951–2966

```
2953 Ветка препроцессора — #if !IS_PROGRAM
2954   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
2956     Объявляет — FText ZenUpdatePromptTitle = NSLOCTEXT("Zen", "Zen_UpdatePromptTitle", "Update required");
2957     Объявляет — FText ZenUpdatePromptText = FText::Format(NSLOCTEXT("Zen", "Zen_UpdatePromptText", "Unreal Zen Storage Server needs to be updated to a new version. Please shut down Unreal Editor and any tools that are using the ZenServer at '{0}'"), FText::FromString(ServerFilePath));
2958     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenUpdatePromptText.ToString(), *ZenUpdatePromptTitle.ToString())
2960   Фрагмент с неоднозначным синтаксисом — else
2964 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Unreal Zen Storage Server needs to be updated to a new version. Please shut down any tools that are using the ZenServer at '%ls'", *ServerFilePath)
```

<a id="sym-995262"></a>

## UE::Zen::PromptUserOfLockedDataFolder

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2969 · function

```
void UE::Zen::PromptUserOfLockedDataFolder(const FString & DataPath)
```

AST с фрагментами · строки 2969–2984

```
2971 Ветка препроцессора — #if !IS_PROGRAM
2972   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
2974     Объявляет — FText ZenLaunchFailurePromptTitle = NSLOCTEXT("Zen", "Zen_NonLocalProcessUsesDataDirPromptTitle", "Failed to launch");
2975     Объявляет — FText ZenLaunchFailurePromptText = FText::Format(NSLOCTEXT("Zen", "Zen_NonLocalProcessUsesDataDirPromptText", "Unreal Zen Storage Server Failed to auto launch, an unknown process is locking the data folder '{0}'"), FText::FromString(DataPath));
2976     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenLaunchFailurePromptText.ToString(), *ZenLaunchFailurePromptTitle.ToString())
2978   Фрагмент с неоднозначным синтаксисом — else
2982 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server Failed to auto launch, an unknown process is locking the data folder '%ls'", *DataPath)
```

<a id="sym-995263"></a>

## UE::Zen::PromptUserOfFailedShutDownOfExistingProcess

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 2987 · function

```
void UE::Zen::PromptUserOfFailedShutDownOfExistingProcess(uint16 Port)
```

AST с фрагментами · строки 2987–3002

```
2989 Ветка препроцессора — #if !IS_PROGRAM
2990   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
2992     Объявляет — FText ZenLaunchFailurePromptTitle = NSLOCTEXT("Zen", "Zen_ShutdownFailurePromptTitle", "Failed to launch");
2993     Объявляет — FText ZenLaunchFailurePromptText = FText::Format(NSLOCTEXT("Zen", "Zen_ShutdownFailurePromptText", "Unreal Zen Storage Server Failed to auto launch, failed to shut down currently running service using port '{0}'"), FText::AsNumber(Port, &FNumberFormattingOptions::DefaultNoGrouping()));
2994     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenLaunchFailurePromptText.ToString(), *ZenLaunchFailurePromptTitle.ToString())
2996   Фрагмент с неоднозначным синтаксисом — else
3000 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server Failed to auto launch, failed to shut down currently running service using port %u", Port)
```

<a id="sym-995264"></a>

## UE::Zen::PromptUserOfFailedSystemServiceInstall

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3005 · function

```
void UE::Zen::PromptUserOfFailedSystemServiceInstall()
```

AST с фрагментами · строки 3005–3020

```
3007 Ветка препроцессора — #if !IS_PROGRAM
3008   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
3010     Объявляет — FText ZenInstallSystemServiceFailurePromptTitle = NSLOCTEXT("Zen", "Zen_SystemServiceInstallFailurePromptTitle", "Failed to install system service");
3011     Объявляет — FText ZenInstallSystemServiceFailurePromptText = NSLOCTEXT("Zen", "Zen_SystemServiceInstallFailurePromptText", "Unreal Zen Storage Server failed to install as a system service. Zen will run using AutoLaunch or ConnectExisting settings.");
3012     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenInstallSystemServiceFailurePromptText.ToString(), *ZenInstallSystemServiceFailurePromptTitle.ToString())
3014   Фрагмент с неоднозначным синтаксисом — else
3018 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server failed to install as a system service. Zen will run using AutoLaunch or ConnectExisting settings.")
```

<a id="sym-995265"></a>

## UE::Zen::PromptUserFailedToSetDataPathPermissions

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3023 · function

```
void UE::Zen::PromptUserFailedToSetDataPathPermissions()
```

AST с фрагментами · строки 3023–3038

```
3025 Ветка препроцессора — #if !IS_PROGRAM
3026   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
3028     Объявляет — FText ZenDataPathPermissionsFailurePromptTitle = NSLOCTEXT("Zen", "Zen_DataPathPermissionsFailurePromptTitle", "Failed to install system service");
3029     Объявляет — FText ZenDataPathPermissionsFailurePromptText = NSLOCTEXT("Zen", "Zen_DataPathPermissionsFailurePromptText", "Failed to update permissions on existing data path for service user. Zen will run using AutoLaunch or ConnectExisting settings.");
3030     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenDataPathPermissionsFailurePromptTitle.ToString(), *ZenDataPathPermissionsFailurePromptText.ToString())
3032   Фрагмент с неоднозначным синтаксисом — else
3036 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to update permissions on existing data path for service user. Zen will run using AutoLaunch or ConnectExisting settings.")
```

<a id="sym-995266"></a>

## UE::Zen::PromptUserOfFailedSystemServiceUninstall

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3041 · function

```
void UE::Zen::PromptUserOfFailedSystemServiceUninstall()
```

AST с фрагментами · строки 3041–3056

```
3043 Ветка препроцессора — #if !IS_PROGRAM
3044   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
3046     Объявляет — FText ZenUninstallSystemServiceFailurePromptTitle = NSLOCTEXT("Zen", "Zen_SystemServiceUninstallFailurePromptTitle", "Failed to uninstall system service");
3047     Объявляет — FText ZenUninstallSystemServiceFailurePromptText = NSLOCTEXT("Zen", "Zen_SystemServiceUninstallFailurePromptText", "Unreal Zen Storage Server was unable to uninstall a running system service instance. Zen AutoLaunch or ConnectExisting settings may fail to function correctly.");
3048     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenUninstallSystemServiceFailurePromptText.ToString(), *ZenUninstallSystemServiceFailurePromptTitle.ToString())
3050   Фрагмент с неоднозначным синтаксисом — else
3054 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server was unable to uninstall a running system service instance. Zen AutoLaunch settings may fail to function correctly.")
```

<a id="sym-995267"></a>

## UE::Zen::PromptUserOfMismatchedSystemServiceConfiguration

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3059 · function

```
void UE::Zen::PromptUserOfMismatchedSystemServiceConfiguration(const FString & DesiredCommandLine,const FString & ActualCommandLine)
```

AST с фрагментами · строки 3059–3074

```
3061 Ветка препроцессора — #if !IS_PROGRAM
3062   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
3064     Объявляет — FText ZenMismatchedSystemServiceConfigurationPromptTitle = NSLOCTEXT("Zen", "Zen_SystemServiceMismatchedConfigurationPromptTitle", "Mismatched configuration for Unreal Zen Storage Server");
3065     Объявляет — FText ZenMismatchedSystemServiceConfigurationPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_SystemServiceMismatchedConfigurationPromptText", "Unreal Zen Storage Server detected mismatched configuration for system service installation.\n  Your configuration requested the following command line: '{0}'.\n  The installed system service is running with the command line: '{1}'\n. To force an update to the system service configuration, use -ForceZenInstall on the command line."), FText::FromString(DesiredCommandLine), FText::FromString(ActualCommandLine));
3066     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenMismatchedSystemServiceConfigurationPromptText.ToString(), *ZenMismatchedSystemServiceConfigurationPromptTitle.ToString())
3068   Фрагмент с неоднозначным синтаксисом — else
3072 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server detected mismatched configuration for system service installation. Zen will run using the existing system service configuration. To force an update to the system service configuration, use -ForceZenInstall on the command line.")
```

<a id="sym-995268"></a>

## UE::Zen::PromptUserUnableToUpdateSystemServiceBinaries

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3077 · function

```
void UE::Zen::PromptUserUnableToUpdateSystemServiceBinaries(const FString & InstallPath)
```

AST с фрагментами · строки 3077–3092

```
3079 Ветка препроцессора — #if !IS_PROGRAM
3080   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
3082     Объявляет — FText ZenUnableToUpdateBinariesPromptTitle = NSLOCTEXT("Zen", "Zen_SystemServiceUnableToUpdateBinariesPromptTitle", "Failed to update Unreal Zen Storage Server binaries");
3083     Объявляет — FText ZenUnableToUpdateBinariesPromptText = FText::Format(NSLOCTEXT("Zen", "Zen_SystemServiceUnableToUpdateBinariesPromptText", "Unreal Zen Storage Server was unable to update the binaries at '%s'. Zen will run using AutoLaunch or ConnectExisting settings."), FText::FromString(InstallPath));
3084     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ZenUnableToUpdateBinariesPromptTitle.ToString(), *ZenUnableToUpdateBinariesPromptText.ToString())
3086   Фрагмент с неоднозначным синтаксисом — else
3090 Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unreal Zen Storage Server was unable to update the binaries at '%ls'.Zen will run using AutoLaunch or ConnectExisting settings.", *InstallPath)
```

<a id="sym-995269"></a>

## UE::Zen::ReadInstalledPluginInfo

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3102 · function

```
TArray<FInstalledPluginInfo> UE::Zen::ReadInstalledPluginInfo()
```

AST · строки 3102–3145

```
3104 Объявляет — FString PluginInfoContents;
3105 Объявляет — TArray<TSharedPtr<FJsonValue>> PluginInfoJson;
3106 Если (FFileHelper::LoadFileToString(PluginInfoContents, *GetServicePluginsVersionInfoPath()))
3108   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PluginInfoContents);
3109   Если (!FJsonSerializer::Deserialize(Reader, PluginInfoJson))
3111     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found malformed plugin info file at '%ls'. Recreating plugin info file.", *GetServicePluginsVersionInfoPath())
3112     Возвращает {}
3115   Объявляет — TArray<FInstalledPluginInfo> PluginInfo;
3116   Перебор — for (const TSharedPtr<FJsonValue>& Value : PluginInfoJson)
3118     Объявляет — int32 Index = PluginInfo.Emplace();
3120     Объявляет — const TSharedPtr<FJsonObject>& Object = Value->AsObject();
3121     Записывает в PluginInfo[Index].Name значение Object->GetStringField(TEXT("name"))
3122     Записывает в PluginInfo[Index].Version значение static_cast<uint32_t>(Object->GetNumberField(TEXT("version")))
3124     Перебор — for (const TSharedPtr<FJsonValue>& Reference : Object->GetArrayField(TEXT("references")))
3126       Вызывает PluginInfo[Index].References.Add(Reference->AsString())
3129     Перебор — for (const TSharedPtr<FJsonValue>& Option : Object->GetArrayField(TEXT("options")))
3131       Перебор — for (const TTuple<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& NameValuePair : Option->AsObject()->Values)
3133         Вызывает PluginInfo[Index].Options.Add(FName(NameValuePair.Get<0>()), NameValuePair.Get<1>()->AsString())
3138   Возвращает PluginInfo
3140 Иначе
3142   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Unable to find existing plugin information at '%ls'. Creating a new plugin info file.", *GetServicePluginsVersionInfoPath())
3143   Возвращает {}
```

<a id="sym-995270"></a>

## UE::Zen::WriteInstalledPluginInfo

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3148 · function

```
bool UE::Zen::WriteInstalledPluginInfo(const TArray<FInstalledPluginInfo> & Info)
```

AST · строки 3148–3190

```
3150 Объявляет — TArray<TSharedPtr<FJsonValue>> Json;
3152 Перебор — for (const FInstalledPluginInfo& PluginInfo : Info)
3154   Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject);
3155   Вызывает Object->SetStringField(TEXT("name"), PluginInfo.Name)
3156   Вызывает Object->SetNumberField(TEXT("version"), PluginInfo.Version)
3158   Объявляет — TArray<TSharedPtr<FJsonValue>> OptionsJson;
3159   Перебор — for (const TTuple<FName, FString>& Option : PluginInfo.Options)
3161     Объявляет — TSharedPtr<FJsonObject> OptionJson = MakeShareable(new FJsonObject);
3162     Вызывает OptionJson->SetStringField(Option.Get<0>().ToString(), Option.Get<1>())
3163     Вызывает OptionsJson.Add(MakeShareable(new FJsonValueObject(OptionJson)))
3166   Вызывает Object->SetArrayField(TEXT("options"), OptionsJson)
3168   Объявляет — TArray<TSharedPtr<FJsonValue>> ReferencesJson;
3169   Перебор — for (const FString& Reference : PluginInfo.References)
3171     Вызывает ReferencesJson.Add(MakeShareable(new FJsonValueString(Reference)))
3174   Вызывает Object->SetArrayField(TEXT("references"), ReferencesJson)
3176   Вызывает Json.Add(MakeShareable(new FJsonValueObject(Object)))
3179 Объявляет — FString OutputString;
3180 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
3181 Если (!FJsonSerializer::Serialize(Json, Writer))
3183   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to serialize plugin version info")
3184   Возвращает false
3187 Объявляет — const FString OutputPath = GetServicePluginsVersionInfoPath();
3188 Вызывает UE_LOGF(LogZenServiceInstance, Display, "Writing plugin version info to '%ls'", *OutputPath)
3189 Возвращает FFileHelper::SaveStringToFile(OutputString, *OutputPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-995271"></a>

## UE::Zen::GetPluginVersion

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3193 · function

```
uint32_t UE::Zen::GetPluginVersion(const FString & Path)
```

AST с фрагментами · строки 3193–3228

```
3195 Ветка препроцессора — #if PLATFORM_WINDOWS
3196   Объявляет — HMODULE DllHandle = LoadLibrary(*Path);
3197   Если (!DllHandle)
3199     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to retrieve plugin info from '%ls' - unable to load library. This plugin will be skipped.", *Path)
3200     Возвращает static_cast<uint32_t>(-1)
3203   Операция — ON_SCOPE_EXIT { FreeLibrary(DllHandle); }
3208   Операция — typedef void (*PfnGetTransportPluginVersion)(uint32_t* OutApiVersion, uint32_t* OutPluginVersion);
3211   Объявляет — PfnGetTransportPluginVersion GetVersionFn = (PfnGetTransportPluginVersion)(void*)GetProcAddress(DllHandle, "GetTransportPluginVersion");
3213   Если (!GetVersionFn)
3215     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to retrieve plugin version info from '%ls' - library does not implement GetTransportPluginVersion()", *Path)
3216     Возвращает static_cast<uint32_t>(-1)
3219   Объявляет — uint32_t ApiVersion;
3220   Объявляет — uint32_t PluginVersion;
3222   Вызывает GetVersionFn(&ApiVersion, &PluginVersion)
3224   Возвращает PluginVersion
3225   Ветка препроцессора — #else
3226     Возвращает static_cast<uint32_t>(-1)
```

<a id="sym-995272"></a>

## UE::Zen::UpdateInstalledPluginInfo

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3237 · function

```
bool UE::Zen::UpdateInstalledPluginInfo(TArray<FInstalledPluginInfo> & InstalledPluginInfo,TArray<FServicePluginSettings> & PluginSettings)
```

AST · строки 3237–3395

```
3239 Объявляет — bool bNeedsUpdate = false;
3240 Объявляет — FString ReferenceDir = FPaths::ConvertRelativePathToFull(FPaths::EngineDir());
3242 Перебор — for (FServicePluginSettings& Plugin : PluginSettings)
3244   Если (FInstalledPluginInfo* InstalledPlugin = InstalledPluginInfo.FindByPredicate([&Plugin](const FInstalledPluginInfo& Info) { return Info.Name == Plugin.Name; }))
3246     Объявляет — uint32_t Version = GetPluginVersion(Plugin.AbsPath);
3247     Если (Version == static_cast<uint32_t>(-1))
3249       Переходит к следующей итерации — continue;
3252     Если (Version > InstalledPlugin->Version)
3254       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Updating plugin '%ls' from version '%d' to version '%d'", *Plugin.Name, InstalledPlugin->Version, Version)
3256       Записывает в InstalledPlugin->Version значение Version
3257       Записывает в InstalledPlugin->Options значение Plugin.Options
3259       Записывает в Plugin.bNeedsInstall значение true
3260       Записывает в bNeedsUpdate значение true
3263     Перебор — for (const TTuple<FName, FString>& Option : Plugin.Options)
3265       Объявляет — const FString* ExistingOption = InstalledPlugin->Options.Find(Option.Get<0>());
3266       Если (!ExistingOption || *ExistingOption != Option.Get<1>())
3268         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Updating plugin installation due to new or changed value for option '%ls' : '%ls'", *(Option.Get<0>().ToString()), *Option.Get<1>())
3270         Вызывает InstalledPlugin->Options.Add(Option.Get<0>(), Option.Get<1>())
3272         Записывает в Plugin.bNeedsInstall значение true
3273         Записывает в bNeedsUpdate значение true
3277     Если (!InstalledPlugin->References.Contains(ReferenceDir))
3279       Вызывает InstalledPlugin->References.Add(ReferenceDir)
3282   Иначе
3284     Объявляет — FInstalledPluginInfo NewPlugin;
3285     Объявляет — uint32_t Version = GetPluginVersion(Plugin.AbsPath);
3286     Если (Version == static_cast<uint32_t>(-1))
3288       Переходит к следующей итерации — continue;
3291     Записывает в NewPlugin.Name значение Plugin.Name
3292     Записывает в NewPlugin.Version значение Version
3293     Записывает в NewPlugin.Options значение Plugin.Options
3294     Вызывает NewPlugin.References.Add(ReferenceDir)
3296     Вызывает InstalledPluginInfo.Add(NewPlugin)
3298     Записывает в Plugin.bNeedsInstall значение true
3299     Записывает в bNeedsUpdate значение true
3303 Объявляет — TArray<FString> PluginsToRemove;
3310 Перебор — for (FInstalledPluginInfo& Info : InstalledPluginInfo)
3312   Объявляет — const FServicePluginSettings* Plugin = PluginSettings.FindByPredicate([&Info](const FServicePluginSettings& P) { return P.Name == Info.Name; });
3313   Если (!Plugin)
3315     Вызывает Info.References.Remove(ReferenceDir)
3316     Если (Info.References.IsEmpty())
3318       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Removing installed plugin '%ls' as it is no longer referenced by any workspace", *Info.Name)
3320       Вызывает PluginsToRemove.Add(Info.Name)
3322       Записывает в bNeedsUpdate значение true
3324     Иначе
3326       Объявляет — FServicePluginSettings NewPlugin;
3327       Записывает в NewPlugin.Name значение Info.Name
3328       Записывает в NewPlugin.Options значение Info.Options
3330       Вызывает PluginSettings.Add(NewPlugin)
3341 Объявляет — const FConfigSection* DenyListSection = GConfig->GetSection(TEXT("Zen.Plugin.DenyList"), false, GEngineIni);
3342 Если (DenyListSection)
3344   Перебор — for (const FInstalledPluginInfo& Info : InstalledPluginInfo)
3346     Объявляет — TArray<FString> DenyVersions;
3347     Если (DenyListSection->GetArray(*Info.Name, DenyVersions))
3349       Перебор — for (const FString& Version : DenyVersions)
3351         Объявляет — uint32 Begin, End;
3352         Если (!LexTryParseString(Begin, *Version))
3354           Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unable to parse plugin deny list version '%ls' for plugin '%ls'", *Version, *Info.Name)
3355           Переходит к следующей итерации — continue;
3358         Если (Version.Contains(TEXT("-")))
3360           Если (Version.EndsWith(TEXT("-")))
3362             Записывает в End значение INT_MAX
3364           Иначе
3366             Объявляет — int32 DashIndex = Version.Find(TEXT("-"));
3367             Если (!LexTryParseString(End, *Version + DashIndex + 1))
3369               Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unable to parse plugin deny list version '%ls' for plugin '%ls'", *Version, *Info.Name)
3370               Переходит к следующей итерации — continue;
3374         Иначе
3376           Записывает в End значение Begin
3379         Если (Info.Version >= Begin && Info.Version <= End)
3381           Вызывает UE_LOGF(LogZenServiceInstance, Display, "Removing denylisted plugin version '%d'", Info.Version)
3382           Вызывает PluginsToRemove.Add(Info.Name)
3384           Записывает в bNeedsUpdate значение true
3391 Вызывает InstalledPluginInfo.RemoveAll([&](const FInstalledPluginInfo& I) { return PluginsToRemove.Contains(I.Name); })
3392 Вызывает PluginSettings.RemoveAll([&](const FServicePluginSettings& S) { return PluginsToRemove.Contains(S.Name); })
3394 Возвращает bNeedsUpdate
```

<a id="sym-995273"></a>

## UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60402

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3244 · function

```
UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60402(const FInstalledPluginInfo& Info)
```

Лямбда AST · строки 3244–3244

```
3244 Захват лямбды — [&Plugin]
3244 Возвращает Info.Name == Plugin.Name
```

<a id="sym-995274"></a>

## UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60502

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3312 · function

```
UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60502(const FServicePluginSettings& P)
```

Лямбда AST · строки 3312–3312

```
3312 Захват лямбды — [&Info]
3312 Возвращает P.Name == Info.Name
```

<a id="sym-995275"></a>

## UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60602

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3391 · function

```
UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60602(const FInstalledPluginInfo& I)
```

Лямбда AST · строки 3391–3391

```
3391 Захват лямбды — [&]
3391 Возвращает PluginsToRemove.Contains(I.Name)
```

<a id="sym-995276"></a>

## UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60702

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3392 · function

```
UE::Zen::UpdateInstalledPluginInfo::__anon4cbdaaa60702(const FServicePluginSettings& S)
```

Лямбда AST · строки 3392–3392

```
3392 Захват лямбды — [&]
3392 Возвращает PluginsToRemove.Contains(S.Name)
```

<a id="sym-995277"></a>

## UE::Zen::IsDirectoryWriteable

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3397 · function

```
bool UE::Zen::IsDirectoryWriteable(const FString & Directory)
```

AST · строки 3397–3423

```
3399 Объявляет — IFileManager& FileManager = IFileManager::Get();
3400 Объявляет — FString NormalizedDirectory = FPaths::ConvertRelativePathToFull(Directory);
3401 Вызывает FPaths::NormalizeDirectoryName(NormalizedDirectory)
3402 Объявляет — FFileStatData StatData = FileManager.GetStatData(*NormalizedDirectory);
3404 Если (StatData.bIsValid && StatData.bIsDirectory)
3406   Объявляет — FString TestFilePath = NormalizedDirectory / FString::Printf(TEXT(".zen-startup-test-file-%d"), FPlatformProcess::GetCurrentProcessId());
3407   Объявляет — FArchive* TestFile = FileManager.CreateFileWriter(*TestFilePath, FILEWRITE_Silent);
3408   Если (!TestFile)
3410     Возвращает false
3413   Вызывает TestFile->Close()
3414   Операция — delete TestFile
3415   Вызывает FileManager.Delete(*TestFilePath)
3417 Иначе
3417   Если (!FileManager.MakeDirectory(*NormalizedDirectory, true))
3419     Возвращает false
3422 Возвращает true
```

<a id="sym-995278"></a>

## UE::Zen::UpdateServiceBinaries

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3425 · function

```
bool UE::Zen::UpdateServiceBinaries(const FString & InTreeUtilityPath,const FString & InstalledUtilityPath,const FString & InTreeServicePath,const FString & InstalledServicePath,const FString & InTreeVersionCache,const FString & InstalledVersionCache)
```

AST · строки 3425–3440

```
3428 Если (!AttemptFileCopyWithRetries(*InstalledServicePath, *InTreeServicePath, 5.0))
3430   Возвращает false
3433 Если (!AttemptFileCopyWithRetries(*InstalledUtilityPath, *InTreeUtilityPath, 5.0))
3435   Возвращает false
3438 Вызывает AttemptFileCopyWithRetries(*InstalledVersionCache, *InTreeVersionCache, 5.0)
3439 Возвращает true
```

<a id="sym-995279"></a>

## UE::Zen::DetermineSystemServiceInfo

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3442 · function

```
bool UE::Zen::DetermineSystemServiceInfo(const FString UtilityPath,FString & OutExecutable,FString & OutCommandLine,uint16 & OutPort)
```

AST · строки 3442–3519

```
3444 Объявляет — FString CommandLine = TEXT("service status");
3445 Объявляет — FString Output;
3446 Объявляет — int ReturnCode;
3448 Если (!RunZenUtility(UtilityPath, CommandLine, Output, ReturnCode) || ReturnCode != 0)
3450   Возвращает false
3455 Если (Output.StartsWith("Unknown command"))
3457   Возвращает false
3460 Объявляет — FString CommandLineOptionsSubstring = TEXT("CommandLineOptions:");
3461 Объявляет — int32 ArgsIndex = Output.Find(CommandLineOptionsSubstring);
3462 Если (ArgsIndex == INDEX_NONE)
3464   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine command line options for running Unreal Zen Storage Server instance")
3465   Возвращает false
3468 Обновляет ArgsIndex операцией += с CommandLineOptionsSubstring.Len()
3469 Объявляет — int32 ArgsEnd = Output.Find("\n", ESearchCase::IgnoreCase, ESearchDir::FromStart, ArgsIndex);
3470 Если (ArgsEnd == INDEX_NONE)
3472   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine command line options for running Unreal Zen Storage Server instance")
3473   Возвращает false
3476 Записывает в OutCommandLine значение Output.Mid(ArgsIndex, ArgsEnd - ArgsIndex).TrimStartAndEnd()
3478 Объявляет — FString PortSubstring = TEXT("--port ");
3479 Объявляет — int32 PortIndex = OutCommandLine.Find(PortSubstring);
3480 Если (PortIndex == INDEX_NONE)
3482   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine port for running Unreal Zen Storage Server instance")
3483   Возвращает false
3485 Обновляет PortIndex операцией += с PortSubstring.Len()
3487 Объявляет — int32 PortEnd = OutCommandLine.Find(" ", ESearchCase::IgnoreCase, ESearchDir::FromStart, PortIndex);
3488 Если (PortEnd == INDEX_NONE)
3490   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine port for running Unreal Zen Storage Server instance")
3491   Возвращает false
3494 Если (!LexTryParseString(OutPort, *OutCommandLine.Mid(PortIndex, PortEnd - PortIndex)))
3496   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine port for running Unreal Zen Storage Server instance")
3497   Возвращает false
3500 Объявляет — FString ExecutableSubstring = TEXT("Executable:");
3501 Объявляет — int32 ExecutableIndex = Output.Find(ExecutableSubstring);
3502 Если (ExecutableIndex == INDEX_NONE)
3504   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine executable for running Unreal Zen Storage Server instance")
3505   Возвращает false
3507 Обновляет ExecutableIndex операцией += с ExecutableSubstring.Len()
3509 Объявляет — int32 ExecutableEnd = Output.Find("\n", ESearchCase::IgnoreCase, ESearchDir::FromStart, ExecutableIndex);
3510 Если (ExecutableEnd == INDEX_NONE)
3512   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to determine executable for running Unreal Zen Storage Server instance")
3513   Возвращает false
3516 Записывает в OutExecutable значение Output.Mid(ExecutableIndex, ExecutableEnd - ExecutableIndex).TrimStartAndEnd()
3518 Возвращает true
```

<a id="sym-995280"></a>

## UE::Zen::AddCurrentProcessAsSponsor

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3522 · function

```
bool UE::Zen::AddCurrentProcessAsSponsor(uint16 DesiredPort)
```

AST · строки 3522–3535

```
3524 Объявляет — ZenServerState State(/*ReadOnly*/ false);
3525 Объявляет — ZenServerState::ZenServerEntry* RunningEntry = State.LookupByDesiredListenPort(DesiredPort);
3526 Если (RunningEntry)
3528   Вызывает RunningEntry->AddSponsorProcess(FPlatformProcess::GetCurrentProcessId())
3529   Возвращает true
3531 Иначе
3533   Возвращает false
```

<a id="sym-995281"></a>

## UE::Zen::UninstallSystemService

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3538 · function

```
bool UE::Zen::UninstallSystemService(FString UtilityPath)
```

AST · строки 3538–3623

```
3541 Объявляет — FString Output;
3542 Объявляет — int32 ReturnCode;
3543 Если (RunZenUtility(UtilityPath, TEXT("service status"), Output, ReturnCode))
3546   Если (ReturnCode == 2)
3548     Возвращает true
3551   Если (ReturnCode == 1 && Output.Contains("is not installed"))
3553     Возвращает true
3558 Объявляет — FString RunningExecutable;
3559 Объявляет — FString RunningCommandLine;
3560 Объявляет — uint16 RunningPort;
3562 Объявляет — bool bIsServiceRunning = DetermineSystemServiceInfo(UtilityPath, RunningExecutable, RunningCommandLine, RunningPort);
3564 Объявляет — FString Output;
3565 Объявляет — int32 ReturnCode;
3567 Если (bIsServiceRunning)
3569   Объявляет — const ZenServerState State(/*ReadOnly*/ true);
3570   Объявляет — const ZenServerState::ZenServerEntry* Entry = State.LookupByEffectiveListenPort(RunningPort);
3572   Если (!Entry)
3574     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to look up running service info to determine active users of service, assuming it is not running")
3575     Возвращает false
3578   Если (!RunZenUtilityElevated(UtilityPath, TEXT("service stop"), Output, ReturnCode))
3580     Вызывает PromptUserOfFailedSystemServiceUninstall()
3581     Возвращает false
3584   Если (ReturnCode == -1)
3586     Вызывает PromptUserNeedsElevatedPermissions()
3587     Возвращает false
3591 Если (!RunZenUtility(UtilityPath, TEXT("service status"), Output, ReturnCode))
3593   Вызывает PromptUserOfFailedSystemServiceUninstall()
3594   Возвращает false
3599 Если (Output.Contains("Unknown command"))
3601   Возвращает true
3605 Если (ReturnCode == 1 && Output.Contains("is not installed"))
3607   Возвращает true
3610 Если (!RunZenUtilityElevated(UtilityPath, TEXT("service uninstall"), Output, ReturnCode))
3612   Вызывает PromptUserOfFailedSystemServiceUninstall()
3613   Возвращает false
3616 Если (ReturnCode != 0)
3618   Вызывает PromptUserNeedsElevatedPermissions()
3619   Возвращает false
3622 Возвращает true
```

<a id="sym-995282"></a>

## UE::Zen::UpdateSystemServiceDataPathPermissions

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3626 · function

```
bool UE::Zen::UpdateSystemServiceDataPathPermissions(const FString & DataPath)
```

AST с фрагментами · строки 3626–3682

```
3628 Ветка препроцессора — #if PLATFORM_WINDOWS
3629   Если (!FPaths::DirectoryExists(DataPath))
3633     Возвращает true
3636   Объявляет — DWORD Result = 0;
3637   Объявляет — PACL OldAcl = nullptr;
3638   Объявляет — PACL NewAcl = nullptr;
3639   Объявляет — PSECURITY_DESCRIPTOR SecurityDescriptor = nullptr;
3640   Объявляет — EXPLICIT_ACCESS Access{};
3642   Записывает в Result значение GetNamedSecurityInfo(*DataPath, SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, NULL, NULL, &OldAcl, NULL, &SecurityDescriptor)
3643   Если (Result != ERROR_SUCCESS)
3645     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to update data path permissions - GetNamedSecurityInfo failed with %d", Result)
3646     Возвращает false
3649   Операция — ON_SCOPE_EXIT{ LocalFree(SecurityDescriptor); }
3651   Записывает в Access.grfAccessMode значение GRANT_ACCESS
3652   Записывает в Access.grfAccessPermissions значение STANDARD_RIGHTS_ALL | FILE_ALL_ACCESS
3653   Записывает в Access.grfInheritance значение SUB_CONTAINERS_AND_OBJECTS_INHERIT
3654   Записывает в Access.Trustee.TrusteeForm значение TRUSTEE_IS_NAME
3655   Записывает в Access.Trustee.TrusteeType значение TRUSTEE_IS_USER
3656   Записывает в Access.Trustee.MultipleTrusteeOperation значение NO_MULTIPLE_TRUSTEE
3658   Объявляет — TCHAR AccountName[26];
3659   Вызывает FPlatformString::Strcpy(AccountName, TEXT("NT AUTHORITY\\LocalService"))
3660   Записывает в Access.Trustee.ptstrName значение AccountName
3662   Записывает в Result значение SetEntriesInAcl(1, &Access, OldAcl, &NewAcl)
3663   Если (Result != ERROR_SUCCESS)
3665     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to update data path permissions - SetEntriesInAcl failed with %d", Result)
3666     Возвращает false
3669   Операция — ON_SCOPE_EXIT{ LocalFree(NewAcl); }
3671   Объявляет — TArray<TCHAR> DataPathArr(*DataPath, DataPath.Len() + 1);
3673   Записывает в Result значение SetNamedSecurityInfo(DataPathArr.GetData(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, NULL, NULL, NewAcl, NULL)
3674   Если (Result != ERROR_SUCCESS)
3676     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to update data path permissions - SetNamedSecurityInfo failed with %d", Result)
3677     Возвращает false
3681 Возвращает true
```

<a id="sym-995283"></a>

## UE::Zen::FZenServiceInstance::ConditionalUpdateSystemServiceInstall

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3684 · function

```
bool UE::Zen::FZenServiceInstance::ConditionalUpdateSystemServiceInstall(const FSystemServiceSettings & InSettings)
```

AST · строки 3684–3787

```
3686 Объявляет — FString SystemServiceInstallPath = GetSystemServiceInstallPath(InSettings);
3687 Объявляет — FString SystemUtilityInstallPath = GetSystemUtilityInstallPath(InSettings);
3688 Объявляет — FString SystemVersionCache = GetSystemServiceVersionCachePath(InSettings);
3690 Объявляет — FString InTreeUtilityPath = GetInTreeUtilityPath();
3691 Объявляет — FString InTreeServicePath = GetInTreeServicePath();
3692 Объявляет — FString InTreeVersionCache = GetInTreeVersionCache();
3694 Объявляет — FString Output;
3695 Объявляет — int ReturnCode;
3697 Объявляет — FSystemWideCriticalSection InstallCriticalSection(TEXT("ZenServerInstall"), FTimespan::FromSeconds(FApp::IsUnattended() ? 30.0 : 10.0));
3698 Если (!InstallCriticalSection.IsValid())
3700   Вызывает PromptUserOfFailedSystemServiceInstall()
3701   Возвращает false
3704 Объявляет — FString SystemInstallPath = GetSystemInstallPath(InSettings);
3705 Объявляет — bool bSecurityConfigChanged = ConditionalUpdateSecurityConfig(InSettings.RemoteNetworkService, SystemInstallPath);
3706 Объявляет — FString SecurityConfigPath = (InSettings.RemoteNetworkService == ERemoteNetworkService::GeneratedStaticKey) ? GetSecurityConfigPath(SystemInstallPath) : FString();
3708 Объявляет — FString RunningExecutable;
3709 Объявляет — FString RunningCommandLine;
3710 Объявляет — uint16 RunningPort;
3712 Объявляет — TArray<FServicePluginSettings> Plugins;
3713 Объявляет — FString DesiredCommandLine = DetermineCmdLineWithoutTransientComponents(InSettings.DataPath, InSettings.ExtraArgs, Plugins, InSettings.bSendUnattendedBugReports, InSettings.RemoteNetworkService, InSettings.DesiredPort, SecurityConfigPath);
3715 Объявляет — FZenVersion Version;
3716 Объявляет — bool bIsServiceRunning = DetermineSystemServiceInfo(InTreeUtilityPath, RunningExecutable, RunningCommandLine, RunningPort);
3717 Объявляет — bool bServiceNeedsUpdate = !bIsServiceRunning || RunningCommandLine != DesiredCommandLine || IsInstallVersionOutOfDate(InTreeUtilityPath, SystemUtilityInstallPath, InTreeServicePath, SystemServiceInstallPath, InTreeVersionCache, SystemVersionCache, Version);
3721 Если (bServiceNeedsUpdate)
3723   Объявляет — const ZenServerState State(/*ReadOnly*/true);
3724   Объявляет — const ZenServerState::ZenServerEntry* RunningEntry = State.LookupByDesiredListenPort(InSettings.DesiredPort);
3725   Объявляет — bool bIsServiceRunningOnPort = (bIsServiceRunning && RunningEntry && RunningEntry->EffectiveListenPort == RunningPort);
3728   Если (RunningEntry != nullptr && !bIsServiceRunningOnPort)
3730     Если (!ShutdownZenServerProcess(RunningEntry->Pid))
3732       Вызывает PromptUserOfFailedShutDownOfExistingProcess(InSettings.DesiredPort)
3733       Возвращает false
3737   Объявляет — FString ServiceInstallCommandLine;
3738   Вызывает ServiceInstallCommandLine.Appendf(TEXT("service install --full --install-path \"%s\""), *GetSystemInstallPath(InSettings))
3739   Ветка препроцессора — #if PLATFORM_LINUX
3740     Вызывает ServiceInstallCommandLine.Appendf(TEXT(" --user %s"), FPlatformProcess::UserName(false))
3743   Если (!UpdateSystemServiceDataPathPermissions(InSettings.DataPath))
3745     Вызывает PromptUserFailedToSetDataPathPermissions()
3746     Возвращает false
3749   Если (!RunZenUtilityElevated(InTreeUtilityPath, ServiceInstallCommandLine, Output, ReturnCode, DesiredCommandLine))
3751     Вызывает PromptUserOfFailedSystemServiceInstall()
3752     Возвращает false
3755   Если (ReturnCode != 0)
3757     Вызывает PromptUserNeedsElevatedPermissions()
3758     Возвращает false
3761   Записывает в bIsServiceRunning значение DetermineSystemServiceInfo(SystemUtilityInstallPath, RunningExecutable, RunningCommandLine, RunningPort)
3764 Если (!bIsServiceRunning)
3766   Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Unknown error starting Unreal Zen Storage Server")
3767   Возвращает false
3770 Вызывает AddCurrentProcessAsSponsor(RunningPort)
3772 Записывает в Endpoint значение FZenServiceEndpoint(TEXT("[::1]"), RunningPort)
3774 Объявляет — FZenLocalServiceRunContext EffectiveRunContext;
3775 Записывает в EffectiveRunContext.Executable значение RunningExecutable
3776 Записывает в EffectiveRunContext.CommandlineArguments значение RunningCommandLine
3777 Записывает в EffectiveRunContext.WorkingDirectory значение SystemServiceInstallPath
3778 Записывает в EffectiveRunContext.DataPath значение InSettings.DataPath
3779 Записывает в EffectiveRunContext.bShowConsole значение false
3780 Записывает в EffectiveRunContext.bLimitProcessLifetime значение false
3782 Вызывает EffectiveRunContext.WriteToJsonFile(*GetServiceRunContextPath())
3784 Записывает в bHasLaunchedSystemService значение true
3786 Возвращает true
```

<a id="sym-995284"></a>

## UE::Zen::FZenServiceInstance::ConditionalUpdateLocalInstall

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 3790 · function

```
bool UE::Zen::FZenServiceInstance::ConditionalUpdateLocalInstall(FServiceAutoLaunchSettings::EInstallMode InstallMode)
```

AST · строки 3790–4061

```
3792 Объявляет — bool bNeedsPluginUpdate = FParse::Param(FCommandLine::Get(), TEXT("ForceZenPluginsInstall"));
3796 Объявляет — TArray<FInstalledPluginInfo> InstalledPluginInfo = ReadInstalledPluginInfo();
3797 Записывает в bNeedsPluginUpdate значение UpdateInstalledPluginInfo(InstalledPluginInfo, Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>().Plugins) || bNeedsPluginUpdate
3798 Вызывает WriteInstalledPluginInfo(InstalledPluginInfo)
3800 Если (InstallMode == FServiceAutoLaunchSettings::EInstallMode::Link)
3802   Объявляет — const FString LinkPath = GetServiceLinkPath();
3803   Объявляет — IFileManager& FileManager = IFileManager::Get();
3805   Объявляет — bool LinkIsValid = false;
3806   Объявляет — const FZenServiceLink Link = FZenServiceLink::Read(LinkPath);
3807   Если (Link)
3809     Если (!FileManager.FileExists(*Link.ServicePath))
3811       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found service link file '%ls' pointing to unreachable service executable '%ls'", *LinkPath, *Link.ServicePath)
3813     Иначе
3813       Если (!FileManager.FileExists(*Link.UtilityPath))
3815         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found service link file '%ls' pointing to unreachable utility executable '%ls'", *LinkPath, *Link.UtilityPath)
3817       Иначе
3819         Записывает в LinkIsValid значение true
3822   Иначе
3822     Если (FileManager.FileExists(*LinkPath))
3824       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found invalid service link file '%ls', ignoring it", *LinkPath)
3827   Объявляет — FString InTreeServicePath = GetInTreeServicePath();
3828   Если (LinkIsValid && InTreeServicePath == Link.ServicePath)
3833     Объявляет — uint32_t Pid = 0;
3834     Если (ZenServerState::FindRunningProcessId(*InTreeServicePath, &Pid))
3836       Если (bNeedsPluginUpdate)
3838         Вызывает UE_LOGF(LogZenServiceInstance, Log, "Plugin update required - stopping running service at '%ls'", *Link.ServicePath)
3839         Вызывает ShutdownZenServerProcess(Pid)
3840         Вызывает WriteLocalPluginsConfig()
3841         Возвращает true
3843       Иначе
3845         Вызывает UE_LOGF(LogZenServiceInstance, Log, "Service link '%ls' pointing to '%ls', version %ls is up and running", *LinkPath, *Link.ServicePath, *Link.Version.ToString(false))
3846         Возвращает true
3851   Объявляет — FString InTreeUtilityPath = GetInTreeUtilityPath();
3852   Объявляет — FZenVersion InTreeVersion;
3853   Если (!GetZenVersion(InTreeUtilityPath, InTreeServicePath, InTreeVersion))
3855     Вызывает checkf(false, TEXT("Unable to determine version using zen utility executable path: '%s'."), *InTreeUtilityPath)
3856     Возвращает false
3858   Если (LinkIsValid)
3860     Если (Link.Version < InTreeVersion)
3862       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Installing service link '%ls' to '%ls', version %ls", *LinkPath, *InTreeServicePath, *InTreeVersion.ToString(false))
3864     Иначе
3867       Объявляет — uint32_t Pid = 0;
3868       Если (ZenServerState::FindRunningProcessId(*Link.ServicePath, &Pid))
3870         Если (bNeedsPluginUpdate)
3872           Вызывает UE_LOGF(LogZenServiceInstance, Log, "Plugin update required - stopping running service at '%ls'", *Link.ServicePath)
3873           Вызывает ShutdownZenServerProcess(Pid)
3874           Вызывает WriteLocalPluginsConfig()
3875           Возвращает true
3877         Иначе
3879           Вызывает UE_LOGF(LogZenServiceInstance, Display, "Service link '%ls' pointing to '%ls', version %ls is up to date and running", *LinkPath, *Link.ServicePath, *Link.Version.ToString(false))
3880           Возвращает true
3885       Объявляет — FZenVersion LinkedVersion;
3886       Если (GetZenVersion(Link.UtilityPath, Link.ServicePath, LinkedVersion))
3888         Если (LinkedVersion == Link.Version)
3890           Вызывает WriteLocalPluginsConfig()
3891           Вызывает UE_LOGF(LogZenServiceInstance, Display, "Service link '%ls' pointing to '%ls', version %ls is up to date", *LinkPath, *Link.ServicePath, *Link.Version.ToString(false))
3892           Возвращает true
3894         Иначе
3896           Вызывает UE_LOGF(LogZenServiceInstance, Display, "Updating service link '%ls' to '%ls', version %ls (link '%ls', version %ls does not match executable version %ls)", *LinkPath, *InTreeServicePath, *InTreeVersion.ToString(false), *Link.ServicePath, *Link.Version.ToString(false), *LinkedVersion.ToString(false))
3899       Иначе
3901         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Updating service link '%ls' to '%ls', version %ls (link '%ls', version %ls pointing to invalid executable)", *LinkPath, *InTreeServicePath, *InTreeVersion.ToString(false), *Link.ServicePath, *Link.Version.ToString(false))
3906   Объявляет — FZenServiceLink NewLink{ .ServicePath = InTreeServicePath, .UtilityPath = InTreeUtilityPath, .Version = InTreeVersion };
3907   Если (!FZenServiceLink::Write(NewLink, LinkPath))
3909     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to update service link file '%ls'", *LinkPath)
3910     Возвращает false
3913   Объявляет — FString ServiceCopyInstallPath = GetServiceCopyInstallPath();
3914   Если (FileManager.FileExists(*ServiceCopyInstallPath))
3916     Вызывает ShutDownZenServerProcessExecutable(ServiceCopyInstallPath)
3919   Вызывает WriteLocalPluginsConfig()
3921   Объявляет — TArray<FString> FilesToCleanUp{ GetUtilityCopyInstallPath(), ServiceCopyInstallPath, GetInstallVersionCachePath(), GetInstallVersionCachePath() };
3922   Ветка препроцессора — #if PLATFORM_WINDOWS
3923     Вызывает FilesToCleanUp.Add(FPaths::SetExtension(FilesToCleanUp[0], TEXT("pdb")))
3924     Вызывает FilesToCleanUp.Add(FPaths::SetExtension(FilesToCleanUp[1], TEXT("pdb")))
3926   Перебор — for (const FString& FileToCleanUp : FilesToCleanUp)
3929     Если (!AttemptFileDeleteWithRetries(*FileToCleanUp, 1.0))
3931       Вызывает UE_LOGF(LogZenServiceInstance, Log, "Failed cleaning up file {%ls} (not critical)", *FileToCleanUp)
3935   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Installed service link '%ls' to '%ls', version %ls", *LinkPath, *InTreeServicePath, *InTreeVersion.ToString(false))
3936   Возвращает true
3938 Иначе
3938   Если (InstallMode == FServiceAutoLaunchSettings::EInstallMode::Copy)
3940     Объявляет — FString InTreeUtilityPath = GetInTreeUtilityPath();
3941     Объявляет — FString InstallUtilityPath = GetUtilityCopyInstallPath();
3942     Объявляет — FString InTreeVersionCache = GetInTreeVersionCache();
3944     Объявляет — FString InTreeServicePath = GetInTreeServicePath();
3945     Объявляет — FString InstallServicePath = GetServiceCopyInstallPath();
3946     Объявляет — FString InstallVersionCache = GetInstallVersionCachePath();
3948     Объявляет — FZenVersion VersionToInstall;
3950     Объявляет — IFileManager& FileManager = IFileManager::Get();
3952     Объявляет — bool bMainExecutablesUpdated = false;
3953     Если (IsInstallVersionOutOfDate(InTreeUtilityPath, InstallUtilityPath, InTreeServicePath, InstallServicePath, InTreeVersionCache, InstallVersionCache, VersionToInstall))
3955       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Installing service version '%ls', from '%ls' to '%ls'", *VersionToInstall.ToString(), *InTreeServicePath, *InstallServicePath)
3956       Если (!ShutDownZenServerProcessExecutable(InstallServicePath))
3958         Вызывает PromptUserToStopRunningServerInstanceForUpdate(InstallServicePath)
3959         Возвращает false
3963       Если (!AttemptFileCopyWithRetries(*InstallServicePath, *InTreeServicePath, 5.0))
3965         Вызывает PromptUserToStopRunningServerInstanceForUpdate(InstallServicePath)
3966         Возвращает false
3969       Если (!AttemptFileCopyWithRetries(*InstallUtilityPath, *InTreeUtilityPath, 5.0))
3971         Вызывает PromptUserToStopRunningServerInstanceForUpdate(InstallServicePath)
3972         Возвращает false
3975       Вызывает AttemptFileCopyWithRetries(*InstallVersionCache, *InTreeVersionCache, 1.0)
3977       Вызывает WriteLocalPluginsConfig()
3979       Записывает в bMainExecutablesUpdated значение true
3981       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Installed service version '%ls' from '%ls' to '%ls'", *VersionToInstall.ToString(), *InTreeServicePath, *InstallServicePath)
3983     Иначе
3985       Вызывает UE_LOGF(LogZenServiceInstance, Display, "Installed service at '%ls' is up to date", *InstallServicePath)
3990     Если (bNeedsPluginUpdate && !bMainExecutablesUpdated)
3992       Если (!ShutDownZenServerProcessExecutable(InstallServicePath))
3994         Вызывает PromptUserToStopRunningServerInstanceForUpdate(InstallServicePath)
3995         Возвращает false
3998       Вызывает WriteLocalPluginsConfig()
3999       Возвращает true
4002     Ветка препроцессора — #if PLATFORM_WINDOWS
4003       Операция — struct FZenExecutable { FString& InTreeFilePath; FString& InstallFilePath; }
4008       Объявляет — const FZenExecutable ZenExecutables[] = { // Service executable (zenserver.exe) {InTreeServicePath, InstallServicePath}, // Utility executable (zen.exe) {InTreeUtilityPath, InstallUtilityPath}, };
4014       Перебор — for (const FZenExecutable& Executable : ZenExecutables)
4016         Объявляет — FString InTreeSymbolFilePath = FPaths::SetExtension(Executable.InTreeFilePath, TEXT("pdb"));
4017         Объявляет — FString InstallSymbolFilePath = FPaths::SetExtension(Executable.InstallFilePath, TEXT("pdb"));
4019         Если (FileManager.FileExists(*InTreeSymbolFilePath) && (bMainExecutablesUpdated || !FileManager.FileExists(*InstallSymbolFilePath)))
4021           Вызывает AttemptFileCopyWithRetries(*InstallSymbolFilePath, *InTreeSymbolFilePath, 1.0)
4026     Объявляет — FString InTreeCrashpadHandlerFilePath = GetInTreeCrashpadHandlerFilePath();
4027     Объявляет — FString InstallCrashpadHandlerFilePath = GetInstallCrashpadHandlerFilePath(InTreeCrashpadHandlerFilePath);
4029     Если (FileManager.FileExists(*InTreeCrashpadHandlerFilePath) && (bMainExecutablesUpdated || !FileManager.FileExists(*InstallCrashpadHandlerFilePath)))
4031       Вызывает AttemptFileCopyWithRetries(*InstallCrashpadHandlerFilePath, *InTreeCrashpadHandlerFilePath, 1.0)
4034     Объявляет — FString InTreeOidcTokenPath = GetInTreeOidcTokenPath();
4035     Объявляет — FString InstallOidcTokenPath = GetInstallOidcTokenPath();
4037     Если (FileManager.FileExists(*InTreeOidcTokenPath) && (bMainExecutablesUpdated || !FileManager.FileExists(*InstallOidcTokenPath)))
4039       Если (!AttemptFileCopyWithRetries(*InstallOidcTokenPath, *InTreeOidcTokenPath, 1.0))
4041         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to update OidcToken executable")
4045     Объявляет — const FString LinkPath = GetServiceLinkPath();
4046     Если (FZenServiceLink Link = FZenServiceLink::Read(LinkPath); Link)
4048       Вызывает ShutDownZenServerProcessExecutable(Link.ServicePath)
4049       Если (!AttemptFileDeleteWithRetries(*LinkPath, 1.0))
4051         Вызывает UE_LOGF(LogZenServiceInstance, Log, "Failed cleaning up file {%ls} (not critical)", *LinkPath)
4055     Возвращает true
4057   Иначе
4059     Возвращает false
```

<a id="sym-995285"></a>

## UE::Zen::FZenServiceInstance::WriteLocalPluginsConfig

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4064 · function

```
bool UE::Zen::FZenServiceInstance::WriteLocalPluginsConfig()
```

AST · строки 4064–4110

```
4066 Ветка препроцессора — #if PLATFORM_WINDOWS
4067   Объявляет — TConstArrayView<FServicePluginSettings> PluginsSettings = Settings.SettingsVariant.Get<FServiceAutoLaunchSettings>().Plugins;
4069   Объявляет — TArray<TSharedPtr<FJsonValue>> JsonArray;
4072   Перебор — for (const FServicePluginSettings& PluginSettings : PluginsSettings)
4074     Объявляет — FString InstallPath = FPaths::Combine(GetLocalInstallPath(), FPaths::GetCleanFilename(PluginSettings.AbsPath));
4076     Если (PluginSettings.bNeedsInstall)
4078       Если (!AttemptFileCopyWithRetries(*InstallPath, *PluginSettings.AbsPath, 5.0))
4080         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed to copy plugin '%ls' to '%ls' - plugin will be skipped", *PluginSettings.AbsPath, *InstallPath)
4081         Переходит к следующей итерации — continue;
4085     Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
4087     Вызывает JsonObject->SetStringField(TEXT("name"), InstallPath)
4088     Перебор — for (const TPair<FName, FString>& Option: PluginSettings.Options)
4090       Вызывает JsonObject->SetStringField(Option.Key.ToString(), Option.Value)
4093     Объявляет — TSharedPtr<FJsonValueObject> JsonValueObject = MakeShareable(new FJsonValueObject(MoveTemp(JsonObject)));
4094     Вызывает JsonArray.Add(JsonValueObject)
4097   Объявляет — FString OutputString;
4098   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
4099   Если (!FJsonSerializer::Serialize(JsonArray, Writer))
4101     Возвращает false
4104   Объявляет — const FString OutputPath = GetServicePluginsConfigPath();
4105   Вызывает UE_LOGF(LogZenServiceInstance, Display, "Writing plugin configuration to '%ls'", *OutputPath)
4106   Возвращает FFileHelper::SaveStringToFile(OutputString, *OutputPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
4107   Ветка препроцессора — #else
4108     Возвращает false
```

<a id="sym-995286"></a>

## UE::Zen::FZenServiceInstance::AutoLaunch

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4113 · function

```
bool UE::Zen::FZenServiceInstance::AutoLaunch(const FServiceAutoLaunchSettings & InSettings,const FString & ExecutablePath,const FString & ExecutionContextFilePath,FZenServiceEndpoint & OutEndpoint)
```

AST · строки 4113–4328

```
4115 Объявляет — IFileManager& FileManager = IFileManager::Get();
4116 Объявляет — const FString LockFilePath = FPaths::Combine(InSettings.DataPath, TEXT(".lock"));
4118 Объявляет — FString WorkingDirectory = FPaths::GetPath(ExecutablePath);
4119 Объявляет — FString SecurityConfigPath = (InSettings.RemoteNetworkService == ERemoteNetworkService::GeneratedStaticKey) ? GetSecurityConfigPath(GetLocalInstallPath()) : FString();
4121 Объявляет — ZenLockFileData LockFileState;
4123 Объявляет — const double MaxWaitDuration = 30;
4125 Объявляет — uint64 ZenWaitForRunningProcessReadyStartTime = FPlatformTime::Cycles64();
4126 Цикл с условием — while (IsZenProcessUsingDataDir(*LockFilePath, &LockFileState) && LockFileState.IsValid && !LockFileState.IsReady)
4129   Объявляет — double ZenWaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ZenWaitForRunningProcessReadyStartTime);
4130   Если (ZenWaitDuration > MaxWaitDuration)
4132     Выходит из ближайшего цикла или switch — break;
4134   Вызывает FPlatformProcess::Sleep(0.1f)
4135   Записывает в LockFileState значение ZenLockFileData()
4139 Объявляет — bool bShutDownExistingInstanceForDataPath = true;
4140 Объявляет — uint32 ShutdownExistingInstanceForPid = 0;
4141 Объявляет — bool bLaunchNewInstance = true;
4143 Если (LockFileState.IsReady)
4145   Объявляет — const ZenServerState State(/*ReadOnly*/true);
4146   Если (State.LookupByPid(LockFileState.ProcessId) == nullptr && IsZenProcessUsingDataDir(*LockFilePath, nullptr))
4148     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Found locked valid lock file '%ls' but can't find registered process (Pid: %d), will attempt shut down", *LockFilePath, LockFileState.ProcessId)
4149     Записывает в bShutDownExistingInstanceForDataPath значение true
4151   Иначе
4153     Если (InSettings.bIsDefaultSharedRunContext)
4155       Объявляет — FZenLocalServiceRunContext DesiredRunContext;
4156       Записывает в DesiredRunContext.Executable значение ExecutablePath
4157       Записывает в DesiredRunContext.CommandlineArguments значение DetermineCmdLineWithoutTransientComponents(InSettings.DataPath, InSettings.ExtraArgs, InSettings.Plugins, InSettings.bSendUnattendedBugReports, InSettings.RemoteNetworkService, InSettings.DesiredPort, SecurityConfigPath)
4158       Записывает в DesiredRunContext.WorkingDirectory значение WorkingDirectory
4159       Записывает в DesiredRunContext.DataPath значение InSettings.DataPath
4160       Записывает в DesiredRunContext.bShowConsole значение InSettings.bShowConsole
4161       Записывает в DesiredRunContext.bLimitProcessLifetime значение InSettings.bLimitProcessLifetime
4163       Объявляет — FZenLocalServiceRunContext CurrentRunContext;
4165       Объявляет — bool ReadCurrentContextOK = CurrentRunContext.ReadFromJsonFile(*ExecutionContextFilePath);
4166       Если (ReadCurrentContextOK && (DesiredRunContext == CurrentRunContext))
4168         Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found existing instance running on port %u matching our settings, no actions needed", InSettings.DesiredPort)
4169         Записывает в bLaunchNewInstance значение false
4170         Записывает в bShutDownExistingInstanceForDataPath значение false
4172       Иначе
4174         Объявляет — FString JsonTcharText;
4176         Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonTcharText);
4177         Вызывает Writer->WriteObjectStart()
4178         Вызывает Writer->WriteObjectStart("Current")
4179         Вызывает CurrentRunContext.WriteToJson(*Writer)
4180         Вызывает Writer->WriteObjectEnd()
4181         Вызывает Writer->WriteObjectStart("Desired")
4182         Вызывает DesiredRunContext.WriteToJson(*Writer)
4183         Вызывает Writer->WriteObjectEnd()
4184         Вызывает Writer->WriteObjectEnd()
4185         Вызывает Writer->Close()
4187         Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found existing instance running on port %u with different run context, will attempt shut down\n{%ls}", InSettings.DesiredPort, *JsonTcharText)
4188         Записывает в bShutDownExistingInstanceForDataPath значение true
4189         Записывает в bLaunchNewInstance значение true
4192     Иначе
4194       Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found existing instance running on port %u when not using shared context, will use it", InSettings.DesiredPort)
4195       Записывает в bShutDownExistingInstanceForDataPath значение false
4196       Записывает в bLaunchNewInstance значение false
4200 Иначе
4202   Объявляет — const ZenServerState State(/*ReadOnly*/true);
4203   Объявляет — const ZenServerState::ZenServerEntry* RunningEntry = State.LookupByDesiredListenPort(InSettings.DesiredPort);
4204   Если (RunningEntry != nullptr)
4210     Вызывает UE_LOGF(LogZenServiceInstance, Log, "Found existing instance running on port %u with different data directory, will attempt shutdown", InSettings.DesiredPort)
4211     Записывает в ShutdownExistingInstanceForPid значение RunningEntry->Pid
4213   Иначе
4215     Вызывает UE_LOGF(LogZenServiceInstance, Log, "No current process using the data dir found, launching a new instance")
4217   Записывает в bShutDownExistingInstanceForDataPath значение false
4218   Записывает в bLaunchNewInstance значение true
4221 Если (bShutDownExistingInstanceForDataPath)
4223   Если (!ShutDownZenServerProcessLockingDataDir(InSettings.DataPath))
4225     Вызывает PromptUserOfFailedShutDownOfExistingProcess(InSettings.DesiredPort)
4226     Возвращает false
4230 Если (ShutdownExistingInstanceForPid != 0)
4232   Если (!ShutdownZenServerProcess(ShutdownExistingInstanceForPid))
4234     Вызывает PromptUserOfFailedShutDownOfExistingProcess(InSettings.DesiredPort)
4235     Возвращает false
4239 Если (bLaunchNewInstance)
4241   Если (InSettings.bIsDefaultDataPath && InSettings.bIsDefaultSharedRunContext)
4248     Вызывает EnsureEditorSettingsConfigLoaded()
4249     Объявляет — FString InUseDefaultDataPath;
4250     Если (!GConfig->GetString(TEXT("/Script/UnrealEd.ZenServerSettings"), TEXT("InUseDefaultDataPath"), InUseDefaultDataPath, GEditorSettingsIni))
4252       Записывает в InUseDefaultDataPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPlatformProcess::ApplicationSettingsDir(), TEXT("Zen\\Data")))
4254     Если (!InUseDefaultDataPath.IsEmpty())
4256       Объявляет — const FString InUseLockFilePath = FPaths::Combine(InUseDefaultDataPath, TEXT(".lock"));
4257       Если (!FPaths::IsSamePath(InUseDefaultDataPath, InSettings.DataPath) && !IsZenProcessUsingDataDir(*InUseLockFilePath, nullptr))
4259         Вызывает UE_LOGF(LogZenServiceInstance, Display, "Migrating default data path from '%ls' to '%ls'.  Old location will be deleted.", *InUseDefaultDataPath, *InSettings.DataPath)
4260         Вызывает IFileManager::Get().DeleteDirectory(*InUseDefaultDataPath, false, true)
4265   Объявляет — FString ParmsWithoutTransients = DetermineCmdLineWithoutTransientComponents(InSettings.DataPath, InSettings.ExtraArgs, InSettings.Plugins, InSettings.bSendUnattendedBugReports, InSettings.RemoteNetworkService, InSettings.DesiredPort, SecurityConfigPath);
4267   Если (InSettings.InstallMode == FServiceAutoLaunchSettings::EInstallMode::Link)
4269     Вызывает ParmsWithoutTransients.Appendf(TEXT(" --oidctoken-exe-path \"%s\""), *GetInTreeOidcTokenPath())
4272   Объявляет — FZenLocalServiceRunContext EffectiveRunContext;
4273   Записывает в EffectiveRunContext.Executable значение ExecutablePath
4274   Записывает в EffectiveRunContext.CommandlineArguments значение ParmsWithoutTransients
4275   Записывает в EffectiveRunContext.WorkingDirectory значение WorkingDirectory
4276   Записывает в EffectiveRunContext.DataPath значение InSettings.DataPath
4277   Записывает в EffectiveRunContext.bShowConsole значение InSettings.bShowConsole
4278   Записывает в EffectiveRunContext.bLimitProcessLifetime значение InSettings.bLimitProcessLifetime
4280   Если (StartLocalService(EffectiveRunContext))
4283     Если (InSettings.bIsDefaultSharedRunContext)
4285       Вызывает EffectiveRunContext.WriteToJsonFile(*ExecutionContextFilePath)
4288   Иначе
4290     Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed launch service using executable '%ls' on port %u", *ExecutablePath, InSettings.DesiredPort)
4291     Возвращает false
4294 Иначе
4294   Если (InSettings.bLimitProcessLifetime)
4296     Объявляет — ZenServerState State(/*ReadOnly*/ false);
4297     Объявляет — ZenServerState::ZenServerEntry* RunningEntry = State.LookupByDesiredListenPort(InSettings.DesiredPort);
4298     Если (RunningEntry == nullptr)
4300       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed attach as sponsor process to executable '%ls' on port %u, can't find entry in shared state", *ExecutablePath, InSettings.DesiredPort)
4302     Иначе
4302       Если (!RunningEntry->AddSponsorProcess(FPlatformProcess::GetCurrentProcessId()))
4304         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Failed attach as sponsor process to executable '%ls' on port %u, too many sponsored processes attached already or zenserver is unresponsive", *ExecutablePath, InSettings.DesiredPort)
4308 Если (InSettings.bIsDefaultDataPath && InSettings.bIsDefaultSharedRunContext)
4310   Вызывает GConfig->SetString(TEXT("/Script/UnrealEd.ZenServerSettings"), TEXT("InUseDefaultDataPath"), *InSettings.DataPath, GEditorSettingsIni)
4313 Объявляет — FStringView HostName = TEXT("[::1]");
4314 Записывает в OutEndpoint значение FZenServiceEndpoint(HostName, InSettings.DesiredPort)
4316 Объявляет — ZenLockFileData RunningLockFileState = ZenLockFileData::ReadCbLockFile(*LockFilePath);
4317 Если (!RunningLockFileState.IsValid)
4319   Возвращает false
4321 Если (!RunningLockFileState.IsReady)
4323   Возвращает false
4326 Записывает в OutEndpoint значение FZenServiceEndpoint(HostName, RunningLockFileState.EffectivePort)
4327 Возвращает true
```

<a id="sym-995287"></a>

## UE::Zen::FZenServiceInstance::GetCacheStats

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4331 · function

```
bool UE::Zen::FZenServiceInstance::GetCacheStats(FZenCacheStats & Stats)
```

AST · строки 4331–4382

```
4334 Объявляет — TUniqueLock Lock(LastCacheStatsMutex);
4336 Если ( CacheStatsRequest.IsReady() == true )
4338   Записывает в LastCacheStats значение CacheStatsRequest.Get()
4339   Записывает в LastCacheStatsTime значение FPlatformTime::Cycles64()
4341   Вызывает CacheStatsRequest.Reset()
4345 Записывает в Stats значение LastCacheStats
4347 Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
4348 Объявляет — constexpr double MinTimeBetweenRequestsInSeconds = 0.5;
4349 Объявляет — const double DeltaTimeInSeconds = FPlatformTime::ToSeconds64(CurrentTime - LastCacheStatsTime);
4351 Если (CacheStatsRequest.IsValid() || DeltaTimeInSeconds <= MinTimeBetweenRequestsInSeconds)
4353   Возвращает Stats.bIsValid
4357 Ветка препроцессора — #if WITH_EDITOR
4358   Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::LargeThreadPool;
4359   Ветка препроцессора — #else
4360     Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::ThreadPool;
4363 Записывает в CacheStatsRequest значение Async(ThreadPool, [&Endpoint = Endpoint] { UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS); TArray64<uint8> GetBuffer; FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/stats/z$"), &GetBuffer, Zen::EContentType::CbObject); FZenCacheStats Stats; if (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200) { FCbFieldView RootView(GetBuffer.GetData()); Stats.bIsValid = LoadFromCompactBinary(RootView, Stats); } return Stats; })
4381 Возвращает Stats.bIsValid
```

<a id="sym-995288"></a>

## UE::Zen::FZenServiceInstance::GetCacheStats::__anon4cbdaaa60802

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4364 · function

```
UE::Zen::FZenServiceInstance::GetCacheStats::__anon4cbdaaa60802
```

Лямбда AST · строки 4364–4379

```
4363 Захват лямбды — [&Endpoint = Endpoint]
4365 Объявляет — UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS);
4367 Объявляет — TArray64<uint8> GetBuffer;
4368 Объявляет — FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/stats/z$"), &GetBuffer, Zen::EContentType::CbObject);
4370 Объявляет — FZenCacheStats Stats;
4372 Если (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200)
4374   Объявляет — FCbFieldView RootView(GetBuffer.GetData());
4375   Записывает в Stats.bIsValid значение LoadFromCompactBinary(RootView, Stats)
4378 Возвращает Stats
```

<a id="sym-995289"></a>

## UE::Zen::FZenServiceInstance::GetProjectStats

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4385 · function

```
bool UE::Zen::FZenServiceInstance::GetProjectStats(FZenProjectStats & Stats)
```

AST · строки 4385–4436

```
4388 Объявляет — TUniqueLock Lock(LastProjectStatsMutex);
4390 Если ( ProjectStatsRequest.IsReady() == true )
4392   Записывает в LastProjectStats значение ProjectStatsRequest.Get()
4393   Записывает в LastProjectStatsTime значение FPlatformTime::Cycles64()
4395   Вызывает ProjectStatsRequest.Reset()
4399 Записывает в Stats значение LastProjectStats
4401 Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
4402 Объявляет — constexpr double MinTimeBetweenRequestsInSeconds = 0.5;
4403 Объявляет — const double DeltaTimeInSeconds = FPlatformTime::ToSeconds64(CurrentTime - LastProjectStatsTime);
4405 Если (ProjectStatsRequest.IsValid() || DeltaTimeInSeconds <= MinTimeBetweenRequestsInSeconds)
4407   Возвращает Stats.bIsValid
4411 Ветка препроцессора — #if WITH_EDITOR
4412   Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::LargeThreadPool;
4413   Ветка препроцессора — #else
4414     Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::ThreadPool;
4417 Записывает в ProjectStatsRequest значение Async(ThreadPool, [&Endpoint = Endpoint] { UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS); TArray64<uint8> GetBuffer; FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/stats/prj"), &GetBuffer, Zen::EContentType::CbObject); FZenProjectStats Stats; if (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200) { FCbFieldView RootView(GetBuffer.GetData()); Stats.bIsValid = LoadFromCompactBinary(RootView, Stats); } return Stats; })
4435 Возвращает Stats.bIsValid
```

<a id="sym-995290"></a>

## UE::Zen::FZenServiceInstance::GetProjectStats::__anon4cbdaaa60902

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4418 · function

```
UE::Zen::FZenServiceInstance::GetProjectStats::__anon4cbdaaa60902
```

Лямбда AST · строки 4418–4433

```
4417 Захват лямбды — [&Endpoint = Endpoint]
4419 Объявляет — UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS);
4421 Объявляет — TArray64<uint8> GetBuffer;
4422 Объявляет — FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/stats/prj"), &GetBuffer, Zen::EContentType::CbObject);
4424 Объявляет — FZenProjectStats Stats;
4426 Если (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200)
4428   Объявляет — FCbFieldView RootView(GetBuffer.GetData());
4429   Записывает в Stats.bIsValid значение LoadFromCompactBinary(RootView, Stats)
4432 Возвращает Stats
```

<a id="sym-995291"></a>

## UE::Zen::FZenServiceInstance::GetGCStatus

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4439 · function

```
bool UE::Zen::FZenServiceInstance::GetGCStatus(FGCStatus & Status)
```

AST · строки 4439–4492

```
4441 Вызывает check(IsInGameThread())
4444 Если (GCStatusRequest.IsReady() == true )
4446   Записывает в LastGCStatus значение GCStatusRequest.Get()
4447   Записывает в LastGCStatusTime значение FPlatformTime::Cycles64()
4449   Вызывает GCStatusRequest.Reset()
4453 Если (LastGCStatus.IsSet())
4455   Записывает в Status значение LastGCStatus.GetValue()
4458 Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
4459 Объявляет — constexpr double MinTimeBetweenRequestsInSeconds = 0.5;
4460 Объявляет — const double DeltaTimeInSeconds = FPlatformTime::ToSeconds64(CurrentTime - LastGCStatusTime);
4462 Если (!GCStatusRequest.IsValid() && DeltaTimeInSeconds > MinTimeBetweenRequestsInSeconds)
4464   Ветка препроцессора — #if WITH_EDITOR
4465     Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::LargeThreadPool;
4466     Ветка препроцессора — #else
4467       Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::ThreadPool;
4470   Записывает в GCStatusRequest значение Async(ThreadPool, [this] { UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS); TArray64<uint8> GetBuffer; FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/admin/gc"), &GetBuffer, Zen::EContentType::CbObject); TOptional<FGCStatus> GCStatus; if (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200) { FCbObjectView RootObjectView(GetBuffer.GetData()); GCStatus.Emplace(); GCStatus->Description = FString(RootObjectView["Status"].AsString()); } return GCStatus; })
4491 Возвращает LastGCStatus.IsSet()
```

<a id="sym-995292"></a>

## UE::Zen::FZenServiceInstance::GetGCStatus::__anon4cbdaaa60a02

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4471 · function

```
UE::Zen::FZenServiceInstance::GetGCStatus::__anon4cbdaaa60a02
```

Лямбда AST · строки 4471–4488

```
4470 Захват лямбды — [this]
4472 Объявляет — UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS);
4474 Объявляет — TArray64<uint8> GetBuffer;
4475 Объявляет — FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/admin/gc"), &GetBuffer, Zen::EContentType::CbObject);
4477 Объявляет — TOptional<FGCStatus> GCStatus;
4479 Если (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200)
4481   Объявляет — FCbObjectView RootObjectView(GetBuffer.GetData());
4483   Вызывает GCStatus.Emplace()
4484   Записывает в GCStatus->Description значение FString(RootObjectView["Status"].AsString())
4487 Возвращает GCStatus
```

<a id="sym-995293"></a>

## UE::Zen::FZenServiceInstance::RequestGC

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4495 · function

```
bool UE::Zen::FZenServiceInstance::RequestGC(const bool * OverrideCollectSmallObjects,const uint32 * OverrideMaxCacheDuration)
```

AST · строки 4495–4526

```
4497 Объявляет — UE::Zen::FZenHttpRequest Request(Endpoint, /*bLogErrors*/ false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS);
4499 Объявляет — TCHAR Separators[] = {TEXT('?'), TEXT('&')};
4500 Объявляет — int32 SeparatorIndex = 0;
4501 Объявляет — TStringBuilder<128> Query;
4502 Операция — Query << TEXTVIEW("/admin/gc")
4504 Если (OverrideCollectSmallObjects)
4506   Операция — Query << Separators[SeparatorIndex] << TEXT("smallobjects=") << ::LexToString(*OverrideCollectSmallObjects)
4507   Записывает в SeparatorIndex значение FMath::Min(SeparatorIndex + 1, (int32)UE_ARRAY_COUNT(Separators))
4510 Если (OverrideMaxCacheDuration)
4512   Операция — Query << Separators[SeparatorIndex] << TEXT("maxcacheduration=") << ::LexToString(*OverrideMaxCacheDuration)
4513   Записывает в SeparatorIndex значение FMath::Min(SeparatorIndex + 1, (int32)UE_ARRAY_COUNT(Separators))
4516 Объявляет — FZenHttpRequest::Result Result = Request.PerformBlockingPost(Query, FMemoryView());
4518 Если (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200)
4520   Объявляет — FCbObjectView ResponseObject = FCbObjectView(Request.GetResponseBuffer().GetData());
4521   Объявляет — FUtf8StringView ResponseStatus = ResponseObject["status"].AsString();
4523   Возвращает (ResponseStatus == "Started") || (ResponseStatus == "Running")
4525 Возвращает false
```

<a id="sym-995294"></a>

## UE::Zen::FZenServiceInstance::GatherAnalytics

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4529 · function

```
bool UE::Zen::FZenServiceInstance::GatherAnalytics(TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 4529–4779

```
4531 Объявляет — FZenCacheStats ZenCacheStats;
4532 Объявляет — FZenProjectStats ZenProjectStats;
4534 Если (GetCacheStats(ZenCacheStats) == false)
4535   Возвращает false
4537 Если (GetProjectStats(ZenProjectStats) == false)
4538   Возвращает false
4540 Объявляет — const FString BaseName = TEXT("Zen_");
4543 Объявляет — FString AttrName = BaseName + TEXT("Enabled");
4544 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.bIsValid && ZenProjectStats.bIsValid)
4549 Объявляет — FString AttrName = BaseName + TEXT("Cache_Size_Disk");
4550 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.Size.Disk)
4554 Объявляет — FString AttrName = BaseName + TEXT("Cache_Size_Memory");
4555 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.Size.Memory)
4559 Объявляет — FString AttrName = BaseName + TEXT("Cache_Hits");
4560 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.Hits)
4564 Объявляет — FString AttrName = BaseName + TEXT("Cache_Misses");
4565 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.Misses)
4569 Объявляет — FString AttrName = BaseName + TEXT("Cache_Writes");
4570 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.Writes)
4574 Объявляет — FString AttrName = BaseName + TEXT("Cache_HitRatio");
4575 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.HitRatio)
4579 Объявляет — FString AttrName = BaseName + TEXT("Cache_Cas_Hits");
4580 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.CidHits)
4584 Объявляет — FString AttrName = BaseName + TEXT("Cache_Cas_Misses");
4585 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.CidMisses)
4589 Объявляет — FString AttrName = BaseName + TEXT("Cache_Cas_Writes");
4590 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.CidWrites)
4594 Объявляет — FString AttrName = BaseName + TEXT("Cache_Requests");
4595 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Request.Count)
4599 Объявляет — FString AttrName = BaseName + TEXT("Cache_BadRequests");
4600 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.General.BadRequestCount)
4605 Объявляет — FString AttrName = BaseName + TEXT("Cache_Requests_Count");
4606 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Request.Count)
4610 Объявляет — FString AttrName = BaseName + TEXT("Cache_Requests_RateMean");
4611 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Request.RateMean)
4615 Объявляет — FString AttrName = BaseName + TEXT("Cache_Requests_TAverage");
4616 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Request.TAverage)
4620 Объявляет — FString AttrName = BaseName + TEXT("Cache_Requests_TMin");
4621 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Request.TMin)
4625 Объявляет — FString AttrName = BaseName + TEXT("Cache_Requests_TMax");
4626 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Request.TMax)
4630 Объявляет — FString AttrName = BaseName + TEXT("Cache_TotalUploadedMB");
4631 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Upstream.TotalUploadedMB)
4635 Объявляет — FString AttrName = BaseName + TEXT("Upstream_TotalDownloadedMB");
4636 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Upstream.TotalDownloadedMB)
4640 Объявляет — FString AttrName = BaseName + TEXT("Upstream_TotalUploadedMB");
4641 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.Upstream.TotalUploadedMB)
4645 Объявляет — FString AttrName = BaseName + TEXT("Upstream_Requests_Count");
4646 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.UpstreamRequest.Count)
4649 Объявляет — FString AttrName = BaseName + TEXT("Upstream_Requests_RateMean");
4650 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.UpstreamRequest.RateMean)
4653 Объявляет — FString AttrName = BaseName + TEXT("Upstream_Requests_TAverage");
4654 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.UpstreamRequest.TAverage)
4657 Объявляет — FString AttrName = BaseName + TEXT("Upstream_Requests_TMin");
4658 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.UpstreamRequest.TMin)
4661 Объявляет — FString AttrName = BaseName + TEXT("Upstream_Requests_TMax");
4662 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.UpstreamRequest.TMax)
4666 Объявляет — FString AttrName = BaseName + TEXT("Cas_Size_Large");
4667 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.CID.Size.Large)
4671 Объявляет — FString AttrName = BaseName + TEXT("Cas_Size_Small");
4672 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.CID.Size.Small)
4676 Объявляет — FString AttrName = BaseName + TEXT("Cas_Size_Tiny");
4677 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.CID.Size.Tiny)
4681 Объявляет — FString AttrName = BaseName + TEXT("Cas_Size_Total");
4682 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenCacheStats.CID.Size.Total)
4687 Объявляет — FString AttrName = BaseName + TEXT("Project_Size_Disk");
4688 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Size.Disk)
4692 Объявляет — FString AttrName = BaseName + TEXT("Project_Size_Memory");
4693 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Size.Memory)
4697 Объявляет — FString AttrName = BaseName + TEXT("Project_WriteCount");
4698 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Project.WriteCount)
4702 Объявляет — FString AttrName = BaseName + TEXT("Project_ReadCount");
4703 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Project.ReadCount)
4707 Объявляет — FString AttrName = BaseName + TEXT("Project_DeleteCount");
4708 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Project.DeleteCount)
4712 Объявляет — FString AttrName = BaseName + TEXT("Project_Oplog_WriteCount");
4713 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Oplog.WriteCount)
4717 Объявляет — FString AttrName = BaseName + TEXT("Project_Oplog_ReadCount");
4718 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Oplog.ReadCount)
4722 Объявляет — FString AttrName = BaseName + TEXT("Project_Oplog_DeleteCount");
4723 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Oplog.DeleteCount)
4727 Объявляет — FString AttrName = BaseName + TEXT("Project_Op_Hits");
4728 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Op.HitCount)
4732 Объявляет — FString AttrName = BaseName + TEXT("Project_Op_Misses");
4733 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Op.MissCount)
4737 Объявляет — FString AttrName = BaseName + TEXT("Project_Op_Writes");
4738 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Op.WriteCount)
4742 Объявляет — FString AttrName = BaseName + TEXT("Project_Chunk_Hits");
4743 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Chunk.HitCount)
4747 Объявляет — FString AttrName = BaseName + TEXT("Project_Chunk_Misses");
4748 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Chunk.MissCount)
4752 Объявляет — FString AttrName = BaseName + TEXT("Project_Chunk_Writes");
4753 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.Chunk.WriteCount)
4757 Объявляет — FString AttrName = BaseName + TEXT("Project_Requests");
4758 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.RequestCount)
4762 Объявляет — FString AttrName = BaseName + TEXT("Project_BadRequests");
4763 Вызывает Attributes.Emplace(MoveTemp(AttrName), ZenProjectStats.General.BadRequestCount)
4767 Объявляет — FString AttrName = BaseName + TEXT("Project_Op_HitRatio");
4768 Объявляет — double Total = static_cast<double>(ZenProjectStats.General.Op.HitCount + ZenProjectStats.General.Op.MissCount);
4769 Вызывает Attributes.Emplace(MoveTemp(AttrName), Total > 0 ? static_cast<double>(ZenProjectStats.General.Op.HitCount) / Total : 0.0)
4773 Объявляет — FString AttrName = BaseName + TEXT("Project_Chunk_HitRatio");
4774 Объявляет — double Total = static_cast<double>(ZenProjectStats.General.Chunk.HitCount + ZenProjectStats.General.Chunk.MissCount);
4775 Вызывает Attributes.Emplace(MoveTemp(AttrName), Total > 0 ? static_cast<double>(ZenProjectStats.General.Chunk.HitCount) / Total : 0.0)
4778 Возвращает true
```

<a id="sym-995295"></a>

## UE::Zen::FZenServiceInstance::GetWorkspaces

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4782 · function

```
bool UE::Zen::FZenServiceInstance::GetWorkspaces(FZenWorkspaces & Workspaces) const
```

AST · строки 4782–4855

```
4784 Ветка препроцессора — #if WITH_EDITOR
4785   Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::LargeThreadPool;
4786   Ветка препроцессора — #else
4787     Объявляет — EAsyncExecution ThreadPool = EAsyncExecution::ThreadPool;
4790 Записывает в WorkspacesRequest значение Async(ThreadPool, [&Endpoint = Endpoint] { UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS); FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/ws"), nullptr, Zen::EContentType::CbObject); FZenWorkspaces Workspaces; if (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200) { FMemoryReaderView Reader(Request.GetResponseBuffer()); FCbObject ResponseObj = LoadCompactBinary(Reader).AsObject(); FCbArrayView WorkspacesArray = ResponseObj["workspaces"].AsArrayView(); for (FCbFieldView WorkspaceField : WorkspacesArray) { FCbObjectView WorkspaceObject = WorkspaceField.AsObjectView(); FZenWorkspaces::Workspace Workspace = { .Id = *WriteToString<64>(WorkspaceObject["id"].AsObjectId()), .BaseDir = FString(WorkspaceObject["root_path"].AsString()), .bDynamicShare = WorkspaceObject["allow_share_creation_from_http"].AsBool() }; if (!Workspace.Id.IsEmpty()) { FCbArrayView WorkspaceShares = WorkspaceObject["shares"].AsArrayView(); UE_LOGF(LogZenServiceInstance, Warning, "Number of shares %lld", WorkspaceShares.Num()); for (int32 Idx = 0; Idx < WorkspaceShares.Num(); ++Idx) { UE_LOGF(LogZenServiceInstance, Warning, "Iterating through share %d", Idx); } for (FCbFieldView ShareField : WorkspaceShares) { FCbObjectView ShareObject = ShareField.AsObjectView(); FZenWorkspaces::Share Share = { .Id = *WriteToString<64>(ShareObject["id"].AsObjectId()), .Dir = FString(ShareObject["share_path"].AsString()), .Alias = FString(ShareObject["alias"].AsString()) }; if (!Share.Id.IsEmpty()) { Workspace.WorkspaceShares.Add(Share); } } Workspaces.ZenWorkspaces.Add(Workspace); } } Workspaces.bIsValid = true; } return Workspaces; })
4851 Вызывает WorkspacesRequest.Wait()
4853 Записывает в Workspaces значение WorkspacesRequest.Get()
4854 Возвращает Workspaces.bIsValid
```

<a id="sym-995296"></a>

## UE::Zen::FZenServiceInstance::GetWorkspaces::__anon4cbdaaa60b02

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4791 · function

```
UE::Zen::FZenServiceInstance::GetWorkspaces::__anon4cbdaaa60b02
```

Лямбда AST · строки 4791–4849

```
4790 Захват лямбды — [&Endpoint = Endpoint]
4792 Объявляет — UE::Zen::FZenHttpRequest Request(Endpoint, false, DefaultSmallOperationConnectTimeoutMS, DefaultSmallOperationTimeoutMS);
4794 Объявляет — FZenHttpRequest::Result Result = Request.PerformBlockingDownload(TEXTVIEW("/ws"), nullptr, Zen::EContentType::CbObject);
4796 Объявляет — FZenWorkspaces Workspaces;
4798 Если (Result == Zen::FZenHttpRequest::Result::Success && Request.GetResponseCode() == 200)
4800   Объявляет — FMemoryReaderView Reader(Request.GetResponseBuffer());
4801   Объявляет — FCbObject ResponseObj = LoadCompactBinary(Reader).AsObject();
4803   Объявляет — FCbArrayView WorkspacesArray = ResponseObj["workspaces"].AsArrayView();
4804   Перебор — for (FCbFieldView WorkspaceField : WorkspacesArray)
4806     Объявляет — FCbObjectView WorkspaceObject = WorkspaceField.AsObjectView();
4808     Объявляет — FZenWorkspaces::Workspace Workspace = { .Id = *WriteToString<64>(WorkspaceObject["id"].AsObjectId()), .BaseDir = FString(WorkspaceObject["root_path"].AsString()), .bDynamicShare = WorkspaceObject["allow_share_creation_from_http"].AsBool() };
4814     Если (!Workspace.Id.IsEmpty())
4816       Объявляет — FCbArrayView WorkspaceShares = WorkspaceObject["shares"].AsArrayView();
4818       Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Number of shares %lld", WorkspaceShares.Num())
4820       Цикл — for (int32 Idx = 0; Idx < WorkspaceShares.Num(); ++Idx)
4822         Вызывает UE_LOGF(LogZenServiceInstance, Warning, "Iterating through share %d", Idx)
4825       Перебор — for (FCbFieldView ShareField : WorkspaceShares)
4827         Объявляет — FCbObjectView ShareObject = ShareField.AsObjectView();
4829         Объявляет — FZenWorkspaces::Share Share = { .Id = *WriteToString<64>(ShareObject["id"].AsObjectId()), .Dir = FString(ShareObject["share_path"].AsString()), .Alias = FString(ShareObject["alias"].AsString()) };
4835         Если (!Share.Id.IsEmpty())
4837           Вызывает Workspace.WorkspaceShares.Add(Share)
4841       Вызывает Workspaces.ZenWorkspaces.Add(Workspace)
4845   Записывает в Workspaces.bIsValid значение true
4848 Возвращает Workspaces
```

<a id="sym-995297"></a>

## UE::Zen::FZenServiceInstance::GetWorkspaceCount

Source/Developer/Zen/Private/ZenServerInterface.cpp, строка 4858 · function

```
int32 UE::Zen::FZenServiceInstance::GetWorkspaceCount() const
```

AST · строки 4858–4867

```
4860 Объявляет — FZenWorkspaces Workspaces;
4861 Если (!GetWorkspaces(Workspaces))
4863   Возвращает 0
4866 Возвращает Workspaces.ZenWorkspaces.Num()
```

<a id="sym-995298"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/ZenServerState.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenServiceState,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995299"></a>

## GetPidStatus

Source/Developer/Zen/Private/ZenServerState.cpp, строка 35 · function

```
char GetPidStatus(int Pid)
```

AST · строки 35–58

```
37 Объявляет — TAnsiStringBuilder<128> StatPath;
38 Вызывает StatPath.Appendf("/proc/%d/stat", Pid)
39 Объявляет — FILE* StatFile = fopen(*StatPath, "r");
40 Если (StatFile)
42   Объявляет — char Buffer[5120];
43   Объявляет — int Size = fread(Buffer, 1, 5120 - 1, StatFile);
44   Вызывает fclose(StatFile)
45   Если (Size > 0)
47     Записывает в Buffer[Size] значение 0
48     Объявляет — char* ScanPtr = strrchr(Buffer, ')');
49     Если (ScanPtr && ScanPtr[1] != '\0')
51       Обновляет ScanPtr операцией += с 2
52       Объявляет — char State = *ScanPtr;
53       Возвращает State
57 Возвращает 0
```

<a id="sym-995300"></a>

## IsZombieProcess

Source/Developer/Zen/Private/ZenServerState.cpp, строка 61 · function

```
bool IsZombieProcess(int pid)
```

AST · строки 61–69

```
63 Объявляет — char Status = GetPidStatus(pid);
64 Если (Status == 'Z' || Status == 0)
66   Возвращает true
68 Возвращает false
```

<a id="sym-995301"></a>

## IsZombieProcess

Source/Developer/Zen/Private/ZenServerState.cpp, строка 75 · function

```
bool IsZombieProcess(int pid)
```

AST · строки 75–92

```
77 Объявляет — struct kinfo_proc Info;
78 Объявляет — int Mib[4] = { CTL_KERN, KERN_PROC, KERN_PROC_PID, pid };
79 Объявляет — size_t InfoSize = sizeof Info;
81 Объявляет — int Res = sysctl(Mib, 4, &Info, &InfoSize, NULL, 0);
82 Если (Res != 0)
84   Возвращает false
86 Если (Info.kp_proc.p_stat == SZOMB)
89   Возвращает true
91 Возвращает false
```

<a id="sym-995302"></a>

## ZenServerState::IsProcessRunning

Source/Developer/Zen/Private/ZenServerState.cpp, строка 97 · function

```
bool ZenServerState::IsProcessRunning(uint32 Pid)
```

AST с фрагментами · строки 97–161

```
99 Если (Pid == 0)
101   Возвращает false
103 Ветка препроцессора — #if PLATFORM_WINDOWS
104   Объявляет — HANDLE Handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, (DWORD)Pid);
106   Если (!Handle)
108     Объявляет — DWORD Error = GetLastError();
110     Если (Error == ERROR_INVALID_PARAMETER)
112       Возвращает false
114     Иначе
114       Если (Error == ERROR_ACCESS_DENIED)
117         Возвращает true
119     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to open running process %d: %d, assuming it is not running", Pid, Error)
120     Возвращает false
122   Операция — ON_SCOPE_EXIT{ CloseHandle(Handle); }
124   Объявляет — DWORD ExitCode = 0;
125   Если (GetExitCodeProcess(Handle, &ExitCode) == 0)
127     Объявляет — DWORD Error = GetLastError();
128     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to get running process exit code %d: %d, assuming it is still running", Pid, Error)
129     Возвращает true
131   Иначе
131     Если (ExitCode == STILL_ACTIVE)
133       Возвращает true
136   Возвращает false
138   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
139     Объявляет — int Res = kill(pid_t(Pid), 0);
140     Если (Res == 0)
142       Если (IsZombieProcess(Pid))
144         Возвращает false
146       Возвращает true
148     Объявляет — int Error = errno;
149     Если (Error == EPERM)
151       Вызывает UE_LOGF(LogZenServiceState, Warning, "No permission to signal running process %d: %d, assuming it is running", Pid, Error)
152       Возвращает true
154     Иначе
154       Если (Error == ESRCH)
156         Возвращает false
158     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to signal running process %d: %d, assuming it is running", Pid, Error)
159     Возвращает true
```

<a id="sym-995303"></a>

## ZenServerState::Terminate

Source/Developer/Zen/Private/ZenServerState.cpp, строка 163 · function

```
bool ZenServerState::Terminate(uint32 Pid)
```

AST с фрагментами · строки 163–211

```
165 Ветка препроцессора — #if PLATFORM_WINDOWS
166   Объявляет — HANDLE Handle = OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, (DWORD)Pid);
167   Если (Handle == NULL)
169     Объявляет — DWORD Error = GetLastError();
171     Если (Error != ERROR_INVALID_PARAMETER)
173       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to open running process for terminate %d: %d", Pid, Error)
174       Возвращает false
176     Возвращает true
178   Операция — ON_SCOPE_EXIT{ CloseHandle(Handle); }
180   Объявляет — BOOL bTerminated = TerminateProcess(Handle, 0);
181   Если (!bTerminated)
183     Объявляет — DWORD Error = GetLastError();
184     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to terminate running process %d: %d", Pid, Error)
185     Возвращает false
187   Объявляет — DWORD WaitResult = WaitForSingleObject(Handle, 15000);
188   Объявляет — BOOL bSuccess = (WaitResult == WAIT_OBJECT_0) || (WaitResult == WAIT_ABANDONED_0);
189   Если (!bSuccess)
191     Если (WaitResult == WAIT_FAILED)
193       Объявляет — DWORD Error = GetLastError();
194       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to wait for terminated process %d: %d", Pid, Error)
196     Возвращает false
198   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
199     Объявляет — int Res = kill(pid_t(Pid), SIGKILL);
200     Если (Res != 0)
202       Объявляет — int LastError = errno;
203       Если (LastError != ESRCH)
205         Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to terminate running process %d: %d", Pid, LastError)
206         Возвращает false
210 Возвращает true
```

<a id="sym-995304"></a>

## ZenServerState::FindRunningProcessId

Source/Developer/Zen/Private/ZenServerState.cpp, строка 213 · function

```
bool ZenServerState::FindRunningProcessId(const TCHAR * ExecutablePath,uint32 * OutPid)
```

AST · строки 213–233

```
215 Объявляет — FString NormalizedExecutablePath(ExecutablePath);
216 Вызывает FPaths::NormalizeFilename(NormalizedExecutablePath)
217 Объявляет — FPlatformProcess::FProcEnumerator ProcIter;
218 Цикл с условием — while (ProcIter.MoveNext())
220   Объявляет — FPlatformProcess::FProcEnumInfo ProcInfo = ProcIter.GetCurrent();
221   Объявляет — FString Candidate = ProcInfo.GetFullPath();
222   Вызывает FPaths::NormalizeFilename(Candidate)
223   Если (Candidate == NormalizedExecutablePath)
225     Если (OutPid)
227       Записывает в *OutPid значение ProcInfo.GetPID()
229     Возвращает true
232 Возвращает false
```

<a id="sym-995305"></a>

## ZenServerState::ZenServerState

Source/Developer/Zen/Private/ZenServerState.cpp, строка 235 · function

```
ZenServerState::ZenServerState(bool ReadOnly)
```

AST · строки 235–288

```
236 Инициализирует — : m_hMapFile(nullptr) , m_Data(nullptr)
239 Объявляет — size_t MapSize = m_MaxEntryCount * sizeof(ZenServerEntry);
241 Ветка препроцессора — #if PLATFORM_WINDOWS
242   Объявляет — DWORD DesiredAccess = ReadOnly ? FILE_MAP_READ : (FILE_MAP_READ | FILE_MAP_WRITE);
243   Объявляет — HANDLE hMap = OpenFileMapping(DesiredAccess, 0, L"Global\\ZenMap");
244   Если (hMap == NULL)
246     Записывает в hMap значение OpenFileMapping(DesiredAccess, 0, L"Local\\ZenMap")
249   Если (hMap == NULL)
251     Завершает вызов без значения
254   Объявляет — void* pBuf = MapViewOfFile(hMap, // handle to map object DesiredAccess, // read permission 0, // offset high 0, // offset low MapSize);
260   Если (pBuf == NULL)
262     Вызывает CloseHandle(hMap)
263     Завершает вызов без значения
265   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
266     Объявляет — int OFlag = ReadOnly ? (O_RDONLY) : (O_RDWR | O_CREAT);
267     Объявляет — int Fd = shm_open("/UnrealEngineZen", OFlag, 0666);
268     Если (Fd < 0)
270       Завершает вызов без значения
272     Объявляет — void* hMap = (void*)intptr_t(Fd);
274     Объявляет — int Prot = ReadOnly ? PROT_READ : (PROT_WRITE | PROT_READ);
275     Объявляет — void* pBuf = mmap(nullptr, MapSize, Prot, MAP_SHARED, Fd, 0);
276     Если (pBuf == MAP_FAILED)
278       Вызывает close(Fd)
279       Завершает вызов без значения
283 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_UNIX || PLATFORM_MAC
284   Записывает в m_hMapFile значение hMap
285   Записывает в m_Data значение reinterpret_cast<ZenServerEntry*>(pBuf)
287 Записывает в m_IsReadOnly значение ReadOnly
```

<a id="sym-995306"></a>

## ZenServerState::~ZenServerState

Source/Developer/Zen/Private/ZenServerState.cpp, строка 290 · function

```
ZenServerState::~ZenServerState()
```

AST · строки 290–313

```
292 Ветка препроцессора — #if PLATFORM_WINDOWS
293   Если (m_Data)
295     Вызывает UnmapViewOfFile(m_Data)
298   Если (m_hMapFile)
300     Вызывает CloseHandle(m_hMapFile)
302   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
303     Если (m_Data != nullptr)
305       Вызывает munmap((void*)m_Data, m_MaxEntryCount * sizeof(ZenServerEntry))
308     Объявляет — int Fd = int(intptr_t(m_hMapFile));
309     Вызывает close(Fd)
311 Записывает в m_hMapFile значение nullptr
312 Записывает в m_Data значение nullptr
```

<a id="sym-995307"></a>

## ZenServerState::LookupByDesiredListenPortInternal

Source/Developer/Zen/Private/ZenServerState.cpp, строка 315 · function

```
const ZenServerState::ZenServerEntry * ZenServerState::LookupByDesiredListenPortInternal(int Port) const
```

AST · строки 315–335

```
317 Если (m_Data == nullptr)
319   Возвращает nullptr
322 Цикл — for (int i = 0; i < m_MaxEntryCount; ++i)
324   Если (m_Data[i].DesiredListenPort.load(std::memory_order_relaxed) == Port)
326     Объявляет — const ZenServerState::ZenServerEntry* Entry = &m_Data[i];
327     Если (IsProcessRunning((uint32)Entry->Pid.load(std::memory_order_relaxed)))
329       Возвращает Entry
334 Возвращает nullptr
```

<a id="sym-995308"></a>

## ZenServerState::LookupByDesiredListenPort

Source/Developer/Zen/Private/ZenServerState.cpp, строка 337 · function

```
const ZenServerState::ZenServerEntry * ZenServerState::LookupByDesiredListenPort(int Port) const
```

Возвращает результат LookupByDesiredListenPortInternal с аргументами Port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает LookupByDesiredListenPortInternal(Port)
```

<a id="sym-995309"></a>

## ZenServerState::LookupByDesiredListenPort

Source/Developer/Zen/Private/ZenServerState.cpp, строка 342 · function

```
ZenServerState::ZenServerEntry * ZenServerState::LookupByDesiredListenPort(int Port)
```

AST · строки 342–346

```
344 Вызывает check(!m_IsReadOnly)
345 Возвращает const_cast<ZenServerState::ZenServerEntry*>(LookupByDesiredListenPortInternal(Port))
```

<a id="sym-995310"></a>

## ZenServerState::LookupByEffectiveListenPortInternal

Source/Developer/Zen/Private/ZenServerState.cpp, строка 348 · function

```
const ZenServerState::ZenServerEntry * ZenServerState::LookupByEffectiveListenPortInternal(int Port) const
```

AST · строки 348–368

```
350 Если (m_Data == nullptr)
352   Возвращает nullptr
355 Цикл — for (int i = 0; i < m_MaxEntryCount; ++i)
357   Объявляет — const ZenServerState::ZenServerEntry* Entry = &m_Data[i];
358   Если (Entry->EffectiveListenPort.load(std::memory_order_relaxed) == Port)
360     Если (IsProcessRunning((uint32)Entry->Pid.load(std::memory_order_relaxed)))
362       Возвращает Entry
367 Возвращает nullptr
```

<a id="sym-995311"></a>

## ZenServerState::LookupByEffectiveListenPort

Source/Developer/Zen/Private/ZenServerState.cpp, строка 370 · function

```
const ZenServerState::ZenServerEntry * ZenServerState::LookupByEffectiveListenPort(int Port) const
```

Возвращает результат LookupByEffectiveListenPortInternal с аргументами Port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает LookupByEffectiveListenPortInternal(Port)
```

<a id="sym-995312"></a>

## ZenServerState::LookupByEffectiveListenPort

Source/Developer/Zen/Private/ZenServerState.cpp, строка 375 · function

```
ZenServerState::ZenServerEntry * ZenServerState::LookupByEffectiveListenPort(int Port)
```

AST · строки 375–379

```
377 Вызывает check(!m_IsReadOnly)
378 Возвращает const_cast<ZenServerState::ZenServerEntry*>(LookupByEffectiveListenPortInternal(Port))
```

<a id="sym-995313"></a>

## ZenServerState::LookupByPid

Source/Developer/Zen/Private/ZenServerState.cpp, строка 381 · function

```
const ZenServerState::ZenServerEntry * ZenServerState::LookupByPid(uint32 Pid) const
```

AST · строки 381–401

```
383 Если (m_Data == nullptr)
385   Возвращает nullptr
388 Цикл — for (int i = 0; i < m_MaxEntryCount; ++i)
390   Объявляет — const ZenServerState::ZenServerEntry* Entry = &m_Data[i];
391   Если (m_Data[i].Pid.load(std::memory_order_relaxed) == Pid)
393     Если (IsProcessRunning(Pid))
395       Возвращает Entry
400 Возвращает nullptr
```

<a id="sym-995314"></a>

## ZenServerState::ZenServerEntry::AddSponsorProcess

Source/Developer/Zen/Private/ZenServerState.cpp, строка 404 · function

```
bool ZenServerState::ZenServerEntry::AddSponsorProcess(uint32 PidToAdd)
```

Границы Ctags · строки 404–442

```
406 Объявляет — uint32_t ServerPid = Pid.load();
409 Объявляет — const FTimespan MaximumWaitForPickup = FTimespan::FromSeconds(2);
410 Объявляет — auto WaitForPickup = [&](uint32_t AddedSlotIndex) { FDateTime StartedWaitingForPickup = FDateTime::UtcNow(); while (SponsorPids[AddedSlotIndex] == PidToAdd) { FTimespan WaitForPickup = FDateTime::UtcNow() - StartedWaitingForPickup; if (WaitForPickup > MaximumWaitForPickup) { SponsorPids[AddedSlotIndex].compare_exchange_strong(PidToAdd, 0); return false; } if (!IsProcessRunning(ServerPid)) { SponsorPids[AddedSlotIndex].compare_exchange_strong(PidToAdd, 0); return false; } FPlatformProcess::Sleep(0.1f); } return true; };
429 Цикл — for (uint32_t SponsorIndex = 0; SponsorIndex < 8; SponsorIndex++)
431   Если (SponsorPids[SponsorIndex].load(std::memory_order_relaxed) == PidToAdd)
433     Возвращает WaitForPickup(SponsorIndex)
435   Объявляет — uint32_t Expected = 0;
436   Если (SponsorPids[SponsorIndex].compare_exchange_strong(Expected, PidToAdd))
438     Возвращает WaitForPickup(SponsorIndex)
441 Возвращает false
```

<a id="sym-995315"></a>

## ZenServerState::ZenServerEntry::AddSponsorProcess::__anon3a7ac7960102

Source/Developer/Zen/Private/ZenServerState.cpp, строка 410 · function

```
ZenServerState::ZenServerEntry::AddSponsorProcess::__anon3a7ac7960102(uint32_t AddedSlotIndex)
```

Лямбда AST · строки 410–428

```
410 Захват лямбды — [&]
411 Объявляет — FDateTime StartedWaitingForPickup = FDateTime::UtcNow();
412 Цикл с условием — while (SponsorPids[AddedSlotIndex] == PidToAdd)
414   Объявляет — FTimespan WaitForPickup = FDateTime::UtcNow() - StartedWaitingForPickup;
415   Если (WaitForPickup > MaximumWaitForPickup)
417     Вызывает SponsorPids[AddedSlotIndex].compare_exchange_strong(PidToAdd, 0)
418     Возвращает false
420   Если (!IsProcessRunning(ServerPid))
422     Вызывает SponsorPids[AddedSlotIndex].compare_exchange_strong(PidToAdd, 0)
423     Возвращает false
425   Вызывает FPlatformProcess::Sleep(0.1f)
427 Возвращает true
```

<a id="sym-995316"></a>

## ZenSharedEvent::ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.cpp, строка 444 · function

```
ZenSharedEvent::ZenSharedEvent(FStringView EventName)
```

AST · строки 444–448

```
445 Инициализирует — : m_EventName(EventName)
447 Вызывает check(m_EventName.Len() > 0)
```

<a id="sym-995317"></a>

## ZenSharedEvent::~ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.cpp, строка 449 · function

```
ZenSharedEvent::~ZenSharedEvent()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает Close()
```

<a id="sym-995318"></a>

## ZenSharedEvent::Create

Source/Developer/Zen/Private/ZenServerState.cpp, строка 454 · function

```
bool ZenSharedEvent::Create()
```

AST · строки 454–516

```
456 Ветка препроцессора — #if PLATFORM_WINDOWS
457   Вызывает check(m_EventHandle == NULL)
458   Объявляет — FString FullEventName = GetFullEventName();
459   Записывает в m_EventHandle значение (void*)CreateEventW(nullptr, true, false, *FullEventName)
460   Если (m_EventHandle == NULL)
462     Объявляет — DWORD LastError = GetLastError();
463     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed creating named event '%ls' (err: %d)", *FullEventName, LastError)
464     Возвращает false
466   Возвращает true
467   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
468     Вызывает check(m_Fd == -1)
469     Вызывает check(m_Semaphore == -1)
470     Объявляет — FAnsiString EventPath = GetEventPath();
472     Записывает в m_Fd значение open(*EventPath, O_RDWR | O_CREAT | O_CLOEXEC, 0666)
473     Если (m_Fd < 0)
475       Объявляет — int LastError = errno;
476       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to create named event '%s' (err: %d)", *EventPath, LastError)
477       Возвращает false
479     Вызывает fchmod(m_Fd, 0666)
482     Объявляет — key_t IpcKey = ftok(*EventPath, 1);
483     Если (IpcKey < 0)
485       Объявляет — int LastError = errno;
486       Вызывает close(m_Fd)
487       Записывает в m_Fd значение -1
488       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to create an SysV IPC key for named event '%s' (err: %d)", *EventPath, LastError)
489       Возвращает false
493     Записывает в m_Semaphore значение semget(IpcKey, 1, 0600 | IPC_CREAT)
494     Если (m_Semaphore < 0)
496       Объявляет — int LastError = errno;
497       Вызывает close(m_Fd)
498       Записывает в m_Fd значение -1
499       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed creating an SysV semaphore for named event '%s' (err: %d)", *EventPath, LastError)
500       Возвращает false
506     Объявляет — int LockResult = flock(m_Fd, LOCK_EX | LOCK_NB);
507     Если (LockResult == 0)
512       Вызывает semctl(m_Semaphore, 0, SETVAL, 1)
514     Возвращает true
```

<a id="sym-995319"></a>

## ZenSharedEvent::Exists

Source/Developer/Zen/Private/ZenServerState.cpp, строка 518 · function

```
bool ZenSharedEvent::Exists() const
```

AST · строки 518–558

```
520 Ветка препроцессора — #if PLATFORM_WINDOWS
521   Объявляет — FString FullEventName = GetFullEventName();
522   Объявляет — HANDLE EventHandle = OpenEventW(READ_CONTROL, false, *FullEventName);
523   Если (EventHandle == NULL)
525     Объявляет — DWORD LastError = GetLastError();
526     Если (LastError != ERROR_FILE_NOT_FOUND)
528       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed checking existance of named event '%ls' (err: %d)", *FullEventName, LastError)
530     Возвращает false
532   Иначе
534     Вызывает CloseHandle(EventHandle)
535     Возвращает false
537   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
538     Объявляет — FAnsiString EventPath = GetEventPath();
539     Объявляет — key_t IpcKey = ftok(*EventPath, 1);
540     Если (IpcKey < 0)
542       Объявляет — int LastError = errno;
543       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to create an SysV IPC key for named event '%s' (err: %d)", *EventPath, LastError)
544       Возвращает false
546     Объявляет — int Semaphore = semget(IpcKey, 1, 0400);
547     Если (Semaphore < 0)
549       Объявляет — int LastError = errno;
550       Если (LastError != ENOENT)
552         Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed checking named event '%s' (err: %d)", *EventPath, LastError)
554       Возвращает false
556     Возвращает true
```

<a id="sym-995320"></a>

## ZenSharedEvent::Open

Source/Developer/Zen/Private/ZenServerState.cpp, строка 560 · function

```
bool ZenSharedEvent::Open()
```

AST · строки 560–599

```
562 Ветка препроцессора — #if PLATFORM_WINDOWS
563   Вызывает check(m_EventHandle == NULL)
564   Объявляет — FString FullEventName = GetFullEventName();
565   Записывает в m_EventHandle значение (void*)OpenEventW(EVENT_MODIFY_STATE, false, *FullEventName)
566   Если (m_EventHandle == NULL)
568     Объявляет — DWORD LastError = GetLastError();
569     Если (LastError != ERROR_FILE_NOT_FOUND)
571       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed opening named event '%ls' (err: %d)", *FullEventName, LastError)
573     Возвращает false
575   Возвращает true
576   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
577     Вызывает check(m_Fd == -1)
578     Вызывает check(m_Semaphore == -1)
579     Объявляет — FAnsiString EventPath = GetEventPath();
580     Объявляет — key_t IpcKey = ftok(*EventPath, 1);
581     Если (IpcKey < 0)
583       Объявляет — int LastError = errno;
584       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed to create an SysV IPC key for named event '%s' (err: %d)", *EventPath, LastError)
585       Возвращает false
587     Записывает в m_Semaphore значение semget(IpcKey, 1, 0600)
588     Если (m_Semaphore < 0)
590       Объявляет — int LastError = errno;
591       Если (LastError != ENOENT)
593         Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed opening named event '%s' (err: %d)", *EventPath, LastError)
595       Возвращает false
597     Возвращает true
```

<a id="sym-995321"></a>

## ZenSharedEvent::Wait

Source/Developer/Zen/Private/ZenServerState.cpp, строка 601 · function

```
bool ZenSharedEvent::Wait(int TimeoutMs)
```

AST · строки 601–678

```
603 Ветка препроцессора — #if PLATFORM_WINDOWS
604   Вызывает check(m_EventHandle != NULL)
606   Объявляет — const DWORD Timeout = (TimeoutMs < 0) ? INFINITE : TimeoutMs;
608   Объявляет — DWORD Result = WaitForSingleObject((HANDLE)m_EventHandle, Timeout);
610   Если (Result == WAIT_FAILED)
612     Объявляет — DWORD LastError = GetLastError();
613     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed waiting for named event '%ls' (err: %d)", *m_EventName, LastError)
614     Возвращает false
617   Возвращает (Result == WAIT_OBJECT_0) || (Result == WAIT_ABANDONED_0)
619   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
620     Вызывает check(m_Semaphore != -1)
622     Объявляет — int Result;
623     Объявляет — struct sembuf SemOp = {};
625     Если (TimeoutMs < 0)
627       Записывает в Result значение semop(m_Semaphore, &SemOp, 1)
628       Если (Result != 0)
630         Объявляет — int LastError = errno;
631         Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed waiting for named event '%ls' (err: %d)", *m_EventName, LastError)
632         Возвращает false
634       Возвращает true
636     Ветка препроцессора — #if PLATFORM_UNIX
637       Объявляет — const int TimeoutSec = TimeoutMs / 1000;
638       Объявляет — struct timespec TimeoutValue = { .tv_sec = TimeoutSec, .tv_nsec = (TimeoutMs - (TimeoutSec * 1000)) * 1000000, };
642       Записывает в Result значение semtimedop(m_Semaphore, &SemOp, 1, &TimeoutValue)
643       Если (Result == 0)
645         Возвращает true
647       Объявляет — int LastError = errno;
648       Если (LastError != EAGAIN)
650         Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed waiting for named event '%ls' (err: %d)", *m_EventName, LastError)
652       Возвращает false
653       Ветка препроцессора — #elif PLATFORM_MAC
654         Объявляет — const unsigned int SleepTimeMs = 10u;
655         Записывает в SemOp.sem_flg значение IPC_NOWAIT
656         Тело цикла — do
658           Записывает в Result значение semop(m_Semaphore, &SemOp, 1)
659           Если (Result == 0)
661             Возвращает true
663           Иначе
665             Объявляет — int LastError = errno;
666             Если (errno != EAGAIN)
668               Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed waiting for named event '%ls' (err: %d)", *m_EventName, LastError)
669               Выходит из ближайшего цикла или switch — break;
672           Вызывает usleep(SleepTimeMs * 1000u)
673           Обновляет TimeoutMs операцией -= с SleepTimeMs
656         Условие продолжения — (TimeoutMs > 0)
675         Возвращает false
```

<a id="sym-995322"></a>

## ZenSharedEvent::Set

Source/Developer/Zen/Private/ZenServerState.cpp, строка 680 · function

```
bool ZenSharedEvent::Set()
```

AST · строки 680–707

```
682 Ветка препроцессора — #if PLATFORM_WINDOWS
683   Вызывает check(m_EventHandle != nullptr)
684   Если (SetEvent((HANDLE)m_EventHandle))
686     Возвращает true
688   Иначе
690     Объявляет — DWORD LastError = GetLastError();
691     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed signalling named event '%ls' (err: %d)", *m_EventName, LastError)
692     Возвращает false
694   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
695     Вызывает check(m_Semaphore != -1)
696     Если (semctl(m_Semaphore, 0, SETVAL, 0) != -1)
698       Возвращает true
700     Иначе
702       Объявляет — int LastError = errno;
703       Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed signalling named event '%ls' (err: %d)", *m_EventName, LastError)
704       Возвращает false
```

<a id="sym-995323"></a>

## ZenSharedEvent::Close

Source/Developer/Zen/Private/ZenServerState.cpp, строка 709 · function

```
void ZenSharedEvent::Close()
```

AST · строки 709–733

```
711 Ветка препроцессора — #if PLATFORM_WINDOWS
712   Если (m_EventHandle != NULL)
714     Вызывает CloseHandle((HANDLE)m_EventHandle)
716   Записывает в m_EventHandle значение NULL
717   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
718     Если (m_Fd != -1)
720       Если (flock(m_Fd, LOCK_EX | LOCK_NB) == 0)
722         Вызывает unlink(*m_EventPath)
724         Вызывает flock(m_Fd, LOCK_UN | LOCK_NB)
725         Вызывает close(m_Fd)
727         Вызывает semctl(m_Semaphore, 0, IPC_RMID)
730     Записывает в m_Fd значение -1
731     Записывает в m_Semaphore значение -1
```

<a id="sym-995324"></a>

## ZenSharedEvent::GetFullEventName

Source/Developer/Zen/Private/ZenServerState.cpp, строка 737 · function

```
FString ZenSharedEvent::GetFullEventName() const
```

AST · строки 737–743

```
739 Объявляет — TStringBuilder<128> Name;
740 Операция — Name << "Local\\"
741 Операция — Name << m_EventName
742 Возвращает *Name
```

<a id="sym-995325"></a>

## ZenSharedEvent::GetEventPath

Source/Developer/Zen/Private/ZenServerState.cpp, строка 747 · function

```
FAnsiString ZenSharedEvent::GetEventPath() const
```

AST · строки 747–753

```
749 Объявляет — TAnsiStringBuilder<128> Name;
750 Операция — Name << "/tmp/"
751 Операция — Name << m_EventName
752 Возвращает *Name
```

<a id="sym-995326"></a>

## ZenSharedEvent::GetShutdownEventName

Source/Developer/Zen/Private/ZenServerState.cpp, строка 756 · function

```
FString ZenSharedEvent::GetShutdownEventName(uint16 EffectiveListenPort)
```

AST · строки 756–759

```
758 Возвращает *WriteToWideString<64>(WIDETEXT("Zen_"), EffectiveListenPort, WIDETEXT("_Shutdown"))
```

<a id="sym-995327"></a>

## ZenSharedEvent::GetStartupEventName

Source/Developer/Zen/Private/ZenServerState.cpp, строка 761 · function

```
FString ZenSharedEvent::GetStartupEventName()
```

AST · строки 761–764

```
763 Возвращает (*WriteToWideString<64>(WIDETEXT("Zen_"), FPlatformProcess::GetCurrentProcessId(), WIDETEXT("_Startup")))
```

<a id="sym-995328"></a>

## ReadLockData

Source/Developer/Zen/Private/ZenServerState.cpp, строка 768 · function

```
ZenLockFileData ReadLockData(FUniqueBuffer && FileBytes)
```

AST · строки 768–793

```
770 Если (ValidateCompactBinary(FileBytes, ECbValidateMode::Default) == ECbValidateError::None)
772   Объявляет — FCbObject LockObject(FileBytes.MoveToShared());
774   Объявляет — int32 ProcessId = LockObject["pid"].AsInt32();
775   Объявляет — FCbObjectId SessionId = LockObject["session_id"].AsObjectId();
776   Объявляет — int32 EffectivePort = LockObject["port"].AsInt32();
777   Объявляет — bool IsReady = LockObject["ready"].AsBool();
778   Объявляет — FUtf8StringView DataDir = LockObject["data"].AsString();
779   Объявляет — FUtf8StringView ExecutablePath = LockObject["executable"].AsString();
781   Объявляет — bool IsValid = ProcessId > 0 && EffectivePort > 0 && EffectivePort <= 0xffff;
783   Возвращает ZenLockFileData{ .ProcessId = static_cast<uint32>(ProcessId), .SessionId = SessionId, .EffectivePort = static_cast<uint16>(EffectivePort), .IsReady = IsReady, .DataDir = FString(DataDir), .ExecutablePath = FString(ExecutablePath), .IsValid = IsValid }
792 Возвращает ZenLockFileData{}
```

<a id="sym-995329"></a>

## ZenLockFileData::IsLockFileLocked

Source/Developer/Zen/Private/ZenServerState.cpp, строка 796 · function

```
bool ZenLockFileData::IsLockFileLocked(const TCHAR * FileName,bool bAttemptCleanUp)
```

AST · строки 796–854

```
798 Ветка препроцессора — #if PLATFORM_WINDOWS
799   Если (bAttemptCleanUp)
801     Вызывает IFileManager::Get().Delete(FileName, false, false, true)
803   Возвращает IFileManager::Get().FileExists(FileName)
804   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
805     Объявляет — TAnsiStringBuilder<256> LockFilePath;
806     Операция — LockFilePath << FileName
808     Если (bAttemptCleanUp)
810       Объявляет — int32 Fd = open(LockFilePath.ToString(), O_RDONLY | O_CLOEXEC);
811       Если (Fd < 0)
813         Объявляет — int LastError = errno;
814         Если (LastError == ENOENT)
816           Возвращает false
818         Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed opening lock file '%s' (err: %d)", *LockFilePath, LastError)
819         Возвращает true
822       Объявляет — int32 LockRet = flock(Fd, LOCK_EX | LOCK_NB);
823       Если (LockRet < 0)
825         Объявляет — int LastError = errno;
826         Вызывает close(Fd)
827         Если (LastError != EWOULDBLOCK)
829           Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed locking lock file '%s' (err: %d)", *LockFilePath, LastError)
831         Возвращает true
834       Вызывает unlink(LockFilePath.ToString())
836       Вызывает flock(Fd, LOCK_UN)
837       Вызывает close(Fd)
840     Объявляет — struct stat Stat;
841     Объявляет — int Res = stat(LockFilePath.ToString(), &Stat);
842     Если (Res == 0)
844       Возвращает true
846     Объявляет — int LastError = errno;
847     Если (LastError == ENOENT)
849       Возвращает false
851     Вызывает UE_LOGF(LogZenServiceState, Warning, "Failed checking stat of '%s' (err: %d)", *LockFilePath, LastError)
852     Возвращает true
```

<a id="sym-995330"></a>

## ZenLockFileData::ReadCbLockFile

Source/Developer/Zen/Private/ZenServerState.cpp, строка 857 · function

```
ZenLockFileData ZenLockFileData::ReadCbLockFile(const TCHAR * FileName)
```

AST с фрагментами · строки 857–927

```
859 Ветка препроцессора — #if PLATFORM_WINDOWS
863   Объявляет — uint32 Access = GENERIC_READ;
864   Объявляет — uint32 WinFlags = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
865   Объявляет — uint32 Create = OPEN_EXISTING;
867   Объявляет — TStringBuilder<MAX_PATH> FullFileNameBuilder;
868   Вызывает FPathViews::ToAbsolutePath(FileName, FullFileNameBuilder)
869   Перебор — for (TCHAR& Char : MakeArrayView(FullFileNameBuilder))
871     Если (Char == TEXT('/'))
873       Записывает в Char значение TEXT('\\')
876   Если (FullFileNameBuilder.Len() >= MAX_PATH)
878     Вызывает FullFileNameBuilder.Prepend(TEXTVIEW("\\\\?\\"))
881   Объявляет — HANDLE Handle = CreateFileW(*FullFileNameBuilder, Access, WinFlags, NULL, Create, FILE_ATTRIBUTE_NORMAL, NULL);
882   Если (Handle != INVALID_HANDLE_VALUE)
884     Операция — ON_SCOPE_EXIT{ CloseHandle(Handle); }
885     Объявляет — LARGE_INTEGER LI;
886     Если (GetFileSizeEx(Handle, &LI))
888       Вызывает checkf(LI.QuadPart == LI.u.LowPart, TEXT("Lock file exceeds supported 2GB limit."))
889       Объявляет — int32 FileSize32 = LI.u.LowPart;
890       Если (FileSize32 != 0)
892         Объявляет — FUniqueBuffer FileBytes = FUniqueBuffer::Alloc(FileSize32);
893         Объявляет — DWORD ReadBytes = 0;
894         Если (ReadFile(Handle, FileBytes.GetData(), FileSize32, &ReadBytes, NULL) && (ReadBytes == FileSize32))
896           Возвращает ReadLockData(std::move(FileBytes))
901   Возвращает {}
902   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
903     Объявляет — TAnsiStringBuilder<256> LockFilePath;
904     Операция — LockFilePath << FileName
905     Объявляет — int32 Fd = open(LockFilePath.ToString(), O_RDONLY | O_CLOEXEC);
906     Если (Fd != -1)
908       Операция — ON_SCOPE_EXIT{ close(Fd); }
909       Объявляет — struct stat Stat;
910       Объявляет — int Res = fstat(Fd, &Stat);
911       Если (Res == 0)
913         Объявляет — uint64 FileSize = uint64(Stat.st_size);
914         Вызывает checkf(FileSize < 2u * 1024u * 1024u * 1024u, TEXT("Lock file exceeds supported 2GB limit."))
915         Если (FileSize != 0)
917           Объявляет — FUniqueBuffer FileBytes = FUniqueBuffer::Alloc(FileSize);
918           Если (read(Fd, FileBytes.GetData(), FileSize) == FileSize)
920             Возвращает ReadLockData(std::move(FileBytes))
925     Возвращает {}
```

<a id="sym-995331"></a>

## ZenServerState::ZenServerState

Source/Developer/Zen/Private/ZenServerState.h, строка 13 · prototype

```
ZenServerState::ZenServerState(bool ReadOnly)
```

[Разбор связанной реализации](symbols-0996.md#sym-995305)

<a id="sym-995332"></a>

## ZenServerState::~ZenServerState

Source/Developer/Zen/Private/ZenServerState.h, строка 14 · prototype

```
ZenServerState::~ZenServerState()
```

[Разбор связанной реализации](symbols-0996.md#sym-995306)

<a id="sym-995333"></a>

## ZenServerState::ZenServerEntry::AddSponsorProcess

Source/Developer/Zen/Private/ZenServerState.h, строка 35 · prototype

```
bool ZenServerState::ZenServerEntry::AddSponsorProcess(uint32 PidToAdd)
```

[Разбор связанной реализации](symbols-0996.md#sym-995314)

<a id="sym-995334"></a>

## ZenServerState::LookupByDesiredListenPort

Source/Developer/Zen/Private/ZenServerState.h, строка 39 · prototype

```
const ZenServerEntry * ZenServerState::LookupByDesiredListenPort(int DesiredListenPort) const
```

Реализация для этой записи пока не установлена.

<a id="sym-995335"></a>

## ZenServerState::LookupByDesiredListenPort

Source/Developer/Zen/Private/ZenServerState.h, строка 40 · prototype

```
ZenServerEntry * ZenServerState::LookupByDesiredListenPort(int DesiredListenPort)
```

[Разбор связанной реализации](symbols-0996.md#sym-995309)

<a id="sym-995336"></a>

## ZenServerState::LookupByEffectiveListenPort

Source/Developer/Zen/Private/ZenServerState.h, строка 41 · prototype

```
const ZenServerEntry * ZenServerState::LookupByEffectiveListenPort(int EffectiveListenPort) const
```

Реализация для этой записи пока не установлена.

<a id="sym-995337"></a>

## ZenServerState::LookupByEffectiveListenPort

Source/Developer/Zen/Private/ZenServerState.h, строка 42 · prototype

```
ZenServerEntry * ZenServerState::LookupByEffectiveListenPort(int EffectiveListenPort)
```

[Разбор связанной реализации](symbols-0996.md#sym-995312)

<a id="sym-995338"></a>

## ZenServerState::LookupByPid

Source/Developer/Zen/Private/ZenServerState.h, строка 43 · prototype

```
const ZenServerEntry * ZenServerState::LookupByPid(uint32 Pid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-995339"></a>

## ZenServerState::IsProcessRunning

Source/Developer/Zen/Private/ZenServerState.h, строка 45 · prototype

```
bool ZenServerState::IsProcessRunning(uint32 Pid)
```

[Разбор связанной реализации](symbols-0996.md#sym-995302)

<a id="sym-995340"></a>

## ZenServerState::Terminate

Source/Developer/Zen/Private/ZenServerState.h, строка 46 · prototype

```
bool ZenServerState::Terminate(uint32 Pid)
```

[Разбор связанной реализации](symbols-0996.md#sym-995303)

<a id="sym-995341"></a>

## ZenServerState::FindRunningProcessId

Source/Developer/Zen/Private/ZenServerState.h, строка 47 · prototype

```
bool ZenServerState::FindRunningProcessId(const TCHAR * ExecutablePath,uint32 * OutPid)
```

[Разбор связанной реализации](symbols-0996.md#sym-995304)

<a id="sym-995342"></a>

## ZenServerState::LookupByDesiredListenPortInternal

Source/Developer/Zen/Private/ZenServerState.h, строка 50 · prototype

```
const ZenServerEntry * ZenServerState::LookupByDesiredListenPortInternal(int DesiredListenPort) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 339](symbols-0996.md#sym-995308)

<a id="sym-995343"></a>

## ZenServerState::LookupByEffectiveListenPortInternal

Source/Developer/Zen/Private/ZenServerState.h, строка 51 · prototype

```
const ZenServerEntry * ZenServerState::LookupByEffectiveListenPortInternal(int EffectiveListenPort) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 372](symbols-0996.md#sym-995311)

<a id="sym-995344"></a>

## ZenSharedEvent::ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.h, строка 61 · prototype

```
ZenSharedEvent::ZenSharedEvent()
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995345"></a>

## ZenSharedEvent::ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.h, строка 62 · prototype

```
ZenSharedEvent::ZenSharedEvent(const ZenSharedEvent &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995346"></a>

## ZenSharedEvent::ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.h, строка 63 · prototype

```
ZenSharedEvent::ZenSharedEvent(ZenSharedEvent &&)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995347"></a>

## ZenSharedEvent::operator =

Source/Developer/Zen/Private/ZenServerState.h, строка 64 · prototype

```
ZenSharedEvent & ZenSharedEvent::operator =(const ZenSharedEvent &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995348"></a>

## ZenSharedEvent::operator =

Source/Developer/Zen/Private/ZenServerState.h, строка 65 · prototype

```
ZenSharedEvent & ZenSharedEvent::operator =(ZenSharedEvent &&)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995349"></a>

## ZenSharedEvent::ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.h, строка 67 · prototype

```
ZenSharedEvent::ZenSharedEvent(FStringView EventName)
```

[Разбор связанной реализации](symbols-0996.md#sym-995316)

<a id="sym-995350"></a>

## ZenSharedEvent::~ZenSharedEvent

Source/Developer/Zen/Private/ZenServerState.h, строка 68 · prototype

```
ZenSharedEvent::~ZenSharedEvent()
```

[Разбор связанной реализации](symbols-0996.md#sym-995317)

<a id="sym-995351"></a>

## ZenSharedEvent::Create

Source/Developer/Zen/Private/ZenServerState.h, строка 70 · prototype

```
bool ZenSharedEvent::Create()
```

[Разбор связанной реализации](symbols-0996.md#sym-995318)

<a id="sym-995352"></a>

## ZenSharedEvent::Exists

Source/Developer/Zen/Private/ZenServerState.h, строка 71 · prototype

```
bool ZenSharedEvent::Exists() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995319)

<a id="sym-995353"></a>

## ZenSharedEvent::Open

Source/Developer/Zen/Private/ZenServerState.h, строка 72 · prototype

```
bool ZenSharedEvent::Open()
```

[Разбор связанной реализации](symbols-0996.md#sym-995320)

<a id="sym-995354"></a>

## ZenSharedEvent::Wait

Source/Developer/Zen/Private/ZenServerState.h, строка 73 · prototype

```
bool ZenSharedEvent::Wait(int TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-0996.md#sym-995321)

<a id="sym-995355"></a>

## ZenSharedEvent::Set

Source/Developer/Zen/Private/ZenServerState.h, строка 74 · prototype

```
bool ZenSharedEvent::Set()
```

[Разбор связанной реализации](symbols-0996.md#sym-995322)

<a id="sym-995356"></a>

## ZenSharedEvent::Close

Source/Developer/Zen/Private/ZenServerState.h, строка 75 · prototype

```
void ZenSharedEvent::Close()
```

[Разбор связанной реализации](symbols-0996.md#sym-995323)

<a id="sym-995357"></a>

## ZenSharedEvent::GetShutdownEventName

Source/Developer/Zen/Private/ZenServerState.h, строка 77 · prototype

```
FString ZenSharedEvent::GetShutdownEventName(uint16 EffectiveListenPort)
```

[Разбор связанной реализации](symbols-0996.md#sym-995326)

<a id="sym-995358"></a>

## ZenSharedEvent::GetStartupEventName

Source/Developer/Zen/Private/ZenServerState.h, строка 78 · prototype

```
FString ZenSharedEvent::GetStartupEventName()
```

[Разбор связанной реализации](symbols-0996.md#sym-995327)

<a id="sym-995359"></a>

## ZenSharedEvent::GetFullEventName

Source/Developer/Zen/Private/ZenServerState.h, строка 84 · prototype

```
FString ZenSharedEvent::GetFullEventName() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995324)

<a id="sym-995360"></a>

## ZenSharedEvent::GetEventPath

Source/Developer/Zen/Private/ZenServerState.h, строка 87 · prototype

```
FAnsiString ZenSharedEvent::GetEventPath() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995325)

<a id="sym-995361"></a>

## ZenLockFileData::IsLockFileLocked

Source/Developer/Zen/Private/ZenServerState.h, строка 104 · prototype

```
bool ZenLockFileData::IsLockFileLocked(const TCHAR * FileName,bool bAttemptCleanUp=false)
```

[Разбор связанной реализации](symbols-0996.md#sym-995329)

<a id="sym-995362"></a>

## ZenLockFileData::ReadCbLockFile

Source/Developer/Zen/Private/ZenServerState.h, строка 105 · prototype

```
ZenLockFileData ZenLockFileData::ReadCbLockFile(const TCHAR * FileName)
```

[Разбор связанной реализации](symbols-0996.md#sym-995330)

<a id="sym-995363"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 9 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenSizeStats & OutValue)
```

AST · строки 9–15

```
11 Объявляет — bool bOk = Field.IsObject();
12 Записывает в bOk значение LoadFromCompactBinary(Field["disk"], OutValue.Disk) & bOk
13 Записывает в bOk значение LoadFromCompactBinary(Field["memory"], OutValue.Memory) & bOk
14 Возвращает bOk
```

<a id="sym-995364"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 17 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCIDSizeStats & OutValue)
```

AST · строки 17–25

```
19 Объявляет — bool bOk = Field.IsObject();
20 Записывает в bOk значение LoadFromCompactBinary(Field["tiny"], OutValue.Tiny) & bOk
21 Записывает в bOk значение LoadFromCompactBinary(Field["small"], OutValue.Small) & bOk
22 Записывает в bOk значение LoadFromCompactBinary(Field["large"], OutValue.Large) & bOk
23 Записывает в bOk значение LoadFromCompactBinary(Field["total"], OutValue.Total) & bOk
24 Возвращает bOk
```

<a id="sym-995365"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 27 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCIDStats & OutValue)
```

AST · строки 27–32

```
29 Объявляет — bool bOk = Field.IsObject();
30 Записывает в bOk значение LoadFromCompactBinary(Field["size"], OutValue.Size) & bOk
31 Возвращает bOk
```

<a id="sym-995366"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 34 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FGeneralStats & OutValue)
```

AST · строки 34–47

```
36 Объявляет — bool bOk = Field.IsObject();
37 Записывает в bOk значение LoadFromCompactBinary(Field["size"], OutValue.Size) & bOk
38 Записывает в bOk значение LoadFromCompactBinary(Field["hits"], OutValue.Hits) & bOk
39 Записывает в bOk значение LoadFromCompactBinary(Field["misses"], OutValue.Misses) & bOk
40 Записывает в bOk значение LoadFromCompactBinary(Field["writes"], OutValue.Writes) & bOk
41 Записывает в bOk значение LoadFromCompactBinary(Field["hit_ratio"], OutValue.HitRatio) & bOk
42 Записывает в bOk значение LoadFromCompactBinary(Field["cidhits"], OutValue.CidHits) & bOk
43 Записывает в bOk значение LoadFromCompactBinary(Field["cidmisses"], OutValue.CidMisses) & bOk
44 Записывает в bOk значение LoadFromCompactBinary(Field["cidwrites"], OutValue.CidWrites) & bOk
45 Записывает в bOk значение LoadFromCompactBinary(Field["badrequestcount"], OutValue.BadRequestCount) & bOk
46 Возвращает bOk
```

<a id="sym-995367"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 49 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FRequestStats & OutValue)
```

AST · строки 49–58

```
51 Объявляет — bool bOk = Field.IsObject();
52 Записывает в bOk значение LoadFromCompactBinary(Field["count"], OutValue.Count) & bOk
53 Записывает в bOk значение LoadFromCompactBinary(Field["rate_mean"], OutValue.RateMean) & bOk
54 Записывает в bOk значение LoadFromCompactBinary(Field["t_avg"], OutValue.TAverage) & bOk
55 Записывает в bOk значение LoadFromCompactBinary(Field["t_min"], OutValue.TMin) & bOk
56 Записывает в bOk значение LoadFromCompactBinary(Field["t_max"], OutValue.TMax) & bOk
57 Возвращает bOk
```

<a id="sym-995368"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 60 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FEndPointStats & OutValue)
```

AST · строки 60–79

```
62 Объявляет — bool bOk = Field.IsObject();
63 Записывает в bOk значение LoadFromCompactBinary(Field["name"], OutValue.Name) & bOk
64 Записывает в bOk значение LoadFromCompactBinary(Field["url"], OutValue.Url) & bOk
65 Записывает в bOk значение LoadFromCompactBinary(Field["state"], OutValue.Health) & bOk
67 Объявляет — FCbFieldView CacheSubfield = Field["cache"];
68 Записывает в bOk значение CacheSubfield.IsObject() & bOk
69 Если (CacheSubfield.IsObject())
71   Записывает в bOk значение LoadFromCompactBinary(CacheSubfield["hit_ratio"], OutValue.HitRatio) & bOk
72   Записывает в bOk значение LoadFromCompactBinary(CacheSubfield["put_bytes"], OutValue.UploadedMB) & bOk
73   Записывает в OutValue.UploadedMB значение OutValue.UploadedMB / 1024.0 / 1024.0
74   Записывает в bOk значение LoadFromCompactBinary(CacheSubfield["get_bytes"], OutValue.DownloadedMB) & bOk
75   Записывает в OutValue.DownloadedMB значение OutValue.DownloadedMB / 1024.0 / 1024.0
76   Записывает в bOk значение LoadFromCompactBinary(CacheSubfield["error_count"], OutValue.ErrorCount) & bOk
78 Возвращает bOk
```

<a id="sym-995369"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 81 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FUpstreamStats & OutValue)
```

AST · строки 81–106

```
83 Объявляет — bool bOk = Field.IsObject();
84 Записывает в bOk значение LoadFromCompactBinary(Field["reading"], OutValue.Reading) & bOk
85 Записывает в bOk значение LoadFromCompactBinary(Field["writing"], OutValue.Writing) & bOk
86 Записывает в bOk значение LoadFromCompactBinary(Field["worker_threads"], OutValue.WorkerThreads) & bOk
87 Записывает в bOk значение LoadFromCompactBinary(Field["queue_count"], OutValue.QueueCount) & bOk
88 Записывает в OutValue.TotalUploadedMB значение 0.0
89 Записывает в OutValue.TotalDownloadedMB значение 0.0
91 Объявляет — FCbFieldView EndpointsSubfield = Field["endpoints"];
92 Если (!EndpointsSubfield.IsNull())
94   Записывает в bOk значение EndpointsSubfield.IsArray() & bOk
96   Перебор — for (FCbFieldView EndpointFieldView : EndpointsSubfield)
98     Объявляет — FZenCacheStats::FEndPointStats& NewEndPoint = OutValue.EndPoint.AddDefaulted_GetRef();
99     Записывает в bOk значение LoadFromCompactBinary(EndpointFieldView, NewEndPoint) & bOk
100     Обновляет OutValue.TotalUploadedMB операцией += с NewEndPoint.UploadedMB
101     Обновляет OutValue.TotalDownloadedMB операцией += с NewEndPoint.DownloadedMB
105 Возвращает bOk
```

<a id="sym-995370"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 108 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats & OutValue)
```

AST · строки 108–122

```
110 Объявляет — bool bOk = Field.IsObject();
111 Записывает в bOk значение LoadFromCompactBinary(Field["cache"], OutValue.General) & bOk
112 Записывает в bOk значение LoadFromCompactBinary(Field["requests"], OutValue.Request) & bOk
114 Объявляет — FCbFieldView UpstreamFieldView = Field["upstream"];
115 Если (UpstreamFieldView.IsObject())
117   Записывает в bOk значение LoadFromCompactBinary(UpstreamFieldView, OutValue.Upstream) & bOk
118   Записывает в bOk значение LoadFromCompactBinary(Field["upstream_gets"], OutValue.UpstreamRequest) & bOk
120 Записывает в bOk значение LoadFromCompactBinary(Field["cid"], OutValue.CID) & bOk
121 Возвращает bOk
```

<a id="sym-995371"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 124 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats::FReadWriteDeleteStats & OutValue)
```

AST · строки 124–131

```
126 Объявляет — bool bOk = Field.IsObject();
127 Записывает в bOk значение LoadFromCompactBinary(Field["readcount"], OutValue.ReadCount) & bOk
128 Записывает в bOk значение LoadFromCompactBinary(Field["writecount"], OutValue.WriteCount) & bOk
129 Записывает в bOk значение LoadFromCompactBinary(Field["deletecount"], OutValue.DeleteCount) & bOk
130 Возвращает bOk
```

<a id="sym-995372"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 133 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats::FHitMissWriteStats & OutValue)
```

AST · строки 133–140

```
135 Объявляет — bool bOk = Field.IsObject();
136 Записывает в bOk значение LoadFromCompactBinary(Field["hitcount"], OutValue.HitCount) & bOk
137 Записывает в bOk значение LoadFromCompactBinary(Field["misscount"], OutValue.MissCount) & bOk
138 Записывает в bOk значение LoadFromCompactBinary(Field["writecount"], OutValue.WriteCount) & bOk
139 Возвращает bOk
```

<a id="sym-995373"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 142 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats::FGeneralStats & OutValue)
```

AST · строки 142–153

```
144 Объявляет — bool bOk = Field.IsObject();
145 Записывает в bOk значение LoadFromCompactBinary(Field["size"], OutValue.Size) & bOk
146 Записывает в bOk значение LoadFromCompactBinary(Field["project"], OutValue.Project) & bOk
147 Записывает в bOk значение LoadFromCompactBinary(Field["oplog"], OutValue.Oplog) & bOk
148 Записывает в bOk значение LoadFromCompactBinary(Field["op"], OutValue.Op) & bOk
149 Записывает в bOk значение LoadFromCompactBinary(Field["chunk"], OutValue.Chunk) & bOk
150 Записывает в bOk значение LoadFromCompactBinary(Field["requestcount"], OutValue.RequestCount) & bOk
151 Записывает в bOk значение LoadFromCompactBinary(Field["badrequestcount"], OutValue.BadRequestCount) & bOk
152 Возвращает bOk
```

<a id="sym-995374"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Private/ZenStatistics.cpp, строка 155 · function

```
bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats & OutValue)
```

AST · строки 155–161

```
157 Объявляет — bool bOk = Field.IsObject();
158 Записывает в bOk значение LoadFromCompactBinary(Field["store"], OutValue.General) & bOk
159 Записывает в bOk значение LoadFromCompactBinary(Field["cid"], OutValue.CID) & bOk
160 Возвращает bOk
```

<a id="sym-995375"></a>

## UE::Zen::FZenVersion::Reset

Source/Developer/Zen/Private/ZenVersion.cpp, строка 9 · function

```
void UE::Zen::FZenVersion::Reset()
```

AST · строки 9–15

```
11 Записывает в MajorVersion значение 0
12 Записывает в MinorVersion значение 0
13 Записывает в PatchVersion значение 0
14 Вызывает Details.Empty()
```

<a id="sym-995376"></a>

## UE::Zen::FZenVersion::TryParse

Source/Developer/Zen/Private/ZenVersion.cpp, строка 17 · function

```
bool UE::Zen::FZenVersion::TryParse(const TCHAR * InString)
```

AST · строки 17–69

```
19 Вызывает Reset()
21 Если (InString == nullptr)
23   Возвращает false
26 Объявляет — const TCHAR* CurrentSegment = InString;
27 Объявляет — uint32 CurrentSegmentIndex;
28 Цикл — for (CurrentSegmentIndex = 0; CurrentSegmentIndex < 3; ++CurrentSegmentIndex)
30   Объявляет — TCHAR* End = nullptr;
31   Объявляет — uint64 ParsedValue = FCString::Strtoui64(CurrentSegment, &End, 10);
33   Если (End == CurrentSegment)
36     Выходит из ближайшего цикла или switch — break;
39   Выбор ветви — switch (CurrentSegmentIndex)
41     Ветка 0
42       Записывает в MajorVersion значение (uint32)ParsedValue
43       Выходит из ближайшего цикла или switch — break;
44     Ветка 1
45       Записывает в MinorVersion значение (uint32)ParsedValue
46       Выходит из ближайшего цикла или switch — break;
47     Ветка 2
48       Записывает в PatchVersion значение (uint32)ParsedValue
49       Выходит из ближайшего цикла или switch — break;
52   Если (*End != TCHAR('.'))
54     Записывает в CurrentSegment значение End
55     Если (*End == TCHAR('-'))
57       Записывает в Details значение End + 1
58       Записывает в CurrentSegment значение End + 1 + Details.Len()
60     Операция — ++CurrentSegmentIndex
61     Выходит из ближайшего цикла или switch — break;
63   Записывает в CurrentSegment значение End + 1
68 Возвращает (CurrentSegmentIndex > 0) && (*CurrentSegment == TEXT('\0'))
```

<a id="sym-995377"></a>

## UE::Zen::FZenVersion::ToString

Source/Developer/Zen/Private/ZenVersion.cpp, строка 71 · function

```
FString UE::Zen::FZenVersion::ToString(bool bDetailed) const
```

AST · строки 71–85

```
73 Объявляет — TStringBuilder<64> Builder;
74 Операция — Builder << MajorVersion
75 Вызывает Builder.AppendChar(TEXT('.'))
76 Операция — Builder << MinorVersion
77 Вызывает Builder.AppendChar(TEXT('.'))
78 Операция — Builder << PatchVersion
79 Если (bDetailed && !Details.IsEmpty())
81   Вызывает Builder.AppendChar(TEXT('-'))
82   Операция — Builder << Details
84 Возвращает FString(Builder)
```

<a id="sym-995378"></a>

## UE::Zen::FZenVersion::operator <

Source/Developer/Zen/Private/ZenVersion.cpp, строка 87 · function

```
bool UE::Zen::FZenVersion::operator <(FZenVersion & Other) const
```

AST · строки 87–112

```
89 Если (MajorVersion < Other.MajorVersion)
91   Возвращает true
93 Иначе
93   Если (MajorVersion == Other.MajorVersion)
95     Если (MinorVersion < Other.MinorVersion)
97       Возвращает true
99     Иначе
99       Если (MinorVersion == Other.MinorVersion)
101         Если (PatchVersion < Other.PatchVersion)
103           Возвращает true
105         Иначе
105           Если (PatchVersion == Other.PatchVersion)
107             Возвращает Details < Other.Details
111 Возвращает false
```

<a id="sym-995379"></a>

## UE::Zen::FZenVersion::operator bool

Source/Developer/Zen/Private/ZenVersion.cpp, строка 114 · function

```
UE::Zen::FZenVersion::operator bool() const
```

Границы Ctags · строки 114–120

```
116 Возвращает MajorVersion != 0 || MinorVersion != 0 || PatchVersion != 0 || !Details.IsEmpty()
```

<a id="sym-995380"></a>

## UE::Zen::Build::FBuildListRetriever::FBuildListRetriever

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 38 · prototype

```
UE_API UE::Zen::Build::FBuildListRetriever::FBuildListRetriever()
```

[Разбор связанной реализации](symbols-0995.md#sym-994891)

<a id="sym-995381"></a>

## UE::Zen::Build::FBuildListRetriever::ConnectToBuildService

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 43 · prototype

```
UE_API void UE::Zen::Build::FBuildListRetriever::ConnectToBuildService()
```

[Разбор связанной реализации](symbols-0995.md#sym-994892)

<a id="sym-995382"></a>

## UE::Zen::Build::FBuildListRetriever::IsConnected

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 44 · prototype

```
UE_API bool UE::Zen::Build::FBuildListRetriever::IsConnected() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994894)

<a id="sym-995383"></a>

## UE::Zen::Build::FBuildListRetriever::QueryBuilds

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 45 · prototype

```
UE_API bool UE::Zen::Build::FBuildListRetriever::QueryBuilds(const FString & InProjectName,const FString & InBuildType,const FString & InStream,FOnQueriesComplete && InOnQueriesCompleteCallback)
```

[Разбор связанной реализации](symbols-0995.md#sym-994901)

<a id="sym-995384"></a>

## UE::Zen::Build::FBuildListRetriever::QueryBuildGroups

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 46 · prototype

```
UE_API bool UE::Zen::Build::FBuildListRetriever::QueryBuildGroups(const FString & InProjectName,const FString & InBuildType,const FString & InStream,FOnGroupQueriesComplete && InOnQueriesCompleteCallback)
```

[Разбор связанной реализации](symbols-0995.md#sym-994902)

<a id="sym-995385"></a>

## UE::Zen::Build::FBuildListRetriever::IsReadyForQuery

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 47 · prototype

```
UE_API bool UE::Zen::Build::FBuildListRetriever::IsReadyForQuery() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994896)

<a id="sym-995386"></a>

## UE::Zen::Build::FBuildListRetriever::SetOnReadyForQuery

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 48 · prototype

```
UE_API void UE::Zen::Build::FBuildListRetriever::SetOnReadyForQuery(FOnReadyForQuery && InOnReadyForQuery)
```

[Разбор связанной реализации](symbols-0995.md#sym-994897)

<a id="sym-995387"></a>

## UE::Zen::Build::FBuildListRetriever::Refresh

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 49 · prototype

```
UE_API void UE::Zen::Build::FBuildListRetriever::Refresh()
```

[Разбор связанной реализации](symbols-0995.md#sym-994898)

<a id="sym-995388"></a>

## UE::Zen::Build::FBuildListRetriever::GetServiceInstance

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 51 · prototype

```
UE_API TSharedRef<FBuildServiceInstance> UE::Zen::Build::FBuildListRetriever::GetServiceInstance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-995389"></a>

## UE::Zen::Build::FBuildListRetriever::GenerateBuildTypesMap

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 71 · prototype

```
UE_API TMap<FString,TSharedRef<FBuildType,ESPMode::ThreadSafe>> UE::Zen::Build::FBuildListRetriever::GenerateBuildTypesMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-995390"></a>

## UE::Zen::Build::FBuildListRetriever::GetBucketInfo

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 81 · prototype

```
UE_API bool UE::Zen::Build::FBuildListRetriever::GetBucketInfo(const FString & BucketId,FBucketInfo & OutBucketInfo)
```

[Разбор связанной реализации](symbols-0995.md#sym-994913)

<a id="sym-995391"></a>

## UE::Zen::Build::FBuildListRetriever::OnNamespacesAndBucketsRefreshed

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 84 · prototype

```
void UE::Zen::Build::FBuildListRetriever::OnNamespacesAndBucketsRefreshed()
```

[Разбор связанной реализации](symbols-0995.md#sym-994899)

<a id="sym-995392"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 85 · prototype

```
void UE::Zen::Build::FBuildListRetriever::IssueBuildQueries(bool bIsGroupQuery)
```

[Разбор связанной реализации](symbols-0995.md#sym-994903)

<a id="sym-995393"></a>

## UE::Zen::Build::FBuildListRetriever::ExtractBuildsFromQueryResult

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 86 · prototype

```
void UE::Zen::Build::FBuildListRetriever::ExtractBuildsFromQueryResult(FListBuildsState & ListBuildsState)
```

[Разбор связанной реализации](symbols-0995.md#sym-994909)

<a id="sym-995394"></a>

## UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 87 · prototype

```
TArray<TSharedRef<FBuildGroup>> UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult(FListBuildsState & ListBuildsState)
```

Реализация для этой записи пока не установлена.

<a id="sym-995395"></a>

## UE::Zen::Build::FBuildListRetriever::MakeBuildType

Source/Developer/Zen/Public/Experimental/BuildListRetriever.h, строка 88 · prototype

```
TSharedRef<FBuildType,ESPMode::ThreadSafe> UE::Zen::Build::FBuildListRetriever::MakeBuildType(const FString & InBuildTypeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-995396"></a>

## UE::Zen::Build::FServiceSettings::ReadFromConfig

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 40 · prototype

```
UE_API bool UE::Zen::Build::FServiceSettings::ReadFromConfig()
```

[Разбор связанной реализации](symbols-0995.md#sym-994928)

<a id="sym-995397"></a>

## UE::Zen::Build::FServiceSettings::ReadFromURL

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 41 · prototype

```
UE_API bool UE::Zen::Build::FServiceSettings::ReadFromURL(FStringView InstanceURL)
```

[Разбор связанной реализации](symbols-0995.md#sym-994929)

<a id="sym-995398"></a>

## UE::Zen::Build::FServiceSettings::GetHost

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 43 · function

```
const FString & UE::Zen::Build::FServiceSettings::GetHost() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Host
```

<a id="sym-995399"></a>

## UE::Zen::Build::FServiceSettings::GetAuthScheme

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 44 · function

```
const FString & UE::Zen::Build::FServiceSettings::GetAuthScheme() const
```

Границы Ctags · строки 44–44

```
44 Возвращает AuthScheme
```

<a id="sym-995400"></a>

## UE::Zen::Build::FServiceSettings::GetOAuthProviderIdentifier

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 45 · function

```
const FString & UE::Zen::Build::FServiceSettings::GetOAuthProviderIdentifier() const
```

Границы Ctags · строки 45–45

```
45 Возвращает OAuthProviderIdentifier
```

<a id="sym-995401"></a>

## UE::Zen::Build::ENUM_CLASS_FLAGS

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 64 · prototype

```
UE::Zen::Build::ENUM_CLASS_FLAGS(EBuildTransferRequestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-995402"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCommitIdentifier

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 104 · prototype

```
UE_API FString UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCommitIdentifier() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994950)

<a id="sym-995403"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCookPlatform

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 105 · prototype

```
UE_API FString UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCookPlatform() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994951)

<a id="sym-995404"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetType

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 131 · prototype

```
UE_API EType UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetType() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994948)

<a id="sym-995405"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDestination

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 132 · prototype

```
UE_API FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDestination() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994949)

<a id="sym-995406"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDescription

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 134 · prototype

```
UE_API FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDescription() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994952)

<a id="sym-995407"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetRecentOutput

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 135 · prototype

```
UE_API FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetRecentOutput() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994953)

<a id="sym-995408"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetStatus

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 136 · prototype

```
UE_API EBuildTransferStatus UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetStatus() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994954)

<a id="sym-995409"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetLogFilename

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 137 · prototype

```
UE_API FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetLogFilename() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994955)

<a id="sym-995410"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetTransferDuration

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 139 · prototype

```
UE_API FMonotonicTimeSpan UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetTransferDuration() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994956)

<a id="sym-995411"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetCurrentProgress

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 141 · prototype

```
UE_API bool UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetCurrentProgress(FString & OutLabel,FString & OutDetail,float & OutPercent) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994957)

<a id="sym-995412"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetOverallProgress

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 142 · prototype

```
UE_API bool UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetOverallProgress(FString & OutLabel,FString & OutDetail,float & OutPercent) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994958)

<a id="sym-995413"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::RequestCancel

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 144 · prototype

```
UE_API void UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::RequestCancel()
```

[Разбор связанной реализации](symbols-0995.md#sym-994959)

<a id="sym-995414"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 156 · prototype

```
UE_API UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance()
```

[Разбор связанной реализации](symbols-0995.md#sym-994930)

<a id="sym-995415"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 157 · prototype

```
UE_API UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance(FStringView InstanceURL)
```

[Разбор связанной реализации](symbols-0995.md#sym-994931)

<a id="sym-995416"></a>

## UE::Zen::Build::FBuildServiceInstance::~FBuildServiceInstance

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 159 · prototype

```
UE_API UE::Zen::Build::FBuildServiceInstance::~FBuildServiceInstance()
```

[Разбор связанной реализации](symbols-0995.md#sym-994932)

<a id="sym-995417"></a>

## UE::Zen::Build::FBuildServiceInstance::GetSettings

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 161 · function

```
const FServiceSettings & UE::Zen::Build::FBuildServiceInstance::GetSettings() const
```

Границы Ctags · строки 161–164

```
163 Возвращает Settings
```

<a id="sym-995418"></a>

## UE::Zen::Build::FBuildServiceInstance::Connect

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 166 · prototype

```
UE_API void UE::Zen::Build::FBuildServiceInstance::Connect(bool bAllowInteractive,FOnConnectionComplete && OnConnectionComplete={})
```

[Разбор связанной реализации](symbols-0995.md#sym-994933)

<a id="sym-995419"></a>

## UE::Zen::Build::FBuildServiceInstance::RefreshNamespacesAndBuckets

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 167 · prototype

```
UE_API void UE::Zen::Build::FBuildServiceInstance::RefreshNamespacesAndBuckets(FOnRefreshNamespacesAndBucketsComplete && InOnRefreshNamespacesAndBucketsComplete={})
```

[Разбор связанной реализации](symbols-0995.md#sym-994935)

<a id="sym-995420"></a>

## UE::Zen::Build::FBuildServiceInstance::GetConnectionState

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 168 · prototype

```
UE_API EConnectionState UE::Zen::Build::FBuildServiceInstance::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994960)

<a id="sym-995421"></a>

## UE::Zen::Build::FBuildServiceInstance::GetEffectiveDomain

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 169 · prototype

```
UE_API FAnsiStringView UE::Zen::Build::FBuildServiceInstance::GetEffectiveDomain() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994961)

<a id="sym-995422"></a>

## UE::Zen::Build::FBuildServiceInstance::OnRefreshNamespacesAndBucketsComplete

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 171 · function

```
TMulticastDelegateRegistration<void ()> & UE::Zen::Build::FBuildServiceInstance::OnRefreshNamespacesAndBucketsComplete()
```

Границы Ctags · строки 171–171

```
171 Возвращает RefreshNamespacesAndBucketsComplete
```

<a id="sym-995423"></a>

## UE::Zen::Build::FBuildServiceInstance::GetNamespacesAndBuckets

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 173 · function

```
const TMultiMap<FString,FString> & UE::Zen::Build::FBuildServiceInstance::GetNamespacesAndBuckets() const
```

Границы Ctags · строки 173–173

```
173 Возвращает NamespacesAndBuckets
```

<a id="sym-995424"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuilds

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 175 · prototype

```
UE_API void UE::Zen::Build::FBuildServiceInstance::ListBuilds(FStringView Namespace,FStringView Bucket,FCbObject && Query,FOnListBuildsComplete && InOnListBuildsComplete)
```

[Разбор связанной реализации](symbols-0995.md#sym-994937)

<a id="sym-995425"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 176 · prototype

```
UE_API void UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets(FStringView Namespace,FStringView BucketRegex,FCbObject && Query,FOnListBuildsComplete && InOnListBuildsComplete)
```

[Разбор связанной реализации](symbols-0995.md#sym-994940)

<a id="sym-995426"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildContents

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 177 · prototype

```
UE_API void UE::Zen::Build::FBuildServiceInstance::ListBuildContents(FStringView Namespace,FStringView Bucket,FStringView BuildId,FOnListBuildContentsComplete && InOnListBuildContentsComplete)
```

[Разбор связанной реализации](symbols-0995.md#sym-994943)

<a id="sym-995427"></a>

## UE::Zen::Build::FBuildServiceInstance::StartBuildTransfer

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 179 · prototype

```
UE_API FBuildTransfer UE::Zen::Build::FBuildServiceInstance::StartBuildTransfer(const FCbObjectId & BuildId,FStringView Name,FStringView DestinationFolder,FStringView Namespace,FStringView Bucket,FStringView IncludeFilter=FStringView (),FStringView ExcludeFilter=FStringView (),FString && DownloadSpecJSONContents=FString (),TArray<FString> && PartIds=TArray<FString> (),TArray<FString> && PartNames=TArray<FString> (),FStringView HostOverride=FStringView (),EBuildTransferRequestFlags RequestFlags=EBuildTransferRequestFlags::Scavenge)
```

[Разбор связанной реализации](symbols-0995.md#sym-994945)

<a id="sym-995428"></a>

## UE::Zen::Build::FBuildServiceInstance::StartOplogBuildTransfer

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 193 · prototype

```
UE_API FBuildTransfer UE::Zen::Build::FBuildServiceInstance::StartOplogBuildTransfer(const FCbObjectId & BuildId,FStringView Name,FStringView DestinationProjectId,FStringView DestinationOplogId,FStringView RootDir,FStringView EngineDir,FStringView ProjectFilePath,FStringView Namespace,FStringView Bucket,FName TargetPlatformName,FStringView HostOverride=FStringView (),EBuildTransferRequestFlags RequestFlags=EBuildTransferRequestFlags::Clean)
```

[Разбор связанной реализации](symbols-0995.md#sym-994946)

<a id="sym-995429"></a>

## UE::Zen::Build::FBuildServiceInstance::RepeatBuildTransfer

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 207 · prototype

```
UE_API FBuildTransfer UE::Zen::Build::FBuildServiceInstance::RepeatBuildTransfer(FBuildTransfer ExistingTransfer)
```

[Разбор связанной реализации](symbols-0995.md#sym-994947)

<a id="sym-995430"></a>

## UE::Zen::Build::FBuildServiceInstance::Initialize

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 212 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::Initialize()
```

[Разбор связанной реализации](symbols-0995.md#sym-994962)

<a id="sym-995431"></a>

## UE::Zen::Build::FBuildServiceInstance::AcquireAccessToken

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 213 · prototype

```
bool UE::Zen::Build::FBuildServiceInstance::AcquireAccessToken(EDesktopLoginInteractionLevel InteractionLevel)
```

[Разбор связанной реализации](symbols-0995.md#sym-994963)

<a id="sym-995432"></a>

## UE::Zen::Build::FBuildServiceInstance::SetAccessTokenAndUnlock

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 214 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::SetAccessTokenAndUnlock(FScopeLock & Lock,FStringView Token,double RefreshDelay=0.0)
```

[Разбор связанной реализации](symbols-0995.md#sym-994964)

<a id="sym-995433"></a>

## UE::Zen::Build::FBuildServiceInstance::GetAccessToken

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 215 · prototype

```
FString UE::Zen::Build::FBuildServiceInstance::GetAccessToken() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994966)

<a id="sym-995434"></a>

## UE::Zen::Build::FBuildServiceInstance::AddZenUtilityBuildServerArguments

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 216 · prototype

```
FString UE::Zen::Build::FBuildServiceInstance::AddZenUtilityBuildServerArguments(const TCHAR * InCommandLineArgs) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994967)

<a id="sym-995435"></a>

## UE::Zen::Build::FBuildServiceInstance::InvokeZenUtilitySync

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 217 · prototype

```
bool UE::Zen::Build::FBuildServiceInstance::InvokeZenUtilitySync(FStringView CommandlineArgs,FString * Output=nullptr)
```

[Разбор связанной реализации](symbols-0995.md#sym-994968)

<a id="sym-995436"></a>

## UE::Zen::Build::FBuildServiceInstance::InvokeZenUtility

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 218 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::InvokeZenUtility(FStringView CommandlineArgs,FPreZenUtilityInvocation && PreInvocation,FOnZenUtilityInvocationComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0995.md#sym-994969)

<a id="sym-995437"></a>

## UE::Zen::Build::FBuildServiceInstance::CallOnRefreshNamespacesAndBucketsComplete

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 219 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::CallOnRefreshNamespacesAndBucketsComplete(FOnRefreshNamespacesAndBucketsComplete && InOnRefreshNamespacesAndBucketsComplete)
```

[Разбор связанной реализации](symbols-0995.md#sym-994971)

<a id="sym-995438"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordAcquireAccessTokenEvent

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 221 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::RecordAcquireAccessTokenEvent(bool Succeeded,const FString & MessageString={})
```

[Разбор связанной реализации](symbols-0995.md#sym-994977)

<a id="sym-995439"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordConnectionEvent

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 222 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::RecordConnectionEvent(bool Succeeded,const FString & MessageString={})
```

[Разбор связанной реализации](symbols-0995.md#sym-994978)

<a id="sym-995440"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordZenServerEvent

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 223 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::RecordZenServerEvent(bool Succeeded,const FString & MessageString={})
```

[Разбор связанной реализации](symbols-0995.md#sym-994979)

<a id="sym-995441"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordTransferStateEvent

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 224 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::RecordTransferStateEvent(TSharedRef<Private::FBuildTransferState> State)
```

[Разбор связанной реализации](symbols-0995.md#sym-994980)

<a id="sym-995442"></a>

## UE::Zen::Build::FBuildServiceInstance::KickBuildTransferThread

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 226 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::KickBuildTransferThread()
```

[Разбор связанной реализации](symbols-0995.md#sym-994972)

<a id="sym-995443"></a>

## UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 227 · prototype

```
void UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop()
```

[Разбор связанной реализации](symbols-0995.md#sym-994974)

<a id="sym-995444"></a>

## UE::Zen::Build::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/BuildServerInterface.h, строка 254 · prototype

```
bool UE::Zen::Build::LoadFromCompactBinary(FCbFieldView Field,FBuildServiceInstance::FBuildRecord & OutBuildRecord)
```

Реализация для этой записи пока не установлена.

<a id="sym-995445"></a>

## UE::Zen::FZenProjectStoreWriter::FZenProjectStoreWriter

Source/Developer/Zen/Public/Experimental/ZenProjectStoreWriter.h, строка 17 · prototype

```
UE_API UE::Zen::FZenProjectStoreWriter::FZenProjectStoreWriter(const TCHAR * TargetFileName)
```

[Разбор связанной реализации](symbols-0996.md#sym-995081)

<a id="sym-995446"></a>

## UE::Zen::FZenProjectStoreWriter::~FZenProjectStoreWriter

Source/Developer/Zen/Public/Experimental/ZenProjectStoreWriter.h, строка 18 · prototype

```
UE::Zen::FZenProjectStoreWriter::~FZenProjectStoreWriter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995447"></a>

## UE::Zen::FZenProjectStoreWriter::Write

Source/Developer/Zen/Public/Experimental/ZenProjectStoreWriter.h, строка 20 · prototype

```
UE_API bool UE::Zen::FZenProjectStoreWriter::Write(FStringView ServiceHostName,uint16 ServicePort,const FString & HostAuthJson,bool bIsRunningLocally,FStringView ProjectId,FStringView OplogId,FName TargetPlatformName)
```

[Разбор связанной реализации](symbols-0996.md#sym-995082)

<a id="sym-995448"></a>

## UE::Zen::FServicePluginSettings::ReadFromConfig

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 49 · prototype

```
UE_API bool UE::Zen::FServicePluginSettings::ReadFromConfig(const FString & InPluginName)
```

[Разбор связанной реализации](symbols-0996.md#sym-995208)

<a id="sym-995449"></a>

## UE::Zen::FServicePluginSettings::ReadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 50 · prototype

```
UE_API bool UE::Zen::FServicePluginSettings::ReadFromCompactBinary(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-0996.md#sym-995209)

<a id="sym-995450"></a>

## UE::Zen::FServicePluginSettings::WriteToCompactBinary

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 51 · prototype

```
UE_API void UE::Zen::FServicePluginSettings::WriteToCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995210)

<a id="sym-995451"></a>

## UE::Zen::FServiceSettings::IsSystemService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 89 · function

```
bool UE::Zen::FServiceSettings::IsSystemService() const
```

AST · строки 89–89

```
89 Возвращает bSystemService
```

<a id="sym-995452"></a>

## UE::Zen::FServiceSettings::IsAutoLaunch

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 90 · function

```
bool UE::Zen::FServiceSettings::IsAutoLaunch() const
```

AST · строки 90–90

```
90 Возвращает IsSystemService() || SettingsVariant.IsType<FServiceAutoLaunchSettings>()
```

<a id="sym-995453"></a>

## UE::Zen::FServiceSettings::IsConnectExisting

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 91 · function

```
bool UE::Zen::FServiceSettings::IsConnectExisting() const
```

AST · строки 91–91

```
91 Возвращает !IsSystemService() && SettingsVariant.IsType<FServiceConnectSettings>()
```

<a id="sym-995454"></a>

## UE::Zen::FServiceSettings::IsRequirePlugins

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 92 · function

```
bool UE::Zen::FServiceSettings::IsRequirePlugins() const
```

AST · строки 92–92

```
92 Возвращает IsAutoLaunch() && !SettingsVariant.Get<FServiceAutoLaunchSettings>().Plugins.IsEmpty()
```

<a id="sym-995455"></a>

## UE::Zen::FServiceSettings::GetRemoteNetworkService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 93 · function

```
ERemoteNetworkService UE::Zen::FServiceSettings::GetRemoteNetworkService() const
```

AST · строки 93–98

```
95 Если (bSystemService)
95   Возвращает SystemServiceSettings.RemoteNetworkService
96 Если (IsAutoLaunch())
96   Возвращает SettingsVariant.Get<FServiceAutoLaunchSettings>().RemoteNetworkService
97 Возвращает ERemoteNetworkService::None
```

<a id="sym-995456"></a>

## UE::Zen::FServiceSettings::ReadFromConfig

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 100 · prototype

```
UE_API bool UE::Zen::FServiceSettings::ReadFromConfig()
```

[Разбор связанной реализации](symbols-0996.md#sym-995212)

<a id="sym-995457"></a>

## UE::Zen::FServiceSettings::ReadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 101 · prototype

```
UE_API bool UE::Zen::FServiceSettings::ReadFromCompactBinary(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-0996.md#sym-995213)

<a id="sym-995458"></a>

## UE::Zen::FServiceSettings::ReadFromURL

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 102 · prototype

```
UE_API bool UE::Zen::FServiceSettings::ReadFromURL(FStringView InstanceURL)
```

[Разбор связанной реализации](symbols-0996.md#sym-995214)

<a id="sym-995459"></a>

## UE::Zen::FServiceSettings::WriteToCompactBinary

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 104 · prototype

```
UE_API void UE::Zen::FServiceSettings::WriteToCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995215)

<a id="sym-995460"></a>

## UE::Zen::FServiceSettings::TryApplyAutoLaunchOverride

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 107 · prototype

```
bool UE::Zen::FServiceSettings::TryApplyAutoLaunchOverride()
```

[Разбор связанной реализации](symbols-0996.md#sym-995216)

<a id="sym-995461"></a>

## UE::Zen::FZenWorkspaces::operator ==

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 131 · function

```
bool UE::Zen::FZenWorkspaces::operator ==(const FZenWorkspaces & Other) const
```

AST · строки 131–170

```
133 Если (ZenWorkspaces.Num() != Other.ZenWorkspaces.Num())
135   Возвращает false
138 Цикл — for (int32 Idx = 0; Idx < ZenWorkspaces.Num(); ++Idx)
140   Объявляет — const Workspace& CurrentWorkspace = ZenWorkspaces[Idx];
141   Объявляет — const Workspace& OtherWorkspace = Other.ZenWorkspaces[Idx];
143   Если (CurrentWorkspace.WorkspaceShares.Num() != OtherWorkspace.WorkspaceShares.Num())
145     Возвращает false
148   Если (CurrentWorkspace.Id != OtherWorkspace.Id || CurrentWorkspace.BaseDir != OtherWorkspace.BaseDir || CurrentWorkspace.bDynamicShare != OtherWorkspace.bDynamicShare)
152     Возвращает false
155   Цикл — for (int32 ShareIdx = 0; ShareIdx < CurrentWorkspace.WorkspaceShares.Num(); ++ShareIdx)
157     Объявляет — const Share& CurrentShare = CurrentWorkspace.WorkspaceShares[ShareIdx];
158     Объявляет — const Share& OtherShare = OtherWorkspace.WorkspaceShares[ShareIdx];
160     Если (CurrentShare.Id != OtherShare.Id || CurrentShare.Dir != OtherShare.Dir || CurrentShare.Alias != OtherShare.Alias)
164       Возвращает false
169 Возвращает true
```

<a id="sym-995462"></a>

## UE::Zen::Private::IsLocalAutoLaunched

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 180 · prototype

```
UE_API bool UE::Zen::Private::IsLocalAutoLaunched(FStringView InstanceURL)
```

[Разбор связанной реализации](symbols-0996.md#sym-995224)

<a id="sym-995463"></a>

## UE::Zen::Private::GetLocalDataCachePathOverride

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 181 · prototype

```
UE_API bool UE::Zen::Private::GetLocalDataCachePathOverride(FString & OutDataPath)
```

[Разбор связанной реализации](symbols-0996.md#sym-995225)

<a id="sym-995464"></a>

## UE::Zen::Private::GetLocalInstallPathOverride

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 189 · prototype

```
UE_API FString UE::Zen::Private::GetLocalInstallPathOverride()
```

[Разбор связанной реализации](symbols-0996.md#sym-995153)

Комментарий исходника

```
For testing purposes only.

This is a bit of a hack, to avoid issues in unit tests where we attempt to remove a copied binary when
testing install in link mode, or vice versa. During unit tests, we need to run those installations sandboxed
to their own install directory so as not to interfere with an actual running zenserver that is being
used outside of the unit tests.
```

<a id="sym-995465"></a>

## UE::Zen::Private::SetLocalInstallPathOverride

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 190 · prototype

```
UE_API void UE::Zen::Private::SetLocalInstallPathOverride(const FString & Path)
```

[Разбор связанной реализации](symbols-0996.md#sym-995152)

<a id="sym-995466"></a>

## UE::Zen::TryGetLocalServiceRunContext

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 196 · prototype

```
UE_API bool UE::Zen::TryGetLocalServiceRunContext(FZenLocalServiceRunContext & OutContext)
```

[Разбор связанной реализации](symbols-0996.md#sym-995226)

<a id="sym-995467"></a>

## UE::Zen::FZenLocalServiceRunContext::GetExecutable

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 201 · function

```
FString UE::Zen::FZenLocalServiceRunContext::GetExecutable() const
```

AST · строки 201–201

```
201 Возвращает Executable
```

<a id="sym-995468"></a>

## UE::Zen::FZenLocalServiceRunContext::GetCommandlineArguments

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 202 · function

```
FString UE::Zen::FZenLocalServiceRunContext::GetCommandlineArguments() const
```

AST · строки 202–202

```
202 Возвращает CommandlineArguments
```

<a id="sym-995469"></a>

## UE::Zen::FZenLocalServiceRunContext::GetWorkingDirectory

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 203 · function

```
FString UE::Zen::FZenLocalServiceRunContext::GetWorkingDirectory() const
```

AST · строки 203–203

```
203 Возвращает WorkingDirectory
```

<a id="sym-995470"></a>

## UE::Zen::FZenLocalServiceRunContext::GetDataPath

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 204 · function

```
FString UE::Zen::FZenLocalServiceRunContext::GetDataPath() const
```

AST · строки 204–204

```
204 Возвращает DataPath
```

<a id="sym-995471"></a>

## UE::Zen::FZenLocalServiceRunContext::GetShowConsole

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 205 · function

```
bool UE::Zen::FZenLocalServiceRunContext::GetShowConsole() const
```

AST · строки 205–205

```
205 Возвращает bShowConsole
```

<a id="sym-995472"></a>

## UE::Zen::FZenLocalServiceRunContext::GetLimitProcessLifetime

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 206 · function

```
bool UE::Zen::FZenLocalServiceRunContext::GetLimitProcessLifetime() const
```

AST · строки 206–206

```
206 Возвращает bLimitProcessLifetime
```

<a id="sym-995473"></a>

## UE::Zen::operator ==

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 208 · function

```
bool UE::Zen::operator ==(FZenLocalServiceRunContext LHS,FZenLocalServiceRunContext RHS)
```

AST · строки 208–211

```
210 Возвращает (LHS.Executable == RHS.Executable) && (LHS.CommandlineArguments == RHS.CommandlineArguments) && (LHS.WorkingDirectory == RHS.WorkingDirectory) && (LHS.DataPath == RHS.DataPath) && (LHS.bLimitProcessLifetime == RHS.bLimitProcessLifetime)
```

<a id="sym-995474"></a>

## UE::Zen::FZenLocalServiceRunContext::ReadFromJson

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 221 · prototype

```
bool UE::Zen::FZenLocalServiceRunContext::ReadFromJson(FJsonObject & JsonObject)
```

[Разбор связанной реализации](symbols-0996.md#sym-995227)

<a id="sym-995475"></a>

## UE::Zen::FZenLocalServiceRunContext::WriteToJson

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 222 · prototype

```
void UE::Zen::FZenLocalServiceRunContext::WriteToJson(TJsonWriter<TCHAR,TPrettyJsonPrintPolicy<TCHAR>> & Writer) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995228)

<a id="sym-995476"></a>

## UE::Zen::FZenLocalServiceRunContext::ReadFromJsonFile

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 224 · prototype

```
bool UE::Zen::FZenLocalServiceRunContext::ReadFromJsonFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0996.md#sym-995229)

<a id="sym-995477"></a>

## UE::Zen::FZenLocalServiceRunContext::WriteToJsonFile

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 225 · prototype

```
bool UE::Zen::FZenLocalServiceRunContext::WriteToJsonFile(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995230)

<a id="sym-995478"></a>

## UE::Zen::IsLocalServiceRunning

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 231 · prototype

```
UE_API bool UE::Zen::IsLocalServiceRunning(const TCHAR * DataPath,uint16 * OutPort=nullptr)
```

[Разбор связанной реализации](symbols-0996.md#sym-995231)

<a id="sym-995479"></a>

## UE::Zen::StartLocalService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 232 · prototype

```
UE_API bool UE::Zen::StartLocalService(const FZenLocalServiceRunContext & Context)
```

[Разбор связанной реализации](symbols-0996.md#sym-995233)

<a id="sym-995480"></a>

## UE::Zen::StopLocalService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 233 · prototype

```
UE_API bool UE::Zen::StopLocalService(const TCHAR * DataPath,double MaximumWaitDurationSeconds=25.0)
```

[Разбор связанной реализации](symbols-0996.md#sym-995234)

<a id="sym-995481"></a>

## UE::Zen::GetLocalServiceInstallPath

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 235 · prototype

```
UE_API FString UE::Zen::GetLocalServiceInstallPath()
```

[Разбор связанной реализации](symbols-0996.md#sym-995235)

<a id="sym-995482"></a>

## UE::Zen::GetLocalServiceInstallVersion

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 236 · prototype

```
UE_API FString UE::Zen::GetLocalServiceInstallVersion(bool bDetailed=true)
```

[Разбор связанной реализации](symbols-0996.md#sym-995237)

<a id="sym-995483"></a>

## UE::Zen::GetLocalInstallUtilityPath

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 237 · prototype

```
UE_API FString UE::Zen::GetLocalInstallUtilityPath()
```

[Разбор связанной реализации](symbols-0996.md#sym-995236)

<a id="sym-995484"></a>

## UE::Zen::GetLocalServiceHostAuth

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 239 · prototype

```
UE_API bool UE::Zen::GetLocalServiceHostAuth(FString & OutAuthJson)
```

[Разбор связанной реализации](symbols-0996.md#sym-995162)

<a id="sym-995485"></a>

## UE::Zen::FZenServiceEndpoint::FZenServiceEndpoint

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 255 · prototype

```
UE::Zen::FZenServiceEndpoint::FZenServiceEndpoint()
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995486"></a>

## UE::Zen::FZenServiceEndpoint::FZenServiceEndpoint

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 256 · prototype

```
UE::Zen::FZenServiceEndpoint::FZenServiceEndpoint(FStringView InName,uint16 InPort)
```

[Разбор связанной реализации](symbols-0996.md#sym-995138)

<a id="sym-995487"></a>

## UE::Zen::FZenServiceEndpoint::GetSocketType

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 257 · function

```
ESocketType UE::Zen::FZenServiceEndpoint::GetSocketType() const
```

AST · строки 257–257

```
257 Возвращает SocketType
```

<a id="sym-995488"></a>

## UE::Zen::FZenServiceEndpoint::GetName

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 258 · function

```
FStringView UE::Zen::FZenServiceEndpoint::GetName() const
```

AST · строки 258–258

```
258 Возвращает Name
```

<a id="sym-995489"></a>

## UE::Zen::FZenServiceEndpoint::GetHostName

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 259 · prototype

```
UE_API FStringView UE::Zen::FZenServiceEndpoint::GetHostName() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995139)

<a id="sym-995490"></a>

## UE::Zen::FZenServiceEndpoint::GetURL

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 260 · prototype

```
UE_API FString UE::Zen::FZenServiceEndpoint::GetURL() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995140)

<a id="sym-995491"></a>

## UE::Zen::FZenServiceEndpoint::GetPort

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 261 · function

```
uint16 UE::Zen::FZenServiceEndpoint::GetPort() const
```

AST · строки 261–261

```
261 Возвращает Port
```

<a id="sym-995492"></a>

## UE::Zen::FScopeZenService::FScopeZenService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 278 · prototype

```
UE_API UE::Zen::FScopeZenService::FScopeZenService()
```

[Разбор связанной реализации](symbols-0996.md#sym-995240)

<a id="sym-995493"></a>

## UE::Zen::FScopeZenService::FScopeZenService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 279 · prototype

```
UE_API UE::Zen::FScopeZenService::FScopeZenService(FStringView InstanceURL)
```

[Разбор связанной реализации](symbols-0996.md#sym-995241)

<a id="sym-995494"></a>

## UE::Zen::FScopeZenService::FScopeZenService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 280 · prototype

```
UE_API UE::Zen::FScopeZenService::FScopeZenService(FServiceSettings && InSettings)
```

[Разбор связанной реализации](symbols-0996.md#sym-995242)

<a id="sym-995495"></a>

## UE::Zen::FScopeZenService::~FScopeZenService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 281 · prototype

```
UE_API UE::Zen::FScopeZenService::~FScopeZenService()
```

[Разбор связанной реализации](symbols-0996.md#sym-995243)

<a id="sym-995496"></a>

## UE::Zen::FScopeZenService::GetInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 284 · function

```
const FZenServiceInstance & UE::Zen::FScopeZenService::GetInstance() const
```

Границы Ctags · строки 284–284

```
284 Возвращает *ServiceInstance
```

<a id="sym-995497"></a>

## UE::Zen::FScopeZenService::GetInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 285 · function

```
FZenServiceInstance & UE::Zen::FScopeZenService::GetInstance()
```

Границы Ctags · строки 285–285

```
285 Возвращает *ServiceInstance
```

<a id="sym-995498"></a>

## UE::Zen::GetDefaultServiceInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 306 · prototype

```
UE_API FZenServiceInstance & UE::Zen::GetDefaultServiceInstance()
```

[Разбор связанной реализации](symbols-0996.md#sym-995238)

Комментарий исходника

```
Gets the default Zen service instance.  The default instance is configured through ZenServiceInstance INI section.
The default instance can (depending on configuration):
 - Auto-launched on demand (optionally elevated on Windows)
 - Be copied out of the workspace tree before execution
 - Shared between multiple tools running concurrently (implemented by launching multiple instances and expecting them to communicate and shutdown as needed)
 - Instigate self-shutdown when all processes that requested it have terminated
 - Use a subdirectory of the existing local DDC cache path as Zen's data path
 - Use an upstream Zen service
 - Be overridden by commandline arguments to reference an existing running instance instead of auto-launching a new instance.
Note that no assumptions should be made about the hostname/port of the default instance.  Calling code should instead expect
that the instance is authoritative over the hostname/port that it will end up using and should query that information from the
instance as needed.
```

<a id="sym-995499"></a>

## UE::Zen::IsDefaultServicePresent

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 307 · prototype

```
UE_API bool UE::Zen::IsDefaultServicePresent()
```

[Разбор связанной реализации](symbols-0996.md#sym-995239)

<a id="sym-995500"></a>

## UE::Zen::FZenServiceInstance::FZenServiceInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 316 · prototype

```
UE_API UE::Zen::FZenServiceInstance::FZenServiceInstance()
```

[Разбор связанной реализации](symbols-0996.md#sym-995244)

<a id="sym-995501"></a>

## UE::Zen::FZenServiceInstance::FZenServiceInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 317 · prototype

```
UE_API UE::Zen::FZenServiceInstance::FZenServiceInstance(FStringView InstanceURL)
```

[Разбор связанной реализации](symbols-0996.md#sym-995245)

<a id="sym-995502"></a>

## UE::Zen::FZenServiceInstance::FZenServiceInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 318 · prototype

```
UE_API UE::Zen::FZenServiceInstance::FZenServiceInstance(FServiceSettings && InSettings)
```

[Разбор связанной реализации](symbols-0996.md#sym-995246)

<a id="sym-995503"></a>

## UE::Zen::FZenServiceInstance::~FZenServiceInstance

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 319 · prototype

```
UE_API UE::Zen::FZenServiceInstance::~FZenServiceInstance()
```

[Разбор связанной реализации](symbols-0996.md#sym-995247)

<a id="sym-995504"></a>

## UE::Zen::FZenServiceInstance::GetPath

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 321 · prototype

```
UE_API const FString UE::Zen::FZenServiceInstance::GetPath() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995248)

<a id="sym-995505"></a>

## UE::Zen::FZenServiceInstance::GetServiceSettings

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 322 · function

```
const FServiceSettings & UE::Zen::FZenServiceInstance::GetServiceSettings() const
```

Границы Ctags · строки 322–322

```
322 Возвращает Settings
```

<a id="sym-995506"></a>

## UE::Zen::FZenServiceInstance::IsServiceRunning

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 323 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::IsServiceRunning()
```

[Разбор связанной реализации](symbols-0996.md#sym-995249)

<a id="sym-995507"></a>

## UE::Zen::FZenServiceInstance::IsServiceReady

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 324 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::IsServiceReady()
```

[Разбор связанной реализации](symbols-0996.md#sym-995250)

<a id="sym-995508"></a>

## UE::Zen::FZenServiceInstance::IsServiceRunningLocally

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 325 · function

```
bool UE::Zen::FZenServiceInstance::IsServiceRunningLocally() const
```

AST · строки 325–325

```
325 Возвращает bIsRunningLocally
```

<a id="sym-995509"></a>

## UE::Zen::FZenServiceInstance::GetEndpoint

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 326 · function

```
const FZenServiceEndpoint & UE::Zen::FZenServiceInstance::GetEndpoint() const
```

Границы Ctags · строки 326–326

```
326 Возвращает Endpoint
```

<a id="sym-995510"></a>

## UE::Zen::FZenServiceInstance::TryRecovery

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 334 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::TryRecovery(ERecoveryMode RecoveryMode)
```

[Разбор связанной реализации](symbols-0996.md#sym-995252)

<a id="sym-995511"></a>

## UE::Zen::FZenServiceInstance::GetCacheStats

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 336 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::GetCacheStats(FZenCacheStats & Stats)
```

[Разбор связанной реализации](symbols-0996.md#sym-995287)

<a id="sym-995512"></a>

## UE::Zen::FZenServiceInstance::GetProjectStats

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 337 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::GetProjectStats(FZenProjectStats & Stats)
```

[Разбор связанной реализации](symbols-0996.md#sym-995289)

<a id="sym-995513"></a>

## UE::Zen::FZenServiceInstance::GatherAnalytics

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 338 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::GatherAnalytics(TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0996.md#sym-995294)

<a id="sym-995514"></a>

## UE::Zen::FZenServiceInstance::GetWorkspaceCount

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 340 · prototype

```
UE_API int32 UE::Zen::FZenServiceInstance::GetWorkspaceCount() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995297)

<a id="sym-995515"></a>

## UE::Zen::FZenServiceInstance::GetWorkspaces

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 341 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::GetWorkspaces(FZenWorkspaces & Workspaces) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995295)

<a id="sym-995516"></a>

## UE::Zen::FZenServiceInstance::GetGCStatus

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 343 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::GetGCStatus(FGCStatus & Status)
```

[Разбор связанной реализации](symbols-0996.md#sym-995291)

<a id="sym-995517"></a>

## UE::Zen::FZenServiceInstance::RequestGC

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 344 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::RequestGC(const bool * OverrideCollectSmallObjects=nullptr,const uint32 * OverrideMaxCacheDuration=nullptr)
```

[Разбор связанной реализации](symbols-0996.md#sym-995293)

<a id="sym-995518"></a>

## UE::Zen::FZenServiceInstance::AddSponsorProcessIDs

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 346 · prototype

```
UE_API bool UE::Zen::FZenServiceInstance::AddSponsorProcessIDs(TArrayView<uint32> SponsorProcessIDs)
```

[Разбор связанной реализации](symbols-0996.md#sym-995253)

<a id="sym-995519"></a>

## UE::Zen::FZenServiceInstance::GetAutoLaunchedPort

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 348 · prototype

```
UE_API uint16 UE::Zen::FZenServiceInstance::GetAutoLaunchedPort()
```

[Разбор связанной реализации](symbols-0996.md#sym-995254)

<a id="sym-995520"></a>

## UE::Zen::FZenServiceInstance::Initialize

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 352 · prototype

```
void UE::Zen::FZenServiceInstance::Initialize()
```

[Разбор связанной реализации](symbols-0996.md#sym-995259)

<a id="sym-995521"></a>

## UE::Zen::FZenServiceInstance::ConditionalUpdateLocalInstall

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 353 · prototype

```
bool UE::Zen::FZenServiceInstance::ConditionalUpdateLocalInstall(FServiceAutoLaunchSettings::EInstallMode InstallMode)
```

[Разбор связанной реализации](symbols-0996.md#sym-995284)

<a id="sym-995522"></a>

## UE::Zen::FZenServiceInstance::WriteLocalPluginsConfig

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 354 · prototype

```
bool UE::Zen::FZenServiceInstance::WriteLocalPluginsConfig()
```

[Разбор связанной реализации](symbols-0996.md#sym-995285)

<a id="sym-995523"></a>

## UE::Zen::FZenServiceInstance::AutoLaunch

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 355 · prototype

```
bool UE::Zen::FZenServiceInstance::AutoLaunch(const FServiceAutoLaunchSettings & InSettings,const FString & ExecutablePath,const FString & ExecutionContextFilePath,FZenServiceEndpoint & OutEndpoint)
```

[Разбор связанной реализации](symbols-0996.md#sym-995286)

<a id="sym-995524"></a>

## UE::Zen::FZenServiceInstance::ConditionalUpdateSystemServiceInstall

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 356 · prototype

```
bool UE::Zen::FZenServiceInstance::ConditionalUpdateSystemServiceInstall(const FSystemServiceSettings & InSettings)
```

[Разбор связанной реализации](symbols-0996.md#sym-995283)

<a id="sym-995525"></a>

## UE::Zen::FZenServiceInstance::PingService

Source/Developer/Zen/Public/Experimental/ZenServerInterface.h, строка 357 · prototype

```
bool UE::Zen::FZenServiceInstance::PingService(uint32_t AttemptCount,bool Silent)
```

[Разбор связанной реализации](symbols-0996.md#sym-995251)

<a id="sym-995526"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 116 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenSizeStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995363)

<a id="sym-995527"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 117 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCIDSizeStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995364)

<a id="sym-995528"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 118 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCIDStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995365)

<a id="sym-995529"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 120 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FGeneralStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995366)

<a id="sym-995530"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 121 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FRequestStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995367)

<a id="sym-995531"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 122 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FEndPointStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995368)

<a id="sym-995532"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 123 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats::FUpstreamStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995369)

<a id="sym-995533"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 124 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenCacheStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995370)

<a id="sym-995534"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 126 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats::FReadWriteDeleteStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995371)

<a id="sym-995535"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 127 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats::FHitMissWriteStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995372)

<a id="sym-995536"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 128 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats::FGeneralStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995373)

<a id="sym-995537"></a>

## UE::Zen::LoadFromCompactBinary

Source/Developer/Zen/Public/Experimental/ZenStatistics.h, строка 129 · prototype

```
UE_API bool UE::Zen::LoadFromCompactBinary(FCbFieldView Field,FZenProjectStats & OutValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995374)

<a id="sym-995538"></a>

## UE::IFileManager::Get

Source/Developer/Zen/Tests/ZenTest.cpp, строка 25 · prototype

```
UE::IFileManager::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-995539"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 45 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995540"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 51 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995541"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 53 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995542"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 71 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995543"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 77 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995544"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 79 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995545"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 97 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995546"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 103 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995547"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 107 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995548"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 123 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995549"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 129 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995550"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 133 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995551"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 149 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995552"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 155 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995553"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 159 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995554"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 175 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995555"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 181 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995556"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 185 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995557"></a>

## UE::ScopeZenService

Source/Developer/Zen/Tests/ZenTest.cpp, строка 201 · prototype

```
FScopeZenService UE::ScopeZenService(MoveTemp (ZenTestServiceSettings))
```

Реализация для этой записи пока не установлена.

<a id="sym-995558"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 207 · prototype

```
UE::CHECK(IsLocalServiceRunning (* DefaultDataPath,& DetectedPort))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995559"></a>

## UE::CHECK

Source/Developer/Zen/Tests/ZenTest.cpp, строка 211 · prototype

```
UE::CHECK(StopLocalService (* DefaultDataPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-995560"></a>

## UE::ReportCompactBinaryDifferences

Source/Developer/ZenOplogUtils/Private/DiffCompactBinary.cpp, строка 10 · prototype

```
void UE::ReportCompactBinaryDifferences(TArray<FUtf8StringView> & PropertyNameStack,FCbFieldView Entry1,FCbFieldView Entry2,TArray<FCbEntryDifference> & OutResults)
```

[Разбор связанной реализации](symbols-0996.md#sym-995564)

<a id="sym-995561"></a>

## UE::CreatePropertyHierarchicalName

Source/Developer/ZenOplogUtils/Private/DiffCompactBinary.cpp, строка 12 · function

```
FUtf8String UE::CreatePropertyHierarchicalName(const TArray<FUtf8StringView> & PropertyNameStack,FUtf8StringView PropertyName={})
```

AST · строки 12–29

```
14 Объявляет — TUtf8StringBuilder<256> NameBuilder;
15 Перебор — for (const FUtf8StringView& Property : PropertyNameStack)
17   Вызывает NameBuilder.Append(Property)
18   Вызывает NameBuilder.Add(GCbDelimiter)
20 Если (PropertyName.Len() == 0 && NameBuilder.Len() > 0)
22   Вызывает NameBuilder.RemoveSuffix(1)
24 Иначе
26   Вызывает NameBuilder.Append(PropertyName)
28 Возвращает NameBuilder.ToString()
```

<a id="sym-995562"></a>

## UE::ReportCompactBinaryDifferences

Source/Developer/ZenOplogUtils/Private/DiffCompactBinary.cpp, строка 31 · function

```
void UE::ReportCompactBinaryDifferences(TArray<FUtf8StringView> & PropertyNameStack,FCbObjectView Entry1,FCbObjectView Entry2,TArray<FCbEntryDifference> & OutResults)
```

AST · строки 31–83

```
34 Операция — struct FCachedObjectFields { FCbFieldView Entry1; FCbFieldView Entry2; }
39 Объявляет — TArray<FUtf8StringView, TInlineAllocator<16>> AllKeys;
40 Объявляет — TArray<FCachedObjectFields, TInlineAllocator<16>> AllFields;
41 Перебор — for (const FCbFieldView EntryChild : Entry1)
43   Если (EntryChild.HasName())
45     Вызывает AllKeys.Add(EntryChild.GetName())
46     Вызывает AllFields.Add(FCachedObjectFields { .Entry1 = EntryChild })
52 Перебор — for (const FCbFieldView EntryChild : Entry2)
54   Если (EntryChild.HasName())
56     Объявляет — int32 NewIndex = AllKeys.AddUnique(EntryChild.GetName());
57     Если (NewIndex >= AllFields.Num())
59       Вызывает AllFields.Emplace()
61     Записывает в AllFields[NewIndex].Entry2 значение EntryChild
65 Цикл — for (int32 FieldIndex = 0; FieldIndex < AllFields.Num(); ++FieldIndex)
67   Объявляет — const FCbFieldView& Entry1Child = AllFields[FieldIndex].Entry1;
68   Объявляет — const FCbFieldView& Entry2Child = AllFields[FieldIndex].Entry2;
69   Если (Entry1Child && Entry2Child)
71     Вызывает ReportCompactBinaryDifferences(PropertyNameStack, Entry1Child, Entry2Child, OutResults)
73   Иначе
75     Вызывает OutResults.Add( { .PropertyName = CreatePropertyHierarchicalName(PropertyNameStack, AllKeys[FieldIndex]), .OldValue = Entry1Child, .NewValue = Entry2Child })
```

<a id="sym-995563"></a>

## UE::ReportCompactBinaryDifferences

Source/Developer/ZenOplogUtils/Private/DiffCompactBinary.cpp, строка 87 · function

```
void UE::ReportCompactBinaryDifferences(TArray<FUtf8StringView> & PropertyNameStack,FCbArrayView Entry1,FCbArrayView Entry2,TArray<FCbEntryDifference> & OutResults)
```

AST · строки 87–115

```
89 Если (Entry1.Num() == Entry2.Num())
91   Объявляет — FCbFieldViewIterator Array1Iterator = Entry1.CreateViewIterator();
92   Объявляет — FCbFieldViewIterator Array2Iterator = Entry2.CreateViewIterator();
93   Объявляет — int32 ArrayIndex = 0;
94   Объявляет — UTF8CHAR ArrayIndexBuffer[32] = { 0 };
95   Цикл с условием — while (Array1Iterator)
97     Вызывает FCStringUtf8::Sprintf(ArrayIndexBuffer, "%d", ArrayIndex++)
98     Вызывает PropertyNameStack.Push(ArrayIndexBuffer)
99     Вызывает ReportCompactBinaryDifferences(PropertyNameStack, Array1Iterator, Array2Iterator, OutResults)
100     Вызывает PropertyNameStack.Pop()
101     Операция — ++Array1Iterator
102     Операция — ++Array2Iterator
105 Иначе
108   Вызывает OutResults.Add( { .PropertyName = CreatePropertyHierarchicalName(PropertyNameStack), .OldValue = Entry1.AsFieldView(), .NewValue = Entry2.AsFieldView() })
```

<a id="sym-995564"></a>

## UE::ReportCompactBinaryDifferences

Source/Developer/ZenOplogUtils/Private/DiffCompactBinary.cpp, строка 117 · function

```
void UE::ReportCompactBinaryDifferences(TArray<FUtf8StringView> & PropertyNameStack,FCbFieldView Entry1,FCbFieldView Entry2,TArray<FCbEntryDifference> & OutResults)
```

AST · строки 117–145

```
119 Объявляет — const bool EntryHasName = Entry1.HasName() && Entry2.HasName();
120 Если (EntryHasName)
122   Вызывает PropertyNameStack.Push(Entry1.GetName())
124 Если (Entry1.IsObject() && Entry2.IsObject())
126   Вызывает ReportCompactBinaryDifferences(PropertyNameStack, Entry1.AsObjectView(), Entry2.AsObjectView(), OutResults)
128 Иначе
128   Если (Entry1.IsArray() && Entry2.IsArray())
130     Вызывает ReportCompactBinaryDifferences(PropertyNameStack, Entry1.AsArrayView(), Entry2.AsArrayView(), OutResults)
132   Иначе
132     Если (!Entry1.Equals(Entry2))
134       Вызывает OutResults.Add( { .PropertyName = CreatePropertyHierarchicalName(PropertyNameStack), .OldValue = Entry1, .NewValue = Entry2 })
141 Если (EntryHasName)
143   Вызывает PropertyNameStack.Pop()
```

<a id="sym-995565"></a>

## UE::DiffCompactBinary

Source/Developer/ZenOplogUtils/Private/DiffCompactBinary.cpp, строка 147 · function

```
TArray<FCbEntryDifference> UE::DiffCompactBinary(const FCbFieldView & cb1,const FCbFieldView & cb2)
```

AST · строки 147–154

```
149 Объявляет — TArray<FCbEntryDifference> Results;
150 Объявляет — TArray<FUtf8StringView> PropertyNames;
151 Вызывает PropertyNames.Reserve(10)
152 Вызывает ReportCompactBinaryDifferences(PropertyNames, cb1, cb2, Results)
153 Возвращает Results
```

<a id="sym-995566"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenOplogUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995567"></a>

## UE::OpDiffContainsCookedOutputChange

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 16 · function

```
bool UE::OpDiffContainsCookedOutputChange(const UE::FOplogDiffChangedOp & Op)
```

AST · строки 16–25

```
18 Объявляет — static const FUtf8String PackageDataArrayName = TEXT("packagedata");
19 Объявляет — static const FUtf8String BulkDataArrayName = TEXT("bulkdata");
20 Объявляет — static const FUtf8String FilesArrayName = TEXT("files");
21 Объявляет — static const FUtf8String CookedDataHashPropertyName = TEXT("data");
22 Возвращает (OpDiffContainsArrayValueChange(Op, PackageDataArrayName, CookedDataHashPropertyName) || OpDiffContainsArrayValueChange(Op, BulkDataArrayName, CookedDataHashPropertyName) || OpDiffContainsArrayValueChange(Op, FilesArrayName, CookedDataHashPropertyName))
```

<a id="sym-995568"></a>

## UE::DiffManifests

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 27 · function

```
FOplogDiffResults UE::DiffManifests(const FOplogManifest & Manifest1,const FOplogManifest & Manifest2)
```

AST · строки 27–95

```
29 Объявляет — FOplogDiffResults Results;
30 Записывает в Results.Manifest1Data значение Manifest1.AllOpsCbData
31 Записывает в Results.Manifest2Data значение Manifest2.AllOpsCbData
35 Объявляет — TArray<FOplogDiffResults> TaskContexts;
36 Вызывает ParallelForWithTaskContext(TaskContexts, Manifest2.Ops.Num(), [&Manifest1, &Manifest2](FOplogDiffResults& RunContext, int32 OpIndex) { const FUtf8String& Op2Key = Manifest2.Ops[OpIndex].GetKey(); const int32* FoundManifest1Index = Manifest1.OpKeyToIndex.Find(Op2Key); if (FoundManifest1Index == nullptr) { RunContext.OpsMissingInManifest1.Add(Op2Key); } })
45 Перебор — for (FOplogDiffResults& TaskResult : TaskContexts) // Combine results
47   Вызывает Results.OpsMissingInManifest1.Append(MoveTemp(TaskResult.OpsMissingInManifest1))
53 Объявляет — TArray<FOplogDiffResults> TaskContexts;
54 Вызывает ParallelForWithTaskContext(TaskContexts, Manifest1.Ops.Num(), [&Manifest1, &Manifest2](FOplogDiffResults& RunContext, int32 OpIndex) { const TPair<FUtf8String, uint32>& Op1KeyAndHash = Manifest1.OpKeysAndHashes[OpIndex]; const int32* FoundManifest2Index = Manifest2.OpKeyToIndex.FindByHash(Op1KeyAndHash.Value, Op1KeyAndHash.Key); if (FoundManifest2Index == nullptr) { RunContext.OpsMissingInManifest2.Add(Op1KeyAndHash.Key); } else { const FOplogManifest::FOp& Op2 = Manifest2.Ops[*FoundManifest2Index]; TArray<FCbEntryDifference> Differences = DiffCompactBinary(Manifest1.Ops[OpIndex].CbData, Op2.CbData); if (Differences.Num() == 0) { RunContext.IdenticalOps.Add(Op1KeyAndHash.Key); } else { Algo::SortBy(Differences, &FCbEntryDifference::PropertyName); // Sort changed properties by name FOplogDiffChangedOp ChangedOp = { Op1KeyAndHash.Key , MoveTemp(Differences) }; if (OpDiffContainsCookedOutputChange(ChangedOp)) { RunContext.ChangedOpsWithOutputDifferences.Emplace(MoveTemp(ChangedOp)); } else { RunContext.ChangedOpsWithSameOutput.Emplace(MoveTemp(ChangedOp)); } } } })
85 Перебор — for (FOplogDiffResults& TaskResult : TaskContexts) // Combine results
87   Вызывает Results.ChangedOpsWithOutputDifferences.Append(MoveTemp(TaskResult.ChangedOpsWithOutputDifferences))
88   Вызывает Results.ChangedOpsWithSameOutput.Append(MoveTemp(TaskResult.ChangedOpsWithSameOutput))
89   Вызывает Results.IdenticalOps.Append(MoveTemp(TaskResult.IdenticalOps))
90   Вызывает Results.OpsMissingInManifest2.Append(MoveTemp(TaskResult.OpsMissingInManifest2))
94 Возвращает Results
```

<a id="sym-995569"></a>

## UE::DiffManifests::__anon23f4ac2a0102

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 37 · function

```
UE::DiffManifests::__anon23f4ac2a0102(FOplogDiffResults& RunContext, int32 OpIndex)
```

Лямбда AST · строки 37–44

```
36 Захват лямбды — [&Manifest1, &Manifest2]
38 Объявляет — const FUtf8String& Op2Key = Manifest2.Ops[OpIndex].GetKey();
39 Объявляет — const int32* FoundManifest1Index = Manifest1.OpKeyToIndex.Find(Op2Key);
40 Если (FoundManifest1Index == nullptr)
42   Вызывает RunContext.OpsMissingInManifest1.Add(Op2Key)
```

<a id="sym-995570"></a>

## UE::DiffManifests::__anon23f4ac2a0202

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 55 · function

```
UE::DiffManifests::__anon23f4ac2a0202(FOplogDiffResults& RunContext, int32 OpIndex)
```

Лямбда AST · строки 55–84

```
54 Захват лямбды — [&Manifest1, &Manifest2]
56 Объявляет — const TPair<FUtf8String, uint32>& Op1KeyAndHash = Manifest1.OpKeysAndHashes[OpIndex];
57 Объявляет — const int32* FoundManifest2Index = Manifest2.OpKeyToIndex.FindByHash(Op1KeyAndHash.Value, Op1KeyAndHash.Key);
58 Если (FoundManifest2Index == nullptr)
60   Вызывает RunContext.OpsMissingInManifest2.Add(Op1KeyAndHash.Key)
62 Иначе
64   Объявляет — const FOplogManifest::FOp& Op2 = Manifest2.Ops[*FoundManifest2Index];
65   Объявляет — TArray<FCbEntryDifference> Differences = DiffCompactBinary(Manifest1.Ops[OpIndex].CbData, Op2.CbData);
66   Если (Differences.Num() == 0)
68     Вызывает RunContext.IdenticalOps.Add(Op1KeyAndHash.Key)
70   Иначе
72     Вызывает Algo::SortBy(Differences, &FCbEntryDifference::PropertyName)
73     Объявляет — FOplogDiffChangedOp ChangedOp = { Op1KeyAndHash.Key , MoveTemp(Differences) };
74     Если (OpDiffContainsCookedOutputChange(ChangedOp))
76       Вызывает RunContext.ChangedOpsWithOutputDifferences.Emplace(MoveTemp(ChangedOp))
78     Иначе
80       Вызывает RunContext.ChangedOpsWithSameOutput.Emplace(MoveTemp(ChangedOp))
```

<a id="sym-995571"></a>

## UE::ChangeIsArrayOrEntryModification

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 97 · function

```
bool UE::ChangeIsArrayOrEntryModification(const FCbEntryDifference & Entry,FUtf8StringView ArrayName,FUtf8StringView PropertyName)
```

AST · строки 97–126

```
99 Вызывает check(ArrayName.Len() > 0 && PropertyName.Len() > 0)
100 Объявляет — FUtf8StringView EntryPropName(Entry.PropertyName);
101 Если (EntryPropName.StartsWith(ArrayName, ESearchCase::IgnoreCase))
103   Вызывает EntryPropName.RightChopInline(ArrayName.Len())
104   Если (EntryPropName.Len() == 0)
106     Возвращает true
108   Если (EntryPropName.EndsWith(PropertyName, ESearchCase::IgnoreCase))
110     Вызывает EntryPropName.LeftChopInline(PropertyName.Len())
111     Если (EntryPropName.StartsWith('/') && EntryPropName.EndsWith('/') && EntryPropName.Len() > 2)
113       Вызывает EntryPropName.MidInline(1, EntryPropName.Len() - 2)
115       Объявляет — auto RemainingAsTchar = StringCast<TCHAR>(EntryPropName.GetData(), EntryPropName.Len());
116       Объявляет — TCHAR* TextEnd = nullptr;
117       Вызывает FCString::Strtoi(RemainingAsTchar.Get(), &TextEnd, 10)
118       Если (TextEnd == (RemainingAsTchar.Get() + RemainingAsTchar.Length()))
120         Возвращает true
125 Возвращает false
```

<a id="sym-995572"></a>

## UE::OpDiffContainsArrayValueChange

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 128 · function

```
bool UE::OpDiffContainsArrayValueChange(const FOplogDiffChangedOp & Op,FUtf8StringView ArrayName,FUtf8StringView PropertyName)
```

AST · строки 128–138

```
130 Перебор — for (const FCbEntryDifference& Entry : Op.Value)
132   Если (ChangeIsArrayOrEntryModification(Entry, ArrayName, PropertyName))
134     Возвращает true
137 Возвращает false
```

<a id="sym-995573"></a>

## UE::SortDiffResults

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 140 · function

```
void UE::SortDiffResults(FOplogDiffResults & FullResults)
```

AST · строки 140–147

```
142 Вызывает Algo::Sort(FullResults.IdenticalOps)
143 Вызывает Algo::Sort(FullResults.OpsMissingInManifest1)
144 Вызывает Algo::Sort(FullResults.OpsMissingInManifest2)
145 Вызывает Algo::SortBy(FullResults.ChangedOpsWithSameOutput, &FOplogDiffChangedOp::Key)
146 Вызывает Algo::SortBy(FullResults.ChangedOpsWithOutputDifferences, &FOplogDiffChangedOp::Key)
```

<a id="sym-995574"></a>

## UE::OutputEachOp

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 151 · function

```
void UE::OutputEachOp(const TArray<OpEntry> & Results,TFunction<void (const OpEntry &)> OutputFn)
```

AST · строки 151–157

```
153 Перебор — for (const OpEntry& Package : Results)
155   Вызывает OutputFn(Package)
```

<a id="sym-995575"></a>

## UE::OutputManifestDiffResultsToJsonImpl

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 160 · function

```
void UE::OutputManifestDiffResultsToJsonImpl(TSharedRef<TJsonWriter<>> & JsonWriter,const FOplogDiffResults & Results,bool bOutputIdentical)
```

AST · строки 160–225

```
162 Объявляет — auto OutputChangedOp = [&JsonWriter](const FOplogDiffChangedOp& Package) { JsonWriter->WriteObjectStart(); JsonWriter->WriteValue("Key", Package.Key); JsonWriter->WriteArrayStart("Diffs"); TUtf8StringBuilder<1024> PropertyDataAsJson; for (const FCbEntryDifference& Difference : Package.Value) { JsonWriter->WriteObjectStart(); JsonWriter->WriteValue("Property", Difference.PropertyName); if constexpr (bOutputPropertyDifferences) { if (Difference.OldValue.HasValue()) { PropertyDataAsJson.Reset(); CompactBinaryToJson(Difference.OldValue, PropertyDataAsJson); JsonWriter->WriteArrayStart("Old"); // We must surround values in arrays since objects cannot contain un-named values JsonWriter->WriteRawJSONValue(PropertyDataAsJson.ToString()); JsonWriter->WriteArrayEnd(); } if (Difference.NewValue.HasValue()) { PropertyDataAsJson.Reset(); CompactBinaryToJson(Difference.NewValue, PropertyDataAsJson); JsonWriter->WriteArrayStart("New"); JsonWriter->WriteRawJSONValue(PropertyDataAsJson.ToString()); JsonWriter->WriteArrayEnd(); } } JsonWriter->WriteObjectEnd(); } JsonWriter->WriteArrayEnd(); // Diffs JsonWriter->WriteObjectEnd(); };
196 Вызывает JsonWriter->WriteObjectStart("Diff")
197 Вызывает JsonWriter->WriteArrayStart("ChangedOpsWithSameOutput")
198 Вызывает OutputEachOp<FOplogDiffChangedOp>(Results.ChangedOpsWithSameOutput, OutputChangedOp)
199 Вызывает JsonWriter->WriteArrayEnd()
200 Вызывает JsonWriter->WriteArrayStart("ChangedOpsWithOutputDifferences")
201 Вызывает OutputEachOp<FOplogDiffChangedOp>(Results.ChangedOpsWithOutputDifferences, OutputChangedOp)
202 Вызывает JsonWriter->WriteArrayEnd()
203 Вызывает JsonWriter->WriteArrayStart("MissingInManifest1")
204 Вызывает OutputEachOp<FUtf8String>(Results.OpsMissingInManifest1, [&JsonWriter](const FUtf8String& Package) { JsonWriter->WriteValue(Package); })
208 Вызывает JsonWriter->WriteArrayEnd()
209 Вызывает JsonWriter->WriteArrayStart("MissingInManifest2")
210 Вызывает OutputEachOp<FUtf8String>(Results.OpsMissingInManifest2, [&JsonWriter](const FUtf8String& Package) { JsonWriter->WriteValue(Package); })
214 Вызывает JsonWriter->WriteArrayEnd()
215 Если (bOutputIdentical)
217   Вызывает JsonWriter->WriteArrayStart("Identical")
218   Вызывает OutputEachOp<FUtf8String>(Results.IdenticalOps, [&JsonWriter](const FUtf8String& Package) { JsonWriter->WriteValue(Package); })
222   Вызывает JsonWriter->WriteArrayEnd()
224 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-995576"></a>

## UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0302

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 163 · function

```
UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0302(const FOplogDiffChangedOp& Package)
```

Лямбда AST · строки 163–195

```
162 Захват лямбды — [&JsonWriter]
164 Вызывает JsonWriter->WriteObjectStart()
165 Вызывает JsonWriter->WriteValue("Key", Package.Key)
166 Вызывает JsonWriter->WriteArrayStart("Diffs")
167 Объявляет — TUtf8StringBuilder<1024> PropertyDataAsJson;
168 Перебор — for (const FCbEntryDifference& Difference : Package.Value)
170   Вызывает JsonWriter->WriteObjectStart()
171   Вызывает JsonWriter->WriteValue("Property", Difference.PropertyName)
172   Если (bOutputPropertyDifferences)
174     Если (Difference.OldValue.HasValue())
176       Вызывает PropertyDataAsJson.Reset()
177       Вызывает CompactBinaryToJson(Difference.OldValue, PropertyDataAsJson)
178       Вызывает JsonWriter->WriteArrayStart("Old")
179       Вызывает JsonWriter->WriteRawJSONValue(PropertyDataAsJson.ToString())
180       Вызывает JsonWriter->WriteArrayEnd()
182     Если (Difference.NewValue.HasValue())
184       Вызывает PropertyDataAsJson.Reset()
185       Вызывает CompactBinaryToJson(Difference.NewValue, PropertyDataAsJson)
186       Вызывает JsonWriter->WriteArrayStart("New")
187       Вызывает JsonWriter->WriteRawJSONValue(PropertyDataAsJson.ToString())
188       Вызывает JsonWriter->WriteArrayEnd()
191   Вызывает JsonWriter->WriteObjectEnd()
193 Вызывает JsonWriter->WriteArrayEnd()
194 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-995577"></a>

## UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0402

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 205 · function

```
UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0402(const FUtf8String& Package)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [&JsonWriter]
206 Вызывает JsonWriter->WriteValue(Package)
```

<a id="sym-995578"></a>

## UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0502

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 211 · function

```
UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0502(const FUtf8String& Package)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [&JsonWriter]
212 Вызывает JsonWriter->WriteValue(Package)
```

<a id="sym-995579"></a>

## UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0602

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 219 · function

```
UE::OutputManifestDiffResultsToJsonImpl::__anon23f4ac2a0602(const FUtf8String& Package)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [&JsonWriter]
220 Вызывает JsonWriter->WriteValue(Package)
```

<a id="sym-995580"></a>

## UE::OutputManifestDiffResultsToCompactBinaryImpl

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 228 · function

```
void UE::OutputManifestDiffResultsToCompactBinaryImpl(FCbWriter & Writer,const FOplogDiffResults & Results,bool bOutputIdentical)
```

AST · строки 228–289

```
230 Объявляет — auto OutputChangedOp = [&Writer](const FOplogDiffChangedOp& Package) { Writer.BeginObject(); Writer.AddString("Key", Package.Key); Writer.BeginArray("Diffs"); for (const FCbEntryDifference& Difference : Package.Value) { Writer.BeginObject(); Writer.AddString("Property", Difference.PropertyName); if constexpr (bOutputPropertyDifferences) { if (Difference.OldValue.HasValue()) { Writer.BeginArray("Old"); Writer.AddField(Difference.OldValue); Writer.EndArray(); } if (Difference.NewValue.HasValue()) { Writer.BeginArray("New"); Writer.AddField(Difference.NewValue); Writer.EndArray(); } } Writer.EndObject(); } Writer.EndArray(); // diffs Writer.EndObject(); };
259 Вызывает Writer.BeginObject("Diff")
260 Вызывает Writer.BeginArray("ChangedOpsWithSameOutput")
261 Вызывает OutputEachOp<FOplogDiffChangedOp>(Results.ChangedOpsWithSameOutput, OutputChangedOp)
262 Вызывает Writer.EndArray()
263 Вызывает Writer.BeginArray("ChangedOpsWithOutputDifferences")
264 Вызывает OutputEachOp<FOplogDiffChangedOp>(Results.ChangedOpsWithOutputDifferences, OutputChangedOp)
265 Вызывает Writer.EndArray()
266 Вызывает Writer.BeginArray("MissingInManifest1")
267 Вызывает OutputEachOp<FUtf8String>(Results.OpsMissingInManifest1, [&Writer](const FUtf8String& Package) { Writer.AddString(Package); })
271 Вызывает Writer.EndArray()
272 Вызывает Writer.BeginArray("MissingInManifest2")
273 Вызывает OutputEachOp<FUtf8String>(Results.OpsMissingInManifest2, [&Writer](const FUtf8String& Package) { Writer.AddString(Package); })
277 Вызывает Writer.EndArray()
278 Если (bOutputIdentical)
280   Вызывает Writer.BeginArray("Identical")
281   Вызывает OutputEachOp<FUtf8String>(Results.IdenticalOps, [&Writer](const FUtf8String& Package) { Writer.AddString(Package); })
285   Вызывает Writer.EndArray()
288 Вызывает Writer.EndObject()
```

<a id="sym-995581"></a>

## UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0702

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 231 · function

```
UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0702(const FOplogDiffChangedOp& Package)
```

Лямбда AST · строки 231–258

```
230 Захват лямбды — [&Writer]
232 Вызывает Writer.BeginObject()
233 Вызывает Writer.AddString("Key", Package.Key)
234 Вызывает Writer.BeginArray("Diffs")
235 Перебор — for (const FCbEntryDifference& Difference : Package.Value)
237   Вызывает Writer.BeginObject()
238   Вызывает Writer.AddString("Property", Difference.PropertyName)
239   Если (bOutputPropertyDifferences)
241     Если (Difference.OldValue.HasValue())
243       Вызывает Writer.BeginArray("Old")
244       Вызывает Writer.AddField(Difference.OldValue)
245       Вызывает Writer.EndArray()
247     Если (Difference.NewValue.HasValue())
249       Вызывает Writer.BeginArray("New")
250       Вызывает Writer.AddField(Difference.NewValue)
251       Вызывает Writer.EndArray()
254   Вызывает Writer.EndObject()
256 Вызывает Writer.EndArray()
257 Вызывает Writer.EndObject()
```

<a id="sym-995582"></a>

## UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0802

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 268 · function

```
UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0802(const FUtf8String& Package)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [&Writer]
269 Вызывает Writer.AddString(Package)
```

<a id="sym-995583"></a>

## UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0902

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 274 · function

```
UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0902(const FUtf8String& Package)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [&Writer]
275 Вызывает Writer.AddString(Package)
```

<a id="sym-995584"></a>

## UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0a02

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 282 · function

```
UE::OutputManifestDiffResultsToCompactBinaryImpl::__anon23f4ac2a0a02(const FUtf8String& Package)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [&Writer]
283 Вызывает Writer.AddString(Package)
```

<a id="sym-995585"></a>

## UE::OutputManifestDiffResultsToJson

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 291 · function

```
void UE::OutputManifestDiffResultsToJson(TSharedRef<TJsonWriter<>> & Writer,const FOplogDiffResults & Results,EOutputManifestDiffOptions Flags)
```

AST · строки 291–302

```
293 Объявляет — const bool bOutputIdentical = EnumHasAnyFlags(Flags, EOutputManifestDiffOptions::OutputIdenticalOps);
294 Если (EnumHasAnyFlags(Flags, EOutputManifestDiffOptions::OutputDifferences))
296   Вызывает OutputManifestDiffResultsToJsonImpl<true>(Writer, Results, bOutputIdentical)
298 Иначе
300   Вызывает OutputManifestDiffResultsToJsonImpl<false>(Writer, Results, bOutputIdentical)
```

<a id="sym-995586"></a>

## UE::OutputManifestDiffResultsToCompactBinary

Source/Developer/ZenOplogUtils/Private/ZenOplogDiff.cpp, строка 304 · function

```
void UE::OutputManifestDiffResultsToCompactBinary(FCbWriter & Writer,const FOplogDiffResults & Results,EOutputManifestDiffOptions Flags)
```

AST · строки 304–315

```
306 Объявляет — const bool bOutputIdentical = EnumHasAnyFlags(Flags, EOutputManifestDiffOptions::OutputIdenticalOps);
307 Если (EnumHasAnyFlags(Flags, EOutputManifestDiffOptions::OutputDifferences))
309   Возвращает OutputManifestDiffResultsToCompactBinaryImpl<true>(Writer, Results, bOutputIdentical)
311 Иначе
313   Возвращает OutputManifestDiffResultsToCompactBinaryImpl<false>(Writer, Results, bOutputIdentical)
```

<a id="sym-995587"></a>

## UE::FOplogManifest::FOp::GetKey

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 14 · function

```
FUtf8String UE::FOplogManifest::FOp::GetKey() const
```

Границы Ctags · строки 14–17

```
16 Возвращает FUtf8String(CbData["key"].AsString())
```

<a id="sym-995588"></a>

## UE::FOplogManifest::FOp::GetArtifactHash

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 19 · function

```
FIoHash UE::FOplogManifest::FOp::GetArtifactHash() const
```

Границы Ctags · строки 19–22

```
21 Возвращает CbData["meta.cook.artifacts"].AsBinaryAttachment()
```

<a id="sym-995589"></a>

## UE::FOplogManifest::FOp::CookImportExport

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 24 · function

```
FIoHash UE::FOplogManifest::FOp::CookImportExport() const
```

Границы Ctags · строки 24–27

```
26 Возвращает CbData["meta.cook.importexport"].AsBinaryAttachment()
```

<a id="sym-995590"></a>

## UE::FOplogManifest::FOp::GetLogs

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 29 · function

```
FIoHash UE::FOplogManifest::FOp::GetLogs() const
```

Границы Ctags · строки 29–32

```
31 Возвращает CbData["meta.cook.logs"].AsBinaryAttachment()
```

<a id="sym-995591"></a>

## UE::FOplogManifest::FOp::GetPackageStoreEntry

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 34 · function

```
FOplogManifest::FOp::FPackageStoreEntry UE::FOplogManifest::FOp::GetPackageStoreEntry() const
```

Границы Ctags · строки 34–57

```
36 Объявляет — FOplogManifest::FOp::FPackageStoreEntry Data;
37 Если (FCbObjectView PackageStoreEntry = CbData["packagestoreentry"].AsObjectView())
39   Записывает в Data.Flags значение PackageStoreEntry["flags"].AsUInt32()
40   Записывает в Data.PackageName значение PackageStoreEntry["packagename"].AsString()
41   Если (PackageStoreEntry["importedpackageids"])
43     Перебор — for (FCbFieldView ArrayField : PackageStoreEntry["importedpackageids"])
45       Вызывает Data.ImportedPackages.Add(ArrayField.AsUInt64())
48   Если (PackageStoreEntry["softpackagereferences"])
50     Перебор — for (FCbFieldView ArrayField : PackageStoreEntry["softpackagereferences"])
52       Вызывает Data.SoftPackageReferences.Add(ArrayField.AsUInt64())
56 Возвращает Data
```

<a id="sym-995592"></a>

## UE::FOplogManifest::FOp::GetPackageDatas

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 59 · function

```
TArray<FOplogManifest::FOp::FPackageData> UE::FOplogManifest::FOp::GetPackageDatas() const
```

Границы Ctags · строки 59–75

```
61 Объявляет — TArray<FOplogManifest::FOp::FPackageData> ParsedData;
62 Объявляет — FCbArrayView PackageDataArray = CbData["packagedata"].AsArrayView();
63 Перебор — for (FCbFieldView PackageDataEntry : PackageDataArray)
65   Объявляет — FCbObjectView PackageDataObject = PackageDataEntry.AsObjectView();
66   Объявляет — FOplogManifest::FOp::FPackageData NewPackageData;
67   Записывает в NewPackageData.ID значение PackageDataEntry["id"].AsObjectId()
68   Записывает в NewPackageData.Size значение PackageDataEntry["size"].AsInt64()
69   Записывает в NewPackageData.RawSize значение PackageDataEntry["rawsize"].AsInt64()
70   Записывает в NewPackageData.DataHash значение PackageDataEntry["data"].AsBinaryAttachment()
71   Записывает в NewPackageData.Filename значение PackageDataEntry["filename"].AsString()
72   Вызывает ParsedData.Add(NewPackageData)
74 Возвращает ParsedData
```

<a id="sym-995593"></a>

## UE::FOplogManifest::FOp::GetBulkDatas

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 77 · function

```
TArray<FOplogManifest::FOp::FBulkData> UE::FOplogManifest::FOp::GetBulkDatas() const
```

Границы Ctags · строки 77–94

```
79 Объявляет — TArray<FOplogManifest::FOp::FBulkData> ParsedData;
80 Объявляет — FCbArrayView BulkDataArray = CbData["bulkdata"].AsArrayView();
81 Перебор — for (FCbFieldView BulkDataEntry : BulkDataArray)
83   Объявляет — FCbObjectView BulkDataObject = BulkDataEntry.AsObjectView();
84   Объявляет — FOplogManifest::FOp::FBulkData NewBulkData;
85   Записывает в NewBulkData.ID значение BulkDataEntry["id"].AsObjectId()
86   Записывает в NewBulkData.TypeStr значение BulkDataEntry["type"].AsString()
87   Записывает в NewBulkData.Size значение BulkDataEntry["size"].AsInt64()
88   Записывает в NewBulkData.RawSize значение BulkDataEntry["rawsize"].AsInt64()
89   Записывает в NewBulkData.DataHash значение BulkDataEntry["data"].AsBinaryAttachment()
90   Записывает в NewBulkData.Filename значение BulkDataEntry["filename"].AsString()
91   Вызывает ParsedData.Add(NewBulkData)
93 Возвращает ParsedData
```

<a id="sym-995594"></a>

## UE::FOplogManifest::FOp::GetFiles

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 96 · function

```
TArray<FOplogManifest::FOp::FFile> UE::FOplogManifest::FOp::GetFiles() const
```

Границы Ctags · строки 96–110

```
98 Объявляет — TArray<FOplogManifest::FOp::FFile> ParsedData;
99 Объявляет — FCbArrayView FilesArray = CbData["files"].AsArrayView();
100 Перебор — for (FCbFieldView FileEntry : FilesArray)
102   Объявляет — FOplogManifest::FOp::FFile NewFile;
103   Записывает в NewFile.ID значение FileEntry["id"].AsObjectId()
104   Записывает в NewFile.ServerPath значение FileEntry["serverpath"].AsString()
105   Записывает в NewFile.ClientPath значение FileEntry["clientpath"].AsString()
106   Записывает в NewFile.DataHash значение FileEntry["data"].AsBinaryAttachment()
107   Вызывает ParsedData.Add(NewFile)
109 Возвращает ParsedData
```

<a id="sym-995595"></a>

## UE::FOplogManifest::FOp::GetMetas

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 112 · function

```
TArray<FOplogManifest::FOp::FMeta> UE::FOplogManifest::FOp::GetMetas() const
```

Границы Ctags · строки 112–125

```
114 Объявляет — TArray<FOplogManifest::FOp::FMeta> ParsedData;
115 Объявляет — FCbArrayView MetaArray = CbData["meta"].AsArrayView();
116 Перебор — for (FCbFieldView MetaEntry : MetaArray)
118   Объявляет — FOplogManifest::FOp::FMeta NewMeta;
119   Записывает в NewMeta.ID значение MetaEntry["id"].AsObjectId()
120   Записывает в NewMeta.Name значение MetaEntry["name"].AsString()
121   Записывает в NewMeta.DataHash значение MetaEntry["data"].AsBinaryAttachment()
122   Вызывает ParsedData.Add(NewMeta)
124 Возвращает ParsedData
```

<a id="sym-995596"></a>

## UE::FOplogManifest::RebuildCachedData

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 127 · function

```
bool UE::FOplogManifest::RebuildCachedData()
```

AST · строки 127–160

```
129 Вызывает check(OpKeyToIndex.Num() == 0)
130 Вызывает check(OpKeysAndHashes.Num() == 0)
131 Вызывает OpKeyToIndex.Reserve(Ops.Num())
132 Вызывает OpKeysAndHashes.AddDefaulted(Ops.Num())
135 Операция — struct CollectedOpKeyToIndex { FUtf8String Key; uint32 KeyHash; int32 OpIndex; }
141 Объявляет — TArray<TArray<CollectedOpKeyToIndex>> PerTaskOpKeyToIndex;
142 Вызывает ParallelForWithTaskContext(PerTaskOpKeyToIndex, Ops.Num(), [this](TArray<CollectedOpKeyToIndex>& ThisTaskOpKeyToIndex, int32 OpIndex) { FUtf8String ThisKey = Ops[OpIndex].GetKey(); uint32 ThisKeyHash = GetTypeHash(ThisKey); ThisTaskOpKeyToIndex.Emplace(ThisKey, ThisKeyHash, OpIndex); OpKeysAndHashes[OpIndex] = { MoveTemp(ThisKey), ThisKeyHash }; })
151 Объявляет — bool bDuplicateKeyFound = false;
152 Перебор — for (TArray<CollectedOpKeyToIndex>& PerTaskEntries : PerTaskOpKeyToIndex)
154   Перебор — for (CollectedOpKeyToIndex& Entry : PerTaskEntries)
156     Обновляет bDuplicateKeyFound операцией |= с (OpKeyToIndex.FindOrAddByHash(Entry.KeyHash, MoveTemp(Entry.Key), Entry.OpIndex) != Entry.OpIndex)
159 Возвращает !bDuplicateKeyFound
```

<a id="sym-995597"></a>

## UE::FOplogManifest::RebuildCachedData::__anon8492ffa80102

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 143 · function

```
UE::FOplogManifest::RebuildCachedData::__anon8492ffa80102(TArray<CollectedOpKeyToIndex>& ThisTaskOpKeyToIndex, int32 OpIndex)
```

Лямбда AST · строки 143–148

```
142 Захват лямбды — [this]
144 Объявляет — FUtf8String ThisKey = Ops[OpIndex].GetKey();
145 Объявляет — uint32 ThisKeyHash = GetTypeHash(ThisKey);
146 Вызывает ThisTaskOpKeyToIndex.Emplace(ThisKey, ThisKeyHash, OpIndex)
147 Записывает в OpKeysAndHashes[OpIndex] значение { MoveTemp(ThisKey), ThisKeyHash }
```

<a id="sym-995598"></a>

## UE::FLoadOplogManifestResult::FLoadOplogManifestResult

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 162 · function

```
UE::FLoadOplogManifestResult::FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus Stat,TOptional<FOplogManifest> && Man)
```

AST · строки 162–166

```
163 Инициализирует — : Result(Stat) , Manifest(MoveTemp(Man))
165 Пустое тело функции.
```

<a id="sym-995599"></a>

## UE::LoadOplogManifestFromCompactBinary

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 168 · function

```
FLoadOplogManifestResult UE::LoadOplogManifestFromCompactBinary(const FCbObject & CompactBinary)
```

AST · строки 168–195

```
170 Объявляет — FOplogManifest LoadedManifest;
172 Объявляет — FCbField AllOps = CompactBinary["ops"];
173 Если (!AllOps.IsArray())
175   Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::ErrorMalformedCompactBinary)
178 Записывает в LoadedManifest.AllOpsCbData значение MoveTemp(AllOps)
179 Перебор — for (FCbFieldView OpEntry : LoadedManifest.AllOpsCbData)
181   Если (!OpEntry["key"].IsString())
183     Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::ErrorMalformedCompactBinary)
186   Объявляет — FOplogManifest::FOp NewOpData;
187   Записывает в NewOpData.CbData значение MoveTemp(OpEntry)
188   Вызывает LoadedManifest.Ops.Add(MoveTemp(NewOpData))
190 Если (!LoadedManifest.RebuildCachedData())
192   Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::Error)
194 Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::Ok, MoveTemp(LoadedManifest))
```

<a id="sym-995600"></a>

## UE::LoadOplogManifestFromFile

Source/Developer/ZenOplogUtils/Private/ZenOplogManifest.cpp, строка 197 · function

```
FLoadOplogManifestResult UE::LoadOplogManifestFromFile(FString Path)
```

AST · строки 197–218

```
199 Объявляет — FString FileExtension = FPaths::GetExtension(Path).ToLower();
200 Если (FileExtension == TEXT("cb"))
202   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*Path));
203   Если (Ar)
205     Объявляет — FCbObject RootObject = LoadCompactBinary(*Ar).AsObject();
206     Если (!RootObject)
208       Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::ErrorMalformedCompactBinary)
210     Возвращает LoadOplogManifestFromCompactBinary(RootObject)
212   Иначе
214     Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::ErrorFileNotFound)
217 Возвращает FLoadOplogManifestResult(FLoadOplogManifestResult::EStatus::ErrorUnsupportedFormat)
```

<a id="sym-995601"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOplogSnapshotUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-995602"></a>

## UE::RunZenExeSync

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 16 · function

```
int32 UE::RunZenExeSync(const TCHAR * CommandLine)
```

AST · строки 16–36

```
18 Объявляет — int32 ReturnCode = -1;
19 Объявляет — FString ZenUtilPath = FPaths::ConvertRelativePathToFull(UE::Zen::GetLocalInstallUtilityPath());
21 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*ZenUtilPath, CommandLine, false, false, false, nullptr, 0, nullptr, nullptr);
22 Если (ProcHandle.IsValid())
24   Вызывает FPlatformProcess::WaitForProc(ProcHandle)
25   Если (!FPlatformProcess::GetProcReturnCode(ProcHandle, &ReturnCode))
27     Вызывает UE_LOGF(LogOplogSnapshotUtils, Warning, "Failed to get return code from zen process")
29   Вызывает FPlatformProcess::CloseProc(ProcHandle)
31 Иначе
33   Вызывает UE_LOGF(LogOplogSnapshotUtils, Warning, "Failed to launch zen utility from %ls", *ZenUtilPath)
35 Возвращает ReturnCode
```

<a id="sym-995603"></a>

## UE::DownloadOplogManifest

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 38 · function

```
FDownloadOplogManifestResult UE::DownloadOplogManifest(const FZenSnapshotDescriptor & Descriptor,FString OutputDirectory,bool bDownloadAsJson)
```

AST · строки 38–69

```
40 Объявляет — FString OidcTokenExePath = FPaths::ConvertRelativePathToFull(FDesktopPlatformModule::Get()->GetOidcTokenExecutableFilename(FPaths::RootDir()));
41 Объявляет — FString OutputDir = FPaths::ConvertRelativePathToFull(FPaths::Combine(FDesktopPlatformModule::Get()->GetUserTempPath(), TEXT("OplogManifests")));
42 Объявляет — FString ManifestFileType = bDownloadAsJson ? TEXT("json") : TEXT("cb");
43 Если (!OutputDirectory.IsEmpty() && FPaths::DirectoryExists(OutputDirectory))
45   Записывает в OutputDir значение OutputDirectory
48 Объявляет — FString ManifestPath = FPaths::Combine(OutputDir, FPaths::MakeValidFileName(FString::Printf(TEXT("%s-%s-%s.%s"), *Descriptor.Namespace, *Descriptor.Bucket, *Descriptor.BuildID, *ManifestFileType)));
50 Объявляет — TStringBuilder<1024> CommandLineArgs;
51 Вызывает CommandLineArgs.Append(TEXT("oplog-download"))
52 Вызывает CommandLineArgs.Append(FString::Printf(TEXT(" --host \"%s\""), *Descriptor.CloudHost))
53 Вызывает CommandLineArgs.Append(FString::Printf(TEXT(" --namespace \"%s\""), *Descriptor.Namespace))
54 Вызывает CommandLineArgs.Append(FString::Printf(TEXT(" --bucket \"%s\""), *Descriptor.Bucket))
55 Вызывает CommandLineArgs.Append(FString::Printf(TEXT(" --build-id \"%s\""), *Descriptor.BuildID))
56 Вызывает CommandLineArgs.Append(FString::Printf(TEXT(" --oidctoken-exe-path \"%s\""), *OidcTokenExePath))
57 Вызывает CommandLineArgs.Append(FString::Printf(TEXT(" --output-path \"%s\""), *ManifestPath))
58 Если (FApp::IsUnattended())
60   Вызывает CommandLineArgs.Append(TEXT(" --oidctoken-exe-unattended"))
63 Объявляет — int32 ZenResult = RunZenExeSync(*CommandLineArgs);
64 Возвращает FDownloadOplogManifestResult { .Result = (ZenResult == 0) ? FDownloadOplogManifestResult::EStatus::Ok : FDownloadOplogManifestResult::EStatus::Error, .DownloadedFilename = (ZenResult == 0) ? FString(ManifestPath) : FString() }
```

<a id="sym-995604"></a>

## UE::ParseSnapshotDescriptorFromJson

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 71 · function

```
TArray<FZenSnapshotDescriptor> UE::ParseSnapshotDescriptorFromJson(FStringView PathToJson)
```

AST · строки 71–108

```
73 Объявляет — TArray<FZenSnapshotDescriptor> NewSnapshots;
74 Объявляет — FString JsonFileContent;
75 Если (FFileHelper::LoadFileToString(JsonFileContent, *WriteToString<256>(PathToJson)))
77   Объявляет — TSharedPtr<FJsonObject> TopLevelObject;
78   Объявляет — const TSharedRef<TJsonReader<>>& Reader = TJsonReaderFactory<>::Create(JsonFileContent);
79   Если (FJsonSerializer::Deserialize(Reader, TopLevelObject))
81     Если (const TSharedPtr <FJsonValue> SnapshotValues = TopLevelObject->GetFieldUntyped(TEXT("snapshots")); SnapshotValues.IsValid())
83       Перебор — for (const TSharedPtr<FJsonValue>& SnapshotEntry : SnapshotValues->AsArray())
85         Если (const TSharedPtr<FJsonObject> SnapshotJson = SnapshotEntry->AsObject())
87           Вызывает NewSnapshots.Add( { .CloudHost = SnapshotJson->GetStringField(TEXT("host")), .Namespace = SnapshotJson->GetStringField(TEXT("namespace")), .Bucket = SnapshotJson->GetStringField(TEXT("bucket")), .BuildID = SnapshotJson->GetStringField(TEXT("builds-id")) })
98   Иначе
100     Вызывает UE_LOGF(LogOplogSnapshotUtils, Warning, "Failed to parse json in %ls", *FString(PathToJson))
103 Иначе
105   Вызывает UE_LOGF(LogOplogSnapshotUtils, Warning, "Failed to load snapshot file %ls", *FString(PathToJson))
107 Возвращает NewSnapshots
```

<a id="sym-995605"></a>

## UE::OnBuildsFound

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 132 · function

```
void UE::OnBuildsFound(TSharedPtr<FFindSnapshotDescriptorContext> Context,TArray<UE::Zen::Build::FBuildServiceInstance::FBuildRecord> && Builds)
```

AST · строки 132–154

```
134 Перебор — for (const UE::Zen::Build::FBuildServiceInstance::FBuildRecord& BuildRecord : Builds)
136   Объявляет — FString CommitID = BuildRecord.GetCommitIdentifier();
137   Если (Context->bLogAllOutput)
139     Вызывает UE_LOGF(LogOplogSnapshotUtils, Display, "\t%ls", *CommitID)
141   Если (CommitID == Context->FindCommitID)
143     Объявляет — FZenSnapshotDescriptor FoundSnapshot;
144     Записывает в FoundSnapshot.Namespace значение Context->FoundNamespace
145     Записывает в FoundSnapshot.CloudHost значение Context->FoundHostname
146     Записывает в FoundSnapshot.BuildID значение WriteToString<64>(BuildRecord.BuildId)
147     Записывает в FoundSnapshot.Bucket значение Context->FoundBucket
148     Вызывает Context->ResultPromise.SetValue(FoundSnapshot)
149     Завершает вызов без значения
152 Вызывает UE_LOGF(LogOplogSnapshotUtils, Warning, "Failed to find a matching build with commit ID %ls in %ls/%ls", *Context->FindCommitID, *Context->FoundNamespace, *Context->FoundBucket)
153 Вызывает Context->ResultPromise.SetValue({})
```

<a id="sym-995606"></a>

## UE::OnNamespacesAndBucketsRefreshed

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 157 · function

```
void UE::OnNamespacesAndBucketsRefreshed(TSharedPtr<FFindSnapshotDescriptorContext> Context)
```

AST · строки 157–193

```
159 Объявляет — TMultiMap<FString, FString> NamespacesAndBuckets = Context->BuildService->GetNamespacesAndBuckets();
160 Объявляет — TStringBuilder<256> BucketNameToFind;
161 Операция — BucketNameToFind << Context->FindProjectName.ToLower() << TEXT(".")
162 Операция — BucketNameToFind << Context->FindBuildType.ToLower() << TEXT(".")
163 Операция — BucketNameToFind << Context->FindStreamName.ToLower() << TEXT(".")
164 Операция — BucketNameToFind << Context->FindPlatformName.ToLower()
166 Если (Context->bLogAllOutput)
168   Вызывает UE_LOGF(LogOplogSnapshotUtils, Display, "Searching for bucket %ls", *BucketNameToFind)
171 Перебор — for (const TPair<FString, FString>& NamespaceAndBucket : NamespacesAndBuckets)
173   Если (Context->bLogAllOutput)
175     Вызывает UE_LOGF(LogOplogSnapshotUtils, Display, "%ls -> %ls", *NamespaceAndBucket.Key, *NamespaceAndBucket.Value)
177   Если (NamespaceAndBucket.Value == BucketNameToFind.ToString())
180     Записывает в Context->FoundNamespace значение NamespaceAndBucket.Key
181     Записывает в Context->FoundBucket значение NamespaceAndBucket.Value
182     Вызывает Context->BuildService->ListBuilds(NamespaceAndBucket.Key, NamespaceAndBucket.Value, FCbObject{}, [Context](TArray<UE::Zen::Build::FBuildServiceInstance::FBuildRecord>&& BuildRecords) { OnBuildsFound(Context, MoveTemp(BuildRecords)); })
187     Завершает вызов без значения
191 Вызывает UE_LOGF(LogOplogSnapshotUtils, Warning, "Failed to find a matching build namespace/bucket")
192 Вызывает Context->ResultPromise.SetValue({})
```

<a id="sym-995607"></a>

## UE::OnNamespacesAndBucketsRefreshed::__anon460f4bb40102

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 184 · function

```
UE::OnNamespacesAndBucketsRefreshed::__anon460f4bb40102(TArray<UE::Zen::Build::FBuildServiceInstance::FBuildRecord>&& BuildRecords)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [Context]
185 Вызывает OnBuildsFound(Context, MoveTemp(BuildRecords))
```

<a id="sym-995608"></a>

## UE::OnBuildServiceConnected

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 196 · function

```
void UE::OnBuildServiceConnected(TSharedPtr<FFindSnapshotDescriptorContext> Context)
```

AST · строки 196–206

```
198 Записывает в Context->FoundHostname значение FString(Context->BuildService->GetEffectiveDomain())
199 Вызывает Context->BuildService->RefreshNamespacesAndBuckets([Context]() { ExecuteOnGameThread(UE_SOURCE_LOCATION, [Context]() { OnNamespacesAndBucketsRefreshed(Context); }); })
```

<a id="sym-995609"></a>

## UE::OnBuildServiceConnected::__anon460f4bb40202

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 200 · function

```
UE::OnBuildServiceConnected::__anon460f4bb40202()
```

Лямбда AST · строки 200–205

```
199 Захват лямбды — [Context]
201 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Context]() { OnNamespacesAndBucketsRefreshed(Context); })
```

<a id="sym-995610"></a>

## UE::OnBuildServiceConnected::__anon460f4bb40202::__anon460f4bb40302

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 202 · function

```
UE::OnBuildServiceConnected::__anon460f4bb40202::__anon460f4bb40302()
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [Context]
203 Вызывает OnNamespacesAndBucketsRefreshed(Context)
```

<a id="sym-995611"></a>

## UE::FindSnapshotDescriptorForBuild

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 208 · function

```
TFuture<TOptional<FZenSnapshotDescriptor>> UE::FindSnapshotDescriptorForBuild(FStringView ProjectName,FStringView StreamName,FStringView PlatformName,FStringView CommitID,bool bLogAllBuilds)
```

AST · строки 208–252

```
210 Объявляет — using namespace UE::Zen::Build;
212 Объявляет — TSharedPtr<FFindSnapshotDescriptorContext> Context = MakeShared<FFindSnapshotDescriptorContext>();
213 Записывает в Context->BuildService значение MakeShared<FBuildServiceInstance>()
214 Записывает в Context->FindProjectName значение FString(ProjectName).ToLower()
215 Записывает в Context->FindStreamName значение FString(StreamName).ToLower()
216 Записывает в Context->FindPlatformName значение FString(PlatformName).ToLower()
217 Записывает в Context->FindCommitID значение CommitID
218 Записывает в Context->FindBuildType значение "oplog"
219 Записывает в Context->bLogAllOutput значение bLogAllBuilds
221 Объявляет — TFuture<TOptional<FZenSnapshotDescriptor>> ResultFuture = Context->ResultPromise.GetFuture();
222 Вызывает Context->BuildService->Connect(!FApp::IsUnattended(), [Context] (FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason) { if (ConnectionState == UE::Zen::Build::FBuildServiceInstance::EConnectionState::ConnectionSucceeded) { OnBuildServiceConnected(Context); } else { UE_LOGF(LogOplogSnapshotUtils, Error, "Failed to connect to build service"); switch (FailureReason) { case FBuildServiceInstance::EConnectionFailureReason::FailedToAcquireAccessToken: UE_LOGF(LogOplogSnapshotUtils, Error, "\tFailed to acquire access token"); break; case FBuildServiceInstance::EConnectionFailureReason::FailedToResolveHost: UE_LOGF(LogOplogSnapshotUtils, Error, "Failed to resolve host"); break; case FBuildServiceInstance::EConnectionFailureReason::UnexpectedState: UE_LOGF(LogOplogSnapshotUtils, Error, "Unexpected state"); break; default: UE_LOGF(LogOplogSnapshotUtils, Error, "Unknown error"); break; } Context->ResultPromise.SetValue({}); } })
251 Возвращает ResultFuture
```

<a id="sym-995612"></a>

## UE::FindSnapshotDescriptorForBuild::__anon460f4bb40402

Source/Developer/ZenOplogUtils/Private/ZenOplogSnapshots.cpp, строка 225 · function

```
UE::FindSnapshotDescriptorForBuild::__anon460f4bb40402(FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason)
```

Лямбда AST · строки 225–250

```
222 Захват лямбды — [Context]
226 Если (ConnectionState == UE::Zen::Build::FBuildServiceInstance::EConnectionState::ConnectionSucceeded)
228   Вызывает OnBuildServiceConnected(Context)
230 Иначе
232   Вызывает UE_LOGF(LogOplogSnapshotUtils, Error, "Failed to connect to build service")
233   Выбор ветви — switch (FailureReason)
235     Ветка FBuildServiceInstance::EConnectionFailureReason::FailedToAcquireAccessToken
236       Вызывает UE_LOGF(LogOplogSnapshotUtils, Error, "\tFailed to acquire access token")
237       Выходит из ближайшего цикла или switch — break;
238     Ветка FBuildServiceInstance::EConnectionFailureReason::FailedToResolveHost
239       Вызывает UE_LOGF(LogOplogSnapshotUtils, Error, "Failed to resolve host")
240       Выходит из ближайшего цикла или switch — break;
241     Ветка FBuildServiceInstance::EConnectionFailureReason::UnexpectedState
242       Вызывает UE_LOGF(LogOplogSnapshotUtils, Error, "Unexpected state")
243       Выходит из ближайшего цикла или switch — break;
244     Ветка default
245       Вызывает UE_LOGF(LogOplogSnapshotUtils, Error, "Unknown error")
246       Выходит из ближайшего цикла или switch — break;
248   Вызывает Context->ResultPromise.SetValue({})
```

<a id="sym-995613"></a>

## UE::DiffCompactBinary

Source/Developer/ZenOplogUtils/Public/Experimental/DiffCompactBinary.h, строка 29 · prototype

```
UE_API TArray<FCbEntryDifference> UE::DiffCompactBinary(const FCbFieldView & cb1,const FCbFieldView & cb2)
```

[Разбор связанной реализации](symbols-0996.md#sym-995565)

Комментарий исходника

```
Recursively diff the contents of a compact binary field/object
Important! Arrays are assumed to be sorted!
```

<a id="sym-995614"></a>

## UE::DiffManifests

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogDiff.h, строка 37 · prototype

```
UE_API FOplogDiffResults UE::DiffManifests(const FOplogManifest & Manifest1,const FOplogManifest & Manifest2)
```

[Разбор связанной реализации](symbols-0996.md#sym-995568)

Комментарий исходника

```
Diff all ops, reports all changes in each op. Results are unsorted
```

<a id="sym-995615"></a>

## UE::SortDiffResults

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogDiff.h, строка 40 · prototype

```
UE_API void UE::SortDiffResults(FOplogDiffResults & FullResults)
```

[Разбор связанной реализации](symbols-0996.md#sym-995573)

Комментарий исходника

```
Sorts the results of the diff
```

<a id="sym-995616"></a>

## UE::OpDiffContainsArrayValueChange

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogDiff.h, строка 45 · prototype

```
UE_API bool UE::OpDiffContainsArrayValueChange(const FOplogDiffChangedOp & Op,FUtf8StringView ArrayName,FUtf8StringView PropertyName)
```

[Разбор связанной реализации](symbols-0996.md#sym-995572)

Комментарий исходника

```
Returns true if any diff entry describes an array modification (array sizes different),
or if an entry in that array contains a change of a specific property
i.e. if changed property name == 'ArrayName' or 'ArrayName/.../PropertyName'
```

<a id="sym-995617"></a>

## UE::ENUM_CLASS_FLAGS

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogDiff.h, строка 55 · prototype

```
UE::ENUM_CLASS_FLAGS(EOutputManifestDiffOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-995618"></a>

## UE::OutputManifestDiffResultsToJson

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogDiff.h, строка 58 · prototype

```
UE_API void UE::OutputManifestDiffResultsToJson(TSharedRef<TJsonWriter<>> & Writer,const FOplogDiffResults & Results,EOutputManifestDiffOptions Flags)
```

[Разбор связанной реализации](symbols-0996.md#sym-995585)

Комментарий исходника

```
Flags = a combination of EOutputManifestDiffOptions
```

<a id="sym-995619"></a>

## UE::OutputManifestDiffResultsToCompactBinary

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogDiff.h, строка 61 · prototype

```
UE_API void UE::OutputManifestDiffResultsToCompactBinary(FCbWriter & Writer,const FOplogDiffResults & Results,EOutputManifestDiffOptions Flags)
```

[Разбор связанной реализации](symbols-0996.md#sym-995586)

Комментарий исходника

```
Flags = a combination of EOutputManifestDiffOptions
```

<a id="sym-995620"></a>

## UE::FOplogManifest::FOp::GetKey

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 22 · prototype

```
UE_API FUtf8String UE::FOplogManifest::FOp::GetKey() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995587)

<a id="sym-995621"></a>

## UE::FOplogManifest::FOp::GetArtifactHash

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 23 · prototype

```
UE_API FIoHash UE::FOplogManifest::FOp::GetArtifactHash() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995588)

<a id="sym-995622"></a>

## UE::FOplogManifest::FOp::CookImportExport

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 24 · prototype

```
UE_API FIoHash UE::FOplogManifest::FOp::CookImportExport() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995589)

<a id="sym-995623"></a>

## UE::FOplogManifest::FOp::GetLogs

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 25 · prototype

```
UE_API FIoHash UE::FOplogManifest::FOp::GetLogs() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995590)

<a id="sym-995624"></a>

## UE::FOplogManifest::FOp::GetPackageStoreEntry

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 34 · prototype

```
UE_API FPackageStoreEntry UE::FOplogManifest::FOp::GetPackageStoreEntry() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995591)

<a id="sym-995625"></a>

## UE::FOplogManifest::FOp::GetPackageDatas

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 44 · prototype

```
UE_API TArray<FPackageData> UE::FOplogManifest::FOp::GetPackageDatas() const
```

Реализация для этой записи пока не установлена.

<a id="sym-995626"></a>

## UE::FOplogManifest::FOp::GetBulkDatas

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 55 · prototype

```
UE_API TArray<FBulkData> UE::FOplogManifest::FOp::GetBulkDatas() const
```

Реализация для этой записи пока не установлена.

<a id="sym-995627"></a>

## UE::FOplogManifest::FOp::GetFiles

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 64 · prototype

```
UE_API TArray<FFile> UE::FOplogManifest::FOp::GetFiles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-995628"></a>

## UE::FOplogManifest::FOp::GetMetas

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 72 · prototype

```
UE_API TArray<FMeta> UE::FOplogManifest::FOp::GetMetas() const
```

Реализация для этой записи пока не установлена.

<a id="sym-995629"></a>

## UE::FOplogManifest::RebuildCachedData

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 78 · prototype

```
UE_API bool UE::FOplogManifest::RebuildCachedData()
```

[Разбор связанной реализации](symbols-0996.md#sym-995596)

Комментарий исходника

```
Caches op keys + hashes, and populates OpKeyToIndex. Call after loading. Returns false on unexpected data
```

<a id="sym-995630"></a>

## UE::FLoadOplogManifestResult::FLoadOplogManifestResult

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 96 · prototype

```
UE::FLoadOplogManifestResult::FLoadOplogManifestResult(EStatus Status,TOptional<FOplogManifest> && Manifest={})
```

Реализация для этой записи пока не установлена.

<a id="sym-995631"></a>

## UE::LoadOplogManifestFromCompactBinary

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 102 · prototype

```
UE_API FLoadOplogManifestResult UE::LoadOplogManifestFromCompactBinary(const FCbObject & CompactBinary)
```

[Разбор связанной реализации](symbols-0996.md#sym-995599)

<a id="sym-995632"></a>

## UE::LoadOplogManifestFromFile

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogManifest.h, строка 103 · prototype

```
UE_API FLoadOplogManifestResult UE::LoadOplogManifestFromFile(FString Path)
```

[Разбор связанной реализации](symbols-0996.md#sym-995600)

<a id="sym-995633"></a>

## UE::ParseSnapshotDescriptorFromJson

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogSnapshots.h, строка 24 · prototype

```
UE_API TArray<FZenSnapshotDescriptor> UE::ParseSnapshotDescriptorFromJson(FStringView PathToJson)
```

[Разбор связанной реализации](symbols-0996.md#sym-995604)

Комментарий исходника

```
Attempt to parse an exported zen snapshot json from horde
```

<a id="sym-995634"></a>

## UE::FindSnapshotDescriptorForBuild

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogSnapshots.h, строка 30 · prototype

```
UE_API TFuture<TOptional<FZenSnapshotDescriptor>> UE::FindSnapshotDescriptorForBuild(FStringView ProjectName,FStringView StreamName,FStringView PlatformName,FStringView CommitID,bool bLogAllBuilds=false)
```

[Разбор связанной реализации](symbols-0996.md#sym-995611)

Комментарий исходника

```
Try to find a snapshot descriptor matching a build from the zen build service
Returns an empty TOptional if the build was not found, or any errors occur
Note this relies on callbacks being fired on the game thread - do not do a blocking wait/get!
bLogAllBuilds - logs all namespaces, buckets, and CLs found
```

<a id="sym-995635"></a>

## UE::DownloadOplogManifest

Source/Developer/ZenOplogUtils/Public/Experimental/ZenOplogSnapshots.h, строка 47 · prototype

```
UE_API FDownloadOplogManifestResult UE::DownloadOplogManifest(const FZenSnapshotDescriptor & Descriptor,FString OutputDirectory={},bool bDownloadAsJson=false)
```

[Разбор связанной реализации](symbols-0996.md#sym-995603)

Комментарий исходника

```
Download an oplog manifest to a local file.
```

<a id="sym-995636"></a>

## UE::TestData::WriteOp

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 20 · function

```
void UE::TestData::WriteOp(FCbWriter & Writer,FString Key,FIoHash ArtifactHash={},FIoHash ImportExportHash={},FIoHash LogsHash={})
```

AST · строки 20–35

```
22 Вызывает Writer.AddString("key", Key)
23 Если (!ArtifactHash.IsZero())
25   Вызывает Writer.AddBinaryAttachment("meta.cook.artifacts", ArtifactHash)
27 Если (!ImportExportHash.IsZero())
29   Вызывает Writer.AddBinaryAttachment("meta.cook.importexport", ImportExportHash)
31 Если (!LogsHash.IsZero())
33   Вызывает Writer.AddBinaryAttachment("meta.cook.logs", LogsHash)
```

<a id="sym-995637"></a>

## UE::TestData::WritePackageStoreEntry

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 37 · function

```
void UE::TestData::WritePackageStoreEntry(FCbWriter & Writer,FString PackageName,int32 Flags,TArray<int64> ImportedPackages={},TArray<int64> SoftReferences={})
```

AST · строки 37–61

```
39 Вызывает Writer.BeginObject("packagestoreentry")
40 Вызывает Writer.AddInteger("flags", Flags)
41 Вызывает Writer.AddString("packagename", PackageName)
42 Если (ImportedPackages.Num() > 0)
44   Вызывает Writer.BeginArray("importedpackageids")
45   Перебор — for (uint64 ID : ImportedPackages)
47     Вызывает Writer.AddInteger(ID)
49   Вызывает Writer.EndArray()
51 Если (SoftReferences.Num() > 0)
53   Вызывает Writer.BeginArray("softpackagereferences")
54   Перебор — for (uint64 ID : SoftReferences)
56     Вызывает Writer.AddInteger(ID)
58   Вызывает Writer.EndArray()
60 Вызывает Writer.EndObject()
```

<a id="sym-995638"></a>

## UE::TestData::WritePackageData

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 63 · function

```
void UE::TestData::WritePackageData(FCbWriter & Writer,const FOplogManifest::FOp::FPackageData & Data)
```

AST · строки 63–72

```
65 Вызывает Writer.BeginObject()
66 Вызывает Writer.AddObjectId("id", Data.ID)
67 Вызывает Writer.AddInteger("size", Data.Size)
68 Вызывает Writer.AddInteger("rawsize", Data.RawSize)
69 Вызывает Writer.AddBinaryAttachment("data", Data.DataHash)
70 Вызывает Writer.AddString("filename", Data.Filename)
71 Вызывает Writer.EndObject()
```

<a id="sym-995639"></a>

## UE::TestData::WriteBulkData

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 74 · function

```
void UE::TestData::WriteBulkData(FCbWriter & Writer,const FOplogManifest::FOp::FBulkData & Data)
```

AST · строки 74–84

```
76 Вызывает Writer.BeginObject()
77 Вызывает Writer.AddObjectId("id", Data.ID)
78 Вызывает Writer.AddString("type", Data.TypeStr)
79 Вызывает Writer.AddInteger("size", Data.Size)
80 Вызывает Writer.AddInteger("rawsize", Data.RawSize)
81 Вызывает Writer.AddBinaryAttachment("data", Data.DataHash)
82 Вызывает Writer.AddString("filename", Data.Filename)
83 Вызывает Writer.EndObject()
```

<a id="sym-995640"></a>

## UE::TestData::WriteFile

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 86 · function

```
void UE::TestData::WriteFile(FCbWriter & Writer,const FOplogManifest::FOp::FFile & Data)
```

AST · строки 86–94

```
88 Вызывает Writer.BeginObject()
89 Вызывает Writer.AddObjectId("id", Data.ID)
90 Вызывает Writer.AddString("serverpath", Data.ServerPath)
91 Вызывает Writer.AddString("clientpath", Data.ClientPath)
92 Вызывает Writer.AddBinaryAttachment("data", Data.DataHash)
93 Вызывает Writer.EndObject()
```

<a id="sym-995641"></a>

## UE::TestData::WriteMeta

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 96 · function

```
void UE::TestData::WriteMeta(FCbWriter & Writer,const FOplogManifest::FOp::FMeta & Data)
```

AST · строки 96–103

```
98 Вызывает Writer.BeginObject()
99 Вызывает Writer.AddObjectId("id", Data.ID)
100 Вызывает Writer.AddString("name", Data.Name)
101 Вызывает Writer.AddBinaryAttachment("data", Data.DataHash)
102 Вызывает Writer.EndObject()
```

<a id="sym-995642"></a>

## UE::TestData::GenerateSimpleTestManifest

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 105 · function

```
FOplogManifest UE::TestData::GenerateSimpleTestManifest(FString Key,FString PackageStoreName,FIoHash PackageHash,int64 PackageSize,FUtf8String PackageDataFilename,TArray<int64> ImportExports={})
```

AST · строки 105–129

```
107 Объявляет — FCbWriter CbWriter;
108 Вызывает CbWriter.BeginObject()
109 Вызывает CbWriter.BeginArray("ops")
110 Вызывает CbWriter.BeginObject()
111 Вызывает WriteOp(CbWriter, Key)
112 Вызывает WritePackageStoreEntry(CbWriter, PackageStoreName, 13, ImportExports, {})
113 Вызывает CbWriter.BeginArray("packagedata")
114 Объявляет — FOplogManifest::FOp::FPackageData PackageData{ .ID = FCbObjectId(FCbObjectId::ByteArray{10}), .Size = PackageSize, .RawSize = 32, .DataHash = PackageHash, .Filename = PackageDataFilename };
121 Вызывает WritePackageData(CbWriter, PackageData)
122 Вызывает CbWriter.EndArray()
123 Вызывает CbWriter.EndObject()
124 Вызывает CbWriter.EndArray()
125 Вызывает CbWriter.EndObject()
126 Объявляет — FLoadOplogManifestResult LoadResult = LoadOplogManifestFromCompactBinary(CbWriter.Save().AsObject());
127 Вызывает CHECK(LoadResult.Result == FLoadOplogManifestResult::EStatus::Ok)
128 Возвращает *LoadResult.Manifest
```

<a id="sym-995643"></a>

## UE::TestData::GenerateCustomTestManifest

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 131 · function

```
FOplogManifest UE::TestData::GenerateCustomTestManifest(TFunction<void (FCbWriter &)> WriteOpsArrayFn)
```

AST · строки 131–142

```
133 Объявляет — FCbWriter CbWriter;
134 Вызывает CbWriter.BeginObject()
135 Вызывает CbWriter.BeginArray("ops")
136 Вызывает WriteOpsArrayFn(CbWriter)
137 Вызывает CbWriter.EndArray()
138 Вызывает CbWriter.EndObject()
139 Объявляет — FLoadOplogManifestResult LoadResult = LoadOplogManifestFromCompactBinary(CbWriter.Save().AsObject());
140 Вызывает CHECK(LoadResult.Result == FLoadOplogManifestResult::EStatus::Ok)
141 Возвращает *LoadResult.Manifest
```

<a id="sym-995644"></a>

## UE::TestData::GenerateManifestWithMultipleOps

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 144 · function

```
FOplogManifest UE::TestData::GenerateManifestWithMultipleOps(TArray<FString> OpKeys)
```

AST · строки 144–160

```
146 Объявляет — FCbWriter CbWriter;
147 Вызывает CbWriter.BeginObject()
148 Вызывает CbWriter.BeginArray("ops")
149 Перебор — for (const FString& Key : OpKeys)
151   Вызывает CbWriter.BeginObject()
152   Вызывает WriteOp(CbWriter, Key)
153   Вызывает CbWriter.EndObject()
155 Вызывает CbWriter.EndArray()
156 Вызывает CbWriter.EndObject()
157 Объявляет — FLoadOplogManifestResult LoadResult = LoadOplogManifestFromCompactBinary(CbWriter.Save().AsObject());
158 Вызывает CHECK(LoadResult.Result == FLoadOplogManifestResult::EStatus::Ok)
159 Возвращает *LoadResult.Manifest
```

<a id="sym-995645"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 173 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995646"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 175 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995647"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 176 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995648"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 185 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995649"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 187 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995650"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 188 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995651"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 197 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995652"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 199 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995653"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 202 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995654"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 203 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995655"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 204 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995656"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 205 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995657"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 214 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995658"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 216 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995659"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 218 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995660"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 219 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995661"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 221 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995662"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 222 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995663"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 224 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995664"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 225 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995665"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 226 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995666"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 235 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995667"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 237 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995668"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 241 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995669"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 242 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995670"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 246 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995671"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 249 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995672"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 250 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995673"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 251 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995674"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 252 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995675"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 253 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995676"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 299 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995677"></a>

## UE::BeginObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 301 · prototype

```
CbWriter. UE::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995678"></a>

## UE::TestData::WritePackageData

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 305 · prototype

```
UE::TestData::WritePackageData(CbWriter,TestPackage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-0996.md#sym-995642)

<a id="sym-995679"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 306 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995680"></a>

## UE::TestData::WriteBulkData

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 308 · prototype

```
UE::TestData::WriteBulkData(CbWriter,TestBulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-995681"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 309 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995682"></a>

## UE::TestData::WriteFile

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 311 · prototype

```
UE::TestData::WriteFile(CbWriter,TestFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-995683"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 312 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995684"></a>

## UE::TestData::WriteMeta

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 314 · prototype

```
UE::TestData::WriteMeta(CbWriter,TestMeta)
```

Реализация для этой записи пока не установлена.

<a id="sym-995685"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 315 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995686"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 316 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995687"></a>

## UE::EndArray

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 317 · prototype

```
CbWriter. UE::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-995688"></a>

## UE::EndObject

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 318 · prototype

```
CbWriter. UE::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-995689"></a>

## UE::FindChangedOp

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 368 · function

```
const FOplogDiffChangedOp * UE::FindChangedOp(const FOplogDiffResults & Diff,FUtf8String OpKeyToFind)
```

AST · строки 368–385

```
370 Объявляет — const FOplogDiffChangedOp* Changed = Diff.ChangedOpsWithSameOutput.FindByPredicate([&OpKeyToFind](const FOplogDiffChangedOp& Entry) { return Entry.Key == OpKeyToFind; });
374 Если (Changed != nullptr)
376   Возвращает Changed
378 Иначе
380   Возвращает Diff.ChangedOpsWithOutputDifferences.FindByPredicate([&OpKeyToFind](const FOplogDiffChangedOp& Entry) { return Entry.Key == OpKeyToFind; })
```

<a id="sym-995690"></a>

## UE::FindChangedOp::__anon05a856da0102

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 371 · function

```
UE::FindChangedOp::__anon05a856da0102(const FOplogDiffChangedOp& Entry)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [&OpKeyToFind]
372 Возвращает Entry.Key == OpKeyToFind
```

<a id="sym-995691"></a>

## UE::FindChangedOp::__anon05a856da0202

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 381 · function

```
UE::FindChangedOp::__anon05a856da0202(const FOplogDiffChangedOp& Entry)
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — [&OpKeyToFind]
382 Возвращает Entry.Key == OpKeyToFind
```

<a id="sym-995692"></a>

## UE::ChangedOpPropertyExists

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 387 · function

```
bool UE::ChangedOpPropertyExists(const FOplogDiffResults & Diff,FUtf8String OpKeyToFind,FUtf8String PropertyName)
```

AST · строки 387–401

```
389 Объявляет — const FOplogDiffChangedOp* Changes = FindChangedOp(Diff, OpKeyToFind);
390 Если (Changes)
392   Перебор — for (const FCbEntryDifference& Difference : Changes->Value)
394     Если (Difference.PropertyName == PropertyName)
396       Возвращает true
400 Возвращает false
```

<a id="sym-995693"></a>

## UE::DiffBothDirections

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 404 · function

```
void UE::DiffBothDirections(const FOplogManifest & Manifest1,const FOplogManifest & Manifest2,TFunction<void (const FOplogDiffResults &)> CheckFn)
```

AST · строки 404–410

```
406 Объявляет — FOplogDiffResults Diff1 = DiffManifests(Manifest1, Manifest2);
407 Объявляет — FOplogDiffResults Diff2 = DiffManifests(Manifest2, Manifest1);
408 Вызывает CheckFn(Diff1)
409 Вызывает CheckFn(Diff2)
```

<a id="sym-995694"></a>

## UE::__anon05a856da0302

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 421 · function

```
UE::__anon05a856da0302(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 421–427

```
420 Захват лямбды — []
422 Вызывает CHECK(Diff.IdenticalOps.Num() == 1)
423 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
424 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
425 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 0)
426 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
```

<a id="sym-995695"></a>

## UE::__anon05a856da0402

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 448 · function

```
UE::__anon05a856da0402(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 448–454

```
447 Захват лямбды — []
449 Вызывает CHECK(Diff.IdenticalOps.Num() == 4)
450 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
451 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
452 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 0)
453 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
```

<a id="sym-995696"></a>

## UE::__anon05a856da0502

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 502 · function

```
UE::__anon05a856da0502(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 502–510

```
501 Захват лямбды — []
503 Вызывает CHECK(Diff.IdenticalOps.Num() == 0)
504 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
505 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
506 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 1)
507 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
508 Вызывает CHECK(FindChangedOp(Diff, "TestOp1"))
509 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagestoreentry/packagename"))
```

<a id="sym-995697"></a>

## UE::__anon05a856da0602

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 528 · function

```
UE::__anon05a856da0602(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 528–536

```
527 Захват лямбды — []
529 Вызывает CHECK(Diff.IdenticalOps.Num() == 0)
530 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
531 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
532 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 1)
533 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
534 Вызывает CHECK(FindChangedOp(Diff, "TestOp1"))
535 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagestoreentry/importedpackageids"))
```

<a id="sym-995698"></a>

## UE::__anon05a856da0702

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 554 · function

```
UE::__anon05a856da0702(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 554–568

```
553 Захват лямбды — []
555 Вызывает CHECK(Diff.IdenticalOps.Num() == 0)
556 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
557 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
558 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 0)
559 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 1)
560 Вызывает CHECK(FindChangedOp(Diff, "TestOp1"))
561 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences[0].Value.Num() == 6)
562 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagestoreentry/packagename"))
563 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagestoreentry/importedpackageids/0"))
564 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagestoreentry/importedpackageids/2"))
565 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagedata/0/filename"))
566 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagedata/0/size"))
567 Вызывает CHECK(ChangedOpPropertyExists(Diff, "TestOp1", "packagedata/0/data"))
```

<a id="sym-995699"></a>

## UE::__anon05a856da0802

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 574 · function

```
UE::__anon05a856da0802(FCbWriter& Writer)
```

Лямбда AST · строки 574–584

```
573 Захват лямбды — []
575 Вызывает Writer.BeginObject()
576 Вызывает TestData::WriteOp(Writer, "Op1", FIoHash(TEXT("aaaabbbbccccdddd4b0e73b1a0740277a82d732d")))
577 Вызывает Writer.EndObject()
578 Вызывает Writer.BeginObject()
579 Вызывает TestData::WriteOp(Writer, "Op2", {}, FIoHash(TEXT("eeeeeeeffffffffaaaaaabbbbbbaaaaaaaa2222d")))
580 Вызывает Writer.EndObject()
581 Вызывает Writer.BeginObject()
582 Вызывает TestData::WriteOp(Writer, "Op3", FIoHash(TEXT("6666666677777777778888888888844444411111")), FIoHash(TEXT("1111111112222222222233333333444444444444")))
583 Вызывает Writer.EndObject()
```

<a id="sym-995700"></a>

## UE::__anon05a856da0902

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 586 · function

```
UE::__anon05a856da0902(FCbWriter& Writer)
```

Лямбда AST · строки 586–596

```
585 Захват лямбды — []
587 Вызывает Writer.BeginObject()
588 Вызывает TestData::WriteOp(Writer, "Op1", {})
589 Вызывает Writer.EndObject()
590 Вызывает Writer.BeginObject()
591 Вызывает TestData::WriteOp(Writer, "Op2", {}, {})
592 Вызывает Writer.EndObject()
593 Вызывает Writer.BeginObject()
594 Вызывает TestData::WriteOp(Writer, "Op3", {}, {})
595 Вызывает Writer.EndObject()
```

<a id="sym-995701"></a>

## UE::__anon05a856da0a02

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 600 · function

```
UE::__anon05a856da0a02(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 600–610

```
599 Захват лямбды — []
601 Вызывает CHECK(Diff.IdenticalOps.Num() == 0)
602 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
603 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
604 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 3)
605 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
606 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "meta.cook.artifacts"))
607 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "meta.cook.importexport"))
608 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op3", "meta.cook.artifacts"))
609 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op3", "meta.cook.importexport"))
```

<a id="sym-995702"></a>

## UE::__anon05a856da0b02

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 616 · function

```
UE::__anon05a856da0b02(FCbWriter& Writer)
```

Лямбда AST · строки 616–648

```
615 Захват лямбды — []
617 Вызывает Writer.BeginObject()
618 Вызывает TestData::WriteOp(Writer, "Op1")
619 Вызывает Writer.BeginArray("packagedata")
620 Вызывает TestData::WritePackageData(Writer, FOplogManifest::FOp::FPackageData{ .ID = FCbObjectId(FCbObjectId::ByteArray{0}), .Size = 20, .RawSize = 32, .DataHash = FIoHash(TEXT("aaaaaabbbbbbbcccccccddddddeeeeeeffffffff")), .Filename = "Pack1" })
627 Вызывает Writer.EndArray()
628 Вызывает Writer.EndObject()
629 Вызывает Writer.BeginObject()
630 Вызывает TestData::WriteOp(Writer, "Op2")
631 Вызывает Writer.BeginArray("packagedata")
632 Вызывает TestData::WritePackageData(Writer, FOplogManifest::FOp::FPackageData{ .ID = FCbObjectId(FCbObjectId::ByteArray{1}), .Size = 30, .RawSize = 40, .DataHash = FIoHash(TEXT("aa1aaa3bbb5bbc7ccc8cddd3dde1eeeeffffffff")), .Filename = "Pack2" })
639 Вызывает TestData::WritePackageData(Writer, FOplogManifest::FOp::FPackageData{ .ID = FCbObjectId(FCbObjectId::ByteArray{2}), .Size = 40, .RawSize = 50, .DataHash = FIoHash(TEXT("aaaaaabb1bb33c3cccc3d3dd6d6ee7e7f7ffffff")), .Filename = "Pack3" })
646 Вызывает Writer.EndArray()
647 Вызывает Writer.EndObject()
```

<a id="sym-995703"></a>

## UE::__anon05a856da0c02

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 652 · function

```
UE::__anon05a856da0c02(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 652–658

```
651 Захват лямбды — []
653 Вызывает CHECK(Diff.IdenticalOps.Num() == 2)
654 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
655 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
656 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 0)
657 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
```

<a id="sym-995704"></a>

## UE::__anon05a856da0d02

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 664 · function

```
UE::__anon05a856da0d02(FCbWriter& Writer)
```

Лямбда AST · строки 664–690

```
663 Захват лямбды — []
665 Объявляет — const FOplogManifest::FOp::FBulkData TestBulkData1 { .ID = FCbObjectId(FCbObjectId::ByteArray{0}), .TypeStr = "Mmap", .Size = 580, .RawSize = 1400, .DataHash = FIoHash(TEXT("aaaabbbbccccdddd4b0e73b1a0740277a82d732d")), .Filename = "SomeFileWithLotsOfData.ubulk" };
674 Объявляет — const FOplogManifest::FOp::FBulkData TestBulkData2 { .ID = FCbObjectId(FCbObjectId::ByteArray{1}), .TypeStr = "Mmap", .Size = 31, .RawSize = 20, .DataHash = FIoHash(TEXT("eeeeefffffffaaaaaabbb3b1a07402aaaaa11111")), .Filename = "AnotherFile.ubulk" };
683 Вызывает Writer.BeginObject()
684 Вызывает TestData::WriteOp(Writer, "Op1")
685 Вызывает Writer.BeginArray("bulkdata")
686 Вызывает TestData::WriteBulkData(Writer, TestBulkData1)
687 Вызывает TestData::WriteBulkData(Writer, TestBulkData2)
688 Вызывает Writer.EndArray()
689 Вызывает Writer.EndObject()
```

<a id="sym-995705"></a>

## UE::__anon05a856da0e02

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 692 · function

```
UE::__anon05a856da0e02(FCbWriter& Writer)
```

Лямбда AST · строки 692–718

```
691 Захват лямбды — []
693 Объявляет — const FOplogManifest::FOp::FBulkData TestBulkData1 { .ID = FCbObjectId(FCbObjectId::ByteArray{0}), .TypeStr = "Mmap", .Size = 580, .RawSize = 1400, .DataHash = FIoHash(TEXT("aaaabbbbccccdddd4b0e73b1a0740277a82d732d")), .Filename = "SomeFileWithLotsOfData.ubulk" };
702 Объявляет — const FOplogManifest::FOp::FBulkData TestBulkData2 { .ID = FCbObjectId(FCbObjectId::ByteArray{8}), .TypeStr = "SomethingElse", .Size = 20, .RawSize = 20, .DataHash = FIoHash(TEXT("eeeeefff1234aaaaaabbb3b1a07402aaaaa11111")), .Filename = "AnotherFileButNotTheSame.ubulk" };
711 Вызывает Writer.BeginObject()
712 Вызывает TestData::WriteOp(Writer, "Op1")
713 Вызывает Writer.BeginArray("bulkdata")
714 Вызывает TestData::WriteBulkData(Writer, TestBulkData1)
715 Вызывает TestData::WriteBulkData(Writer, TestBulkData2)
716 Вызывает Writer.EndArray()
717 Вызывает Writer.EndObject()
```

<a id="sym-995706"></a>

## UE::__anon05a856da0f02

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 722 · function

```
UE::__anon05a856da0f02(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 722–733

```
721 Захват лямбды — []
723 Вызывает CHECK(Diff.IdenticalOps.Num() == 0)
724 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
725 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
726 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 0)
727 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 1)
728 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "bulkdata/1/id"))
729 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "bulkdata/1/type"))
730 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "bulkdata/1/size"))
731 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "bulkdata/1/data"))
732 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "bulkdata/1/filename"))
```

<a id="sym-995707"></a>

## UE::__anon05a856da1002

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 767 · function

```
UE::__anon05a856da1002(FCbWriter& Writer)
```

Лямбда AST · строки 767–789

```
766 Захват лямбды — [&]
768 Вызывает Writer.BeginObject()
769 Вызывает TestData::WriteOp(Writer, "Op1")
770 Вызывает Writer.BeginArray("files")
771 Вызывает TestData::WriteFile(Writer, TestFile1)
772 Вызывает TestData::WriteFile(Writer, TestFile2)
773 Вызывает Writer.EndArray()
774 Вызывает Writer.EndObject()
775 Вызывает Writer.BeginObject()
776 Вызывает TestData::WriteOp(Writer, "Op2")
777 Вызывает Writer.BeginArray("files")
778 Вызывает TestData::WriteFile(Writer, TestFile3)
779 Вызывает Writer.EndArray()
780 Вызывает Writer.EndObject()
781 Вызывает Writer.BeginObject()
782 Вызывает TestData::WriteOp(Writer, "Op3")
783 Вызывает Writer.BeginArray("files")
784 Вызывает TestData::WriteFile(Writer, TestFile1)
785 Вызывает TestData::WriteFile(Writer, TestFile3)
786 Вызывает TestData::WriteFile(Writer, TestFile4)
787 Вызывает Writer.EndArray()
788 Вызывает Writer.EndObject()
```

<a id="sym-995708"></a>

## UE::__anon05a856da1102

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 791 · function

```
UE::__anon05a856da1102(FCbWriter& Writer)
```

Лямбда AST · строки 791–813

```
790 Захват лямбды — [&]
792 Вызывает Writer.BeginObject()
793 Вызывает TestData::WriteOp(Writer, "Op1")
794 Вызывает Writer.BeginArray("files")
795 Вызывает TestData::WriteFile(Writer, TestFile3)
796 Вызывает Writer.EndArray()
797 Вызывает Writer.EndObject()
798 Вызывает Writer.BeginObject()
799 Вызывает TestData::WriteOp(Writer, "Op2")
800 Вызывает Writer.BeginArray("files")
801 Вызывает TestData::WriteFile(Writer, TestFile1)
802 Вызывает Writer.EndArray()
803 Вызывает Writer.EndObject()
804 Вызывает Writer.BeginObject()
805 Вызывает TestData::WriteOp(Writer, "Op3")
806 Вызывает Writer.BeginArray("files")
807 Вызывает TestData::WriteFile(Writer, TestFile1)
808 Вызывает TestData::WriteFile(Writer, TestFile2)
809 Вызывает TestData::WriteFile(Writer, TestFile3)
810 Вызывает TestData::WriteFile(Writer, TestFile4)
811 Вызывает Writer.EndArray()
812 Вызывает Writer.EndObject()
```

<a id="sym-995709"></a>

## UE::__anon05a856da1202

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 817 · function

```
UE::__anon05a856da1202(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 817–829

```
816 Захват лямбды — []
818 Вызывает CHECK(Diff.IdenticalOps.Num() == 0)
819 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
820 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
821 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 0)
822 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 3)
823 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op1", "files"))
824 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "files/0/id"))
825 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "files/0/serverpath"))
826 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "files/0/clientpath"))
827 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "files/0/data"))
828 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op3", "files"))
```

<a id="sym-995710"></a>

## UE::__anon05a856da1302

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 835 · function

```
UE::__anon05a856da1302(FCbWriter& Writer)
```

Лямбда AST · строки 835–850

```
834 Захват лямбды — []
836 Вызывает Writer.BeginObject()
837 Вызывает TestData::WriteOp(Writer, "Op1")
838 Вызывает Writer.AddString("somenewstring", "Blah")
839 Вызывает Writer.AddInteger("somenewinteger", 32)
840 Вызывает Writer.EndObject()
841 Вызывает Writer.BeginObject()
842 Вызывает TestData::WriteOp(Writer, "Op2")
843 Вызывает Writer.BeginArray("SomeNewArray")
844 Вызывает Writer.BeginObject()
845 Вызывает Writer.AddBinaryAttachment("SomeNewAttachment", FIoHash(TEXT("aaaaaaaaabbbbbbbbbbddddddddddddddddddddd")))
846 Вызывает Writer.AddString("FilenameOrSomething", "Test")
847 Вызывает Writer.EndObject()
848 Вызывает Writer.EndArray()
849 Вызывает Writer.EndObject()
```

<a id="sym-995711"></a>

## UE::__anon05a856da1402

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 852 · function

```
UE::__anon05a856da1402(FCbWriter& Writer)
```

Лямбда AST · строки 852–869

```
851 Захват лямбды — []
853 Вызывает Writer.BeginObject()
854 Вызывает TestData::WriteOp(Writer, "Op1")
855 Вызывает Writer.AddString("somenewstring", "Blah")
856 Вызывает Writer.AddInteger("somenewinteger", 32)
857 Вызывает Writer.EndObject()
858 Вызывает Writer.BeginObject()
859 Вызывает TestData::WriteOp(Writer, "Op2")
860 Вызывает Writer.AddString("someotherstring", "Eh?")
861 Вызывает Writer.AddString("adifferentstring", "Wat")
862 Вызывает Writer.BeginArray("SomeNewArray")
863 Вызывает Writer.BeginObject()
864 Вызывает Writer.AddBinaryAttachment("SomeNewAttachment", FIoHash(TEXT("eeeeeeeeeeffffffffffffaaaaaaaaaaaaaddddd")))
865 Вызывает Writer.AddString("FilenameOrSomething", "TestingThisThing")
866 Вызывает Writer.EndObject()
867 Вызывает Writer.EndArray()
868 Вызывает Writer.EndObject()
```

<a id="sym-995712"></a>

## UE::__anon05a856da1502

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 873 · function

```
UE::__anon05a856da1502(const FOplogDiffResults& Diff)
```

Лямбда AST · строки 873–883

```
872 Захват лямбды — []
874 Вызывает CHECK(Diff.IdenticalOps.Num() == 1)
875 Вызывает CHECK(Diff.OpsMissingInManifest1.Num() == 0)
876 Вызывает CHECK(Diff.OpsMissingInManifest2.Num() == 0)
877 Вызывает CHECK(Diff.ChangedOpsWithSameOutput.Num() == 1)
878 Вызывает CHECK(Diff.ChangedOpsWithOutputDifferences.Num() == 0)
879 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "someotherstring"))
880 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "SomeNewArray/0/SomeNewAttachment"))
881 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "SomeNewArray/0/FilenameOrSomething"))
882 Вызывает CHECK(ChangedOpPropertyExists(Diff, "Op2", "adifferentstring"))
```

<a id="sym-995713"></a>

## UE::__anon05a856da1602

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 889 · function

```
UE::__anon05a856da1602(FCbWriter& Writer)
```

Лямбда AST · строки 889–916

```
888 Захват лямбды — []
890 Вызывает Writer.BeginObject()
891 Вызывает TestData::WriteOp(Writer, "OpA")
892 Вызывает Writer.EndObject()
893 Вызывает Writer.BeginObject()
894 Вызывает TestData::WriteOp(Writer, "OpD")
895 Вызывает Writer.AddString("SomeValue", "Blah")
896 Вызывает Writer.EndObject()
897 Вызывает Writer.BeginObject()
898 Вызывает TestData::WriteOp(Writer, "OpC")
899 Вызывает Writer.EndObject()
900 Вызывает Writer.BeginObject()
901 Вызывает TestData::WriteOp(Writer, "OpE")
902 Вызывает Writer.EndObject()
903 Вызывает Writer.BeginObject()
904 Вызывает TestData::WriteOp(Writer, "OpB")
905 Вызывает Writer.EndObject()
906 Вызывает Writer.BeginObject()
907 Вызывает TestData::WriteOp(Writer, "OpF")
908 Вызывает Writer.AddString("SomeValue", "Blah2")
909 Вызывает Writer.EndObject()
910 Вызывает Writer.BeginObject()
911 Вызывает TestData::WriteOp(Writer, "OpH")
912 Вызывает Writer.EndObject()
913 Вызывает Writer.BeginObject()
914 Вызывает TestData::WriteOp(Writer, "OpG")
915 Вызывает Writer.EndObject()
```

<a id="sym-995714"></a>

## UE::__anon05a856da1702

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 918 · function

```
UE::__anon05a856da1702(FCbWriter& Writer)
```

Лямбда AST · строки 918–945

```
917 Захват лямбды — []
919 Вызывает Writer.BeginObject()
920 Вызывает TestData::WriteOp(Writer, "OpC")
921 Вызывает Writer.EndObject()
922 Вызывает Writer.BeginObject()
923 Вызывает TestData::WriteOp(Writer, "OpA")
924 Вызывает Writer.EndObject()
925 Вызывает Writer.BeginObject()
926 Вызывает TestData::WriteOp(Writer, "OpD")
927 Вызывает Writer.AddString("SomeValue", "Eh")
928 Вызывает Writer.EndObject()
929 Вызывает Writer.BeginObject()
930 Вызывает TestData::WriteOp(Writer, "OpF")
931 Вызывает Writer.AddString("SomeValue", "Hmm")
932 Вызывает Writer.EndObject()
933 Вызывает Writer.BeginObject()
934 Вызывает TestData::WriteOp(Writer, "OpH")
935 Вызывает Writer.EndObject()
936 Вызывает Writer.BeginObject()
937 Вызывает TestData::WriteOp(Writer, "OpG")
938 Вызывает Writer.EndObject()
939 Вызывает Writer.BeginObject()
940 Вызывает TestData::WriteOp(Writer, "OpJ")
941 Вызывает Writer.EndObject()
942 Вызывает Writer.BeginObject()
943 Вызывает TestData::WriteOp(Writer, "OpI")
944 Вызывает Writer.EndObject()
```

<a id="sym-995715"></a>

## UE::UE::SortDiffResults

Source/Developer/ZenOplogUtils/Tests/ZenOplogUtilsTest.cpp, строка 955 · prototype

```
UE::UE::SortDiffResults(Diff)
```

Реализация для этой записи пока не установлена.

<a id="sym-995716"></a>

## zen::TransportServerConnection::AddRef

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 49 · prototype

```
uint32_t zen::TransportServerConnection::AddRef() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995717"></a>

## zen::TransportServerConnection::Release

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 50 · prototype

```
uint32_t zen::TransportServerConnection::Release() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995718"></a>

## zen::TransportServerConnection::OnBytesRead

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 51 · prototype

```
void zen::TransportServerConnection::OnBytesRead(const void * Buffer,size_t DataSize)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995719"></a>

## zen::TransportServer::CreateConnectionHandler

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 64 · prototype

```
TransportServerConnection * zen::TransportServer::CreateConnectionHandler(TransportConnection * Connection)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995720"></a>

## zen::TransportLogger::LogMessage

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 87 · prototype

```
void zen::TransportLogger::LogMessage(LogLevel Level,const char * Message)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995721"></a>

## zen::TransportPlugin::AddRef

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 107 · prototype

```
uint32_t zen::TransportPlugin::AddRef() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995722"></a>

## zen::TransportPlugin::Release

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 108 · prototype

```
uint32_t zen::TransportPlugin::Release() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995723"></a>

## zen::TransportPlugin::Configure

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 109 · prototype

```
void zen::TransportPlugin::Configure(const char * OptionTag,const char * OptionValue)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995724"></a>

## zen::TransportPlugin::Initialize

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 110 · prototype

```
void zen::TransportPlugin::Initialize(TransportServer * ServerInterface)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995725"></a>

## zen::TransportPlugin::Shutdown

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 111 · prototype

```
void zen::TransportPlugin::Shutdown()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995726"></a>

## zen::TransportPlugin::GetDebugName

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 112 · prototype

```
const char * zen::TransportPlugin::GetDebugName()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995727"></a>

## zen::TransportPlugin::IsAvailable

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 116 · prototype

```
bool zen::TransportPlugin::IsAvailable()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995728"></a>

## zen::TransportConnection::WriteBytes

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 130 · prototype

```
int64_t zen::TransportConnection::WriteBytes(const void * Buffer,size_t DataSize)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995729"></a>

## zen::TransportConnection::Shutdown

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 131 · prototype

```
void zen::TransportConnection::Shutdown(bool Receive,bool Transmit)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995730"></a>

## zen::TransportConnection::CloseConnection

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 132 · prototype

```
void zen::TransportConnection::CloseConnection()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995731"></a>

## zen::TransportConnection::GetDebugName

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 133 · prototype

```
const char * zen::TransportConnection::GetDebugName()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-995732"></a>

## GetTransportPluginVersion

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 152 · prototype

```
DLL_TRANSPORT_API void GetTransportPluginVersion(uint32_t * OutApiVersion,uint32_t * OutPluginVersion)
```

Комментарий исходника

```
Provide information about plugin version

Fills out API version (kTransportApiVersion) plugin was built against.
Fills out plugin own version ever increasing version number,
a copy of plugin with higher version will be used.
```

<a id="sym-995733"></a>

## CreateTransportPlugin

Source/Developer/ZenPluggableTransport/transport-sdk/include/transportplugin.h, строка 155 · prototype

```
DLL_TRANSPORT_API zen::TransportPlugin * CreateTransportPlugin(zen::TransportLogger * Logger)
```

[Разбор связанной реализации](symbols-0933.md#sym-932963)

Комментарий исходника

```
Return nullptr if requested api version mismatches api version plugin was built against
```

<a id="sym-995734"></a>

## ParseInt

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 31 · function

```
ZEN_THIRD_PARTY_INCLUDES_START ZEN_THIRD_PARTY_INCLUDES_END std::optional<T> ParseInt(const std::string_view & Input)
```

AST · строки 31–40

```
33 Объявляет — T Out = 0;
34 Объявляет — const std::from_chars_result Result = std::from_chars(Input.data(), Input.data() + Input.size(), Out);
35 Если (Result.ec == std::errc::invalid_argument || Result.ec == std::errc::result_out_of_range)
37   Возвращает std::nullopt
39 Возвращает Out
```

<a id="sym-995735"></a>

## WinsockTransportPlugin::WinsockTransportPlugin

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 49 · prototype

```
WinsockTransportPlugin::WinsockTransportPlugin()
```

[Разбор связанной реализации](symbols-0996.md#sym-995760)

<a id="sym-995736"></a>

## WinsockTransportPlugin::~WinsockTransportPlugin

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 50 · prototype

```
WinsockTransportPlugin::~WinsockTransportPlugin()
```

[Разбор связанной реализации](symbols-0996.md#sym-995761)

<a id="sym-995737"></a>

## WinsockTransportPlugin::AddRef

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 54 · prototype

```
uint32_t WinsockTransportPlugin::AddRef() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995762)

<a id="sym-995738"></a>

## WinsockTransportPlugin::Release

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 55 · prototype

```
uint32_t WinsockTransportPlugin::Release() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995763)

<a id="sym-995739"></a>

## WinsockTransportPlugin::Configure

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 56 · prototype

```
void WinsockTransportPlugin::Configure(const char * OptionTag,const char * OptionValue)
```

[Разбор связанной реализации](symbols-0996.md#sym-995764)

<a id="sym-995740"></a>

## WinsockTransportPlugin::Initialize

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 57 · prototype

```
void WinsockTransportPlugin::Initialize(TransportServer * ServerInterface)
```

[Разбор связанной реализации](symbols-0996.md#sym-995765)

<a id="sym-995741"></a>

## WinsockTransportPlugin::Shutdown

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 58 · prototype

```
void WinsockTransportPlugin::Shutdown()
```

[Разбор связанной реализации](symbols-0996.md#sym-995768)

<a id="sym-995742"></a>

## WinsockTransportPlugin::GetDebugName

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 59 · prototype

```
const char * WinsockTransportPlugin::GetDebugName()
```

[Разбор связанной реализации](symbols-0996.md#sym-995769)

<a id="sym-995743"></a>

## WinsockTransportPlugin::IsAvailable

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 60 · prototype

```
bool WinsockTransportPlugin::IsAvailable()
```

[Разбор связанной реализации](symbols-0996.md#sym-995770)

<a id="sym-995744"></a>

## WinsockTransportConnection::WinsockTransportConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 76 · prototype

```
WinsockTransportConnection::WinsockTransportConnection()
```

[Разбор связанной реализации](symbols-0996.md#sym-995752)

<a id="sym-995745"></a>

## WinsockTransportConnection::~WinsockTransportConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 77 · prototype

```
WinsockTransportConnection::~WinsockTransportConnection()
```

[Разбор связанной реализации](symbols-0996.md#sym-995753)

<a id="sym-995746"></a>

## WinsockTransportConnection::Initialize

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 79 · prototype

```
void WinsockTransportConnection::Initialize(TransportServerConnection * ServerConnection,SOCKET ClientSocket)
```

[Разбор связанной реализации](symbols-0996.md#sym-995754)

<a id="sym-995747"></a>

## WinsockTransportConnection::HandleConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 80 · prototype

```
void WinsockTransportConnection::HandleConnection()
```

[Разбор связанной реализации](symbols-0996.md#sym-995755)

<a id="sym-995748"></a>

## WinsockTransportConnection::WriteBytes

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 84 · prototype

```
int64_t WinsockTransportConnection::WriteBytes(const void * Buffer,size_t DataSize)
```

[Разбор связанной реализации](symbols-0996.md#sym-995758)

<a id="sym-995749"></a>

## WinsockTransportConnection::Shutdown

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 85 · prototype

```
void WinsockTransportConnection::Shutdown(bool Receive,bool Transmit)
```

[Разбор связанной реализации](symbols-0996.md#sym-995759)

<a id="sym-995750"></a>

## WinsockTransportConnection::CloseConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 86 · prototype

```
void WinsockTransportConnection::CloseConnection()
```

[Разбор связанной реализации](symbols-0996.md#sym-995756)

<a id="sym-995751"></a>

## WinsockTransportConnection::GetDebugName

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 87 · prototype

```
const char * WinsockTransportConnection::GetDebugName()
```

[Разбор связанной реализации](symbols-0996.md#sym-995757)

<a id="sym-995752"></a>

## WinsockTransportConnection::WinsockTransportConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 97 · function

```
WinsockTransportConnection::WinsockTransportConnection()
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-995753"></a>

## WinsockTransportConnection::~WinsockTransportConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 101 · function

```
WinsockTransportConnection::~WinsockTransportConnection()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-995754"></a>

## WinsockTransportConnection::Initialize

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 106 · function

```
void WinsockTransportConnection::Initialize(TransportServerConnection * ServerConnection,SOCKET ClientSocket)
```

AST · строки 106–112

```
110 Записывает в m_ConnectionHandler значение ServerConnection
111 Записывает в m_ClientSocket значение ClientSocket
```

<a id="sym-995755"></a>

## WinsockTransportConnection::HandleConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 115 · function

```
void WinsockTransportConnection::HandleConnection()
```

AST · строки 115–139

```
119 Объявляет — const int InputBufferSize = 64 * 1024;
120 Объявляет — std::unique_ptr<uint8_t[]> InputBuffer{new uint8_t[64 * 1024]};
122 Тело цикла — do
124   Объявляет — const int RecvBytes = recv(m_ClientSocket, (char*)InputBuffer.get(), InputBufferSize, /* flags */ 0);
126   Если (RecvBytes == 0)
129     Возвращает CloseConnection()
131   Иначе
131     Если (RecvBytes < 0)
134       Возвращает CloseConnection()
137   Вызывает m_ConnectionHandler->OnBytesRead(InputBuffer.get(), RecvBytes)
122 Условие продолжения — (m_ClientSocket)
```

<a id="sym-995756"></a>

## WinsockTransportConnection::CloseConnection

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 142 · function

```
void WinsockTransportConnection::CloseConnection()
```

AST · строки 142–156

```
144 Если (m_IsTerminated)
146   Завершает вызов без значения
150 Записывает в m_IsTerminated значение true
152 Вызывает shutdown(m_ClientSocket, SD_BOTH)
154 Вызывает closesocket(m_ClientSocket)
155 Записывает в m_ClientSocket значение 0
```

<a id="sym-995757"></a>

## WinsockTransportConnection::GetDebugName

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 159 · function

```
const char * WinsockTransportConnection::GetDebugName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 159–162

```
161 Возвращает nullptr
```

<a id="sym-995758"></a>

## WinsockTransportConnection::WriteBytes

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 165 · function

```
int64_t WinsockTransportConnection::WriteBytes(const void * Buffer,size_t DataSize)
```

AST · строки 165–188

```
167 Объявляет — const uint8_t* BufferCursor = reinterpret_cast<const uint8_t*>(Buffer);
168 Объявляет — int64_t TotalBytesSent = 0;
170 Цикл с условием — while (DataSize)
172   Объявляет — const int MaxBlockSize = 128 * 1024;
173   Объявляет — const int SendBlockSize = (DataSize > MaxBlockSize) ? MaxBlockSize : (int)DataSize;
174   Объявляет — const int SentBytes = send(m_ClientSocket, (const char*)BufferCursor, SendBlockSize, /* flags */ 0);
176   Если (SentBytes < 0)
179     Возвращает SentBytes
182   Обновляет BufferCursor операцией += с SentBytes
183   Обновляет DataSize операцией -= с SentBytes
184   Обновляет TotalBytesSent операцией += с SentBytes
187 Возвращает TotalBytesSent
```

<a id="sym-995759"></a>

## WinsockTransportConnection::Shutdown

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 191 · function

```
void WinsockTransportConnection::Shutdown(bool Receive,bool Transmit)
```

AST · строки 191–208

```
193 Если (Receive)
195   Если (Transmit)
197     Вызывает shutdown(m_ClientSocket, SD_BOTH)
199   Иначе
201     Вызывает shutdown(m_ClientSocket, SD_RECEIVE)
204 Иначе
204   Если (Transmit)
206     Вызывает shutdown(m_ClientSocket, SD_SEND)
```

<a id="sym-995760"></a>

## WinsockTransportPlugin::WinsockTransportPlugin

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 212 · function

```
WinsockTransportPlugin::WinsockTransportPlugin()
```

AST · строки 212–222

```
214 Ветка препроцессора — #if ZEN_PLATFORM_WINDOWS
215   Объявляет — WSADATA wsaData;
216   Если (int Result = WSAStartup(0x202, &wsaData); Result != 0)
218     Записывает в m_IsOk значение false
219     Вызывает WSACleanup()
```

<a id="sym-995761"></a>

## WinsockTransportPlugin::~WinsockTransportPlugin

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 224 · function

```
WinsockTransportPlugin::~WinsockTransportPlugin()
```

AST · строки 224–234

```
226 Вызывает Shutdown()
228 Ветка препроцессора — #if ZEN_PLATFORM_WINDOWS
229   Если (m_IsOk)
231     Вызывает WSACleanup()
```

<a id="sym-995762"></a>

## WinsockTransportPlugin::AddRef

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 237 · function

```
uint32_t WinsockTransportPlugin::AddRef() const
```

Возвращает результат RefCounted::AddRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает RefCounted::AddRef()
```

<a id="sym-995763"></a>

## WinsockTransportPlugin::Release

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 243 · function

```
uint32_t WinsockTransportPlugin::Release() const
```

Возвращает результат RefCounted::Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает RefCounted::Release()
```

<a id="sym-995764"></a>

## WinsockTransportPlugin::Configure

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 249 · function

```
void WinsockTransportPlugin::Configure(const char * OptionTag,const char * OptionValue)
```

AST · строки 249–264

```
251 Объявляет — using namespace std::literals;
253 Если (OptionTag == "port"sv)
255   Если (auto PortNum = ParseInt<uint16_t>(OptionValue))
257     Записывает в m_BasePort значение *PortNum
260 Иначе
```

<a id="sym-995765"></a>

## WinsockTransportPlugin::Initialize

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 267 · function

```
void WinsockTransportPlugin::Initialize(TransportServer * ServerInterface)
```

AST · строки 267–335

```
269 Объявляет — uint16_t Port = m_BasePort;
271 Записывает в m_ServerInterface значение ServerInterface
272 Записывает в m_ListenSocket значение socket(AF_INET6, SOCK_STREAM, 0)
274 Если (m_ListenSocket == SOCKET_ERROR || m_ListenSocket == INVALID_SOCKET)
276   Выбрасывает исключение — throw std::system_error(std::error_code(WSAGetLastError(), std::system_category()), "socket creation failed in HTTP plugin server init");
280 Объявляет — sockaddr_in6 Server{};
281 Записывает в Server.sin6_family значение AF_INET6
282 Записывает в Server.sin6_port значение htons(Port)
283 Записывает в Server.sin6_addr значение in6addr_any
285 Если (int Result = bind(m_ListenSocket, (sockaddr*)&Server, sizeof(Server)); Result == SOCKET_ERROR)
287   Выбрасывает исключение — throw std::system_error(std::error_code(WSAGetLastError(), std::system_category()), "bind call failed in HTTP plugin server init");
290 Если (int Result = listen(m_ListenSocket, AF_INET6); Result == SOCKET_ERROR)
292   Выбрасывает исключение — throw std::system_error(std::error_code(WSAGetLastError(), std::system_category()), "listen call failed in HTTP plugin server init");
296 Вызывает m_KeepRunning.test_and_set()
298 Записывает в m_AcceptThread значение std::thread([&] { // SetCurrentThreadName("http_plugin_acceptor"); // ZEN_INFO("HTTP plugin server waiting for connections"); do { if (SOCKET ClientSocket = accept(m_ListenSocket, NULL, NULL); ClientSocket != SOCKET_ERROR) { int Flag = 1; setsockopt(ClientSocket, IPPROTO_TCP, TCP_NODELAY, (char*)&Flag, sizeof(Flag)); // Handle new connection WinsockTransportConnection* Connection = new WinsockTransportConnection(); TransportServerConnection* ConnectionInterface{m_ServerInterface->CreateConnectionHandler(Connection)}; Connection->Initialize(ConnectionInterface, ClientSocket); m_Connections.push_back(std::async(std::launch::async, [Connection] { try { Connection->HandleConnection(); } catch (const std::exception&) { // ZEN_WARN("exception caught in connection loop: {}", Ex.what()); } delete Connection; })); } else { } } while (m_KeepRunning.test()); // ZEN_INFO("HTTP plugin server accept thread exit"); })
```

<a id="sym-995766"></a>

## WinsockTransportPlugin::Initialize::__anon79b0eef20102

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 298 · function

```
WinsockTransportPlugin::Initialize::__anon79b0eef20102
```

Лямбда AST · строки 298–334

```
298 Захват лямбды — [&]
303 Тело цикла — do
305   Если (SOCKET ClientSocket = accept(m_ListenSocket, NULL, NULL); ClientSocket != SOCKET_ERROR)
307     Объявляет — int Flag = 1;
308     Вызывает setsockopt(ClientSocket, IPPROTO_TCP, TCP_NODELAY, (char*)&Flag, sizeof(Flag))
311     Объявляет — WinsockTransportConnection* Connection = new WinsockTransportConnection();
312     Объявляет — TransportServerConnection* ConnectionInterface{m_ServerInterface->CreateConnectionHandler(Connection)};
313     Вызывает Connection->Initialize(ConnectionInterface, ClientSocket)
315     Вызывает m_Connections.push_back(std::async(std::launch::async, [Connection] { try { Connection->HandleConnection(); } catch (const std::exception&) { // ZEN_WARN("exception caught in connection loop: {}", Ex.what()); } delete Connection; }))
328   Иначе
303 Условие продолжения — (m_KeepRunning.test())
```

<a id="sym-995767"></a>

## WinsockTransportPlugin::Initialize::__anon79b0eef20102::__anon79b0eef20202

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 315 · function

```
WinsockTransportPlugin::Initialize::__anon79b0eef20102::__anon79b0eef20202
```

Лямбда AST · строки 315–326

```
315 Захват лямбды — [Connection]
316 Защищённый блок — try
318   Вызывает Connection->HandleConnection()
320   Обработчик исключения — catch (const std::exception&)
325 Операция — delete Connection
```

<a id="sym-995768"></a>

## WinsockTransportPlugin::Shutdown

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 338 · function

```
void WinsockTransportPlugin::Shutdown()
```

AST · строки 338–351

```
342 Вызывает m_KeepRunning.clear()
344 Вызывает closesocket(m_ListenSocket)
345 Записывает в m_ListenSocket значение 0
347 Если (m_AcceptThread.joinable())
349   Вызывает m_AcceptThread.join()
```

<a id="sym-995769"></a>

## WinsockTransportPlugin::GetDebugName

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 354 · function

```
const char * WinsockTransportPlugin::GetDebugName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 354–357

```
356 Возвращает nullptr
```

<a id="sym-995770"></a>

## WinsockTransportPlugin::IsAvailable

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 360 · function

```
bool WinsockTransportPlugin::IsAvailable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 360–363

```
362 Возвращает true
```

<a id="sym-995771"></a>

## GetTransportPluginVersion

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 368 · function

```
void GetTransportPluginVersion(uint32_t * OutApiVersion,uint32_t * OutPluginVersion)
```

AST · строки 368–379

```
370 Если (OutApiVersion != nullptr)
372   Записывает в *OutApiVersion значение kTransportApiVersion
375 Если (OutPluginVersion != nullptr)
377   Записывает в *OutPluginVersion значение 1
```

<a id="sym-995772"></a>

## CreateTransportPlugin

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 382 · function

```
TransportPlugin * CreateTransportPlugin(TransportLogger * Logger)
```

AST · строки 382–385

```
384 Возвращает new WinsockTransportPlugin
```

<a id="sym-995773"></a>

## DllMain

Source/Developer/ZenPluggableTransport/winsock/winsock.cpp, строка 388 · function

```
BOOL WINAPI DllMain(HINSTANCE hinstDLL,DWORD fdwReason,LPVOID lpvReserved)
```

AST · строки 388–413

```
393 Выбор ветви — switch (fdwReason)
395   Ветка DLL_PROCESS_ATTACH
396     Выходит из ближайшего цикла или switch — break;
398   Ветка DLL_THREAD_ATTACH
399     Выходит из ближайшего цикла или switch — break;
401   Ветка DLL_THREAD_DETACH
402     Выходит из ближайшего цикла или switch — break;
404   Ветка DLL_PROCESS_DETACH
405     Если (lpvReserved != nullptr)
407       Выходит из ближайшего цикла или switch — break;
409     Выходит из ближайшего цикла или switch — break;
412 Возвращает TRUE
```

<a id="sym-995774"></a>

## zen::AtomicIncrement

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/atomic.h, строка 18 · function

```
uint32_t zen::AtomicIncrement(volatile uint32_t & value)
```

AST · строки 18–25

```
20 Ветка препроцессора — #if ZEN_COMPILER_MSC
21   Возвращает _InterlockedIncrement((long volatile*)&value)
22   Ветка препроцессора — #else
23     Возвращает ((std::atomic<uint32_t>*)(&value))->fetch_add(1, std::memory_order_seq_cst) + 1
```

<a id="sym-995775"></a>

## zen::AtomicDecrement

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/atomic.h, строка 27 · function

```
uint32_t zen::AtomicDecrement(volatile uint32_t & value)
```

AST · строки 27–34

```
29 Ветка препроцессора — #if ZEN_COMPILER_MSC
30   Возвращает _InterlockedDecrement((long volatile*)&value)
31   Ветка препроцессора — #else
32     Возвращает ((std::atomic<uint32_t>*)(&value))->fetch_sub(1, std::memory_order_seq_cst) - 1
```

<a id="sym-995776"></a>

## zen::AtomicIncrement

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/atomic.h, строка 37 · function

```
uint64_t zen::AtomicIncrement(volatile uint64_t & value)
```

AST · строки 37–44

```
39 Ветка препроцессора — #if ZEN_COMPILER_MSC
40   Возвращает _InterlockedIncrement64((__int64 volatile*)&value)
41   Ветка препроцессора — #else
42     Возвращает ((std::atomic<uint64_t>*)(&value))->fetch_add(1, std::memory_order_seq_cst) + 1
```

<a id="sym-995777"></a>

## zen::AtomicDecrement

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/atomic.h, строка 46 · function

```
uint64_t zen::AtomicDecrement(volatile uint64_t & value)
```

AST · строки 46–53

```
48 Ветка препроцессора — #if ZEN_COMPILER_MSC
49   Возвращает _InterlockedDecrement64((__int64 volatile*)&value)
50   Ветка препроцессора — #else
51     Возвращает ((std::atomic<uint64_t>*)(&value))->fetch_sub(1, std::memory_order_seq_cst) - 1
```

<a id="sym-995778"></a>

## zen::AtomicAdd

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/atomic.h, строка 56 · function

```
uint32_t zen::AtomicAdd(volatile uint32_t & value,uint32_t amount)
```

AST · строки 56–63

```
58 Ветка препроцессора — #if ZEN_COMPILER_MSC
59   Возвращает _InterlockedExchangeAdd((long volatile*)&value, amount)
60   Ветка препроцессора — #else
61     Возвращает ((std::atomic<uint32_t>*)(&value))->fetch_add(amount, std::memory_order_seq_cst)
```

<a id="sym-995779"></a>

## zen::AtomicAdd

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/atomic.h, строка 65 · function

```
uint64_t zen::AtomicAdd(volatile uint64_t & value,uint64_t amount)
```

AST · строки 65–72

```
67 Ветка препроцессора — #if ZEN_COMPILER_MSC
68   Возвращает _InterlockedExchangeAdd64((__int64 volatile*)&value, amount)
69   Ветка препроцессора — #else
70     Возвращает ((std::atomic<uint64_t>*)(&value))->fetch_add(amount, std::memory_order_seq_cst)
```

<a id="sym-995780"></a>

## std::invoke

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/concepts.h, строка 33 · prototype

```
std::invoke(std::forward<F> (f),std::forward<A> (a)...)
```

Реализация для этой записи пока не установлена.

<a id="sym-995781"></a>

## zen::RefCounted::RefCounted

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 17 · prototype

```
zen::RefCounted::RefCounted()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995782"></a>

## zen::RefCounted::~RefCounted

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 18 · prototype

```
zen::RefCounted::~RefCounted()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995783"></a>

## zen::RefCounted::AddRef

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 20 · function

```
uint32_t zen::RefCounted::AddRef() const
```

AST · строки 20–20

```
20 Возвращает AtomicIncrement(const_cast<RefCounted*>(this)->m_RefCount)
```

<a id="sym-995784"></a>

## zen::RefCounted::Release

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 21 · function

```
uint32_t zen::RefCounted::Release() const
```

AST · строки 21–29

```
23 Объявляет — const uint32_t RefCount = AtomicDecrement(const_cast<RefCounted*>(this)->m_RefCount);
24 Если (RefCount == 0)
26   Операция — delete this
28 Возвращает RefCount
```

<a id="sym-995785"></a>

## zen::RefCounted::RefCounted

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 33 · prototype

```
zen::RefCounted::RefCounted(const RefCounted &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995786"></a>

## zen::RefCounted::RefCounted

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 34 · prototype

```
zen::RefCounted::RefCounted(RefCounted &&)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-995787"></a>

## zen::RefCounted::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 35 · prototype

```
RefCounted & zen::RefCounted::operator =(const RefCounted &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-995788"></a>

## zen::RefCounted::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 36 · prototype

```
RefCounted & zen::RefCounted::operator =(RefCounted &&)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-995789"></a>

## zen::RefCounted::RefCount

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 39 · function

```
uint32_t zen::RefCounted::RefCount() const
```

AST · строки 39–39

```
39 Возвращает m_RefCount
```

<a id="sym-995790"></a>

## zen::RefPtr::RefPtr

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 53 · prototype

```
zen::RefPtr::RefPtr()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995791"></a>

## zen::RefPtr::RefPtr

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 54 · function

```
zen::RefPtr::RefPtr(const RefPtr & Rhs)
```

AST · строки 54–54

```
54 Инициализирует — : m_Ref(Rhs.m_Ref)
54 Операция — m_Ref && m_Ref->AddRef()
```

<a id="sym-995792"></a>

## zen::RefPtr::RefPtr

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 55 · function

```
zen::RefPtr::RefPtr(T * Ptr)
```

AST · строки 55–55

```
55 Инициализирует — : m_Ref(Ptr)
55 Операция — m_Ref && m_Ref->AddRef()
```

<a id="sym-995793"></a>

## zen::RefPtr::~RefPtr

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 56 · function

```
zen::RefPtr::~RefPtr()
```

AST · строки 56–56

```
56 Операция — m_Ref && m_Ref->Release()
```

<a id="sym-995794"></a>

## zen::RefPtr::IsNull

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 58 · function

```
bool zen::RefPtr::IsNull() const
```

Результат определяет оператор == для левого операнда m_Ref и правого операнда nullptr.

AST · строки 58–58

```
58 Возвращает m_Ref == nullptr
```

<a id="sym-995795"></a>

## zen::RefPtr::operator bool

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 59 · function

```
zen::RefPtr::operator bool() const
```

Результат определяет оператор != для левого операнда m_Ref и правого операнда nullptr.

Границы Ctags · строки 59–59

```
59 Возвращает m_Ref != nullptr
```

<a id="sym-995796"></a>

## zen::RefPtr::operator T*

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 60 · function

```
zen::RefPtr::operator T*() const
```

Границы Ctags · строки 60–60

```
60 Возвращает m_Ref
```

<a id="sym-995797"></a>

## zen::RefPtr::operator ->

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 61 · function

```
T * zen::RefPtr::operator ->() const
```

AST · строки 61–61

```
61 Возвращает m_Ref
```

<a id="sym-995798"></a>

## zen::RefPtr::operator <=>

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 63 · prototype

```
std::strong_ordering zen::RefPtr::operator <=>(const RefPtr & Rhs) const
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-995799"></a>

## zen::RefPtr::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 65 · function

```
RefPtr & zen::RefPtr::operator =(T * Rhs)
```

Границы Ctags · строки 65–71

```
67 Операция — Rhs && Rhs->AddRef()
68 Операция — m_Ref && m_Ref->Release()
69 Записывает в m_Ref значение Rhs
70 Возвращает *this
```

<a id="sym-995800"></a>

## zen::RefPtr::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 72 · function

```
RefPtr & zen::RefPtr::operator =(const RefPtr & Rhs)
```

Границы Ctags · строки 72–81

```
74 Если (&Rhs != this)
76   Операция — Rhs && Rhs->AddRef()
77   Операция — m_Ref && m_Ref->Release()
78   Записывает в m_Ref значение Rhs.m_Ref
80 Возвращает *this
```

<a id="sym-995801"></a>

## zen::RefPtr::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 82 · function

```
RefPtr & zen::RefPtr::operator =(RefPtr && Rhs)
```

Границы Ctags · строки 82–91

```
84 Если (&Rhs != this)
86   Операция — m_Ref && m_Ref->Release()
87   Записывает в m_Ref значение Rhs.m_Ref
88   Записывает в Rhs.m_Ref значение nullptr
90 Возвращает *this
```

<a id="sym-995802"></a>

## zen::RefPtr::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 93 · function

```
RefPtr & zen::RefPtr::operator =(RefPtr<OtherType> && Rhs)
```

Границы Ctags · строки 93–102

```
95 Если ((RefPtr*)&Rhs != this)
97   Операция — m_Ref && m_Ref->Release()
98   Записывает в m_Ref значение Rhs.m_Ref
99   Записывает в Rhs.m_Ref значение nullptr
101 Возвращает *this
```

<a id="sym-995803"></a>

## zen::RefPtr::RefPtr

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 103 · function

```
zen::RefPtr::RefPtr(RefPtr && Rhs)
```

AST · строки 103–103

```
103 Инициализирует — : m_Ref(Rhs.m_Ref)
103 Записывает в Rhs.m_Ref значение nullptr
```

<a id="sym-995804"></a>

## zen::RefPtr::RefPtr

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 105 · function

```
zen::RefPtr::RefPtr(RefPtr<OtherType> && Rhs)
```

AST · строки 105–108

```
105 Инициализирует — : m_Ref(Rhs.m_Ref)
107 Записывает в Rhs.m_Ref значение nullptr
```

<a id="sym-995805"></a>

## zen::Ref::Ref

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 127 · prototype

```
zen::Ref::Ref()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-995806"></a>

## zen::Ref::Ref

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 128 · function

```
zen::Ref::Ref(const Ref & Rhs)
```

AST · строки 128–128

```
128 Инициализирует — : m_Ref(Rhs.m_Ref)
128 Операция — m_Ref && m_Ref->AddRef()
```

<a id="sym-995807"></a>

## zen::Ref::Ref

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 129 · function

```
zen::Ref::Ref(T * Ptr)
```

AST · строки 129–129

```
129 Инициализирует — : m_Ref(Ptr)
129 Операция — m_Ref && m_Ref->AddRef()
```

<a id="sym-995808"></a>

## zen::Ref::~Ref

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 130 · function

```
zen::Ref::~Ref()
```

AST · строки 130–130

```
130 Операция — m_Ref && m_Ref->Release()
```

<a id="sym-995809"></a>

## zen::Ref::Ref

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 134 · function

```
requires DerivedFrom<DerivedType,T> zen::Ref::Ref(const Ref<DerivedType> & Rhs)
```

AST · строки 134–134

```
134 Инициализирует — : Ref(Rhs.m_Ref)
134 Пустое тело функции.
```

<a id="sym-995810"></a>

## zen::Ref::IsNull

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 136 · function

```
bool zen::Ref::IsNull() const
```

Результат определяет оператор == для левого операнда m_Ref и правого операнда nullptr.

AST · строки 136–136

```
136 Возвращает m_Ref == nullptr
```

<a id="sym-995811"></a>

## zen::Ref::operator bool

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 137 · function

```
zen::Ref::operator bool() const
```

Результат определяет оператор != для левого операнда m_Ref и правого операнда nullptr.

Границы Ctags · строки 137–137

```
137 Возвращает m_Ref != nullptr
```

<a id="sym-995812"></a>

## zen::Ref::operator ->

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 138 · function

```
T * zen::Ref::operator ->() const
```

AST · строки 138–138

```
138 Возвращает m_Ref
```

<a id="sym-995813"></a>

## zen::Ref::operator *

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 139 · function

```
T & zen::Ref::operator *() const
```

Границы Ctags · строки 139–139

```
139 Возвращает *m_Ref
```

<a id="sym-995814"></a>

## zen::Ref::Get

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 140 · function

```
T * zen::Ref::Get() const
```

AST · строки 140–140

```
140 Возвращает m_Ref
```

<a id="sym-995815"></a>

## zen::Ref::operator <=>

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 142 · prototype

```
std::strong_ordering zen::Ref::operator <=>(const Ref & Rhs) const
```

Явное объявление · строки 142–142

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-995816"></a>

## zen::Ref::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 144 · function

```
Ref & zen::Ref::operator =(T * Rhs)
```

Границы Ctags · строки 144–150

```
146 Операция — Rhs && Rhs->AddRef()
147 Операция — m_Ref && m_Ref->Release()
148 Записывает в m_Ref значение Rhs
149 Возвращает *this
```

<a id="sym-995817"></a>

## zen::Ref::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 151 · function

```
Ref & zen::Ref::operator =(const Ref & Rhs)
```

Границы Ctags · строки 151–160

```
153 Если (&Rhs != this)
155   Операция — Rhs && Rhs->AddRef()
156   Операция — m_Ref && m_Ref->Release()
157   Записывает в m_Ref значение Rhs.m_Ref
159 Возвращает *this
```

<a id="sym-995818"></a>

## zen::Ref::operator =

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 161 · function

```
Ref & zen::Ref::operator =(Ref && Rhs)
```

Границы Ctags · строки 161–170

```
163 Если (&Rhs != this)
165   Операция — m_Ref && m_Ref->Release()
166   Записывает в m_Ref значение Rhs.m_Ref
167   Записывает в Rhs.m_Ref значение nullptr
169 Возвращает *this
```

<a id="sym-995819"></a>

## zen::Ref::Ref

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/refcount.h, строка 171 · function

```
zen::Ref::Ref(Ref && Rhs)
```

AST · строки 171–171

```
171 Инициализирует — : m_Ref(Rhs.m_Ref)
171 Записывает в Rhs.m_Ref значение nullptr
```

<a id="sym-995820"></a>

## ZenArrayCountHelper

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/zenbase.h, строка 189 · prototype

```
std::enable_if<__is_array (T),char (&)[sizeof (t)/sizeof (t[0])+1]>::type ZenArrayCountHelper(T & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-995821"></a>

## ZenArrayCountHelper

Source/Developer/ZenPluggableTransport/zenbase/include/zenbase/zenbase.h, строка 192 · prototype

```
char (&)[N+1] ZenArrayCountHelper(const T (&)[N])
```

Реализация для этой записи пока не установлена.

<a id="sym-995822"></a>

## UAIGraph::OnCreated

Source/Editor/AIGraph/Classes/AIGraph.h, строка 28 · prototype

```
UE_API void UAIGraph::OnCreated()
```

[Разбор связанной реализации](symbols-0996.md#sym-995949)

<a id="sym-995823"></a>

## UAIGraph::OnLoaded

Source/Editor/AIGraph/Classes/AIGraph.h, строка 29 · prototype

```
UE_API void UAIGraph::OnLoaded()
```

[Разбор связанной реализации](symbols-0996.md#sym-995950)

<a id="sym-995824"></a>

## UAIGraph::Initialize

Source/Editor/AIGraph/Classes/AIGraph.h, строка 30 · prototype

```
UE_API void UAIGraph::Initialize()
```

[Разбор связанной реализации](symbols-0996.md#sym-995951)

<a id="sym-995825"></a>

## UAIGraph::UpdateAsset

Source/Editor/AIGraph/Classes/AIGraph.h, строка 32 · prototype

```
UE_API void UAIGraph::UpdateAsset(int32 UpdateFlags=0)
```

[Разбор связанной реализации](symbols-0996.md#sym-995948)

<a id="sym-995826"></a>

## UAIGraph::UpdateVersion

Source/Editor/AIGraph/Classes/AIGraph.h, строка 33 · prototype

```
UE_API void UAIGraph::UpdateVersion()
```

[Разбор связанной реализации](symbols-0996.md#sym-995952)

<a id="sym-995827"></a>

## UAIGraph::MarkVersion

Source/Editor/AIGraph/Classes/AIGraph.h, строка 34 · prototype

```
UE_API void UAIGraph::MarkVersion()
```

[Разбор связанной реализации](symbols-0996.md#sym-995953)

<a id="sym-995828"></a>

## UAIGraph::OnSubNodeDropped

Source/Editor/AIGraph/Classes/AIGraph.h, строка 36 · prototype

```
UE_API void UAIGraph::OnSubNodeDropped()
```

[Разбор связанной реализации](symbols-0996.md#sym-995969)

<a id="sym-995829"></a>

## UAIGraph::OnNodesPasted

Source/Editor/AIGraph/Classes/AIGraph.h, строка 37 · prototype

```
UE_API void UAIGraph::OnNodesPasted(const FString & ImportStr)
```

[Разбор связанной реализации](symbols-0996.md#sym-995964)

<a id="sym-995830"></a>

## UAIGraph::UpdateUnknownNodeClasses

Source/Editor/AIGraph/Classes/AIGraph.h, строка 39 · prototype

```
UE_API bool UAIGraph::UpdateUnknownNodeClasses()
```

[Разбор связанной реализации](symbols-0996.md#sym-995954)

<a id="sym-995831"></a>

## UAIGraph::UpdateDeprecatedClasses

Source/Editor/AIGraph/Classes/AIGraph.h, строка 42 · prototype

```
UE_API void UAIGraph::UpdateDeprecatedClasses()
```

[Разбор связанной реализации](symbols-0996.md#sym-995956)

<a id="sym-995832"></a>

## UAIGraph::UpdateErrorMessages

Source/Editor/AIGraph/Classes/AIGraph.h, строка 45 · prototype

```
UE_API void UAIGraph::UpdateErrorMessages()
```

[Разбор связанной реализации](symbols-0996.md#sym-995957)

Комментарий исходника

```
Sets error messages and logs errors about nodes.
```

<a id="sym-995833"></a>

## UAIGraph::RemoveOrphanedNodes

Source/Editor/AIGraph/Classes/AIGraph.h, строка 46 · prototype

```
UE_API void UAIGraph::RemoveOrphanedNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995962)

<a id="sym-995834"></a>

## UAIGraph::UpdateClassData

Source/Editor/AIGraph/Classes/AIGraph.h, строка 47 · prototype

```
UE_API void UAIGraph::UpdateClassData()
```

[Разбор связанной реализации](symbols-0996.md#sym-995959)

<a id="sym-995835"></a>

## UAIGraph::IsLocked

Source/Editor/AIGraph/Classes/AIGraph.h, строка 49 · prototype

```
UE_API bool UAIGraph::IsLocked() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995966)

<a id="sym-995836"></a>

## UAIGraph::LockUpdates

Source/Editor/AIGraph/Classes/AIGraph.h, строка 50 · prototype

```
UE_API void UAIGraph::LockUpdates()
```

[Разбор связанной реализации](symbols-0996.md#sym-995967)

<a id="sym-995837"></a>

## UAIGraph::UnlockUpdates

Source/Editor/AIGraph/Classes/AIGraph.h, строка 51 · prototype

```
UE_API void UAIGraph::UnlockUpdates()
```

[Разбор связанной реализации](symbols-0996.md#sym-995968)

<a id="sym-995838"></a>

## UAIGraph::Serialize

Source/Editor/AIGraph/Classes/AIGraph.h, строка 54 · prototype

```
UE_API void UAIGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0996.md#sym-995958)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-995839"></a>

## UAIGraph::CollectAllNodeInstances

Source/Editor/AIGraph/Classes/AIGraph.h, строка 64 · prototype

```
UE_API void UAIGraph::CollectAllNodeInstances(TSet<UObject * > & NodeInstances)
```

[Разбор связанной реализации](symbols-0996.md#sym-995960)

<a id="sym-995840"></a>

## UAIGraph::CanRemoveNestedObject

Source/Editor/AIGraph/Classes/AIGraph.h, строка 65 · prototype

```
UE_API bool UAIGraph::CanRemoveNestedObject(UObject * TestObject) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995961)

<a id="sym-995841"></a>

## UAIGraph::OnNodeInstanceRemoved

Source/Editor/AIGraph/Classes/AIGraph.h, строка 66 · prototype

```
UE_API void UAIGraph::OnNodeInstanceRemoved(UObject * NodeInstance)
```

[Разбор связанной реализации](symbols-0996.md#sym-995963)

<a id="sym-995842"></a>

## UAIGraph::FindGraphNodePin

Source/Editor/AIGraph/Classes/AIGraph.h, строка 68 · prototype

```
UE_API UEdGraphPin * UAIGraph::FindGraphNodePin(UEdGraphNode * Node,EEdGraphPinDirection Dir)
```

[Разбор связанной реализации](symbols-0996.md#sym-995965)

<a id="sym-995843"></a>

## UAIGraphNode::GetAIGraph

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 54 · prototype

```
UE_API class UAIGraph * UAIGraphNode::GetAIGraph()
```

[Разбор связанной реализации](symbols-0997.md#sym-996022)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-995844"></a>

## UAIGraphNode::AutowireNewNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 55 · prototype

```
UE_API void UAIGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0997.md#sym-996021)

<a id="sym-995845"></a>

## UAIGraphNode::PostPlacedNewNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 56 · prototype

```
UE_API void UAIGraphNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0997.md#sym-996009)

<a id="sym-995846"></a>

## UAIGraphNode::PrepareForCopying

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 57 · prototype

```
UE_API void UAIGraphNode::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0997.md#sym-996012)

<a id="sym-995847"></a>

## UAIGraphNode::CanDuplicateNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 58 · prototype

```
UE_API bool UAIGraphNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996010)

<a id="sym-995848"></a>

## UAIGraphNode::CanUserDeleteNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 59 · prototype

```
UE_API bool UAIGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996011)

<a id="sym-995849"></a>

## UAIGraphNode::DestroyNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 60 · prototype

```
UE_API void UAIGraphNode::DestroyNode()
```

[Разбор связанной реализации](symbols-0997.md#sym-996035)

<a id="sym-995850"></a>

## UAIGraphNode::GetTooltipText

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 61 · prototype

```
UE_API FText UAIGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996018)

<a id="sym-995851"></a>

## UAIGraphNode::NodeConnectionListChanged

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 62 · prototype

```
UE_API void UAIGraphNode::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-0997.md#sym-996024)

<a id="sym-995852"></a>

## UAIGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 63 · prototype

```
UE_API bool UAIGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996025)

<a id="sym-995853"></a>

## UAIGraphNode::FindDiffs

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 64 · prototype

```
UE_API void UAIGraphNode::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-0997.md#sym-996027)

<a id="sym-995854"></a>

## UAIGraphNode::GetPropertyNameAndValueForDiff

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 65 · prototype

```
UE_API FString UAIGraphNode::GetPropertyNameAndValueForDiff(const FProperty * Prop,const uint8 * PropertyAddr) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996026)

<a id="sym-995855"></a>

## UAIGraphNode::PostEditImport

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 70 · prototype

```
UE_API void UAIGraphNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0997.md#sym-996013)

<a id="sym-995856"></a>

## UAIGraphNode::PostEditUndo

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 71 · prototype

```
UE_API void UAIGraphNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-0997.md#sym-996014)

<a id="sym-995857"></a>

## UAIGraphNode::GetInputPin

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 76 · prototype

```
UE_API UEdGraphPin * UAIGraphNode::GetInputPin(int32 InputIndex=0) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996019)

Комментарий исходника

```
@return the input pin for this state
```

<a id="sym-995858"></a>

## UAIGraphNode::GetOutputPin

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 78 · prototype

```
UE_API UEdGraphPin * UAIGraphNode::GetOutputPin(int32 InputIndex=0) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996020)

Комментарий исходника

```
@return the output pin for this state
```

<a id="sym-995859"></a>

## UAIGraphNode::GetBoundGraph

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 79 · function

```
UEdGraph * UAIGraphNode::GetBoundGraph() const
```

AST · строки 79–79

```
79 Возвращает NULL
```

<a id="sym-995860"></a>

## UAIGraphNode::GetDescription

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 81 · prototype

```
UE_API FText UAIGraphNode::GetDescription() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996017)

<a id="sym-995861"></a>

## UAIGraphNode::PostCopyNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 82 · prototype

```
UE_API void UAIGraphNode::PostCopyNode()
```

[Разбор связанной реализации](symbols-0997.md#sym-996015)

<a id="sym-995862"></a>

## UAIGraphNode::AddSubNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 84 · prototype

```
UE_API void UAIGraphNode::AddSubNode(UAIGraphNode * SubNode,class UEdGraph * ParentGraph)
```

[Разбор связанной реализации](symbols-0997.md#sym-996028)

<a id="sym-995863"></a>

## UAIGraphNode::RemoveSubNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 85 · prototype

```
UE_API void UAIGraphNode::RemoveSubNode(UAIGraphNode * SubNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996030)

<a id="sym-995864"></a>

## UAIGraphNode::RemoveAllSubNodes

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 86 · prototype

```
UE_API void UAIGraphNode::RemoveAllSubNodes()
```

[Разбор связанной реализации](symbols-0997.md#sym-996031)

<a id="sym-995865"></a>

## UAIGraphNode::OnSubNodeRemoved

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 87 · prototype

```
UE_API void UAIGraphNode::OnSubNodeRemoved(UAIGraphNode * SubNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996032)

<a id="sym-995866"></a>

## UAIGraphNode::OnSubNodeAdded

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 88 · prototype

```
UE_API void UAIGraphNode::OnSubNodeAdded(UAIGraphNode * SubNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996029)

<a id="sym-995867"></a>

## UAIGraphNode::FindSubNodeDropIndex

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 90 · prototype

```
UE_API int32 UAIGraphNode::FindSubNodeDropIndex(UAIGraphNode * SubNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996033)

<a id="sym-995868"></a>

## UAIGraphNode::InsertSubNodeAt

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 91 · prototype

```
UE_API void UAIGraphNode::InsertSubNodeAt(UAIGraphNode * SubNode,int32 DropIndex)
```

[Разбор связанной реализации](symbols-0997.md#sym-996034)

<a id="sym-995869"></a>

## UAIGraphNode::IsSubNode

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 94 · prototype

```
UE_API bool UAIGraphNode::IsSubNode() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996023)

Комментарий исходника

```
check if node is subnode
```

<a id="sym-995870"></a>

## UAIGraphNode::InitializeInstance

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 97 · prototype

```
UE_API void UAIGraphNode::InitializeInstance()
```

[Разбор связанной реализации](symbols-0997.md#sym-996008)

Комментарий исходника

```
initialize instance object
```

<a id="sym-995871"></a>

## UAIGraphNode::RefreshNodeClass

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 100 · prototype

```
UE_API bool UAIGraphNode::RefreshNodeClass()
```

[Разбор связанной реализации](symbols-0997.md#sym-996037)

Комментарий исходника

```
reinitialize node instance
```

<a id="sym-995872"></a>

## UAIGraphNode::UpdateNodeClassData

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 103 · prototype

```
UE_API void UAIGraphNode::UpdateNodeClassData()
```

[Разбор связанной реализации](symbols-0997.md#sym-996038)

Комментарий исходника

```
updates ClassData from node instance
```

<a id="sym-995873"></a>

## UAIGraphNode::UpdateErrorMessage

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 109 · prototype

```
UE_API void UAIGraphNode::UpdateErrorMessage()
```

[Разбор связанной реализации](symbols-0997.md#sym-996039)

Комментарий исходника

```
Checks for any errors in this node and updates ErrorMessage with any resulting message
Called every time the graph is serialized (i.e. loaded, saved, execution index changed, etc)
```

<a id="sym-995874"></a>

## UAIGraphNode::UsesBlueprint

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 112 · prototype

```
UE_API bool UAIGraphNode::UsesBlueprint() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996036)

Комментарий исходника

```
Check if node instance uses blueprint for its implementation
```

<a id="sym-995875"></a>

## UAIGraphNode::HasErrors

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 115 · prototype

```
UE_API bool UAIGraphNode::HasErrors() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996041)

Комментарий исходника

```
check if node has any errors, used for assigning colors on graph
```

<a id="sym-995876"></a>

## UAIGraphNode::UpdateNodeClassDataFrom

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 117 · prototype

```
UE_API void UAIGraphNode::UpdateNodeClassDataFrom(UClass * InstanceClass,FGraphNodeClassData & UpdatedData)
```

[Разбор связанной реализации](symbols-0997.md#sym-996040)

<a id="sym-995877"></a>

## UAIGraphNode::ResetNodeOwner

Source/Editor/AIGraph/Classes/AIGraphNode.h, строка 121 · prototype

```
UE_API void UAIGraphNode::ResetNodeOwner()
```

[Разбор связанной реализации](symbols-0997.md#sym-996016)

<a id="sym-995878"></a>

## FAISchemaAction_AddComment::FAISchemaAction_AddComment

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 22 · function

```
FAISchemaAction_AddComment::FAISchemaAction_AddComment()
```

AST · строки 22–22

```
22 Инициализирует — : FEdGraphSchemaAction()
22 Пустое тело функции.
```

<a id="sym-995879"></a>

## FAISchemaAction_AddComment::FAISchemaAction_AddComment

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 23 · function

```
FAISchemaAction_AddComment::FAISchemaAction_AddComment(FText InDescription,FText InToolTip)
```

AST · строки 23–26

```
24 Инициализирует — : FEdGraphSchemaAction(FText(), MoveTemp(InDescription), MoveTemp(InToolTip), 0)
25 Пустое тело функции.
```

<a id="sym-995880"></a>

## FAISchemaAction_AddComment::PerformAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 29 · prototype

```
UE_API UEdGraphNode * FAISchemaAction_AddComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996042)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-995881"></a>

## FAISchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 37 · prototype

```
FAISchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-995882"></a>

## FAISchemaAction_NewNode::FAISchemaAction_NewNode

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 43 · function

```
FAISchemaAction_NewNode::FAISchemaAction_NewNode()
```

AST · строки 43–46

```
44 Инициализирует — : FEdGraphSchemaAction() , NodeTemplate(nullptr)
46 Пустое тело функции.
```

<a id="sym-995883"></a>

## FAISchemaAction_NewNode::FAISchemaAction_NewNode

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 48 · function

```
FAISchemaAction_NewNode::FAISchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 48–51

```
49 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NodeTemplate(nullptr)
51 Пустое тело функции.
```

<a id="sym-995884"></a>

## FAISchemaAction_NewNode::PerformAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 54 · prototype

```
UE_API UEdGraphNode * FAISchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996043)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-995885"></a>

## FAISchemaAction_NewNode::PerformAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 55 · prototype

```
UE_API UEdGraphNode * FAISchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996044)

<a id="sym-995886"></a>

## FAISchemaAction_NewNode::AddReferencedObjects

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 56 · prototype

```
UE_API void FAISchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0997.md#sym-996045)

<a id="sym-995887"></a>

## FAISchemaAction_NewSubNode::GENERATED_USTRUCT_BODY

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 64 · prototype

```
FAISchemaAction_NewSubNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-995888"></a>

## FAISchemaAction_NewSubNode::FAISchemaAction_NewSubNode

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 74 · function

```
FAISchemaAction_NewSubNode::FAISchemaAction_NewSubNode()
```

AST · строки 74–78

```
75 Инициализирует — : FEdGraphSchemaAction() , NodeTemplate(nullptr) , ParentNode(nullptr)
78 Пустое тело функции.
```

<a id="sym-995889"></a>

## FAISchemaAction_NewSubNode::FAISchemaAction_NewSubNode

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 80 · function

```
FAISchemaAction_NewSubNode::FAISchemaAction_NewSubNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 80–84

```
81 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NodeTemplate(nullptr) , ParentNode(nullptr)
84 Пустое тело функции.
```

<a id="sym-995890"></a>

## FAISchemaAction_NewSubNode::PerformAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 87 · prototype

```
UE_API UEdGraphNode * FAISchemaAction_NewSubNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996046)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-995891"></a>

## FAISchemaAction_NewSubNode::PerformAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 88 · prototype

```
UE_API UEdGraphNode * FAISchemaAction_NewSubNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996047)

<a id="sym-995892"></a>

## FAISchemaAction_NewSubNode::AddReferencedObjects

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 89 · prototype

```
UE_API void FAISchemaAction_NewSubNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0997.md#sym-996048)

<a id="sym-995893"></a>

## UAIGraphSchema::GetContextMenuActions

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 99 · prototype

```
UE_API void UAIGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996054)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-995894"></a>

## UAIGraphSchema::GetPinTypeColor

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 100 · prototype

```
UE_API FLinearColor UAIGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996058)

<a id="sym-995895"></a>

## UAIGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 101 · prototype

```
UE_API bool UAIGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996059)

<a id="sym-995896"></a>

## UAIGraphSchema::CreateConnectionDrawingPolicy

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 102 · prototype

```
UE_API class FConnectionDrawingPolicy * UAIGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996060)

<a id="sym-995897"></a>

## UAIGraphSchema::BreakNodeLinks

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 103 · prototype

```
UE_API void UAIGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996055)

<a id="sym-995898"></a>

## UAIGraphSchema::BreakPinLinks

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 104 · prototype

```
UE_API void UAIGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996056)

<a id="sym-995899"></a>

## UAIGraphSchema::BreakSinglePinLink

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 105 · prototype

```
UE_API void UAIGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996057)

<a id="sym-995900"></a>

## UAIGraphSchema::GetCreateCommentAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 106 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> UAIGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996061)

<a id="sym-995901"></a>

## UAIGraphSchema::GetNodeSelectionCount

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 107 · prototype

```
UE_API int32 UAIGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996062)

<a id="sym-995902"></a>

## UAIGraphSchema::GetGraphNodeContextActions

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 110 · prototype

```
UE_API void UAIGraphSchema::GetGraphNodeContextActions(FGraphContextMenuBuilder & ContextMenuBuilder,int32 SubNodeFlags) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996053)

<a id="sym-995903"></a>

## UAIGraphSchema::GetSubNodeClasses

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 111 · prototype

```
UE_API void UAIGraphSchema::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996052)

<a id="sym-995904"></a>

## UAIGraphSchema::AddNewNodeAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 115 · prototype

```
UE_API TSharedPtr<FAISchemaAction_NewNode> UAIGraphSchema::AddNewNodeAction(FGraphActionListBuilderBase & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip)
```

[Разбор связанной реализации](symbols-0997.md#sym-996050)

<a id="sym-995905"></a>

## UAIGraphSchema::AddNewSubNodeAction

Source/Editor/AIGraph/Classes/AIGraphSchema.h, строка 116 · prototype

```
UE_API TSharedPtr<FAISchemaAction_NewSubNode> UAIGraphSchema::AddNewSubNodeAction(FGraphActionListBuilderBase & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip)
```

[Разбор связанной реализации](symbols-0997.md#sym-996051)

<a id="sym-995906"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FGraphNodeClassData::FGraphNodeClassData()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-995907"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 18 · prototype

```
UE_API FGraphNodeClassData::FGraphNodeClassData(UClass * InClass,const FString & InDeprecatedMessage)
```

[Разбор связанной реализации](symbols-0997.md#sym-996063)

<a id="sym-995908"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 19 · prototype

```
UE_API FGraphNodeClassData::FGraphNodeClassData(const FTopLevelAssetPath & InGeneratedClassPath,UClass * InClass)
```

[Разбор связанной реализации](symbols-0997.md#sym-996064)

<a id="sym-995909"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 20 · prototype

```
UE_API FGraphNodeClassData::FGraphNodeClassData(const FString & InAssetName,const FString & InGeneratedClassPackage,const FString & InClassName,UClass * InClass)
```

[Разбор связанной реализации](symbols-0997.md#sym-996065)

<a id="sym-995910"></a>

## FGraphNodeClassData::ToString

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 22 · prototype

```
UE_API FString FGraphNodeClassData::ToString() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996066)

<a id="sym-995911"></a>

## FGraphNodeClassData::GetClassName

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 23 · prototype

```
UE_API FString FGraphNodeClassData::GetClassName() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996067)

<a id="sym-995912"></a>

## FGraphNodeClassData::GetCategory

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 24 · prototype

```
UE_API FText FGraphNodeClassData::GetCategory() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996070)

<a id="sym-995913"></a>

## FGraphNodeClassData::GetDisplayName

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 25 · prototype

```
UE_API FString FGraphNodeClassData::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996068)

<a id="sym-995914"></a>

## FGraphNodeClassData::GetTooltip

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 26 · prototype

```
UE_API FText FGraphNodeClassData::GetTooltip() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996069)

<a id="sym-995915"></a>

## FGraphNodeClassData::GetClass

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 27 · prototype

```
UE_API UClass * FGraphNodeClassData::GetClass(bool bSilent=false)
```

[Разбор связанной реализации](symbols-0997.md#sym-996072)

<a id="sym-995916"></a>

## FGraphNodeClassData::IsAbstract

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 28 · prototype

```
UE_API bool FGraphNodeClassData::IsAbstract() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996071)

<a id="sym-995917"></a>

## FGraphNodeClassData::IsBlueprint

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 30 · function

```
bool FGraphNodeClassData::IsBlueprint() const
```

AST · строки 30–30

```
30 Возвращает AssetName.Len() > 0
```

<a id="sym-995918"></a>

## FGraphNodeClassData::IsDeprecated

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 31 · function

```
bool FGraphNodeClassData::IsDeprecated() const
```

AST · строки 31–31

```
31 Возвращает DeprecatedMessage.Len() > 0
```

<a id="sym-995919"></a>

## FGraphNodeClassData::GetDeprecatedMessage

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 32 · function

```
FString FGraphNodeClassData::GetDeprecatedMessage() const
```

AST · строки 32–32

```
32 Возвращает DeprecatedMessage
```

<a id="sym-995920"></a>

## FGraphNodeClassData::GetPackageName

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 33 · function

```
FString FGraphNodeClassData::GetPackageName() const
```

AST · строки 33–33

```
33 Возвращает GeneratedClassPackage
```

<a id="sym-995921"></a>

## FGraphNodeClassNode::AddUniqueSubNode

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 73 · prototype

```
UE_API void FGraphNodeClassNode::AddUniqueSubNode(TSharedPtr<FGraphNodeClassNode> SubNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996075)

<a id="sym-995922"></a>

## FGraphNodeClassHelper::DECLARE_MULTICAST_DELEGATE

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 78 · prototype

```
FGraphNodeClassHelper::DECLARE_MULTICAST_DELEGATE(FOnPackageListUpdated)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageListUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-995923"></a>

## FGraphNodeClassHelper::FGraphNodeClassHelper

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 80 · prototype

```
UE_API FGraphNodeClassHelper::FGraphNodeClassHelper(UClass * InRootClass)
```

[Разбор связанной реализации](symbols-0997.md#sym-996073)

<a id="sym-995924"></a>

## FGraphNodeClassHelper::~FGraphNodeClassHelper

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 81 · prototype

```
UE_API FGraphNodeClassHelper::~FGraphNodeClassHelper()
```

[Разбор связанной реализации](symbols-0997.md#sym-996074)

<a id="sym-995925"></a>

## FGraphNodeClassHelper::GatherClasses

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 83 · prototype

```
UE_API void FGraphNodeClassHelper::GatherClasses(const UClass * BaseClass,TArray<FGraphNodeClassData> & AvailableClasses)
```

[Разбор связанной реализации](symbols-0997.md#sym-996076)

<a id="sym-995926"></a>

## FGraphNodeClassHelper::GetDeprecationMessage

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 84 · prototype

```
UE_API FString FGraphNodeClassHelper::GetDeprecationMessage(const UClass * Class)
```

[Разбор связанной реализации](symbols-0997.md#sym-996077)

<a id="sym-995927"></a>

## FGraphNodeClassHelper::OnAssetAdded

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 86 · prototype

```
UE_API void FGraphNodeClassHelper::OnAssetAdded(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0997.md#sym-996083)

<a id="sym-995928"></a>

## FGraphNodeClassHelper::OnAssetRemoved

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 87 · prototype

```
UE_API void FGraphNodeClassHelper::OnAssetRemoved(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0997.md#sym-996084)

<a id="sym-995929"></a>

## FGraphNodeClassHelper::InvalidateCache

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 88 · prototype

```
UE_API void FGraphNodeClassHelper::InvalidateCache()
```

[Разбор связанной реализации](symbols-0997.md#sym-996085)

<a id="sym-995930"></a>

## FGraphNodeClassHelper::OnReloadComplete

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 89 · prototype

```
UE_API void FGraphNodeClassHelper::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-0997.md#sym-996086)

<a id="sym-995931"></a>

## FGraphNodeClassHelper::AddUnknownClass

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 91 · prototype

```
UE_API void FGraphNodeClassHelper::AddUnknownClass(const FGraphNodeClassData & ClassData)
```

[Разбор связанной реализации](symbols-0997.md#sym-996079)

<a id="sym-995932"></a>

## FGraphNodeClassHelper::IsClassKnown

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 92 · prototype

```
UE_API bool FGraphNodeClassHelper::IsClassKnown(const FGraphNodeClassData & ClassData)
```

[Разбор связанной реализации](symbols-0997.md#sym-996078)

<a id="sym-995933"></a>

## FGraphNodeClassHelper::GetObservedBlueprintClassCount

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 95 · prototype

```
UE_API int32 FGraphNodeClassHelper::GetObservedBlueprintClassCount(UClass * BaseNativeClass)
```

[Разбор связанной реализации](symbols-0997.md#sym-996092)

<a id="sym-995934"></a>

## FGraphNodeClassHelper::AddObservedBlueprintClasses

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 96 · prototype

```
UE_API void FGraphNodeClassHelper::AddObservedBlueprintClasses(UClass * BaseNativeClass)
```

[Разбор связанной реализации](symbols-0997.md#sym-996093)

<a id="sym-995935"></a>

## FGraphNodeClassHelper::UpdateAvailableBlueprintClasses

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 97 · prototype

```
UE_API void FGraphNodeClassHelper::UpdateAvailableBlueprintClasses()
```

[Разбор связанной реализации](symbols-0997.md#sym-996094)

<a id="sym-995936"></a>

## FGraphNodeClassHelper::AddForcedHiddenClass

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 100 · prototype

```
UE_API void FGraphNodeClassHelper::AddForcedHiddenClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0997.md#sym-996095)

Комментарий исходника

```
Adds a single class to the list of hidden classes
```

<a id="sym-995937"></a>

## FGraphNodeClassHelper::SetForcedHiddenClasses

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 103 · prototype

```
UE_API void FGraphNodeClassHelper::SetForcedHiddenClasses(const TSet<UClass * > & Classes)
```

[Разбор связанной реализации](symbols-0997.md#sym-996096)

Комментарий исходника

```
Overrides all previously set hidden classes
```

<a id="sym-995938"></a>

## FGraphNodeClassHelper::SetGatherBlueprints

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 105 · prototype

```
UE_API void FGraphNodeClassHelper::SetGatherBlueprints(bool bGather)
```

[Разбор связанной реализации](symbols-0997.md#sym-996097)

<a id="sym-995939"></a>

## FGraphNodeClassHelper::CreateClassDataNode

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 116 · prototype

```
UE_API TSharedPtr<FGraphNodeClassNode> FGraphNodeClassHelper::CreateClassDataNode(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0997.md#sym-996087)

<a id="sym-995940"></a>

## FGraphNodeClassHelper::FindBaseClassNode

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 117 · prototype

```
UE_API TSharedPtr<FGraphNodeClassNode> FGraphNodeClassHelper::FindBaseClassNode(TSharedPtr<FGraphNodeClassNode> Node,const FString & ClassName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996088)

<a id="sym-995941"></a>

## FGraphNodeClassHelper::FindAllSubClasses

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 118 · prototype

```
UE_API void FGraphNodeClassHelper::FindAllSubClasses(TSharedPtr<FGraphNodeClassNode> Node,TArray<FGraphNodeClassData> & AvailableClasses)
```

[Разбор связанной реализации](symbols-0997.md#sym-996089)

<a id="sym-995942"></a>

## FGraphNodeClassHelper::BuildClassGraph

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 120 · prototype

```
UE_API void FGraphNodeClassHelper::BuildClassGraph()
```

[Разбор связанной реализации](symbols-0997.md#sym-996090)

<a id="sym-995943"></a>

## FGraphNodeClassHelper::AddClassGraphChildren

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 121 · prototype

```
UE_API void FGraphNodeClassHelper::AddClassGraphChildren(TSharedPtr<FGraphNodeClassNode> Node,TArray<TSharedPtr<FGraphNodeClassNode>> & NodeList)
```

[Разбор связанной реализации](symbols-0997.md#sym-996091)

<a id="sym-995944"></a>

## FGraphNodeClassHelper::IsHidingClass

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 123 · prototype

```
UE_API bool FGraphNodeClassHelper::IsHidingClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0997.md#sym-996081)

<a id="sym-995945"></a>

## FGraphNodeClassHelper::IsHidingParentClass

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 124 · prototype

```
UE_API bool FGraphNodeClassHelper::IsHidingParentClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0997.md#sym-996080)

<a id="sym-995946"></a>

## FGraphNodeClassHelper::IsPackageSaved

Source/Editor/AIGraph/Classes/AIGraphTypes.h, строка 125 · prototype

```
UE_API bool FGraphNodeClassHelper::IsPackageSaved(FName PackageName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996082)

<a id="sym-995947"></a>

## UAIGraph::UAIGraph

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 25 · function

```
UAIGraph::UAIGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в bLockUpdates значение false
```

<a id="sym-995948"></a>

## UAIGraph::UpdateAsset

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 30 · function

```
void UAIGraph::UpdateAsset(int32 UpdateFlags)
```

AST · строки 30–33

```
31 Пустое тело функции.
```

<a id="sym-995949"></a>

## UAIGraph::OnCreated

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 35 · function

```
void UAIGraph::OnCreated()
```

Передаёт управление MarkVersion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает MarkVersion()
```

<a id="sym-995950"></a>

## UAIGraph::OnLoaded

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 40 · function

```
void UAIGraph::OnLoaded()
```

AST · строки 40–44

```
42 Вызывает UpdateErrorMessages()
43 Вызывает UpdateUnknownNodeClasses()
```

<a id="sym-995951"></a>

## UAIGraph::Initialize

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 46 · function

```
void UAIGraph::Initialize()
```

Передаёт управление UpdateVersion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает UpdateVersion()
```

<a id="sym-995952"></a>

## UAIGraph::UpdateVersion

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 51 · function

```
void UAIGraph::UpdateVersion()
```

AST · строки 51–60

```
53 Если (GraphVersion == 1)
55   Завершает вызов без значения
58 Вызывает MarkVersion()
59 Вызывает Modify()
```

<a id="sym-995953"></a>

## UAIGraph::MarkVersion

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 62 · function

```
void UAIGraph::MarkVersion()
```

Выполняет присваивание GraphVersion из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в GraphVersion значение 1
```

<a id="sym-995954"></a>

## UAIGraph::UpdateUnknownNodeClasses

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 67 · function

```
bool UAIGraph::UpdateUnknownNodeClasses()
```

AST · строки 67–90

```
69 Объявляет — bool bUpdated = false;
70 Цикл — for (int32 NodeIdx = 0; NodeIdx < Nodes.Num(); NodeIdx++)
72   Объявляет — UAIGraphNode* MyNode = Cast<UAIGraphNode>(Nodes[NodeIdx]);
73   Если (MyNode)
75     Объявляет — const bool bUpdatedNode = MyNode->RefreshNodeClass();
76     Записывает в bUpdated значение bUpdated || bUpdatedNode
78     Цикл — for (int32 SubNodeIdx = 0; SubNodeIdx < MyNode->SubNodes.Num(); SubNodeIdx++)
80       Если (MyNode->SubNodes[SubNodeIdx])
82         Объявляет — const bool bUpdatedSubNode = MyNode->SubNodes[SubNodeIdx]->RefreshNodeClass();
83         Записывает в bUpdated значение bUpdated || bUpdatedSubNode
89 Возвращает bUpdated
```

<a id="sym-995955"></a>

## UpdateAIGraphNodeErrorMessage

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 92 · function

```
void UpdateAIGraphNodeErrorMessage(UAIGraphNode & Node)
```

AST · строки 92–126

```
95 Если (Node.NodeInstance)
97   Записывает в Node.ErrorMessage значение FGraphNodeClassHelper::GetDeprecationMessage(Node.NodeInstance->GetClass())
100   Если (Node.ErrorMessage.IsEmpty())
102     Вызывает Node.UpdateErrorMessage()
105     Завершает вызов без значения
108 Иначе
111   Объявляет — FString StoredClassName = Node.ClassData.GetClassName();
112   Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
114   Если (!StoredClassName.IsEmpty())
117     Объявляет — static const FString IsMissingClassMessage(" class missing. Referenced by ");
118     Записывает в Node.ErrorMessage значение StoredClassName + IsMissingClassMessage + Node.GetFullName()
122 Если (Node.HasErrors())
124   Вызывает UE_LOGF(LogAIGraph, Error, "%ls", *Node.ErrorMessage)
```

<a id="sym-995956"></a>

## UAIGraph::UpdateDeprecatedClasses

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 129 · function

```
void UAIGraph::UpdateDeprecatedClasses()
```

Передаёт управление UpdateErrorMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает UpdateErrorMessages()
```

<a id="sym-995957"></a>

## UAIGraph::UpdateErrorMessages

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 134 · function

```
void UAIGraph::UpdateErrorMessages()
```

AST · строки 134–152

```
136 Цикл — for (int32 Idx = 0, IdxNum = Nodes.Num(); Idx < IdxNum; ++Idx)
138   Объявляет — UAIGraphNode* Node = Cast<UAIGraphNode>(Nodes[Idx]);
139   Если (Node != nullptr)
141     Вызывает UpdateAIGraphNodeErrorMessage(*Node)
143     Цикл — for (int32 SubIdx = 0, SubIdxNum = Node->SubNodes.Num(); SubIdx < SubIdxNum; ++SubIdx)
145       Если (Node->SubNodes[SubIdx] != nullptr)
147         Вызывает UpdateAIGraphNodeErrorMessage(*Node->SubNodes[SubIdx])
```

<a id="sym-995958"></a>

## UAIGraph::Serialize

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 154 · function

```
void UAIGraph::Serialize(FArchive & Ar)
```

AST · строки 154–166

```
157 Вызывает Super::Serialize(Ar)
161 Если ((Ar.IsSaving() && Ar.IsPersistent()) || Ar.IsCooking())
164   Вызывает UpdateErrorMessages()
```

<a id="sym-995959"></a>

## UAIGraph::UpdateClassData

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 168 · function

```
void UAIGraph::UpdateClassData()
```

AST · строки 168–186

```
170 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
172   Объявляет — UAIGraphNode* Node = Cast<UAIGraphNode>(Nodes[Idx]);
173   Если (Node)
175     Вызывает Node->UpdateNodeClassData()
177     Цикл — for (int32 SubIdx = 0; SubIdx < Node->SubNodes.Num(); SubIdx++)
179       Если (UAIGraphNode* SubNode = Node->SubNodes[SubIdx])
181         Вызывает SubNode->UpdateNodeClassData()
```

<a id="sym-995960"></a>

## UAIGraph::CollectAllNodeInstances

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 188 · function

```
void UAIGraph::CollectAllNodeInstances(TSet<UObject * > & NodeInstances)
```

AST · строки 188–206

```
190 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
192   Объявляет — UAIGraphNode* MyNode = Cast<UAIGraphNode>(Nodes[Idx]);
193   Если (MyNode)
195     Вызывает NodeInstances.Add(MyNode->NodeInstance)
197     Цикл — for (int32 SubIdx = 0; SubIdx < MyNode->SubNodes.Num(); SubIdx++)
199       Если (MyNode->SubNodes[SubIdx])
201         Вызывает NodeInstances.Add(MyNode->SubNodes[SubIdx]->NodeInstance)
```

<a id="sym-995961"></a>

## UAIGraph::CanRemoveNestedObject

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 208 · function

```
bool UAIGraph::CanRemoveNestedObject(UObject * TestObject) const
```

AST · строки 208–213

```
210 Возвращает !TestObject->IsA(UEdGraphNode::StaticClass()) && !TestObject->IsA(UEdGraph::StaticClass()) && !TestObject->IsA(UEdGraphSchema::StaticClass())
```

<a id="sym-995962"></a>

## UAIGraph::RemoveOrphanedNodes

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 215 · function

```
void UAIGraph::RemoveOrphanedNodes()
```

AST · строки 215–236

```
217 Объявляет — TSet<UObject*> NodeInstances;
218 Вызывает CollectAllNodeInstances(NodeInstances)
220 Вызывает NodeInstances.Remove(nullptr)
223 Объявляет — TArray<UObject*> AllInners;
224 Вызывает GetObjectsWithOuter(GetOuter(), AllInners, EGetObjectsFlags::None)
225 Цикл — for (auto InnerIt = AllInners.CreateConstIterator(); InnerIt; ++InnerIt)
227   Объявляет — UObject* TestObject = *InnerIt;
228   Если (!NodeInstances.Contains(TestObject) && CanRemoveNestedObject(TestObject))
230     Вызывает OnNodeInstanceRemoved(TestObject)
232     Вызывает TestObject->SetFlags(RF_Transient)
233     Вызывает TestObject->Rename(NULL, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-995963"></a>

## UAIGraph::OnNodeInstanceRemoved

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 238 · function

```
void UAIGraph::OnNodeInstanceRemoved(UObject * NodeInstance)
```

AST · строки 238–241

```
239 Пустое тело функции.
```

<a id="sym-995964"></a>

## UAIGraph::OnNodesPasted

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 243 · function

```
void UAIGraph::OnNodesPasted(const FString & ImportStr)
```

AST · строки 243–246

```
244 Пустое тело функции.
```

<a id="sym-995965"></a>

## UAIGraph::FindGraphNodePin

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 248 · function

```
UEdGraphPin * UAIGraph::FindGraphNodePin(UEdGraphNode * Node,EEdGraphPinDirection Dir)
```

AST · строки 248–261

```
250 Объявляет — UEdGraphPin* Pin = nullptr;
251 Цикл — for (int32 Idx = 0; Idx < Node->Pins.Num(); Idx++)
253   Если (Node->Pins[Idx]->Direction == Dir)
255     Записывает в Pin значение Node->Pins[Idx]
256     Выходит из ближайшего цикла или switch — break;
260 Возвращает Pin
```

<a id="sym-995966"></a>

## UAIGraph::IsLocked

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 263 · function

```
bool UAIGraph::IsLocked() const
```

AST · строки 263–266

```
265 Возвращает bLockUpdates
```

<a id="sym-995967"></a>

## UAIGraph::LockUpdates

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 268 · function

```
void UAIGraph::LockUpdates()
```

Выполняет присваивание bLockUpdates из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–271

```
270 Записывает в bLockUpdates значение true
```

<a id="sym-995968"></a>

## UAIGraph::UnlockUpdates

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 273 · function

```
void UAIGraph::UnlockUpdates()
```

AST · строки 273–277

```
275 Записывает в bLockUpdates значение false
276 Вызывает UpdateAsset()
```

<a id="sym-995969"></a>

## UAIGraph::OnSubNodeDropped

Source/Editor/AIGraph/Private/AIGraph.cpp, строка 279 · function

```
void UAIGraph::OnSubNodeDropped()
```

Передаёт управление NotifyGraphChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает NotifyGraphChanged()
```

<a id="sym-995970"></a>

## FAIGraphConnectionDrawingPolicy::FAIGraphConnectionDrawingPolicy

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 23 · function

```
FAIGraphConnectionDrawingPolicy::FAIGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 23–27

```
24 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
26 Пустое тело функции.
```

<a id="sym-995971"></a>

## FAIGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 29 · function

```
void FAIGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 29–40

```
31 Записывает в Params.AssociatedPin1 значение OutputPin
32 Записывает в Params.AssociatedPin2 значение InputPin
33 Записывает в Params.WireThickness значение 1.5f
35 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
36 Если (bDeemphasizeUnhoveredPins)
38   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin, /*inout*/ Params.WireThickness, /*inout*/ Params.WireColor)
```

<a id="sym-995972"></a>

## FAIGraphConnectionDrawingPolicy::Draw

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 42 · function

```
void FAIGraphConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 42–55

```
45 Вызывает NodeWidgetMap.Empty()
46 Цикл — for (int32 NodeIndex = 0; NodeIndex < ArrangedNodes.Num(); ++NodeIndex)
48   Объявляет — FArrangedWidget& CurWidget = ArrangedNodes[NodeIndex];
49   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(CurWidget.Widget);
50   Вызывает NodeWidgetMap.Add(ChildNode->GetNodeObj(), NodeIndex)
54 Вызывает FConnectionDrawingPolicy::Draw(InPinGeometries, ArrangedNodes)
```

<a id="sym-995973"></a>

## FAIGraphConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 57 · function

```
void FAIGraphConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

AST · строки 57–70

```
59 Объявляет — FConnectionParams Params;
60 Вызывает DetermineWiringStyle(Pin, nullptr, /*inout*/ Params)
62 Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
64   Вызывает DrawSplineWithArrow(FGeometryHelper::FindClosestPointOnGeom(PinGeometry, EndPoint), EndPoint, Params)
66 Иначе
68   Вызывает DrawSplineWithArrow(FGeometryHelper::FindClosestPointOnGeom(PinGeometry, StartPoint), StartPoint, Params)
```

<a id="sym-995974"></a>

## FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 72 · function

```
void FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

AST · строки 72–79

```
75 Объявляет — const FVector2f& P0 = Params.bUserFlag1 ? EndAnchorPoint : StartAnchorPoint;
76 Объявляет — const FVector2f& P1 = Params.bUserFlag1 ? StartAnchorPoint : EndAnchorPoint;
78 Вызывает Internal_DrawLineWithArrow(P0, P1, Params)
```

<a id="sym-995975"></a>

## FAIGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 81 · function

```
void FAIGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow(const UE::Slate::FDeprecateVector2DParameter & StartAnchorPoint,const UE::Slate::FDeprecateVector2DParameter & EndAnchorPoint,const FConnectionParams & Params)
```

AST · строки 81–116

```
84 Объявляет — const float LineSeparationAmount = 4.5f;
86 Объявляет — const FVector2f StartAnchorPointTemp(StartAnchorPoint);
87 Объявляет — const FVector2f EndAnchorPointTemp(static_cast<float>(EndAnchorPoint.X), static_cast<float>(EndAnchorPoint.Y));
88 Объявляет — const FVector2f DeltaPos = EndAnchorPointTemp - StartAnchorPointTemp;
89 Объявляет — const FVector2f UnitDelta = DeltaPos.GetSafeNormal();
90 Объявляет — const FVector2f Normal = FVector2f(DeltaPos.Y, -DeltaPos.X).GetSafeNormal();
93 Объявляет — const FVector2f DirectionBias = Normal * LineSeparationAmount;
94 Объявляет — const FVector2f LengthBias = ArrowRadius.X * UnitDelta;
95 Объявляет — const FVector2f StartPoint = StartAnchorPointTemp + DirectionBias + LengthBias;
96 Объявляет — const FVector2f EndPoint = EndAnchorPointTemp + DirectionBias - LengthBias;
99 Вызывает DrawConnection(WireLayerID, StartPoint, EndPoint, Params)
102 Объявляет — const FVector2f ArrowDrawPos = EndPoint - ArrowRadius;
103 Объявляет — const float AngleInRadians = static_cast<float>(FMath::Atan2(DeltaPos.Y, DeltaPos.X));
105 Вызывает FSlateDrawElement::MakeRotatedBox( DrawElementsList, ArrowLayerID, FPaintGeometry(ArrowDrawPos, ArrowImage->ImageSize * ZoomFactor, ZoomFactor), ArrowImage, ESlateDrawEffect::None, AngleInRadians, TOptional<FVector2f>(), FSlateDrawElement::RelativeToElement, Params.WireColor )
```

<a id="sym-995976"></a>

## FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 118 · function

```
void FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

AST · строки 118–130

```
121 Объявляет — const FVector2f StartCenter = FGeometryHelper::CenterOf(StartGeom);
122 Объявляет — const FVector2f EndCenter = FGeometryHelper::CenterOf(EndGeom);
123 Объявляет — const FVector2f SeedPoint = (StartCenter + EndCenter) * 0.5f;
126 Объявляет — const FVector2f StartAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(StartGeom, SeedPoint);
127 Объявляет — const FVector2f EndAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(EndGeom, SeedPoint);
129 Вызывает DrawSplineWithArrow(StartAnchorPoint, EndAnchorPoint, Params)
```

<a id="sym-995977"></a>

## FAIGraphConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/AIGraph/Private/AIGraphConnectionDrawingPolicy.cpp, строка 132 · function

```
FVector2f FAIGraphConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 132–138

```
134 Объявляет — const FVector2f Delta = End - Start;
135 Объявляет — const FVector2f NormDelta = Delta.GetSafeNormal();
137 Возвращает NormDelta
```

<a id="sym-995978"></a>

## FAIGraphEditor::FAIGraphEditor

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 19 · function

```
FAIGraphEditor::FAIGraphEditor()
```

AST · строки 19–28

```
21 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
22 Если (Editor != NULL)
24   Вызывает Editor->RegisterForUndo(this)
27 Записывает в OnClassListUpdatedDelegateHandle значение FGraphNodeClassHelper::OnPackageListUpdated.AddRaw(this, &FAIGraphEditor::OnClassListUpdated)
```

<a id="sym-995979"></a>

## FAIGraphEditor::~FAIGraphEditor

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 30 · function

```
FAIGraphEditor::~FAIGraphEditor()
```

AST · строки 30–39

```
32 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
33 Если (Editor)
35   Вызывает Editor->UnregisterForUndo(this)
38 Вызывает FGraphNodeClassHelper::OnPackageListUpdated.Remove(OnClassListUpdatedDelegateHandle)
```

<a id="sym-995980"></a>

## FAIGraphEditor::CreateCommandList

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 41 · function

```
void FAIGraphEditor::CreateCommandList()
```

AST · строки 41–89

```
43 Если (GraphEditorCommands.IsValid())
45   Завершает вызов без значения
48 Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
54 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateRaw(this, &FAIGraphEditor::SelectAllNodes), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanSelectAllNodes) )
59 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateRaw(this, &FAIGraphEditor::DeleteSelectedNodes), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanDeleteNodes) )
64 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FAIGraphEditor::CopySelectedNodes), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanCopyNodes) )
69 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateRaw(this, &FAIGraphEditor::CutSelectedNodes), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanCutNodes) )
74 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateRaw(this, &FAIGraphEditor::PasteNodes), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanPasteNodes) )
79 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateRaw(this, &FAIGraphEditor::DuplicateNodes), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanDuplicateNodes) )
84 Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateRaw(this, &FAIGraphEditor::OnCreateComment), FCanExecuteAction::CreateRaw(this, &FAIGraphEditor::CanCreateComment) )
```

<a id="sym-995981"></a>

## FAIGraphEditor::GetSelectedNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 91 · function

```
FGraphPanelSelectionSet FAIGraphEditor::GetSelectedNodes() const
```

AST · строки 91–100

```
93 Объявляет — FGraphPanelSelectionSet CurrentSelection;
94 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin())
96   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
99 Возвращает CurrentSelection
```

<a id="sym-995982"></a>

## FAIGraphEditor::OnSelectedNodesChanged

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 102 · function

```
void FAIGraphEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-995983"></a>

## FAIGraphEditor::PostUndo

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 107 · function

```
void FAIGraphEditor::PostUndo(bool bSuccess)
```

AST · строки 107–119

```
109 Если (bSuccess)
112   Если (TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin())
114     Вызывает CurrentGraphEditor->ClearSelectionSet()
115     Вызывает CurrentGraphEditor->NotifyGraphChanged()
117   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-995984"></a>

## FAIGraphEditor::PostRedo

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 121 · function

```
void FAIGraphEditor::PostRedo(bool bSuccess)
```

AST · строки 121–133

```
123 Если (bSuccess)
126   Если (TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin())
128     Вызывает CurrentGraphEditor->ClearSelectionSet()
129     Вызывает CurrentGraphEditor->NotifyGraphChanged()
131   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-995985"></a>

## FAIGraphEditor::SelectAllNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 135 · function

```
void FAIGraphEditor::SelectAllNodes()
```

AST · строки 135–141

```
137 Если (TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin())
139   Вызывает CurrentGraphEditor->SelectAllNodes()
```

<a id="sym-995986"></a>

## FAIGraphEditor::CanSelectAllNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 143 · function

```
bool FAIGraphEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–146

```
145 Возвращает true
```

<a id="sym-995987"></a>

## FAIGraphEditor::DeleteSelectedNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 148 · function

```
void FAIGraphEditor::DeleteSelectedNodes()
```

AST · строки 148–173

```
150 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
151 Если (!CurrentGraphEditor.IsValid())
153   Завершает вызов без значения
156 Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Delete->GetDescription());
157 Вызывает CurrentGraphEditor->GetCurrentGraph()->Modify()
159 Объявляет — const FGraphPanelSelectionSet SelectedNodes = CurrentGraphEditor->GetSelectedNodes();
160 Вызывает CurrentGraphEditor->ClearSelectionSet()
162 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
164   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
166     Если (Node->CanUserDeleteNode())
168       Вызывает Node->Modify()
169       Вызывает Node->DestroyNode()
```

<a id="sym-995988"></a>

## FAIGraphEditor::CanDeleteNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 175 · function

```
bool FAIGraphEditor::CanDeleteNodes() const
```

AST · строки 175–189

```
178 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
179 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
181   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
182   Если (Node && Node->CanUserDeleteNode())
184     Возвращает true
188 Возвращает false
```

<a id="sym-995989"></a>

## FAIGraphEditor::DeleteSelectedDuplicatableNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 191 · function

```
void FAIGraphEditor::DeleteSelectedDuplicatableNodes()
```

AST · строки 191–223

```
193 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
194 Если (!CurrentGraphEditor.IsValid())
196   Завершает вызов без значения
199 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = CurrentGraphEditor->GetSelectedNodes();
200 Вызывает CurrentGraphEditor->ClearSelectionSet()
202 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
204   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
205   Если (Node && Node->CanDuplicateNode())
207     Вызывает CurrentGraphEditor->SetNodeSelection(Node, true)
212 Вызывает DeleteSelectedNodes()
214 Вызывает CurrentGraphEditor->ClearSelectionSet()
216 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
218   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
220     Вызывает CurrentGraphEditor->SetNodeSelection(Node, true)
```

<a id="sym-995990"></a>

## FAIGraphEditor::CutSelectedNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 225 · function

```
void FAIGraphEditor::CutSelectedNodes()
```

AST · строки 225–229

```
227 Вызывает CopySelectedNodes()
228 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-995991"></a>

## FAIGraphEditor::CanCutNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 231 · function

```
bool FAIGraphEditor::CanCutNodes() const
```

AST · строки 231–234

```
233 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-995992"></a>

## FAIGraphEditor::CopySelectedNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 236 · function

```
void FAIGraphEditor::CopySelectedNodes()
```

AST · строки 236–289

```
239 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
240 Объявляет — TArray<UAIGraphNode*> SubNodes;
242 Объявляет — FString ExportedText;
244 Объявляет — int32 CopySubNodeIndex = 0;
245 Цикл — for (FGraphPanelSelectionSet::TIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
247   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
248   Объявляет — UAIGraphNode* AINode = Cast<UAIGraphNode>(Node);
249   Если (Node == nullptr)
251     Вызывает SelectedIter.RemoveCurrent()
252     Переходит к следующей итерации — continue;
255   Вызывает Node->PrepareForCopying()
257   Если (AINode)
259     Записывает в AINode->CopySubNodeIndex значение CopySubNodeIndex
262     Цикл — for (int32 Idx = 0; Idx < AINode->SubNodes.Num(); Idx++)
264       Записывает в AINode->SubNodes[Idx]->CopySubNodeIndex значение CopySubNodeIndex
265       Вызывает SubNodes.Add(AINode->SubNodes[Idx])
268     Операция — CopySubNodeIndex++
272 Цикл — for (int32 Idx = 0; Idx < SubNodes.Num(); Idx++)
274   Вызывает SelectedNodes.Add(SubNodes[Idx])
275   Вызывает SubNodes[Idx]->PrepareForCopying()
278 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
279 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
281 Цикл — for (FGraphPanelSelectionSet::TIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
283   Объявляет — UAIGraphNode* Node = Cast<UAIGraphNode>(*SelectedIter);
284   Если (Node)
286     Вызывает Node->PostCopyNode()
```

<a id="sym-995993"></a>

## FAIGraphEditor::CanCopyNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 291 · function

```
bool FAIGraphEditor::CanCopyNodes() const
```

AST · строки 291–305

```
294 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
295 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
297   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
298   Если (Node && Node->CanDuplicateNode())
300     Возвращает true
304 Возвращает false
```

<a id="sym-995994"></a>

## FAIGraphEditor::PasteNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 307 · function

```
void FAIGraphEditor::PasteNodes()
```

AST · строки 307–313

```
309 Если (TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin())
311   Вызывает PasteNodesHere(CurrentGraphEditor->GetPasteLocation2f())
```

<a id="sym-995995"></a>

## FAIGraphEditor::PasteNodesHere

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 315 · function

```
void FAIGraphEditor::PasteNodesHere(const FVector2D & Location)
```

AST · строки 315–486

```
317 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
318 Если (!CurrentGraphEditor.IsValid())
320   Завершает вызов без значения
324 Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
325 Объявляет — UEdGraph* EdGraph = CurrentGraphEditor->GetCurrentGraph();
326 Объявляет — UAIGraph* AIGraph = Cast<UAIGraph>(EdGraph);
328 Вызывает EdGraph->Modify()
329 Если (AIGraph)
331   Вызывает AIGraph->LockUpdates()
334 Объявляет — UAIGraphNode* SelectedParent = NULL;
335 Объявляет — bool bHasMultipleNodesSelected = false;
337 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
338 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
340   Объявляет — UAIGraphNode* Node = Cast<UAIGraphNode>(*SelectedIter);
341   Если (Node && Node->IsSubNode())
343     Записывает в Node значение Node->ParentNode
346   Если (Node)
348     Если (SelectedParent == nullptr)
350       Записывает в SelectedParent значение Node
352     Иначе
354       Записывает в bHasMultipleNodesSelected значение true
355       Выходит из ближайшего цикла или switch — break;
361 Вызывает CurrentGraphEditor->ClearSelectionSet()
364 Объявляет — FString TextToImport;
365 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
368 Объявляет — TSet<UEdGraphNode*> PastedNodes;
369 Вызывает FEdGraphUtilities::ImportNodesFromText(EdGraph, TextToImport, /*out*/ PastedNodes)
372 Объявляет — FVector2D AvgNodePosition(0.0f, 0.0f);
375 Объявляет — int32 AvgCount = 0;
377 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
379   Объявляет — UEdGraphNode* EdNode = *It;
380   Объявляет — UAIGraphNode* AINode = Cast<UAIGraphNode>(EdNode);
381   Если (EdNode && (AINode == nullptr || !AINode->IsSubNode()))
383     Обновляет AvgNodePosition.X операцией += с EdNode->NodePosX
384     Обновляет AvgNodePosition.Y операцией += с EdNode->NodePosY
385     Операция — ++AvgCount
389 Если (AvgCount > 0)
391   Объявляет — float InvNumNodes = 1.0f / float(AvgCount);
392   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
393   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
396 Объявляет — bool bPastedParentNode = false;
398 Объявляет — TMap<FGuid/*New*/, FGuid/*Old*/> NewToOldNodeMapping;
400 Объявляет — TMap<int32, UAIGraphNode*> ParentMap;
401 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
403   Объявляет — UEdGraphNode* PasteNode = *It;
404   Объявляет — UAIGraphNode* PasteAINode = Cast<UAIGraphNode>(PasteNode);
406   Если (PasteNode && (PasteAINode == nullptr || !PasteAINode->IsSubNode()))
408     Записывает в bPastedParentNode значение true
411     Вызывает CurrentGraphEditor->SetNodeSelection(PasteNode, true)
413     Объявляет — const FVector::FReal NodePosX = (PasteNode->NodePosX - AvgNodePosition.X) + Location.X;
414     Объявляет — const FVector::FReal NodePosY = (PasteNode->NodePosY - AvgNodePosition.Y) + Location.Y;
416     Записывает в PasteNode->NodePosX значение static_cast<int32>(NodePosX)
417     Записывает в PasteNode->NodePosY значение static_cast<int32>(NodePosY)
419     Вызывает PasteNode->SnapToGrid(16)
421     Объявляет — const FGuid OldGuid = PasteNode->NodeGuid;
424     Вызывает PasteNode->CreateNewGuid()
426     Объявляет — const FGuid NewGuid = PasteNode->NodeGuid;
428     Вызывает NewToOldNodeMapping.Add(NewGuid, OldGuid)
430     Если (PasteAINode)
432       Вызывает PasteAINode->RemoveAllSubNodes()
433       Вызывает ParentMap.Add(PasteAINode->CopySubNodeIndex, PasteAINode)
438 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
440   Объявляет — UAIGraphNode* PasteNode = Cast<UAIGraphNode>(*It);
441   Если (PasteNode && PasteNode->IsSubNode())
443     Объявляет — const FGuid OldGuid = PasteNode->NodeGuid;
445     Записывает в PasteNode->NodePosX значение 0
446     Записывает в PasteNode->NodePosY значение 0
449     Вызывает PasteNode->DestroyNode()
451     Записывает в PasteNode->ParentNode значение ParentMap.FindRef(PasteNode->CopySubNodeIndex)
452     Если (PasteNode->ParentNode)
454       Вызывает PasteNode->ParentNode->AddSubNode(PasteNode, EdGraph)
456     Иначе
456       Если (!bHasMultipleNodesSelected && !bPastedParentNode && SelectedParent)
458         Записывает в PasteNode->ParentNode значение SelectedParent
459         Вызывает SelectedParent->AddSubNode(PasteNode, EdGraph)
463     Объявляет — const FGuid NewGuid = PasteNode->NodeGuid;
464     Вызывает NewToOldNodeMapping.Add(NewGuid, OldGuid)
468 Вызывает FixupPastedNodes(PastedNodes, NewToOldNodeMapping)
470 Если (AIGraph)
472   Вызывает AIGraph->UpdateClassData()
473   Вызывает AIGraph->OnNodesPasted(TextToImport)
474   Вызывает AIGraph->UnlockUpdates()
478 Вызывает CurrentGraphEditor->NotifyGraphChanged()
480 Объявляет — UObject* GraphOwner = EdGraph->GetOuter();
481 Если (GraphOwner)
483   Вызывает GraphOwner->PostEditChange()
484   Вызывает GraphOwner->MarkPackageDirty()
```

<a id="sym-995996"></a>

## FAIGraphEditor::FixupPastedNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 488 · function

```
void FAIGraphEditor::FixupPastedNodes(const TSet<UEdGraphNode * > & PastedGraphNodes,const TMap<FGuid,FGuid> & NewToOldNodeMapping)
```

AST · строки 488–491

```
489 Пустое тело функции.
```

<a id="sym-995997"></a>

## FAIGraphEditor::CanPasteNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 493 · function

```
bool FAIGraphEditor::CanPasteNodes() const
```

AST · строки 493–505

```
495 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
496 Если (!CurrentGraphEditor.IsValid())
498   Возвращает false
501 Объявляет — FString ClipboardContent;
502 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
504 Возвращает FEdGraphUtilities::CanImportNodesFromText(CurrentGraphEditor->GetCurrentGraph(), ClipboardContent)
```

<a id="sym-995998"></a>

## FAIGraphEditor::DuplicateNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 507 · function

```
void FAIGraphEditor::DuplicateNodes()
```

AST · строки 507–511

```
509 Вызывает CopySelectedNodes()
510 Вызывает PasteNodes()
```

<a id="sym-995999"></a>

## FAIGraphEditor::CanDuplicateNodes

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 513 · function

```
bool FAIGraphEditor::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает CanCopyNodes()
```

<a id="sym-996000"></a>

## FAIGraphEditor::CanCreateComment

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 518 · function

```
bool FAIGraphEditor::CanCreateComment() const
```

AST · строки 518–522

```
520 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
521 Возвращает CurrentGraphEditor.IsValid()
```

