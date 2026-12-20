# Записи 464001–465000

[По модулям](README.md) · [Предыдущий том](symbols-0464.md) · [Следующий том](symbols-0466.md)

<a id="sym-464001"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 18 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FWaitForSignalling,double,TimeoutSeconds,TSharedPtr<IPixelStreamingStreamer>,OutStreamer,bool,bIsExpectedSignalling)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464002"></a>

## UE::PixelStreaming::FWaitForSignalling::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 19 · function

```
bool UE::PixelStreaming::FWaitForSignalling::Update()
```

AST · строки 19–45

```
21 Если (!OutStreamer.IsValid())
23   Вызывает UE_LOGF(LogPixelStreaming, Error, "Streamer not found")
24   Возвращает true
27 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
28 Если (DeltaTime > TimeoutSeconds)
30   Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for streamer to dis/connect to signalling server.")
31   Возвращает true
34 Если (bIsExpectedSignalling && OutStreamer->IsSignallingConnected())
36   Вызывает UE_LOGF(LogPixelStreaming, Log, "Signalling Connected as expected")
37   Возвращает true
39 Иначе
39   Если (!bIsExpectedSignalling && !OutStreamer->IsSignallingConnected())
41     Вызывает UE_LOGF(LogPixelStreaming, Log, "Signalling Disconnected as expected")
42     Возвращает true
44 Возвращает false
```

<a id="sym-464003"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 47 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForServerOrTimeout,TSharedPtr<UE::PixelStreamingServers::IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-464004"></a>

## UE::PixelStreaming::FWaitForServerOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 48 · function

```
bool UE::PixelStreaming::FWaitForServerOrTimeout::Update()
```

AST · строки 48–51

```
50 Возвращает Server->IsTimedOut() || Server->IsReady()
```

<a id="sym-464005"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 53 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FDisconnectStreamer,TSharedPtr<IPixelStreamingStreamer>,Streamer)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-464006"></a>

## UE::PixelStreaming::FDisconnectStreamer::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 54 · function

```
bool UE::PixelStreaming::FDisconnectStreamer::Update()
```

AST · строки 54–58

```
56 Вызывает Streamer->StopStreaming()
57 Возвращает true
```

<a id="sym-464007"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 60 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupServer,TSharedPtr<UE::PixelStreamingServers::IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-464008"></a>

## UE::PixelStreaming::FCleanupServer::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 61 · function

```
bool UE::PixelStreaming::FCleanupServer::Update()
```

AST · строки 61–66

```
63 Вызывает Server->Stop()
64 Вызывает Server.Reset()
65 Возвращает true
```

<a id="sym-464009"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 68 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupStreamer,TSharedPtr<IPixelStreamingStreamer>,Streamer)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-464010"></a>

## UE::PixelStreaming::FCleanupStreamer::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 69 · function

```
bool UE::PixelStreaming::FCleanupStreamer::Update()
```

AST · строки 69–74

```
71 Вызывает Streamer->StopStreaming()
72 Вызывает Streamer.Reset()
73 Возвращает true
```

<a id="sym-464011"></a>

## UE::PixelStreaming::FCheckNumConnected::FCheckNumConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 79 · function

```
UE::PixelStreaming::FCheckNumConnected::FCheckNumConnected(double InTimeoutSeconds,TSharedPtr<UE::PixelStreamingServers::IServer> InSignallingServer,uint16 InNumExpected)
```

AST · строки 79–88

```
82 Инициализирует — : TimeoutSeconds(InTimeoutSeconds) , SignallingServer(InSignallingServer) , NumExpected(InNumExpected) , bRequestedNumStreamers(false) , bHasNumStreamers(false) , NumStreamers(0)
88 Пустое тело функции.
```

<a id="sym-464012"></a>

## UE::PixelStreaming::FCheckNumConnected::~FCheckNumConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 89 · prototype

```
UE::PixelStreaming::FCheckNumConnected::~FCheckNumConnected()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464013"></a>

## UE::PixelStreaming::FCheckNumConnected::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 90 · prototype

```
bool UE::PixelStreaming::FCheckNumConnected::Update()
```

[Разбор связанной реализации](symbols-0465.md#sym-464014)

<a id="sym-464014"></a>

## UE::PixelStreaming::FCheckNumConnected::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 101 · function

```
bool UE::PixelStreaming::FCheckNumConnected::Update()
```

AST · строки 101–140

```
103 Если (!bRequestedNumStreamers)
105   Записывает в bRequestedNumStreamers значение true
106   Вызывает SignallingServer->GetNumStreamers([this](uint16 InNumStreamers){ NumStreamers = InNumStreamers; bHasNumStreamers = true; })
112 Если (bHasNumStreamers)
114   Если (NumStreamers == NumExpected)
116     Вызывает UE_LOGF(LogPixelStreaming, Log, "Expected %d streamers and found %d", NumExpected, NumStreamers)
117     Возвращает true
119   Иначе
121     Записывает в bRequestedNumStreamers значение false
125 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
126 Если (DeltaTime > TimeoutSeconds)
128   Если (bHasNumStreamers)
130     Вызывает UE_LOGF(LogPixelStreaming, Error, "Expected %d streamers but found %d", NumExpected, NumStreamers)
132   Иначе
134     Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for number of streamers to be retrieved.")
136   Возвращает true
139 Возвращает false
```

<a id="sym-464015"></a>

## UE::PixelStreaming::FCheckNumConnected::Update::__anonb8d9240f0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 106 · function

```
UE::PixelStreaming::FCheckNumConnected::Update::__anonb8d9240f0102(uint16 InNumStreamers)
```

Лямбда AST · строки 106–109

```
106 Захват лямбды — [this]
107 Записывает в NumStreamers значение InNumStreamers
108 Записывает в bHasNumStreamers значение true
```

<a id="sym-464016"></a>

## UE::PixelStreaming::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 142 · function

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::CreateStreamer(FString StreamerName,int StreamerPort)
```

AST · строки 142–152

```
144 Объявляет — TSharedPtr<IPixelStreamingStreamer> OutStreamer = IPixelStreamingModule::Get().CreateStreamer(StreamerName);
145 Вызывает OutStreamer->SetVideoInput(FPixelStreamingVideoInputBackBuffer::Create())
146 Вызывает OutStreamer->SetSignallingServerURL(FString::Printf(TEXT("ws://127.0.0.1:%d"), StreamerPort))
148 Объявляет — TSharedPtr<IPixelStreamingSignallingConnection> SignallingConnection = MakeShared<FPixelStreamingSignallingConnection>(OutStreamer->GetSignallingConnectionObserver().Pin(), StreamerName);
149 Вызывает SignallingConnection->SetAutoReconnect(true)
150 Вызывает OutStreamer->SetSignallingConnection(SignallingConnection)
151 Возвращает OutStreamer
```

<a id="sym-464017"></a>

## UE::PixelStreaming::FMultipleSignallingConnectionsTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 155 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMultipleSignallingConnectionsTest,"System.Plugins.PixelStreaming.MultipleSignallingConnectionsTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FMultipleSignallingConnectionsTest::RunTest(const FString & Parameters)
```

AST · строки 155–212

```
157 Вызывает UE_LOGF(LogPixelStreaming, Log, "----------- ConnectAndDisconnectMultipleStreamersEmbeddedCirrus -----------")
159 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
160 Объявляет — const int HttpPort = 85;
162 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = UE::PixelStreamingServers::MakeSignallingServer();
163 Объявляет — UE::PixelStreamingServers::FLaunchArgs LaunchArgs;
164 Записывает в LaunchArgs.bPollUntilReady значение true
165 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
166 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
167 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), HttpPort, StreamerPort)
169 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<UE::PixelStreamingServers::EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); })
173 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
177 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
178 Вызывает UE_LOGF(LogPixelStreaming, Log, "Embedded cirrus launched: %ls", bLaunched ? TEXT("true") : TEXT("false"))
179 Вызывает TestTrue("Embedded cirrus launched.", bLaunched)
181 Если (!bLaunched)
183   Возвращает false
187 Объявляет — FString StreamerName1 = FString("Streamer1");
188 Объявляет — FString StreamerName2 = FString("Streamer2");
189 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer1 = CreateStreamer(StreamerName1, StreamerPort);
190 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer2 = CreateStreamer(StreamerName2, StreamerPort);
191 Вызывает Streamer1->StartStreaming()
192 Вызывает Streamer2->StartStreaming()
194 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
195 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForSignalling(5.0f, Streamer1, true))
196 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForSignalling(5.0f, Streamer2, true))
197 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumConnected(5.0f, SignallingServer, 2))
199 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDisconnectStreamer(Streamer1))
200 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForSignalling(5.0f, Streamer1, false))
201 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumConnected(5.0f, SignallingServer, 1))
203 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDisconnectStreamer(Streamer2))
204 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForSignalling(5.0f, Streamer2, false))
205 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumConnected(5.0f, SignallingServer, 0))
207 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupStreamer(Streamer1))
208 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupStreamer(Streamer2))
209 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
211 Возвращает true
```

<a id="sym-464018"></a>

## UE::PixelStreaming::FMultipleSignallingConnectionsTest::RunTest::__anonb8d9240f0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 169 · function

```
UE::PixelStreaming::FMultipleSignallingConnectionsTest::RunTest::__anonb8d9240f0202(TMap<UE::PixelStreamingServers::EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 169–171

```
169 Захват лямбды — [this]
170 Вызывает TestTrue("Got server OnReady.", true)
```

<a id="sym-464019"></a>

## UE::PixelStreaming::FMultipleSignallingConnectionsTest::RunTest::__anonb8d9240f0302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/MultipleSignallingConnectionsTest.cpp, строка 173 · function

```
UE::PixelStreaming::FMultipleSignallingConnectionsTest::RunTest::__anonb8d9240f0302()
```

Лямбда AST · строки 173–175

```
173 Захват лямбды — [this]
174 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-464020"></a>

## UE::PixelStreaming::FProtocolTestAddMessage::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/ProtocolTest.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FProtocolTestAddMessage,"System.Plugins.PixelStreaming.FProtocolTestAddMessage",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FProtocolTestAddMessage::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 18–80

```
20 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
21 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
23 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
25 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = CreateStreamer(StreamerPort);
26 Объявляет — TSharedPtr<FPixelStreamingVideoInputI420> VideoInput = MakeShared<FPixelStreamingVideoInputI420>();
27 Вызывает Streamer->SetVideoInput(VideoInput)
30 Объявляет — FPixelStreamingInputMessage Message = FPixelStreamingInputMessage({ EPixelStreamingMessageTypes::Uint16 } /* Structure */);
32 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("CustomMessage", Message)
34 Объявляет — const TFunction<void(FString, FMemoryReader)> Handler = [this](FString, FMemoryReader Ar) { /* Do nothing */ };
36 Вызывает Streamer->GetInputHandler().Pin()->RegisterMessageHandler("CustomMessage", Handler)
38 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(FMockPlayer::EMode::AcceptOffers);
39 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = MakeShared<FMockVideoSink>();
40 Записывает в Player->VideoSink значение VideoSink
42 Объявляет — TSharedPtr<bool> bComplete = MakeShared<bool>(false);
43 Объявляет — TFunction<void(uint8, const webrtc::DataBuffer&)> Callback = [bComplete](uint8 Type, const webrtc::DataBuffer& RawBuffer) { if (Type == 255) { const size_t DescriptorSize = (RawBuffer.data.size() - 1) / sizeof(TCHAR); const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.data.data() + 1); const FString JsonRaw = FString::ConstructFromPtrSize(DescPtr, DescriptorSize); TSharedPtr<FJsonObject> JsonParsed; TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw); if (FJsonSerializer::Deserialize(JsonReader, JsonParsed)) { double Direction = JsonParsed->GetNumberField(TEXT("Direction")); if (!(Direction == static_cast<double>(EPixelStreamingMessageDirection::ToStreamer))) { return; } if (JsonParsed->HasField(TEXT("CustomMessage"))) { *bComplete.Get() = true; } else { UE_LOGF(LogPixelStreaming, Error, "Expected custom message definition to be in the received protocol."); } } } };
72 Вызывает Streamer->StartStreaming()
74 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, Streamer, Player, PlayerPort))
75 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, Player, PlayerPort))
76 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForICEConnectedOrTimeout(5.0, Player))
77 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelMessageOrTimeout(15.0, Player, Callback, bComplete))
78 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(SignallingServer, Streamer, Player))
79 Возвращает true
```

<a id="sym-464021"></a>

## UE::PixelStreaming::FProtocolTestAddMessage::RunTest::__anon99fcc5ca0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/ProtocolTest.cpp, строка 34 · function

```
UE::PixelStreaming::FProtocolTestAddMessage::RunTest::__anon99fcc5ca0102(FString, FMemoryReader Ar)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Пустое тело функции.
```

<a id="sym-464022"></a>

## UE::PixelStreaming::FProtocolTestAddMessage::RunTest::__anon99fcc5ca0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/ProtocolTest.cpp, строка 43 · function

```
UE::PixelStreaming::FProtocolTestAddMessage::RunTest::__anon99fcc5ca0202(uint8 Type, const webrtc::DataBuffer& RawBuffer)
```

Лямбда AST · строки 43–70

```
43 Захват лямбды — [bComplete]
44 Если (Type == 255)
46   Объявляет — const size_t DescriptorSize = (RawBuffer.data.size() - 1) / sizeof(TCHAR);
47   Объявляет — const TCHAR* DescPtr = reinterpret_cast<const TCHAR*>(RawBuffer.data.data() + 1);
48   Объявляет — const FString JsonRaw = FString::ConstructFromPtrSize(DescPtr, DescriptorSize);
50   Объявляет — TSharedPtr<FJsonObject> JsonParsed;
51   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw);
52   Если (FJsonSerializer::Deserialize(JsonReader, JsonParsed))
54     Объявляет — double Direction = JsonParsed->GetNumberField(TEXT("Direction"));
55     Если (!(Direction == static_cast<double>(EPixelStreamingMessageDirection::ToStreamer)))
57       Завершает вызов без значения
60     Если (JsonParsed->HasField(TEXT("CustomMessage")))
62       Записывает в *bComplete.Get() значение true
64     Иначе
66       Вызывает UE_LOGF(LogPixelStreaming, Error, "Expected custom message definition to be in the received protocol.")
```

<a id="sym-464023"></a>

## UE::PixelStreaming::FProtocolTestUseCustomMessage::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/ProtocolTest.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FProtocolTestUseCustomMessage,"System.Plugins.PixelStreaming.FProtocolTestUseCustomMessage",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FProtocolTestUseCustomMessage::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 83–126

```
85 Объявляет — int32 StreamerPort = TestUtils::NextStreamerPort();
86 Объявляет — int32 PlayerPort = TestUtils::NextPlayerPort();
88 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = CreateSignallingServer(StreamerPort, PlayerPort);
90 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = CreateStreamer(StreamerPort);
91 Объявляет — TSharedPtr<FPixelStreamingVideoInputI420> VideoInput = MakeShared<FPixelStreamingVideoInputI420>();
92 Вызывает Streamer->SetVideoInput(VideoInput)
95 Объявляет — FPixelStreamingInputMessage Message = FPixelStreamingInputMessage({ EPixelStreamingMessageTypes::Uint16 } /* Structure */);
97 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("CustomMessage", Message)
99 Объявляет — TSharedPtr<bool> bComplete = MakeShared<bool>(false);
100 Объявляет — const TFunction<void(FString, FMemoryReader)> Handler = [this, bComplete](FString, FMemoryReader Ar) { *bComplete.Get() = true; uint16 Out; Ar << Out; TestTrue(TEXT("Expected message content to be 1337."), Out == 1337); };
107 Вызывает Streamer->GetInputHandler().Pin()->RegisterMessageHandler("CustomMessage", Handler)
110 Объявляет — TFunction<void(uint8, const webrtc::DataBuffer&)> Callback = [](uint8 Type, const webrtc::DataBuffer& RawBuffer) { /* Do nothing */ };
113 Объявляет — TSharedPtr<FMockPlayer> Player = CreatePlayer(FMockPlayer::EMode::AcceptOffers);
114 Объявляет — TSharedPtr<FMockVideoSink> VideoSink = MakeShared<FMockVideoSink>();
115 Записывает в Player->VideoSink значение VideoSink
117 Вызывает Streamer->StartStreaming()
119 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectPlayerAfterStreamerConnectedOrTimeout(5.0, Streamer, Player, PlayerPort))
120 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForPlayerConnectedOrTimeout(5.0, Player, PlayerPort))
121 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelOrTimeout(5.0, Player))
122 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSendCustomMessageToStreamer(Player, Message.GetID(), 1337))
123 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForDataChannelMessageOrTimeout(15.0, Player, Callback, bComplete))
124 Объявляет — ADD_LATENT_AUTOMATION_COMMAND(FCleanupAll(SignallingServer, Streamer, Player))
125 Возвращает true
```

<a id="sym-464024"></a>

## UE::PixelStreaming::FProtocolTestUseCustomMessage::RunTest::__anon99fcc5ca0302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/ProtocolTest.cpp, строка 100 · function

```
UE::PixelStreaming::FProtocolTestUseCustomMessage::RunTest::__anon99fcc5ca0302(FString, FMemoryReader Ar)
```

Лямбда AST · строки 100–105

```
100 Захват лямбды — [this, bComplete]
101 Записывает в *bComplete.Get() значение true
102 Объявляет — uint16 Out;
103 Операция — Ar << Out
104 Вызывает TestTrue(TEXT("Expected message content to be 1337."), Out == 1337)
```

<a id="sym-464025"></a>

## UE::PixelStreaming::FProtocolTestUseCustomMessage::RunTest::__anon99fcc5ca0402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/ProtocolTest.cpp, строка 110 · function

```
UE::PixelStreaming::FProtocolTestUseCustomMessage::RunTest::__anon99fcc5ca0402(uint8 Type, const webrtc::DataBuffer& RawBuffer)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Пустое тело функции.
```

<a id="sym-464026"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMockPixelStreamingSS,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-464027"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogMockPixelStreamingSS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-464028"></a>

## __anon491602da0111::FMockConnectionObserver::~FMockConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 22 · prototype

```
__anon491602da0111::FMockConnectionObserver::~FMockConnectionObserver()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464029"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 24 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingConnected()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-464030"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 25 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-464031"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 26 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingError(const FString & ErrorMsg)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-464032"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 28 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

Выполняет присваивание SetConfig из Config. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в SetConfig значение Config
```

<a id="sym-464033"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 31 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingSessionDescription(FPixelStreamingPlayerId PlayerId,webrtc::SdpType Type,const FString & Sdp)
```

AST · строки 31–34

```
33 Записывает в SetSDP значение { Type, Sdp, PlayerId }
```

<a id="sym-464034"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 35 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingRemoteIceCandidate(FPixelStreamingPlayerId PlayerId,const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 35–38

```
37 Записывает в SetIceCandidate значение { SdpMid, SdpMLineIndex, Sdp, PlayerId }
```

<a id="sym-464035"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 39 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingPlayerConnected(FPixelStreamingPlayerId,const FPixelStreamingPlayerConfig &,bool bSendOffer)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-464036"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 40 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-464037"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 41 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-464038"></a>

## __anon491602da0111::FMockConnectionObserver::OnPlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 42 · function

```
void __anon491602da0111::FMockConnectionObserver::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-464039"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 45 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

AST · строки 45–48

```
47 Записывает в SetSDP значение { Type, Sdp }
```

<a id="sym-464040"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 49 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 49–52

```
51 Записывает в SetIceCandidate значение { SdpMid, SdpMLineIndex, Sdp }
```

<a id="sym-464041"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 53 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingPlayerCount(uint32 Count)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-464042"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 54 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-464043"></a>

## __anon491602da0111::FMockConnectionObserver::OnSignallingStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 55 · function

```
void __anon491602da0111::FMockConnectionObserver::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-464044"></a>

## __anon491602da0111::FMockConnectionObserver::Reset

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 57 · function

```
void __anon491602da0111::FMockConnectionObserver::Reset()
```

AST · строки 57–62

```
59 Вызывает SetConfig.Reset()
60 Вызывает SetSDP.Reset()
61 Вызывает SetIceCandidate.Reset()
```

<a id="sym-464045"></a>

## __anon491602da0111::FMockWebSocket::FMockWebSocket

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 88 · prototype

```
__anon491602da0111::FMockWebSocket::FMockWebSocket()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464046"></a>

## __anon491602da0111::FMockWebSocket::~FMockWebSocket

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 89 · prototype

```
__anon491602da0111::FMockWebSocket::~FMockWebSocket()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464047"></a>

## __anon491602da0111::FMockWebSocket::Connect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 90 · function

```
void __anon491602da0111::FMockWebSocket::Connect()
```

AST · строки 90–94

```
92 Записывает в bConnected значение true
93 Вызывает OnConnectedEvent.Broadcast()
```

<a id="sym-464048"></a>

## __anon491602da0111::FMockWebSocket::Close

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 95 · function

```
void __anon491602da0111::FMockWebSocket::Close(int32 Code=1000,const FString & Reason=FString ())
```

Выполняет присваивание bConnected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в bConnected значение false
```

<a id="sym-464049"></a>

## __anon491602da0111::FMockWebSocket::IsConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 96 · function

```
bool __anon491602da0111::FMockWebSocket::IsConnected()
```

AST · строки 96–96

```
96 Возвращает bConnected
```

<a id="sym-464050"></a>

## __anon491602da0111::FMockWebSocket::Send

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 97 · function

```
void __anon491602da0111::FMockWebSocket::Send(const FString & Data)
```

Передаёт управление OnMessageSentEvent.Broadcast с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает OnMessageSentEvent.Broadcast(Data)
```

<a id="sym-464051"></a>

## __anon491602da0111::FMockWebSocket::Send

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 98 · function

```
void __anon491602da0111::FMockWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary=false)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-464052"></a>

## __anon491602da0111::FMockWebSocket::SetTextMessageMemoryLimit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 99 · function

```
void __anon491602da0111::FMockWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-464053"></a>

## __anon491602da0111::FMockWebSocket::OnConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 100 · function

```
FWebSocketConnectedEvent & __anon491602da0111::FMockWebSocket::OnConnected()
```

Границы Ctags · строки 100–100

```
100 Возвращает OnConnectedEvent
```

<a id="sym-464054"></a>

## __anon491602da0111::FMockWebSocket::OnConnectionError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 101 · function

```
FWebSocketConnectionErrorEvent & __anon491602da0111::FMockWebSocket::OnConnectionError()
```

Границы Ctags · строки 101–101

```
101 Возвращает OnErrorEvent
```

<a id="sym-464055"></a>

## __anon491602da0111::FMockWebSocket::OnClosed

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 102 · function

```
FWebSocketClosedEvent & __anon491602da0111::FMockWebSocket::OnClosed()
```

Границы Ctags · строки 102–102

```
102 Возвращает OnClosedEvent
```

<a id="sym-464056"></a>

## __anon491602da0111::FMockWebSocket::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 103 · function

```
FWebSocketMessageEvent & __anon491602da0111::FMockWebSocket::OnMessage()
```

Границы Ctags · строки 103–103

```
103 Возвращает OnMessageEvent
```

<a id="sym-464057"></a>

## __anon491602da0111::FMockWebSocket::OnBinaryMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 104 · function

```
FWebSocketBinaryMessageEvent & __anon491602da0111::FMockWebSocket::OnBinaryMessage()
```

Границы Ctags · строки 104–104

```
104 Возвращает OnBinaryMessageEvent
```

<a id="sym-464058"></a>

## __anon491602da0111::FMockWebSocket::OnRawMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 105 · function

```
FWebSocketRawMessageEvent & __anon491602da0111::FMockWebSocket::OnRawMessage()
```

Границы Ctags · строки 105–105

```
105 Возвращает OnRawMessageEvent
```

<a id="sym-464059"></a>

## __anon491602da0111::FMockWebSocket::OnMessageSent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 106 · function

```
FWebSocketMessageSentEvent & __anon491602da0111::FMockWebSocket::OnMessageSent()
```

Границы Ctags · строки 106–106

```
106 Возвращает OnMessageSentEvent
```

<a id="sym-464060"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::~FMockSessionDescriptionInterface

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 123 · prototype

```
__anon491602da0111::FMockSessionDescriptionInterface::~FMockSessionDescriptionInterface()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464061"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::description

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 124 · function

```
cricket::SessionDescription * __anon491602da0111::FMockSessionDescriptionInterface::description()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 124–124

```
124 Возвращает nullptr
```

<a id="sym-464062"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::description

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 125 · function

```
const cricket::SessionDescription * __anon491602da0111::FMockSessionDescriptionInterface::description() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 125–125

```
125 Возвращает nullptr
```

<a id="sym-464063"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::session_id

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 126 · function

```
std::string __anon491602da0111::FMockSessionDescriptionInterface::session_id() const
```

AST · строки 126–126

```
126 Возвращает ""
```

<a id="sym-464064"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::session_version

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 127 · function

```
std::string __anon491602da0111::FMockSessionDescriptionInterface::session_version() const
```

AST · строки 127–127

```
127 Возвращает ""
```

<a id="sym-464065"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::type

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 128 · function

```
std::string __anon491602da0111::FMockSessionDescriptionInterface::type() const
```

AST · строки 128–128

```
128 Возвращает ""
```

<a id="sym-464066"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::AddCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 129 · function

```
bool __anon491602da0111::FMockSessionDescriptionInterface::AddCandidate(const webrtc::IceCandidateInterface * candidate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-464067"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::RemoveCandidates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 130 · function

```
size_t __anon491602da0111::FMockSessionDescriptionInterface::RemoveCandidates(const std::vector<cricket::Candidate> & candidates)
```

AST · строки 130–130

```
130 Возвращает 0
```

<a id="sym-464068"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::number_of_mediasections

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 131 · function

```
size_t __anon491602da0111::FMockSessionDescriptionInterface::number_of_mediasections() const
```

AST · строки 131–131

```
131 Возвращает 0
```

<a id="sym-464069"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::candidates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 132 · function

```
const webrtc::IceCandidateCollection * __anon491602da0111::FMockSessionDescriptionInterface::candidates(size_t mediasection_index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–132

```
132 Возвращает nullptr
```

<a id="sym-464070"></a>

## __anon491602da0111::FMockSessionDescriptionInterface::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 133 · function

```
bool __anon491602da0111::FMockSessionDescriptionInterface::ToString(std::string * out) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-464071"></a>

## __anon491602da0111::FMockIceCandidateInterface::~FMockIceCandidateInterface

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 139 · prototype

```
__anon491602da0111::FMockIceCandidateInterface::~FMockIceCandidateInterface()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464072"></a>

## __anon491602da0111::FMockIceCandidateInterface::sdp_mid

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 140 · function

```
std::string __anon491602da0111::FMockIceCandidateInterface::sdp_mid() const
```

AST · строки 140–140

```
140 Возвращает ""
```

<a id="sym-464073"></a>

## __anon491602da0111::FMockIceCandidateInterface::sdp_mline_index

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 141 · function

```
int __anon491602da0111::FMockIceCandidateInterface::sdp_mline_index() const
```

AST · строки 141–141

```
141 Возвращает 0
```

<a id="sym-464074"></a>

## __anon491602da0111::FMockIceCandidateInterface::candidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 142 · function

```
const cricket::Candidate & __anon491602da0111::FMockIceCandidateInterface::candidate() const
```

Границы Ctags · строки 142–142

```
142 Возвращает MockCandidate
```

<a id="sym-464075"></a>

## __anon491602da0111::FMockIceCandidateInterface::server_url

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 143 · function

```
std::string __anon491602da0111::FMockIceCandidateInterface::server_url() const
```

AST · строки 143–143

```
143 Возвращает ""
```

<a id="sym-464076"></a>

## __anon491602da0111::FMockIceCandidateInterface::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 144 · function

```
bool __anon491602da0111::FMockIceCandidateInterface::ToString(std::string * out) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–144

```
144 Возвращает true
```

<a id="sym-464077"></a>

## __anon491602da0111::OnMessageReceived

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 160 · prototype

```
void __anon491602da0111::OnMessageReceived(const FString & Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-464078"></a>

## __anon491602da0111::END_DEFINE_SPEC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 161 · function

```
__anon491602da0111::END_DEFINE_SPEC(FSignallingServerConnectionSpec)
```

Границы Ctags · строки 161–297

```
164 Вызывает Describe("Mocked connection tests", [this]() { BeforeEach([this]() { Observer = MakeShared<FMockConnectionObserver>(); WebSocket = MakeShared<FMockWebSocket>(); SignallingServerConnection = MakeUnique<FPixelStreamingSignallingConnection>(Observer, ServerID, WebSocket); SignallingServerConnection->TryConnect("Fake Url"); OnMessageDelegateHandle = WebSocket->OnMessageSent().AddLambda([this](const FString& message) { OnMessageReceived(message); }); }); AfterEach([this]() { LastJsonMsg.Reset(); WebSocket->OnMessageSent().Remove(OnMessageDelegateHandle); SignallingServerConnection.Reset(); }); It("should be connected", [this]() { TestTrue("Connected", SignallingServerConnection->IsConnected()); }); It("should be able to send an offer", [this]() { // these calls should probably set some data on these mock objects // and then check that the received data is correct, like the mock // sends below SignallingServerConnection->SendOffer(MockPlayerId, MockSDP); }); It("should be able to send an answer with no player it", [this]() { SignallingServerConnection->SendAnswer(MockSDP); }); It("should be able to send an answer with a player id", [this]() { SignallingServerConnection->SendAnswer(MockPlayerId, MockSDP); }); It("should be able to send an ice candidate with no player id", [this]() { SignallingServerConnection->SendIceCandidate(MockCandidate); }); It("should be able to send an ice candidate with a player id", [this]() { SignallingServerConnection->SendIceCandidate(MockPlayerId, MockCandidate); }); It("should be able to send a player disconnect message", [this]() { SignallingServerConnection->SendDisconnectPlayer(MockPlayerId, "No Reason"); }); It("should be able to send a custom message", [this]() { SignallingServerConnection->SendMessage(R"({ "type": "custom message"})"); }); It("should reply to an identity request", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({"type" : "identify"})"); TestEqual("Type", LastJsonMsg->GetStringField(TEXT("type")), "endpointId"); TestEqual("Id", LastJsonMsg->GetStringField(TEXT("id")), ServerID); }); It("should receive configurations", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "config", "peerConnectionOptions": {} })"); TestTrue("Config IsSet", Observer->SetConfig.IsSet()); }); It("should be able to receive offers with no player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "offer", "sdp": "sdp goes here" })"); if (TestTrue("SDP IsSet", Observer->SetSDP.IsSet())) { TestEqual("Offer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kOffer); TestFalse("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet()); TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here"); } }); It("should be able to receive offers with a player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "offer", "playerId": "101", "sdp": "sdp goes here" })"); if (TestTrue("SDP IsSet", Observer->SetSDP.IsSet())) { TestEqual("Offer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kOffer); if (TestTrue("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet())) { TestEqual("Player id", Observer->SetSDP.GetValue().PlayerId.GetValue(), "101"); } TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here"); } }); It("should be able to receive an answer", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "answer", "playerId": "102", "sdp": "sdp goes here" })"); if (TestTrue("SDP IsSet", Observer->SetSDP.IsSet())) { TestEqual("Answer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kAnswer); TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here"); if (TestTrue("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet())) { TestEqual("Player id", Observer->SetSDP.GetValue().PlayerId.GetValue(), "102"); } } }); It("should be able to receive an ice candidate with no player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "iceCandidate", "candidate": { "sdpMid": "mid", "sdpMlineIndex": 10, "candidate": "sdp string" } })"); if (TestTrue("Ice Candidate IsSet", Observer->SetIceCandidate.IsSet())) { TestEqual("sdp mid", Observer->SetIceCandidate.GetValue().SdpMid, "mid"); TestEqual("sdp mline index", Observer->SetIceCandidate.GetValue().SdpMLineIndex, 10); TestEqual("sdp value", Observer->SetIceCandidate.GetValue().SDP, "sdp string"); TestFalse("PlayerId IsSet", Observer->SetIceCandidate.GetValue().PlayerId.IsSet()); } }); It("should be able to receive an ice candidate with a player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "iceCandidate", "playerId": "103", "candidate": { "sdpMid": "mid", "sdpMlineIndex": 10, "candidate": "sdp string" } })"); if (TestTrue("Ice Candidate IsSet", Observer->SetIceCandidate.IsSet())) { TestEqual("sdp mid", Observer->SetIceCandidate.GetValue().SdpMid, "mid"); TestEqual("sdp mline index", Observer->SetIceCandidate.GetValue().SdpMLineIndex, 10); TestEqual("sdp value", Observer->SetIceCandidate.GetValue().SDP, "sdp string"); if (TestTrue("Player id IsSet", Observer->SetIceCandidate.GetValue().PlayerId.IsSet())) { TestEqual("Player id", Observer->SetIceCandidate.GetValue().PlayerId.GetValue(), "103"); } } }); })
```

<a id="sym-464079"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 164 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202()
```

Лямбда AST · строки 164–296

```
164 Захват лямбды — [this]
165 Вызывает BeforeEach([this]() { Observer = MakeShared<FMockConnectionObserver>(); WebSocket = MakeShared<FMockWebSocket>(); SignallingServerConnection = MakeUnique<FPixelStreamingSignallingConnection>(Observer, ServerID, WebSocket); SignallingServerConnection->TryConnect("Fake Url"); OnMessageDelegateHandle = WebSocket->OnMessageSent().AddLambda([this](const FString& message) { OnMessageReceived(message); }); })
176 Вызывает AfterEach([this]() { LastJsonMsg.Reset(); WebSocket->OnMessageSent().Remove(OnMessageDelegateHandle); SignallingServerConnection.Reset(); })
182 Вызывает It("should be connected", [this]() { TestTrue("Connected", SignallingServerConnection->IsConnected()); })
187 Вызывает It("should be able to send an offer", [this]() { // these calls should probably set some data on these mock objects // and then check that the received data is correct, like the mock // sends below SignallingServerConnection->SendOffer(MockPlayerId, MockSDP); })
194 Вызывает It("should be able to send an answer with no player it", [this]() { SignallingServerConnection->SendAnswer(MockSDP); })
198 Вызывает It("should be able to send an answer with a player id", [this]() { SignallingServerConnection->SendAnswer(MockPlayerId, MockSDP); })
202 Вызывает It("should be able to send an ice candidate with no player id", [this]() { SignallingServerConnection->SendIceCandidate(MockCandidate); })
206 Вызывает It("should be able to send an ice candidate with a player id", [this]() { SignallingServerConnection->SendIceCandidate(MockPlayerId, MockCandidate); })
210 Вызывает It("should be able to send a player disconnect message", [this]() { SignallingServerConnection->SendDisconnectPlayer(MockPlayerId, "No Reason"); })
214 Вызывает It("should be able to send a custom message", [this]() { SignallingServerConnection->SendMessage(R"({ "type": "custom message"})"); })
218 Вызывает It("should reply to an identity request", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({"type" : "identify"})"); TestEqual("Type", LastJsonMsg->GetStringField(TEXT("type")), "endpointId"); TestEqual("Id", LastJsonMsg->GetStringField(TEXT("id")), ServerID); })
225 Вызывает It("should receive configurations", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "config", "peerConnectionOptions": {} })"); TestTrue("Config IsSet", Observer->SetConfig.IsSet()); })
231 Вызывает It("should be able to receive offers with no player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "offer", "sdp": "sdp goes here" })"); if (TestTrue("SDP IsSet", Observer->SetSDP.IsSet())) { TestEqual("Offer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kOffer); TestFalse("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet()); TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here"); } })
242 Вызывает It("should be able to receive offers with a player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "offer", "playerId": "101", "sdp": "sdp goes here" })"); if (TestTrue("SDP IsSet", Observer->SetSDP.IsSet())) { TestEqual("Offer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kOffer); if (TestTrue("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet())) { TestEqual("Player id", Observer->SetSDP.GetValue().PlayerId.GetValue(), "101"); } TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here"); } })
256 Вызывает It("should be able to receive an answer", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "answer", "playerId": "102", "sdp": "sdp goes here" })"); if (TestTrue("SDP IsSet", Observer->SetSDP.IsSet())) { TestEqual("Answer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kAnswer); TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here"); if (TestTrue("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet())) { TestEqual("Player id", Observer->SetSDP.GetValue().PlayerId.GetValue(), "102"); } } })
270 Вызывает It("should be able to receive an ice candidate with no player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "iceCandidate", "candidate": { "sdpMid": "mid", "sdpMlineIndex": 10, "candidate": "sdp string" } })"); if (TestTrue("Ice Candidate IsSet", Observer->SetIceCandidate.IsSet())) { TestEqual("sdp mid", Observer->SetIceCandidate.GetValue().SdpMid, "mid"); TestEqual("sdp mline index", Observer->SetIceCandidate.GetValue().SdpMLineIndex, 10); TestEqual("sdp value", Observer->SetIceCandidate.GetValue().SDP, "sdp string"); TestFalse("PlayerId IsSet", Observer->SetIceCandidate.GetValue().PlayerId.IsSet()); } })
282 Вызывает It("should be able to receive an ice candidate with a player id", [this]() { // Simulate the signalling server sending this message to the application WebSocket->OnMessage().Broadcast(R"({ "type": "iceCandidate", "playerId": "103", "candidate": { "sdpMid": "mid", "sdpMlineIndex": 10, "candidate": "sdp string" } })"); if (TestTrue("Ice Candidate IsSet", Observer->SetIceCandidate.IsSet())) { TestEqual("sdp mid", Observer->SetIceCandidate.GetValue().SdpMid, "mid"); TestEqual("sdp mline index", Observer->SetIceCandidate.GetValue().SdpMLineIndex, 10); TestEqual("sdp value", Observer->SetIceCandidate.GetValue().SDP, "sdp string"); if (TestTrue("Player id IsSet", Observer->SetIceCandidate.GetValue().PlayerId.IsSet())) { TestEqual("Player id", Observer->SetIceCandidate.GetValue().PlayerId.GetValue(), "103"); } } })
```

<a id="sym-464080"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 165 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0302()
```

Лямбда AST · строки 165–174

```
165 Захват лямбды — [this]
166 Записывает в Observer значение MakeShared<FMockConnectionObserver>()
167 Записывает в WebSocket значение MakeShared<FMockWebSocket>()
169 Записывает в SignallingServerConnection значение MakeUnique<FPixelStreamingSignallingConnection>(Observer, ServerID, WebSocket)
170 Вызывает SignallingServerConnection->TryConnect("Fake Url")
171 Записывает в OnMessageDelegateHandle значение WebSocket->OnMessageSent().AddLambda([this](const FString& message) { OnMessageReceived(message); })
```

<a id="sym-464081"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0302::__anon491602da0402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 171 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0302::__anon491602da0402(const FString& message)
```

Лямбда AST · строки 171–173

```
171 Захват лямбды — [this]
172 Вызывает OnMessageReceived(message)
```

<a id="sym-464082"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 176 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0502()
```

Лямбда AST · строки 176–180

```
176 Захват лямбды — [this]
177 Вызывает LastJsonMsg.Reset()
178 Вызывает WebSocket->OnMessageSent().Remove(OnMessageDelegateHandle)
179 Вызывает SignallingServerConnection.Reset()
```

<a id="sym-464083"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 183 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0602()
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [this]
184 Вызывает TestTrue("Connected", SignallingServerConnection->IsConnected())
```

<a id="sym-464084"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 187 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0702()
```

Лямбда AST · строки 187–192

```
187 Захват лямбды — [this]
191 Вызывает SignallingServerConnection->SendOffer(MockPlayerId, MockSDP)
```

<a id="sym-464085"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0802

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 194 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0802()
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — [this]
195 Вызывает SignallingServerConnection->SendAnswer(MockSDP)
```

<a id="sym-464086"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0902

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 198 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0902()
```

Лямбда AST · строки 198–200

```
198 Захват лямбды — [this]
199 Вызывает SignallingServerConnection->SendAnswer(MockPlayerId, MockSDP)
```

<a id="sym-464087"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0a02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 202 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0a02()
```

Лямбда AST · строки 202–204

```
202 Захват лямбды — [this]
203 Вызывает SignallingServerConnection->SendIceCandidate(MockCandidate)
```

<a id="sym-464088"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0b02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 206 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0b02()
```

Лямбда AST · строки 206–208

```
206 Захват лямбды — [this]
207 Вызывает SignallingServerConnection->SendIceCandidate(MockPlayerId, MockCandidate)
```

<a id="sym-464089"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0c02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 210 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0c02()
```

Лямбда AST · строки 210–212

```
210 Захват лямбды — [this]
211 Вызывает SignallingServerConnection->SendDisconnectPlayer(MockPlayerId, "No Reason")
```

<a id="sym-464090"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0d02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 214 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0d02()
```

Лямбда AST · строки 214–216

```
214 Захват лямбды — [this]
215 Вызывает SignallingServerConnection->SendMessage(R"({ "type": "custom message"})")
```

<a id="sym-464091"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0e02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 218 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0e02()
```

Лямбда AST · строки 218–223

```
218 Захват лямбды — [this]
220 Вызывает WebSocket->OnMessage().Broadcast(R"({"type" : "identify"})")
221 Вызывает TestEqual("Type", LastJsonMsg->GetStringField(TEXT("type")), "endpointId")
222 Вызывает TestEqual("Id", LastJsonMsg->GetStringField(TEXT("id")), ServerID)
```

<a id="sym-464092"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0f02

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 225 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da0f02()
```

Лямбда AST · строки 225–229

```
225 Захват лямбды — [this]
227 Вызывает WebSocket->OnMessage().Broadcast(R"({ "type": "config", "peerConnectionOptions": {} })")
228 Вызывает TestTrue("Config IsSet", Observer->SetConfig.IsSet())
```

<a id="sym-464093"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1002

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 231 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1002()
```

Лямбда AST · строки 231–240

```
231 Захват лямбды — [this]
233 Вызывает WebSocket->OnMessage().Broadcast(R"({ "type": "offer", "sdp": "sdp goes here" })")
234 Если (TestTrue("SDP IsSet", Observer->SetSDP.IsSet()))
236   Вызывает TestEqual("Offer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kOffer)
237   Вызывает TestFalse("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet())
238   Вызывает TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here")
```

<a id="sym-464094"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 242 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1102()
```

Лямбда AST · строки 242–254

```
242 Захват лямбды — [this]
244 Вызывает WebSocket->OnMessage().Broadcast(R"({ "type": "offer", "playerId": "101", "sdp": "sdp goes here" })")
245 Если (TestTrue("SDP IsSet", Observer->SetSDP.IsSet()))
247   Вызывает TestEqual("Offer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kOffer)
248   Если (TestTrue("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet()))
250     Вызывает TestEqual("Player id", Observer->SetSDP.GetValue().PlayerId.GetValue(), "101")
252   Вызывает TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here")
```

<a id="sym-464095"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 256 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1202()
```

Лямбда AST · строки 256–268

```
256 Захват лямбды — [this]
258 Вызывает WebSocket->OnMessage().Broadcast(R"({ "type": "answer", "playerId": "102", "sdp": "sdp goes here" })")
259 Если (TestTrue("SDP IsSet", Observer->SetSDP.IsSet()))
261   Вызывает TestEqual("Answer type", Observer->SetSDP.GetValue().Type, webrtc::SdpType::kAnswer)
262   Вызывает TestEqual("SDP value", Observer->SetSDP.GetValue().SDP, "sdp goes here")
263   Если (TestTrue("Player id IsSet", Observer->SetSDP.GetValue().PlayerId.IsSet()))
265     Вызывает TestEqual("Player id", Observer->SetSDP.GetValue().PlayerId.GetValue(), "102")
```

<a id="sym-464096"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 270 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1302()
```

Лямбда AST · строки 270–280

```
270 Захват лямбды — [this]
272 Вызывает WebSocket->OnMessage().Broadcast(R"({ "type": "iceCandidate", "candidate": { "sdpMid": "mid", "sdpMlineIndex": 10, "candidate": "sdp string" } })")
273 Если (TestTrue("Ice Candidate IsSet", Observer->SetIceCandidate.IsSet()))
275   Вызывает TestEqual("sdp mid", Observer->SetIceCandidate.GetValue().SdpMid, "mid")
276   Вызывает TestEqual("sdp mline index", Observer->SetIceCandidate.GetValue().SdpMLineIndex, 10)
277   Вызывает TestEqual("sdp value", Observer->SetIceCandidate.GetValue().SDP, "sdp string")
278   Вызывает TestFalse("PlayerId IsSet", Observer->SetIceCandidate.GetValue().PlayerId.IsSet())
```

<a id="sym-464097"></a>

## __anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 282 · function

```
__anon491602da0111::END_DEFINE_SPEC::__anon491602da0202::__anon491602da1402()
```

Лямбда AST · строки 282–295

```
282 Захват лямбды — [this]
284 Вызывает WebSocket->OnMessage().Broadcast(R"({ "type": "iceCandidate", "playerId": "103", "candidate": { "sdpMid": "mid", "sdpMlineIndex": 10, "candidate": "sdp string" } })")
285 Если (TestTrue("Ice Candidate IsSet", Observer->SetIceCandidate.IsSet()))
287   Вызывает TestEqual("sdp mid", Observer->SetIceCandidate.GetValue().SdpMid, "mid")
288   Вызывает TestEqual("sdp mline index", Observer->SetIceCandidate.GetValue().SdpMLineIndex, 10)
289   Вызывает TestEqual("sdp value", Observer->SetIceCandidate.GetValue().SDP, "sdp string")
290   Если (TestTrue("Player id IsSet", Observer->SetIceCandidate.GetValue().PlayerId.IsSet()))
292     Вызывает TestEqual("Player id", Observer->SetIceCandidate.GetValue().PlayerId.GetValue(), "103")
```

<a id="sym-464098"></a>

## __anon491602da0111::FSignallingServerConnectionSpec::OnMessageReceived

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/SignallingServerConnectionTests.cpp, строка 300 · function

```
void __anon491602da0111::FSignallingServerConnectionSpec::OnMessageReceived(const FString & Response)
```

AST · строки 300–304

```
302 Объявляет — const auto JsonReader = TJsonReaderFactory<TCHAR>::Create(Response);
303 Вызывает TestTrue("Deserialised JsonMsg", FJsonSerializer::Deserialize(JsonReader, LastJsonMsg))
```

<a id="sym-464099"></a>

## UE::PixelStreaming::TestUtils::NextStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 16 · function

```
int32 UE::PixelStreaming::TestUtils::NextStreamerPort()
```

AST · строки 16–22

```
19 Объявляет — static int NextStreamerPort = 49152;
20 Записывает в NextStreamerPort значение GetNextAvailablePort(NextStreamerPort)
21 Возвращает NextStreamerPort++
```

<a id="sym-464100"></a>

## UE::PixelStreaming::TestUtils::NextPlayerPort

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 24 · function

```
int32 UE::PixelStreaming::TestUtils::NextPlayerPort()
```

AST · строки 24–30

```
27 Объявляет — static int NextPlayerPort = 57344;
28 Записывает в NextPlayerPort значение GetNextAvailablePort(NextPlayerPort)
29 Возвращает NextPlayerPort++
```

<a id="sym-464101"></a>

## UE::PixelStreaming::FWaitSeconds::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 34 · function

```
bool UE::PixelStreaming::FWaitSeconds::Update()
```

AST · строки 34–42

```
36 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
37 Если (DeltaTime > WaitSeconds)
39   Возвращает true
41 Возвращает false
```

<a id="sym-464102"></a>

## UE::PixelStreaming::FSendSolidColorFrame::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 44 · function

```
bool UE::PixelStreaming::FSendSolidColorFrame::Update()
```

AST · строки 44–67

```
46 Объявляет — TSharedPtr<FPixelCaptureBufferI420> Buffer = MakeShared<FPixelCaptureBufferI420>(FrameConfig.Width, FrameConfig.Height);
48 Объявляет — uint8_t* yData = Buffer->GetMutableDataY();
49 Объявляет — uint8_t* uData = Buffer->GetMutableDataU();
50 Объявляет — uint8_t* vData = Buffer->GetMutableDataV();
51 Цикл — for (int y = 0; y < Buffer->GetHeight(); ++y)
53   Цикл — for (int x = 0; x < Buffer->GetWidth(); ++x)
55     Объявляет — const int x2 = x / 2;
56     Объявляет — const int y2 = y / 2;
58     Записывает в yData[x + (y * Buffer->GetStrideY())] значение FrameConfig.Y
59     Записывает в uData[x2 + (y2 * Buffer->GetStrideUV())] значение FrameConfig.U
60     Записывает в vData[x2 + (y2 * Buffer->GetStrideUV())] значение FrameConfig.V
64 Объявляет — FPixelCaptureInputFrameI420 Frame(Buffer);
65 Вызывает VideoInput->OnFrame(Frame)
66 Возвращает true
```

<a id="sym-464103"></a>

## UE::PixelStreaming::FSendDataChannelMessageToPlayer::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 69 · function

```
bool UE::PixelStreaming::FSendDataChannelMessageToPlayer::Update()
```

AST · строки 69–73

```
71 Вызывает Streamer->SendPlayerMessage(Id, Body)
72 Возвращает true
```

<a id="sym-464104"></a>

## UE::PixelStreaming::FSendDataChannelMessageToStreamer::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 75 · function

```
bool UE::PixelStreaming::FSendDataChannelMessageToStreamer::Update()
```

AST · строки 75–87

```
77 Вызывает UE_LOGF(LogPixelStreaming, Log, "SendDataChannelMessageToStreamer: %d, %ls", Id, *Body)
78 Если (!Player->DataChannel)
80   Вызывает UE_LOGF(LogPixelStreaming, Error, "No DataChannel on player.")
82 Иначе
84   Вызывает Player->DataChannel->SendMessage(Id, Body)
86 Возвращает true
```

<a id="sym-464105"></a>

## UE::PixelStreaming::FSendCustomMessageToStreamer::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 89 · function

```
bool UE::PixelStreaming::FSendCustomMessageToStreamer::Update()
```

AST · строки 89–101

```
91 Вызывает UE_LOGF(LogPixelStreaming, Log, "SendDataChannelMessageToStreamer: %d, %d", Id, Body)
92 Если (!Player->DataChannel)
94   Вызывает UE_LOGF(LogPixelStreaming, Error, "No DataChannel on player.")
96 Иначе
98   Вызывает Player->DataChannel->SendMessage(Id, Body)
100 Возвращает true
```

<a id="sym-464106"></a>

## UE::PixelStreaming::FWaitForFrameReceived::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 103 · function

```
bool UE::PixelStreaming::FWaitForFrameReceived::Update()
```

AST · строки 103–168

```
105 Если (VideoSink && VideoSink->HasReceivedFrame())
107   Вызывает UE_LOGF(LogPixelStreaming, Log, "Successfully received streamed frame.")
111   Объявляет — FString WidthTestString = FString::Printf(TEXT("Expected frame res=%dx%d, actual res=%dx%d"), FrameConfig.Width, FrameConfig.Height, VideoSink->GetReceivedWidth(), VideoSink->GetReceivedHeight());
117   Если (FrameConfig.Width != VideoSink->GetReceivedWidth() || FrameConfig.Height != VideoSink->GetReceivedHeight())
119     Вызывает UE_LOGF(LogPixelStreaming, Error, "%ls", *WidthTestString)
121   Иначе
123     Вызывает UE_LOGF(LogPixelStreaming, Log, "%ls", *WidthTestString)
128   Объявляет — rtc::scoped_refptr<webrtc::VideoFrameBuffer> Buffer = VideoSink->GetReceivedBuffer();
129   Объявляет — const webrtc::I420BufferInterface* I420Buffer = Buffer->GetI420();
132   Объявляет — FString PixelTestString = FString::Printf(TEXT("Expected solid color frame.| Expect: Y=%d, Actual: Y=%d | Expected: U=%d, Actual: U=%d | Expected: V=%d, Actual: V=%d"), FrameConfig.Y, *I420Buffer->DataY(), FrameConfig.U, *I420Buffer->DataU(), FrameConfig.V, *I420Buffer->DataV());
140   Объявляет — const int YDelta = FMath::Max(FrameConfig.Y, *I420Buffer->DataY()) - FMath::Min(FrameConfig.Y, *I420Buffer->DataY());
141   Объявляет — const int UDelta = FMath::Max(FrameConfig.U, *I420Buffer->DataU()) - FMath::Min(FrameConfig.U, *I420Buffer->DataU());
142   Объявляет — const int VDelta = FMath::Max(FrameConfig.V, *I420Buffer->DataV()) - FMath::Min(FrameConfig.V, *I420Buffer->DataV());
143   Объявляет — const int Tolerance = 5;
146   Если (YDelta > Tolerance || UDelta > Tolerance || VDelta > Tolerance)
148     Вызывает UE_LOGF(LogPixelStreaming, Error, "%ls", *PixelTestString)
150   Иначе
152     Вызывает UE_LOGF(LogPixelStreaming, Log, "%ls", *PixelTestString)
156   Вызывает VideoSink->ResetReceivedFrame()
158   Возвращает true
161 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
162 Если (DeltaTime > TimeoutSeconds)
164   Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting to receive a frame of video through the video sink.")
165   Возвращает true
167 Возвращает false
```

<a id="sym-464107"></a>

## UE::PixelStreaming::FWaitForICEConnectedOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 170 · function

```
bool UE::PixelStreaming::FWaitForICEConnectedOrTimeout::Update()
```

AST · строки 170–190

```
173 Если (!OutPlayer->IsSignallingConnected())
175   Вызывает UE_LOGF(LogPixelStreaming, Error, "Early exiting waiting for ICE connected as player is not connected to signalling server.")
176   Возвращает true
179 Если (OutPlayer)
181   Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
182   Если (DeltaTime > TimeoutSeconds)
184     Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for RTC connection between streamer and player.")
185     Возвращает true
187   Возвращает OutPlayer->Completed
189 Возвращает true
```

<a id="sym-464108"></a>

## UE::PixelStreaming::FWaitForDataChannelOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 192 · function

```
bool UE::PixelStreaming::FWaitForDataChannelOrTimeout::Update()
```

AST · строки 192–212

```
195 Если (!OutPlayer->IsSignallingConnected())
197   Вызывает UE_LOGF(LogPixelStreaming, Error, "Early exiting waiting for data channel as player is not connected to signalling server.")
198   Возвращает true
201 Если (OutPlayer)
203   Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
204   Если (DeltaTime > TimeoutSeconds)
206     Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for data channel between streamer and player.")
207     Возвращает true
209   Возвращает OutPlayer->HaveDataChannel
211 Возвращает true
```

<a id="sym-464109"></a>

## UE::PixelStreaming::FWaitForStreamerConnectedOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 214 · function

```
bool UE::PixelStreaming::FWaitForStreamerConnectedOrTimeout::Update()
```

AST · строки 214–229

```
216 Если (OutStreamer->IsSignallingConnected())
218   Вызывает UE_LOGF(LogPixelStreaming, Log, "Streamer connected to signalling server.")
219   Возвращает true
222 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
223 Если (DeltaTime > TimeoutSeconds)
225   Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for streamer to connect to signalling server.")
226   Возвращает true
228 Возвращает false
```

<a id="sym-464110"></a>

## UE::PixelStreaming::FConnectPlayerAfterStreamerConnectedOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 231 · function

```
bool UE::PixelStreaming::FConnectPlayerAfterStreamerConnectedOrTimeout::Update()
```

AST · строки 231–247

```
233 Если (OutStreamer->IsSignallingConnected())
235   Вызывает UE_LOGF(LogPixelStreaming, Log, "Streamer connected to signalling server. Attempting to connect player...")
236   Вызывает OutPlayer->Connect(PlayerPort)
237   Возвращает true
240 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
241 Если (DeltaTime > TimeoutSeconds)
243   Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for streamer to connect to signalling server.")
244   Возвращает true
246 Возвращает false
```

<a id="sym-464111"></a>

## UE::PixelStreaming::FWaitForPlayerConnectedOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 249 · function

```
bool UE::PixelStreaming::FWaitForPlayerConnectedOrTimeout::Update()
```

AST · строки 249–264

```
251 Если (OutPlayer->IsSignallingConnected())
253   Вызывает UE_LOGF(LogPixelStreaming, Log, "Player connected to signalling server.")
254   Возвращает true
257 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
258 Если (DeltaTime > TimeoutSeconds)
260   Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for player to connect to signalling server.")
261   Возвращает true
263 Возвращает false
```

<a id="sym-464112"></a>

## UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 266 · function

```
bool UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::Update()
```

AST · строки 266–275

```
268 Объявляет — double DeltaTime = FPlatformTime::Seconds() - StartTime;
269 Если (DeltaTime > TimeoutSeconds)
271   Вызывает UE_LOGF(LogPixelStreaming, Error, "Timed out waiting for a datachannel message.")
272   Возвращает true
274 Возвращает *bComplete.Get()
```

<a id="sym-464113"></a>

## UE::PixelStreaming::FCheckTransceivers::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 277 · function

```
bool UE::PixelStreaming::FCheckTransceivers::Update()
```

AST · строки 277–306

```
279 Если (!Streamer)
281   Вызывает UE_LOGF(LogPixelStreaming, Error, "Streamer is invalid!")
282   Возвращает true
285 Объявляет — FStreamer* StreamerPtr = (FStreamer*)Streamer.Get();
287 Объявляет — bool bTransceiverExists = false;
288 Объявляет — const TFunction<void(rtc::scoped_refptr<webrtc::RtpTransceiverInterface>)> TranceiverFunc = [&bTransceiverExists = bTransceiverExists, this](rtc::scoped_refptr<webrtc::RtpTransceiverInterface> Transceiver) { bTransceiverExists |= CheckFunc(Transceiver); };
293 Объявляет — const TFunction<void(FPixelStreamingPlayerId, FPlayerContext)> PlayerFunc = [&TranceiverFunc = TranceiverFunc, this](FPixelStreamingPlayerId PlayerId, FPlayerContext PlayerContext) { PlayerContext.PeerConnection->ForEachTransceiver(TranceiverFunc); };
298 Вызывает StreamerPtr->ForEachPlayer(PlayerFunc)
300 Если (!bTransceiverExists)
302   Вызывает UE_LOGF(LogPixelStreaming, Error, "Transceivers don't exist!")
305 Возвращает true
```

<a id="sym-464114"></a>

## UE::PixelStreaming::FCheckTransceivers::Update::__anonf7b013090102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 289 · function

```
UE::PixelStreaming::FCheckTransceivers::Update::__anonf7b013090102(rtc::scoped_refptr<webrtc::RtpTransceiverInterface> Transceiver)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [&bTransceiverExists = bTransceiverExists, this]
290 Обновляет bTransceiverExists операцией |= с CheckFunc(Transceiver)
```

<a id="sym-464115"></a>

## UE::PixelStreaming::FCheckTransceivers::Update::__anonf7b013090202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 294 · function

```
UE::PixelStreaming::FCheckTransceivers::Update::__anonf7b013090202(FPixelStreamingPlayerId PlayerId, FPlayerContext PlayerContext)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [&TranceiverFunc = TranceiverFunc, this]
295 Вызывает PlayerContext.PeerConnection->ForEachTransceiver(TranceiverFunc)
```

<a id="sym-464116"></a>

## UE::PixelStreaming::FCleanupAll::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 308 · function

```
bool UE::PixelStreaming::FCleanupAll::Update()
```

AST · строки 308–328

```
310 Если (OutPlayer)
312   Вызывает OutPlayer->Disconnect(TEXT("Cleaning up tests"))
313   Вызывает OutPlayer.Reset()
316 Если (OutStreamer)
318   Вызывает OutStreamer->StopStreaming()
319   Вызывает OutStreamer.Reset()
322 Если (OutSignallingServer)
324   Вызывает OutSignallingServer->Stop()
325   Вызывает OutSignallingServer.Reset()
327 Возвращает true
```

<a id="sym-464117"></a>

## UE::PixelStreaming::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 332 · function

```
void UE::PixelStreaming::SetCodec(EPixelStreamingCodec Codec,bool bUseComputeShaders)
```

AST · строки 332–339

```
335 Вызывает UE::PixelStreaming::DoOnGameThreadAndWait(MAX_uint32, [Codec, bUseComputeShaders]() { Settings::SetCodec(Codec); Settings::CVarPixelStreamingVPXUseCompute->Set(bUseComputeShaders, ECVF_SetByCode); })
```

<a id="sym-464118"></a>

## UE::PixelStreaming::SetCodec::__anonf7b013090302

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 335 · function

```
UE::PixelStreaming::SetCodec::__anonf7b013090302()
```

Лямбда AST · строки 335–338

```
335 Захват лямбды — [Codec, bUseComputeShaders]
336 Вызывает Settings::SetCodec(Codec)
337 Вызывает Settings::CVarPixelStreamingVPXUseCompute->Set(bUseComputeShaders, ECVF_SetByCode)
```

<a id="sym-464119"></a>

## UE::PixelStreaming::SetDisableTransmitAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 341 · function

```
void UE::PixelStreaming::SetDisableTransmitAudio(bool bDisableTransmitAudio)
```

AST · строки 341–347

```
344 Вызывает UE::PixelStreaming::DoOnGameThreadAndWait(MAX_uint32, [bDisableTransmitAudio]() { Settings::CVarPixelStreamingWebRTCDisableTransmitAudio->Set(bDisableTransmitAudio, ECVF_SetByCode); })
```

<a id="sym-464120"></a>

## UE::PixelStreaming::SetDisableTransmitAudio::__anonf7b013090402

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 344 · function

```
UE::PixelStreaming::SetDisableTransmitAudio::__anonf7b013090402()
```

Лямбда AST · строки 344–346

```
344 Захват лямбды — [bDisableTransmitAudio]
345 Вызывает Settings::CVarPixelStreamingWebRTCDisableTransmitAudio->Set(bDisableTransmitAudio, ECVF_SetByCode)
```

<a id="sym-464121"></a>

## UE::PixelStreaming::SetDisableReceiveAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 349 · function

```
void UE::PixelStreaming::SetDisableReceiveAudio(bool bDisableReceiveAudio)
```

AST · строки 349–355

```
352 Вызывает UE::PixelStreaming::DoOnGameThreadAndWait(MAX_uint32, [bDisableReceiveAudio]() { Settings::CVarPixelStreamingWebRTCDisableReceiveAudio->Set(bDisableReceiveAudio, ECVF_SetByCode); })
```

<a id="sym-464122"></a>

## UE::PixelStreaming::SetDisableReceiveAudio::__anonf7b013090502

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 352 · function

```
UE::PixelStreaming::SetDisableReceiveAudio::__anonf7b013090502()
```

Лямбда AST · строки 352–354

```
352 Захват лямбды — [bDisableReceiveAudio]
353 Вызывает Settings::CVarPixelStreamingWebRTCDisableReceiveAudio->Set(bDisableReceiveAudio, ECVF_SetByCode)
```

<a id="sym-464123"></a>

## UE::PixelStreaming::SetDisableTransmitVideo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 357 · function

```
void UE::PixelStreaming::SetDisableTransmitVideo(bool bDisableTransmitVideo)
```

AST · строки 357–363

```
360 Вызывает UE::PixelStreaming::DoOnGameThreadAndWait(MAX_uint32, [bDisableTransmitVideo]() { Settings::CVarPixelStreamingWebRTCDisableTransmitVideo->Set(bDisableTransmitVideo, ECVF_SetByCode); })
```

<a id="sym-464124"></a>

## UE::PixelStreaming::SetDisableTransmitVideo::__anonf7b013090602

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 360 · function

```
UE::PixelStreaming::SetDisableTransmitVideo::__anonf7b013090602()
```

Лямбда AST · строки 360–362

```
360 Захват лямбды — [bDisableTransmitVideo]
361 Вызывает Settings::CVarPixelStreamingWebRTCDisableTransmitVideo->Set(bDisableTransmitVideo, ECVF_SetByCode)
```

<a id="sym-464125"></a>

## UE::PixelStreaming::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 365 · function

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::CreateStreamer(int StreamerPort)
```

AST · строки 365–376

```
367 Объявляет — FString StreamerName("Mock Streamer");
368 Объявляет — TSharedPtr<IPixelStreamingStreamer> OutStreamer = IPixelStreamingModule::Get().CreateStreamer(StreamerName);
369 Вызывает OutStreamer->SetVideoInput(FPixelStreamingVideoInputBackBuffer::Create())
370 Вызывает OutStreamer->SetSignallingServerURL(FString::Printf(TEXT("ws://127.0.0.1:%d"), StreamerPort))
372 Объявляет — TSharedPtr<IPixelStreamingSignallingConnection> SignallingConnection = MakeShared<FPixelStreamingSignallingConnection>(OutStreamer->GetSignallingConnectionObserver().Pin(), StreamerName);
373 Вызывает SignallingConnection->SetAutoReconnect(true)
374 Вызывает OutStreamer->SetSignallingConnection(SignallingConnection)
375 Возвращает OutStreamer
```

<a id="sym-464126"></a>

## UE::PixelStreaming::CreatePlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 378 · function

```
TSharedPtr<FMockPlayer> UE::PixelStreaming::CreatePlayer(FMockPlayer::EMode OfferMode)
```

AST · строки 378–390

```
380 Объявляет — TSharedPtr<FMockPlayer> OutPlayer = MakeShared<FMockPlayer>();
383 Записывает в OutPlayer->SignallingServerConnection значение MakeUnique<FPixelStreamingSignallingConnection>(OutPlayer, TEXT("FMockPlayer"))
384 Вызывает UE::PixelStreaming::DoOnGameThreadAndWait(MAX_uint32, []() { Settings::CVarPixelStreamingSuppressICECandidateErrors->Set(true, ECVF_SetByCode); })
388 Вызывает OutPlayer->SetMode(OfferMode)
389 Возвращает OutPlayer
```

<a id="sym-464127"></a>

## UE::PixelStreaming::CreatePlayer::__anonf7b013090702

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 384 · function

```
UE::PixelStreaming::CreatePlayer::__anonf7b013090702()
```

Лямбда AST · строки 384–386

```
384 Захват лямбды — []
385 Вызывает Settings::CVarPixelStreamingSuppressICECandidateErrors->Set(true, ECVF_SetByCode)
```

<a id="sym-464128"></a>

## UE::PixelStreaming::CreateSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 392 · function

```
TSharedPtr<UE::PixelStreamingServers::IServer> UE::PixelStreaming::CreateSignallingServer(int StreamerPort,int PlayerPort,bool bCreateLegacySignallingServer)
```

AST · строки 392–406

```
395 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> OutSignallingServer = bCreateLegacySignallingServer ? UE::PixelStreamingServers::MakeLegacySignallingServer() : UE::PixelStreamingServers::MakeSignallingServer();
397 Объявляет — UE::PixelStreamingServers::FLaunchArgs LaunchArgs;
398 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--StreamerPort=%d --HttpPort=%d"), StreamerPort, PlayerPort)
399 Объявляет — bool bLaunchedSignallingServer = OutSignallingServer->Launch(LaunchArgs);
400 Если (!bLaunchedSignallingServer)
402   Вызывает UE_LOGF(LogPixelStreaming, Error, "Failed to launch signalling server.")
404 Вызывает UE_LOGF(LogPixelStreaming, Log, "Signalling server launched=%ls", bLaunchedSignallingServer ? TEXT("true") : TEXT("false"))
405 Возвращает OutSignallingServer
```

<a id="sym-464129"></a>

## UE::PixelStreaming::CreateSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 408 · function

```
TSharedPtr<UE::PixelStreamingServers::IServer> UE::PixelStreaming::CreateSignallingServer(int StreamerPort,int PlayerPort)
```

Возвращает результат CreateSignallingServer с аргументами StreamerPort, PlayerPort, false /*bCreateLegacySignallingServer*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает CreateSignallingServer(StreamerPort, PlayerPort, false /*bCreateLegacySignallingServer*/)
```

<a id="sym-464130"></a>

## UE::PixelStreaming::CreateLegacySignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.cpp, строка 413 · function

```
TSharedPtr<UE::PixelStreamingServers::IServer> UE::PixelStreaming::CreateLegacySignallingServer(int StreamerPort,int PlayerPort)
```

Возвращает результат CreateSignallingServer с аргументами StreamerPort, PlayerPort, true /*bCreateLegacySignallingServer*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает CreateSignallingServer(StreamerPort, PlayerPort, true /*bCreateLegacySignallingServer*/)
```

<a id="sym-464131"></a>

## UE::PixelStreaming::TestUtils::NextStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 17 · prototype

```
int32 UE::PixelStreaming::TestUtils::NextStreamerPort()
```

[Разбор связанной реализации](symbols-0465.md#sym-464099)

<a id="sym-464132"></a>

## UE::PixelStreaming::TestUtils::NextPlayerPort

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 18 · prototype

```
int32 UE::PixelStreaming::TestUtils::NextPlayerPort()
```

[Разбор связанной реализации](symbols-0465.md#sym-464100)

<a id="sym-464133"></a>

## UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 25 · function

```
UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout(double InTimeoutSeconds,TSharedPtr<FMockPlayer> InPlayer,TFunction<void (uint8,const webrtc::DataBuffer &)> & InCallback,TSharedPtr<bool> InbComplete)
```

AST · строки 25–34

```
26 Инициализирует — : TimeoutSeconds(InTimeoutSeconds) , Player(InPlayer) , Callback(InCallback) , bComplete(InbComplete)
31 Записывает в MessageReceivedHandle значение Player->OnMessageReceived.AddLambda([this](uint8 Type, const webrtc::DataBuffer& RawBuffer) { (Callback)(Type, RawBuffer); })
```

<a id="sym-464134"></a>

## UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout::__anon645ee5ee0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 31 · function

```
UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::FWaitForDataChannelMessageOrTimeout::__anon645ee5ee0102(uint8 Type, const webrtc::DataBuffer& RawBuffer)
```

Лямбда AST · строки 31–33

```
31 Захват лямбды — [this]
32 Вызывает (Callback)(Type, RawBuffer)
```

<a id="sym-464135"></a>

## UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::~FWaitForDataChannelMessageOrTimeout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 36 · function

```
UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::~FWaitForDataChannelMessageOrTimeout()
```

Передаёт управление Player->OnMessageReceived.Remove с аргументами MessageReceivedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Player->OnMessageReceived.Remove(MessageReceivedHandle)
```

<a id="sym-464136"></a>

## UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 40 · prototype

```
bool UE::PixelStreaming::FWaitForDataChannelMessageOrTimeout::Update()
```

[Разбор связанной реализации](symbols-0465.md#sym-464112)

<a id="sym-464137"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 49 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitSeconds,double,WaitSeconds)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-464138"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 50 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FSendDataChannelMessageToPlayer,TSharedPtr<IPixelStreamingStreamer>,Streamer,uint8,Id,const FString,Body)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464139"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 51 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FSendDataChannelMessageToStreamer,TSharedPtr<FMockPlayer>,Player,uint8,Id,const FString,Body)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464140"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 52 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FSendCustomMessageToStreamer,TSharedPtr<FMockPlayer>,Player,uint8,Id,uint16,Body)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464141"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 53 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FSendSolidColorFrame,TSharedPtr<FPixelStreamingVideoInputI420>,VideoInput,FMockVideoFrameConfig,FrameConfig)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-464142"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 54 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FWaitForFrameReceived,double,TimeoutSeconds,TSharedPtr<FMockVideoSink>,VideoSink,FMockVideoFrameConfig,FrameConfig)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464143"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 55 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FWaitForICEConnectedOrTimeout,double,TimeoutSeconds,TSharedPtr<FMockPlayer>,OutPlayer)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-464144"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 56 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FWaitForDataChannelOrTimeout,double,TimeoutSeconds,TSharedPtr<FMockPlayer>,OutPlayer)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-464145"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 57 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FWaitForStreamerConnectedOrTimeout,double,TimeoutSeconds,TSharedPtr<IPixelStreamingStreamer>,OutStreamer)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-464146"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 58 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER(FConnectPlayerAfterStreamerConnectedOrTimeout,double,TimeoutSeconds,TSharedPtr<IPixelStreamingStreamer>,OutStreamer,TSharedPtr<FMockPlayer>,OutPlayer,int,PlayerPort)
```

[Одноимённые определения макроса](macros.md#macro-417)

<a id="sym-464147"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 59 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FWaitForPlayerConnectedOrTimeout,double,TimeoutSeconds,TSharedPtr<FMockPlayer>,OutPlayer,int,PlayerPort)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464148"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 60 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCheckTransceivers,TSharedPtr<IPixelStreamingStreamer>,Streamer,const TFunction<bool (rtc::scoped_refptr<webrtc::RtpTransceiverInterface>)>,CheckFunc)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-464149"></a>

## UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 61 · prototype

```
UE::PixelStreaming::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FCleanupAll,TSharedPtr<UE::PixelStreamingServers::IServer>,OutSignallingServer,TSharedPtr<IPixelStreamingStreamer>,OutStreamer,TSharedPtr<FMockPlayer>,OutPlayer)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-464150"></a>

## UE::PixelStreaming::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 63 · prototype

```
TSharedPtr<IPixelStreamingStreamer> UE::PixelStreaming::CreateStreamer(int StreamerPort)
```

[Разбор связанной реализации](symbols-0465.md#sym-464125)

<a id="sym-464151"></a>

## UE::PixelStreaming::CreatePlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 64 · prototype

```
TSharedPtr<FMockPlayer> UE::PixelStreaming::CreatePlayer(FMockPlayer::EMode OfferMode)
```

[Разбор связанной реализации](symbols-0465.md#sym-464126)

<a id="sym-464152"></a>

## UE::PixelStreaming::CreateSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 65 · prototype

```
TSharedPtr<UE::PixelStreamingServers::IServer> UE::PixelStreaming::CreateSignallingServer(int StreamerPort,int PlayerPort)
```

[Разбор связанной реализации](symbols-0465.md#sym-464129)

<a id="sym-464153"></a>

## UE::PixelStreaming::CreateLegacySignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 66 · prototype

```
TSharedPtr<UE::PixelStreamingServers::IServer> UE::PixelStreaming::CreateLegacySignallingServer(int StreamerPort,int PlayerPort)
```

[Разбор связанной реализации](symbols-0465.md#sym-464130)

<a id="sym-464154"></a>

## UE::PixelStreaming::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 67 · prototype

```
void UE::PixelStreaming::SetCodec(EPixelStreamingCodec Codec,bool bUseComputeShaders)
```

[Разбор связанной реализации](symbols-0465.md#sym-464117)

<a id="sym-464155"></a>

## UE::PixelStreaming::SetDisableTransmitAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 68 · prototype

```
void UE::PixelStreaming::SetDisableTransmitAudio(bool bDisableTransmitAudio)
```

[Разбор связанной реализации](symbols-0465.md#sym-464119)

<a id="sym-464156"></a>

## UE::PixelStreaming::SetDisableReceiveAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 69 · prototype

```
void UE::PixelStreaming::SetDisableReceiveAudio(bool bDisableReceiveAudio)
```

[Разбор связанной реализации](symbols-0465.md#sym-464121)

<a id="sym-464157"></a>

## UE::PixelStreaming::SetDisableTransmitVideo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/TestUtils.h, строка 70 · prototype

```
void UE::PixelStreaming::SetDisableTransmitVideo(bool bDisableTransmitVideo)
```

[Разбор связанной реализации](symbols-0465.md#sym-464123)

<a id="sym-464158"></a>

## UE::PixelStreaming::FVP8FrameReceivedTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP8Tests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP8FrameReceivedTest,"System.Plugins.PixelStreaming.FVP8FrameReceivedTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP8FrameReceivedTest::RunTest(const FString & Parameters)
```

AST · строки 10–15

```
12 Вызывает SetCodec(EPixelStreamingCodec::VP8, false /*bUseComputeShader*/)
13 Вызывает DoFrameReceiveTest()
14 Возвращает true
```

<a id="sym-464159"></a>

## UE::PixelStreaming::FVP8ComputeShaderFrameReceivedTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP8Tests.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP8ComputeShaderFrameReceivedTest,"System.Plugins.PixelStreaming.FVP8ComuteShaderFrameReceivedTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP8ComputeShaderFrameReceivedTest::RunTest(const FString & Parameters)
```

AST · строки 18–23

```
20 Вызывает SetCodec(EPixelStreamingCodec::VP8, true /*bUseComputeShader*/)
21 Вызывает DoFrameReceiveTest()
22 Возвращает true
```

<a id="sym-464160"></a>

## UE::PixelStreaming::FVP8FrameResizeTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP8Tests.cpp, строка 26 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP8FrameResizeTest,"System.Plugins.PixelStreaming.FVP8FrameResizeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP8FrameResizeTest::RunTest(const FString & Parameters)
```

AST · строки 26–31

```
28 Вызывает SetCodec(EPixelStreamingCodec::VP8, false /*bUseComputeShader*/)
29 Вызывает DoFrameResizeMultipleTimesTest()
30 Возвращает true
```

<a id="sym-464161"></a>

## UE::PixelStreaming::FVP8ComputeShaderFrameResizeTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP8Tests.cpp, строка 34 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP8ComputeShaderFrameResizeTest,"System.Plugins.PixelStreaming.FVP8ComputeShaderFrameResizeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP8ComputeShaderFrameResizeTest::RunTest(const FString & Parameters)
```

AST · строки 34–39

```
36 Вызывает SetCodec(EPixelStreamingCodec::VP8, true /*bUseComputeShader*/)
37 Вызывает DoFrameResizeMultipleTimesTest()
38 Возвращает true
```

<a id="sym-464162"></a>

## UE::PixelStreaming::FVP9FrameReceivedTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP9Tests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP9FrameReceivedTest,"System.Plugins.PixelStreaming.FVP9FrameReceivedTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP9FrameReceivedTest::RunTest(const FString & Parameters)
```

AST · строки 10–15

```
12 Вызывает SetCodec(EPixelStreamingCodec::VP9, false /*bUseComputeShader*/)
13 Вызывает DoFrameReceiveTest()
14 Возвращает true
```

<a id="sym-464163"></a>

## UE::PixelStreaming::FVP9ComputeShaderFrameReceivedTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP9Tests.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP9ComputeShaderFrameReceivedTest,"System.Plugins.PixelStreaming.FVP9ComuteShaderFrameReceivedTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP9ComputeShaderFrameReceivedTest::RunTest(const FString & Parameters)
```

AST · строки 18–23

```
20 Вызывает SetCodec(EPixelStreamingCodec::VP9, true /*bUseComputeShader*/)
21 Вызывает DoFrameReceiveTest()
22 Возвращает true
```

<a id="sym-464164"></a>

## UE::PixelStreaming::FVP9FrameResizeTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP9Tests.cpp, строка 26 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP9FrameResizeTest,"System.Plugins.PixelStreaming.FVP9FrameResizeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP9FrameResizeTest::RunTest(const FString & Parameters)
```

AST · строки 26–31

```
28 Вызывает SetCodec(EPixelStreamingCodec::VP9, false /*bUseComputeShader*/)
29 Вызывает DoFrameResizeMultipleTimesTest()
30 Возвращает true
```

<a id="sym-464165"></a>

## UE::PixelStreaming::FVP9ComputeShaderFrameResizeTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VP9Tests.cpp, строка 34 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVP9ComputeShaderFrameResizeTest,"System.Plugins.PixelStreaming.FVP9ComputeShaderFrameResizeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVP9ComputeShaderFrameResizeTest::RunTest(const FString & Parameters)
```

AST · строки 34–39

```
36 Вызывает SetCodec(EPixelStreamingCodec::VP9, false /*bUseComputeShader*/)
37 Вызывает DoFrameResizeMultipleTimesTest()
38 Возвращает true
```

<a id="sym-464166"></a>

## UE::PixelStreaming::FVideoSendOnlyTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VideoDirectionTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVideoSendOnlyTest,"System.Plugins.PixelStreaming.FVideoSendOnlyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVideoSendOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 12–18

```
14 Вызывает SetDisableTransmitVideo(false)
15 Вызывает DoDirectionTest(cricket::MediaType::MEDIA_TYPE_VIDEO, webrtc::RtpTransceiverDirection::kSendOnly)
17 Возвращает true
```

<a id="sym-464167"></a>

## UE::PixelStreaming::FVideoInactiveTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Tests/VideoDirectionTest.cpp, строка 21 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVideoInactiveTest,"System.Plugins.PixelStreaming.FVideoInactiveTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming::FVideoInactiveTest::RunTest(const FString & Parameters)
```

AST · строки 21–27

```
23 Вызывает SetDisableTransmitVideo(true)
24 Вызывает DoDirectionTest(cricket::MediaType::MEDIA_TYPE_VIDEO, webrtc::RtpTransceiverDirection::kInactive)
26 Возвращает true
```

<a id="sym-464168"></a>

## UE::PixelStreaming::TThreadSafeMap::NewEmptyElement

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 24 · function

```
InternalElementType UE::PixelStreaming::TThreadSafeMap::NewEmptyElement()
```

AST · строки 24–24

```
24 Возвращает MakeShared<ValueType>()
```

<a id="sym-464169"></a>

## UE::PixelStreaming::TThreadSafeMap::NewElement

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 25 · function

```
InternalElementType UE::PixelStreaming::TThreadSafeMap::NewElement(const ValueType & Value)
```

AST · строки 25–25

```
25 Возвращает MakeShared<ValueType>(Value)
```

<a id="sym-464170"></a>

## UE::PixelStreaming::TThreadSafeMap::GetValuePtr

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 26 · function

```
ValueType * UE::PixelStreaming::TThreadSafeMap::GetValuePtr(const InternalElementType & Element) const
```

Возвращает результат Element.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Element.Get()
```

<a id="sym-464171"></a>

## UE::PixelStreaming::TThreadSafeMap::GetValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 27 · function

```
ValueType & UE::PixelStreaming::TThreadSafeMap::GetValue(const InternalElementType & Element) const
```

Границы Ctags · строки 27–27

```
27 Возвращает *GetValuePtr(Element)
```

<a id="sym-464172"></a>

## UE::PixelStreaming::TThreadSafeMap::Add

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 30 · function

```
bool UE::PixelStreaming::TThreadSafeMap::Add(KeyType Key,const ValueType & Value)
```

AST · строки 30–39

```
32 Объявляет — FScopeLock Lock(&Mutex);
33 Если (!InnerMap.Contains(Key))
35   Вызывает InnerMap.Add(Key, NewElement(Value))
36   Возвращает true
38 Возвращает false
```

<a id="sym-464173"></a>

## UE::PixelStreaming::TThreadSafeMap::Remove

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 41 · function

```
bool UE::PixelStreaming::TThreadSafeMap::Remove(KeyType Key)
```

AST · строки 41–45

```
43 Объявляет — FScopeLock Lock(&Mutex);
44 Возвращает InnerMap.Remove(Key) != 0
```

<a id="sym-464174"></a>

## UE::PixelStreaming::TThreadSafeMap::GetOrAdd

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 47 · function

```
ValueType & UE::PixelStreaming::TThreadSafeMap::GetOrAdd(KeyType Key)
```

Границы Ctags · строки 47–56

```
49 Объявляет — FScopeLock Lock(&Mutex);
50 Если (InnerMap.Contains(Key))
52   Возвращает *InnerMap[Key].Get()
54 Объявляет — InternalElementType& NewElement = InnerMap.Add(Key, NewEmptyElement());
55 Возвращает GetValue(NewElement)
```

<a id="sym-464175"></a>

## UE::PixelStreaming::TThreadSafeMap::Find

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 58 · function

```
ValueType * UE::PixelStreaming::TThreadSafeMap::Find(KeyType Key)
```

AST · строки 58–66

```
60 Объявляет — FScopeLock Lock(&Mutex);
61 Если (InternalElementType* Found = InnerMap.Find(Key))
63   Возвращает GetValuePtr(*Found)
65 Возвращает nullptr
```

<a id="sym-464176"></a>

## UE::PixelStreaming::TThreadSafeMap::Find

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 68 · function

```
const ValueType * UE::PixelStreaming::TThreadSafeMap::Find(KeyType Key) const
```

AST · строки 68–76

```
70 Объявляет — FScopeLock Lock(&Mutex);
71 Если (const InternalElementType* Found = InnerMap.Find(Key))
73   Возвращает GetValuePtr(*Found)
75 Возвращает nullptr
```

<a id="sym-464177"></a>

## UE::PixelStreaming::TThreadSafeMap::Empty

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 78 · function

```
void UE::PixelStreaming::TThreadSafeMap::Empty()
```

AST · строки 78–82

```
80 Объявляет — FScopeLock Lock(&Mutex);
81 Вызывает InnerMap.Empty()
```

<a id="sym-464178"></a>

## UE::PixelStreaming::TThreadSafeMap::IsEmpty

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 84 · function

```
bool UE::PixelStreaming::TThreadSafeMap::IsEmpty() const
```

AST · строки 84–88

```
86 Объявляет — FScopeLock Lock(&Mutex);
87 Возвращает InnerMap.IsEmpty()
```

<a id="sym-464179"></a>

## UE::PixelStreaming::TThreadSafeMap::Apply

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 92 · function

```
void UE::PixelStreaming::TThreadSafeMap::Apply(T && Visitor)
```

AST · строки 92–104

```
95 Объявляет — TMap<KeyType, InternalElementType> MapCopy;
97 Объявляет — FScopeLock Lock(&Mutex);
98 Записывает в MapCopy значение InnerMap
100 Перебор — for (auto&& [Key, Element] : MapCopy)
102   Вызывает Visitor(Key, GetValue(Element))
```

<a id="sym-464180"></a>

## UE::PixelStreaming::TThreadSafeMap::ApplyUntil

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ThreadSafeMap.h, строка 108 · function

```
void UE::PixelStreaming::TThreadSafeMap::ApplyUntil(T && Visitor)
```

AST · строки 108–123

```
111 Объявляет — TMap<KeyType, InternalElementType> MapCopy;
113 Объявляет — FScopeLock Lock(&Mutex);
114 Записывает в MapCopy значение InnerMap
116 Перебор — for (auto&& [Key, Element] : MapCopy)
118   Если (Visitor(Key, GetValue(Element)))
120     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-464181"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 18 · function

```
FString UE::PixelStreaming::ToString(const std::string & Str)
```

AST · строки 18–21

```
20 Возвращает UTF8_TO_TCHAR(Str.c_str())
```

<a id="sym-464182"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 23 · function

```
std::string UE::PixelStreaming::ToString(const FString & Str)
```

Возвращает результат TCHAR_TO_UTF8 с аргументами *Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TCHAR_TO_UTF8(*Str)
```

<a id="sym-464183"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 28 · function

```
FString UE::PixelStreaming::ToString(const TSharedPtr<FJsonObject> & JsonObj,bool bPretty=true)
```

AST · строки 28–42

```
30 Объявляет — FString Res;
31 Если (bPretty)
33   Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&Res);
34   Вызывает FJsonSerializer::Serialize(JsonObj.ToSharedRef(), JsonWriter)
36 Иначе
38   Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Res);
39   Вызывает FJsonSerializer::Serialize(JsonObj.ToSharedRef(), JsonWriter)
41 Возвращает Res
```

<a id="sym-464184"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 44 · function

```
const TCHAR * UE::PixelStreaming::ToString(webrtc::PeerConnectionInterface::SignalingState Val)
```

AST · строки 44–56

```
46 Объявляет — TCHAR const* SignallingStatesStr[] = { TEXT("Stable"), TEXT("HaveLocalOffer"), TEXT("HaveLocalPrAnswer"), TEXT("HaveRemoteOffer"), TEXT("HaveRemotePrAnswer"), TEXT("Closed") };
55 Возвращает ensureMsgf(0 <= Val && Val <= webrtc::PeerConnectionInterface::kClosed, TEXT("Invalid `webrtc::PeerConnectionInterface::SignalingState` value: %d"), static_cast<uint32>(Val)) ? SignallingStatesStr[Val] : TEXT("Unknown")
```

<a id="sym-464185"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 58 · function

```
const TCHAR * UE::PixelStreaming::ToString(webrtc::PeerConnectionInterface::IceConnectionState Val)
```

AST · строки 58–76

```
60 Объявляет — TCHAR const* IceConnectionStatsStr[] = { TEXT("IceConnectionNew"), TEXT("IceConnectionChecking"), TEXT("IceConnectionConnected"), TEXT("IceConnectionCompleted"), TEXT("IceConnectionFailed"), TEXT("IceConnectionDisconnected"), TEXT("IceConnectionClosed") };
70 Возвращает ensureMsgf( 0 <= Val && Val < webrtc::PeerConnectionInterface::kIceConnectionMax, TEXT("Invalid `webrtc::PeerConnectionInterface::IceConnectionState` value: %d"), static_cast<uint32>(Val)) ? IceConnectionStatsStr[Val] : TEXT("Unknown")
```

<a id="sym-464186"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 78 · function

```
FString UE::PixelStreaming::ToString(const webrtc::SessionDescriptionInterface & Sdp)
```

AST · строки 78–83

```
80 Объявляет — std::string SdpAnsi;
81 Вызывает verifyf(Sdp.ToString(&SdpAnsi), TEXT("Failed to serialize IceCandidate"))
82 Возвращает ToString(SdpAnsi)
```

<a id="sym-464187"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 85 · function

```
FString UE::PixelStreaming::ToString(const webrtc::IceCandidateInterface & IceCandidate)
```

AST · строки 85–90

```
87 Объявляет — std::string CandidateAnsi;
88 Вызывает verifyf(IceCandidate.ToString(&CandidateAnsi), TEXT("Failed to serialize IceCandidate"))
89 Возвращает ToString(CandidateAnsi)
```

<a id="sym-464188"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 92 · function

```
const TCHAR * UE::PixelStreaming::ToString(webrtc::PeerConnectionInterface::IceGatheringState Val)
```

AST · строки 92–106

```
94 Объявляет — TCHAR const* IceGatheringStatsStr[] = { TEXT("IceGatheringNew"), TEXT("IceGatheringGathering"), TEXT("IceGatheringComplete") };
100 Возвращает ensureMsgf( 0 <= Val && Val <= webrtc::PeerConnectionInterface::kIceGatheringComplete, TEXT("Invalid `webrtc::PeerConnectionInterface::IceGatheringState` value: %d"), static_cast<uint32>(Val)) ? IceGatheringStatsStr[Val] : TEXT("Unknown")
```

<a id="sym-464189"></a>

## UE::PixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/ToStringExtensions.h, строка 108 · function

```
const TCHAR * UE::PixelStreaming::ToString(webrtc::VideoFrameType FrameType)
```

AST · строки 108–123

```
110 Объявляет — TCHAR const* FrameTypesStr[] = { TEXT("EmptyFrame"), TEXT("AudioFrameSpeech"), TEXT("AudioFrameCN"), TEXT("VideoFrameKey"), TEXT("VideoFrameDelta") };
117 Объявляет — int FrameTypeInt = (int)FrameType;
118 Возвращает ensureMsgf( 0 <= FrameTypeInt && FrameTypeInt <= (int)webrtc::VideoFrameType::kVideoFrameDelta, TEXT("Invalid `webrtc::FrameType`: %d"), static_cast<uint32>(FrameType)) ? FrameTypesStr[FrameTypeInt] : TEXT("Unknown")
```

<a id="sym-464190"></a>

## UE::PixelStreaming::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 14 · function

```
void UE::PixelStreaming::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

AST · строки 14–19

```
16 Объявляет — T Value;
17 Если (FParse::Value(FCommandLine::Get(), Match, Value))
18   Вызывает CVar->Set(Value, ECVF_SetByCommandline)
```

<a id="sym-464191"></a>

## UE::PixelStreaming::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 21 · function

```
void UE::PixelStreaming::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<FString> & CVar,bool bStopOnSeparator=false)
```

AST · строки 21–26

```
23 Объявляет — FString Value;
24 Если (FParse::Value(FCommandLine::Get(), Match, Value, bStopOnSeparator))
25   Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
```

<a id="sym-464192"></a>

## UE::PixelStreaming::CommandLineParseOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 28 · function

```
void UE::PixelStreaming::CommandLineParseOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 28–48

```
30 Объявляет — FString ValueMatch(Match);
31 Вызывает ValueMatch.Append(TEXT("="))
32 Объявляет — FString Value;
33 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
35   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
37     Вызывает CVar->Set(true, ECVF_SetByCommandline)
39   Иначе
39     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
41       Вызывает CVar->Set(false, ECVF_SetByCommandline)
44 Иначе
44   Если (FParse::Param(FCommandLine::Get(), Match))
46     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-464193"></a>

## UE::PixelStreaming::DoOnGameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 51 · function

```
void UE::PixelStreaming::DoOnGameThread(T && Func)
```

AST · строки 51–61

```
53 Если (IsInGameThread())
55   Вызывает Func()
57 Иначе
59   Вызывает AsyncTask(ENamedThreads::GameThread, [Func]() { Func(); })
```

<a id="sym-464194"></a>

## UE::PixelStreaming::DoOnGameThread::__anone9a5f86c0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 59 · function

```
UE::PixelStreaming::DoOnGameThread::__anone9a5f86c0102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [Func]
59 Вызывает Func()
```

<a id="sym-464195"></a>

## UE::PixelStreaming::DoOnGameThreadAndWait

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 64 · function

```
void UE::PixelStreaming::DoOnGameThreadAndWait(uint32 Timeout,T && Func)
```

AST · строки 64–80

```
66 Если (IsInGameThread())
68   Вызывает Func()
70 Иначе
72   Объявляет — FEvent* TaskEvent = FPlatformProcess::GetSynchEventFromPool();
73   Вызывает AsyncTask(ENamedThreads::GameThread, [Func, TaskEvent]() { Func(); TaskEvent->Trigger(); })
77   Вызывает TaskEvent->Wait(Timeout)
78   Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskEvent)
```

<a id="sym-464196"></a>

## UE::PixelStreaming::DoOnGameThreadAndWait::__anone9a5f86c0202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 73 · function

```
UE::PixelStreaming::DoOnGameThreadAndWait::__anone9a5f86c0202()
```

Лямбда AST · строки 73–76

```
73 Захват лямбды — [Func, TaskEvent]
74 Вызывает Func()
75 Вызывает TaskEvent->Trigger()
```

<a id="sym-464197"></a>

## UE::PixelStreaming::CreateH264Format

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 82 · function

```
webrtc::SdpVideoFormat UE::PixelStreaming::CreateH264Format(webrtc::H264Profile profile,webrtc::H264Level level)
```

AST · строки 82–92

```
84 Объявляет — const absl::optional<std::string> ProfileString = webrtc::H264ProfileLevelIdToString(webrtc::H264ProfileLevelId(profile, level));
86 Вызывает check(ProfileString)
87 Возвращает webrtc::SdpVideoFormat( cricket::kH264CodecName, { { cricket::kH264FmtpProfileLevelId, *ProfileString }, { cricket::kH264FmtpLevelAsymmetryAllowed, "1" }, { cricket::kH264FmtpPacketizationMode, "1" } })
```

<a id="sym-464198"></a>

## UE::PixelStreaming::MemCpyStride

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 94 · function

```
void UE::PixelStreaming::MemCpyStride(void * Dest,const void * Src,size_t DestStride,size_t SrcStride,size_t Height)
```

AST · строки 94–103

```
96 Объявляет — char* DestPtr = static_cast<char*>(Dest);
97 Объявляет — const char* SrcPtr = static_cast<const char*>(Src);
98 Объявляет — size_t Row = Height;
99 Цикл с условием — while (Row--)
101   Вызывает FMemory::Memcpy(DestPtr + DestStride * Row, SrcPtr + SrcStride * Row, DestStride)
```

<a id="sym-464199"></a>

## UE::PixelStreaming::SerializeToBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/Utils.h, строка 105 · function

```
size_t UE::PixelStreaming::SerializeToBuffer(rtc::CopyOnWriteBuffer & Buffer,size_t Pos,const void * Data,size_t DataSize)
```

AST · строки 105–109

```
107 Вызывает FMemory::Memcpy(Buffer.MutableData() + Pos, Data, DataSize)
108 Возвращает Pos + DataSize
```

<a id="sym-464200"></a>

## UE::PixelStreaming::CreateSupportedDecoderFormatMap

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderFactory.cpp, строка 24 · function

```
TMap<EPixelStreamingCodec,std::vector<webrtc::SdpVideoFormat>> UE::PixelStreaming::CreateSupportedDecoderFormatMap()
```

AST · строки 24–47

```
26 Объявляет — TMap<EPixelStreamingCodec, std::vector<webrtc::SdpVideoFormat>> Codecs;
27 Перебор — for (auto& Codec : SupportedDecoderCodecList)
29   Вызывает Codecs.Add(Codec)
32 Вызывает Codecs[EPixelStreamingCodec::VP8].push_back(webrtc::SdpVideoFormat(cricket::kVp8CodecName))
33 Вызывает Codecs[EPixelStreamingCodec::VP9].push_back(webrtc::SdpVideoFormat(cricket::kVp9CodecName))
35 Если (IsDecoderSupported<FVideoDecoderConfigH264>())
37   Вызывает Codecs[EPixelStreamingCodec::H264].push_back(UE::PixelStreaming::CreateH264Format(webrtc::H264Profile::kProfileConstrainedBaseline, webrtc::H264Level::kLevel3_1))
38   Вызывает Codecs[EPixelStreamingCodec::H264].push_back(UE::PixelStreaming::CreateH264Format(webrtc::H264Profile::kProfileBaseline, webrtc::H264Level::kLevel3_1))
41 Если (IsDecoderSupported<FVideoDecoderConfigAV1>())
43   Вызывает Codecs[EPixelStreamingCodec::AV1].push_back(webrtc::SdpVideoFormat(cricket::kAv1CodecName))
46 Возвращает Codecs
```

<a id="sym-464201"></a>

## UE::PixelStreaming::AddSupportedCodecFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderFactory.cpp, строка 52 · function

```
void UE::PixelStreaming::AddSupportedCodecFormats(EPixelStreamingCodec Codec,const TMap<EPixelStreamingCodec,std::vector<webrtc::SdpVideoFormat>> & SupportedFormatsForCodecs,std::vector<webrtc::SdpVideoFormat> & OutFormats)
```

AST · строки 52–66

```
56 Если (SupportedFormatsForCodecs.Contains(Codec))
58   Перебор — for (auto& Format : SupportedFormatsForCodecs[Codec])
60     Если (std::find(std::begin(OutFormats), std::end(OutFormats), Format) == std::end(OutFormats))
62       Вызывает OutFormats.push_back(Format)
```

<a id="sym-464202"></a>

## UE::PixelStreaming::FVideoDecoderFactory::GetSupportedFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderFactory.cpp, строка 68 · function

```
std::vector<webrtc::SdpVideoFormat> UE::PixelStreaming::FVideoDecoderFactory::GetSupportedFormats() const
```

AST · строки 68–127

```
71 Объявляет — static TMap<EPixelStreamingCodec, std::vector<webrtc::SdpVideoFormat>> CodecMap = CreateSupportedDecoderFormatMap();
73 Объявляет — static EPixelStreamingCodec LastSelectedCodec = EPixelStreamingCodec::Invalid;
74 Объявляет — const EPixelStreamingCodec SelectedCodec = Settings::GetSelectedCodec();
75 Объявляет — const bool NegotiateCodecs = Settings::CVarPixelStreamingWebRTCNegotiateCodecs.GetValueOnAnyThread();
79 Объявляет — static std::vector<webrtc::SdpVideoFormat> SupportedFormats;
83 Если (!NegotiateCodecs)
85   Объявляет — std::vector<webrtc::SdpVideoFormat> TempSupportedFormats;
86   Вызывает AddSupportedCodecFormats(SelectedCodec, CodecMap, TempSupportedFormats)
88   Если (TempSupportedFormats.empty())
90     Вызывает UE_LOGF(LogPixelStreaming, Error, "Selected codec was not a supported codec, falling back to negotiating codecs...")
92   Иначе
94     Вызывает SupportedFormats.clear()
95     Записывает в SupportedFormats значение TempSupportedFormats
96     Возвращает SupportedFormats
103 Если (LastSelectedCodec != SelectedCodec)
105   Вызывает SupportedFormats.clear()
106   Записывает в LastSelectedCodec значение SelectedCodec
109   Объявляет — TArray<EPixelStreamingCodec> OrderedCodecList;
110   Вызывает OrderedCodecList.Add(SelectedCodec)
111   Перебор — for (auto& SupportedCodec : SupportedDecoderCodecList)
113     Если (SupportedCodec != SelectedCodec)
115       Вызывает OrderedCodecList.Add(SupportedCodec)
120   Перебор — for (auto& Codec : OrderedCodecList)
122     Вызывает AddSupportedCodecFormats(Codec, CodecMap, SupportedFormats)
126 Возвращает SupportedFormats
```

<a id="sym-464203"></a>

## UE::PixelStreaming::FVideoDecoderFactory::CreateVideoDecoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderFactory.cpp, строка 129 · function

```
std::unique_ptr<webrtc::VideoDecoder> UE::PixelStreaming::FVideoDecoderFactory::CreateVideoDecoder(const webrtc::SdpVideoFormat & format)
```

AST · строки 129–148

```
131 Если (absl::EqualsIgnoreCase(format.name, cricket::kVp8CodecName))
133   Возвращает std::make_unique<FVideoDecoderSoftware>(EPixelStreamingCodec::VP8)
135 Иначе
135   Если (absl::EqualsIgnoreCase(format.name, cricket::kVp9CodecName))
137     Возвращает std::make_unique<FVideoDecoderSoftware>(EPixelStreamingCodec::VP9)
139   Иначе
139     Если (absl::EqualsIgnoreCase(format.name, cricket::kH264CodecName))
141       Возвращает std::make_unique<FVideoDecoderHardware>(EPixelStreamingCodec::H264)
143     Иначе
143       Если (absl::EqualsIgnoreCase(format.name, cricket::kAv1CodecName))
145         Возвращает std::make_unique<FVideoDecoderHardware>(EPixelStreamingCodec::AV1)
147 Возвращает std::make_unique<FVideoDecoderStub>()
```

<a id="sym-464204"></a>

## UE::PixelStreaming::FVideoDecoderFactory::GetSupportedFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderFactory.h, строка 11 · prototype

```
std::vector<webrtc::SdpVideoFormat> UE::PixelStreaming::FVideoDecoderFactory::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464202)

<a id="sym-464205"></a>

## UE::PixelStreaming::FVideoDecoderFactory::CreateVideoDecoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderFactory.h, строка 12 · prototype

```
std::unique_ptr<webrtc::VideoDecoder> UE::PixelStreaming::FVideoDecoderFactory::CreateVideoDecoder(const webrtc::SdpVideoFormat & format)
```

[Разбор связанной реализации](symbols-0465.md#sym-464203)

<a id="sym-464206"></a>

## UE::PixelStreaming::FFakeDeleter::operator ()

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.cpp, строка 15 · function

```
void UE::PixelStreaming::FFakeDeleter::operator ()(uint8 * Object) const
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-464207"></a>

## UE::PixelStreaming::FVideoDecoderHardware::FVideoDecoderHardware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.cpp, строка 20 · function

```
UE::PixelStreaming::FVideoDecoderHardware::FVideoDecoderHardware(EPixelStreamingCodec Codec)
```

AST · строки 20–39

```
22 Выбор ветви — switch(Codec)
24   Ветка EPixelStreamingCodec::H264
26     Объявляет — FVideoDecoderConfigH264 DecoderConfig;
27     Записывает в Decoder значение FVideoDecoder::CreateChecked<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), DecoderConfig)
28     Выходит из ближайшего цикла или switch — break;
30   Ветка EPixelStreamingCodec::AV1
32     Объявляет — FVideoDecoderConfigAV1 DecoderConfig;
33     Записывает в Decoder значение FVideoDecoder::CreateChecked<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), DecoderConfig)
34     Выходит из ближайшего цикла или switch — break;
36   Ветка default
37     Вызывает checkNoEntry()
```

<a id="sym-464208"></a>

## UE::PixelStreaming::FVideoDecoderHardware::Configure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.cpp, строка 41 · function

```
bool UE::PixelStreaming::FVideoDecoderHardware::Configure(const Settings & settings)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-464209"></a>

## UE::PixelStreaming::FVideoDecoderHardware::Decode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.cpp, строка 46 · function

```
int32 UE::PixelStreaming::FVideoDecoderHardware::Decode(const webrtc::EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

AST · строки 46–94

```
48 Объявляет — const int64 TimestampDecodeStart = rtc::TimeMillis();
49 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Hardware Decoding Video", PixelStreamingChannel)
51 Объявляет — FAVResult Result = Decoder->SendPacket(FVideoPacket( MakeShareable<uint8>(input_image.GetEncodedData()->data(), FFakeDeleter()), input_image.GetEncodedData()->size(), input_image.Timestamp(), FrameCount++, input_image.qp_, input_image._frameType == webrtc::VideoFrameType::kVideoFrameKey));
59 Если (Output != nullptr && Result.IsNotError())
61   Объявляет — FResolvableVideoResourceRHI DecoderResource;
62   Объявляет — const FAVResult DecodeResult = Decoder->ReceiveFrame(DecoderResource);
64   Если (DecodeResult.IsSuccess())
66     Ветка препроцессора — #if WEBRTC_5414
67       Объявляет — rtc::scoped_refptr<webrtc::VideoFrameBuffer> FrameBuffer = rtc::make_ref_counted<UE::PixelStreaming::FFrameBufferRHI>(DecoderResource);
68       Ветка препроцессора — #else
69         Объявляет — rtc::scoped_refptr<webrtc::VideoFrameBuffer> FrameBuffer = new rtc::RefCountedObject<UE::PixelStreaming::FFrameBufferRHI>(DecoderResource);
71     Вызывает check(FrameBuffer->width() != 0 && FrameBuffer->height() != 0)
73     Объявляет — webrtc::VideoFrame Frame = webrtc::VideoFrame::Builder() .set_video_frame_buffer(FrameBuffer) .set_timestamp_rtp(input_image.Timestamp()) // NOTE This timestamp is load bearing as WebRTC stores the frames in a map with this as the index .set_color_space(input_image.ColorSpace()) .build();
79     Вызывает Output->Decoded(Frame, rtc::TimeMillis() - TimestampDecodeStart, input_image.qp_)
81     Возвращает WEBRTC_VIDEO_CODEC_OK
84 Иначе
86   Вызывает UE_LOGF(LogTemp, Warning, "FVideoDecoderHardware::Decode FAILED")
88   Возвращает WEBRTC_VIDEO_CODEC_OK_REQUEST_KEYFRAME
91 Вызывает UE_LOG(LogTemp, Error, TEXT("FVideoDecoderHardware::Decode ERROR"))
93 Возвращает WEBRTC_VIDEO_CODEC_ERROR
```

<a id="sym-464210"></a>

## UE::PixelStreaming::FVideoDecoderHardware::RegisterDecodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.cpp, строка 96 · function

```
int32 UE::PixelStreaming::FVideoDecoderHardware::RegisterDecodeCompleteCallback(webrtc::DecodedImageCallback * callback)
```

AST · строки 96–101

```
98 Записывает в Output значение callback
100 Возвращает 0
```

<a id="sym-464211"></a>

## UE::PixelStreaming::FVideoDecoderHardware::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.cpp, строка 103 · function

```
int32 UE::PixelStreaming::FVideoDecoderHardware::Release()
```

AST · строки 103–108

```
105 Вызывает Decoder.Reset()
107 Возвращает 0
```

<a id="sym-464212"></a>

## UE::PixelStreaming::FVideoDecoderHardware::FVideoDecoderHardware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 16 · prototype

```
UE::PixelStreaming::FVideoDecoderHardware::FVideoDecoderHardware(EPixelStreamingCodec Codec)
```

[Разбор связанной реализации](symbols-0465.md#sym-464207)

<a id="sym-464213"></a>

## UE::PixelStreaming::FVideoDecoderHardware::~FVideoDecoderHardware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 17 · prototype

```
UE::PixelStreaming::FVideoDecoderHardware::~FVideoDecoderHardware()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464214"></a>

## UE::PixelStreaming::FVideoDecoderHardware::Configure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 19 · prototype

```
bool UE::PixelStreaming::FVideoDecoderHardware::Configure(const Settings & settings)
```

[Разбор связанной реализации](symbols-0465.md#sym-464208)

<a id="sym-464215"></a>

## UE::PixelStreaming::FVideoDecoderHardware::Decode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 20 · prototype

```
int32 UE::PixelStreaming::FVideoDecoderHardware::Decode(const webrtc::EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

[Разбор связанной реализации](symbols-0465.md#sym-464209)

<a id="sym-464216"></a>

## UE::PixelStreaming::FVideoDecoderHardware::RegisterDecodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 21 · prototype

```
int32 UE::PixelStreaming::FVideoDecoderHardware::RegisterDecodeCompleteCallback(webrtc::DecodedImageCallback * callback)
```

[Разбор связанной реализации](symbols-0465.md#sym-464210)

<a id="sym-464217"></a>

## UE::PixelStreaming::FVideoDecoderHardware::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 22 · prototype

```
int32 UE::PixelStreaming::FVideoDecoderHardware::Release()
```

[Разбор связанной реализации](symbols-0465.md#sym-464211)

<a id="sym-464218"></a>

## UE::PixelStreaming::FVideoDecoderHardware::ImplementationName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderHardware.h, строка 23 · function

```
const char * UE::PixelStreaming::FVideoDecoderHardware::ImplementationName() const
```

AST · строки 23–23

```
23 Возвращает "FVideoDecoderHardware"
```

<a id="sym-464219"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::FVideoDecoderSoftware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.cpp, строка 9 · function

```
UE::PixelStreaming::FVideoDecoderSoftware::FVideoDecoderSoftware(EPixelStreamingCodec Codec)
```

AST · строки 9–25

```
11 Выбор ветви — switch(Codec)
13   Ветка EPixelStreamingCodec::VP8
14     Записывает в VideoDecoder значение webrtc::VP8Decoder::Create()
15     Выходит из ближайшего цикла или switch — break;
16   Ветка EPixelStreamingCodec::VP9
17     Записывает в VideoDecoder значение webrtc::VP9Decoder::Create()
18     Выходит из ближайшего цикла или switch — break;
19   Ветка EPixelStreamingCodec::H264
20   Ветка EPixelStreamingCodec::AV1
21   Ветка default
22     Вызывает UE_LOGF(LogPixelStreaming, Fatal, "Unsupported video codec")
23     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-464220"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::Configure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.cpp, строка 27 · function

```
bool UE::PixelStreaming::FVideoDecoderSoftware::Configure(const Settings & settings)
```

Возвращает результат VideoDecoder->Configure с аргументами settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает VideoDecoder->Configure(settings)
```

<a id="sym-464221"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::Decode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.cpp, строка 32 · function

```
int32 UE::PixelStreaming::FVideoDecoderSoftware::Decode(const webrtc::EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

AST · строки 32–36

```
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Software Decoding Video", PixelStreamingChannel)
35 Возвращает VideoDecoder->Decode(input_image, missing_frames, render_time_ms)
```

<a id="sym-464222"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::RegisterDecodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.cpp, строка 38 · function

```
int32 UE::PixelStreaming::FVideoDecoderSoftware::RegisterDecodeCompleteCallback(webrtc::DecodedImageCallback * callback)
```

Возвращает результат VideoDecoder->RegisterDecodeCompleteCallback с аргументами callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает VideoDecoder->RegisterDecodeCompleteCallback(callback)
```

<a id="sym-464223"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.cpp, строка 43 · function

```
int32 UE::PixelStreaming::FVideoDecoderSoftware::Release()
```

Возвращает результат VideoDecoder->Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает VideoDecoder->Release()
```

<a id="sym-464224"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::FVideoDecoderSoftware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 13 · prototype

```
UE::PixelStreaming::FVideoDecoderSoftware::FVideoDecoderSoftware(EPixelStreamingCodec Codec)
```

[Разбор связанной реализации](symbols-0465.md#sym-464219)

<a id="sym-464225"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::~FVideoDecoderSoftware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 14 · prototype

```
UE::PixelStreaming::FVideoDecoderSoftware::~FVideoDecoderSoftware()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464226"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::Configure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 16 · prototype

```
bool UE::PixelStreaming::FVideoDecoderSoftware::Configure(const Settings & settings)
```

[Разбор связанной реализации](symbols-0465.md#sym-464220)

<a id="sym-464227"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::Decode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 17 · prototype

```
int32 UE::PixelStreaming::FVideoDecoderSoftware::Decode(const webrtc::EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

[Разбор связанной реализации](symbols-0465.md#sym-464221)

<a id="sym-464228"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::RegisterDecodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 18 · prototype

```
int32 UE::PixelStreaming::FVideoDecoderSoftware::RegisterDecodeCompleteCallback(webrtc::DecodedImageCallback * callback)
```

[Разбор связанной реализации](symbols-0465.md#sym-464222)

<a id="sym-464229"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 19 · prototype

```
int32 UE::PixelStreaming::FVideoDecoderSoftware::Release()
```

[Разбор связанной реализации](symbols-0465.md#sym-464223)

<a id="sym-464230"></a>

## UE::PixelStreaming::FVideoDecoderSoftware::ImplementationName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderSoftware.h, строка 20 · function

```
const char * UE::PixelStreaming::FVideoDecoderSoftware::ImplementationName() const
```

AST · строки 20–20

```
20 Возвращает "VideoDecoderSoftware"
```

<a id="sym-464231"></a>

## UE::PixelStreaming::FVideoDecoderStub::Configure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderStub.h, строка 11 · function

```
bool UE::PixelStreaming::FVideoDecoderStub::Configure(const Settings & settings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 11–11

```
11 Возвращает false
```

<a id="sym-464232"></a>

## UE::PixelStreaming::FVideoDecoderStub::Decode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderStub.h, строка 12 · function

```
int32_t UE::PixelStreaming::FVideoDecoderStub::Decode(const webrtc::EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

AST · строки 12–12

```
12 Возвращает 0
```

<a id="sym-464233"></a>

## UE::PixelStreaming::FVideoDecoderStub::RegisterDecodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderStub.h, строка 13 · function

```
int32_t UE::PixelStreaming::FVideoDecoderStub::RegisterDecodeCompleteCallback(webrtc::DecodedImageCallback * callback)
```

AST · строки 13–13

```
13 Возвращает 0
```

<a id="sym-464234"></a>

## UE::PixelStreaming::FVideoDecoderStub::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoDecoderStub.h, строка 14 · function

```
int32_t UE::PixelStreaming::FVideoDecoderStub::Release()
```

AST · строки 14–14

```
14 Возвращает 0
```

<a id="sym-464235"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::FVideoEncoderFactoryLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 17 · function

```
UE::PixelStreaming::FVideoEncoderFactoryLayered::FVideoEncoderFactoryLayered()
```

AST · строки 17–26

```
18 Инициализирует — : PrimaryEncoderFactory(MakeUnique<FVideoEncoderFactorySingleLayer>())
20 Объявляет — FScopeLock Lock(&EncoderFactoriesGuard);
21 Вызывает EncoderFactories.SetNum(Settings::SimulcastParameters.Layers.Num())
22 Цикл — for (int i = 0; i < Settings::SimulcastParameters.Layers.Num(); i++)
24   Записывает в EncoderFactories[i] значение MakeUnique<FVideoEncoderFactorySingleLayer>()
```

<a id="sym-464236"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::~FVideoEncoderFactoryLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 28 · function

```
UE::PixelStreaming::FVideoEncoderFactoryLayered::~FVideoEncoderFactoryLayered()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-464237"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::CreateVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 32 · function

```
std::unique_ptr<webrtc::VideoEncoder> UE::PixelStreaming::FVideoEncoderFactoryLayered::CreateVideoEncoder(const webrtc::SdpVideoFormat & format)
```

AST · строки 32–35

```
34 Возвращает std::make_unique<FVideoEncoderLayered>(*this, format)
```

<a id="sym-464238"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::GetEncoderFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 37 · function

```
FVideoEncoderFactorySingleLayer * UE::PixelStreaming::FVideoEncoderFactoryLayered::GetEncoderFactory(int StreamIndex)
```

AST · строки 37–41

```
39 Объявляет — FScopeLock Lock(&EncoderFactoriesGuard);
40 Возвращает EncoderFactories[StreamIndex].Get()
```

<a id="sym-464239"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 43 · function

```
void UE::PixelStreaming::FVideoEncoderFactoryLayered::ForceKeyFrame()
```

AST · строки 43–50

```
45 Объявляет — FScopeLock Lock(&EncoderFactoriesGuard);
46 Перебор — for (auto&& Encoder : EncoderFactories)
48   Вызывает Encoder->ForceKeyFrame()
```

<a id="sym-464240"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::GetSupportedFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 52 · function

```
std::vector<webrtc::SdpVideoFormat> UE::PixelStreaming::FVideoEncoderFactoryLayered::GetSupportedFormats() const
```

Возвращает результат PrimaryEncoderFactory->GetSupportedFormats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает PrimaryEncoderFactory->GetSupportedFormats()
```

<a id="sym-464241"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryCodecSupport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 57 · function

```
FVideoEncoderFactoryLayered::CodecSupport UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryCodecSupport(const webrtc::SdpVideoFormat & format,absl::optional<std::string> scalability_mode) const
```

Возвращает результат PrimaryEncoderFactory->QueryCodecSupport с аргументами format, scalability_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает PrimaryEncoderFactory->QueryCodecSupport(format, scalability_mode)
```

<a id="sym-464242"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.cpp, строка 62 · function

```
FVideoEncoderFactoryLayered::CodecInfo UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryVideoEncoder(const webrtc::SdpVideoFormat & format) const
```

Возвращает результат PrimaryEncoderFactory->QueryVideoEncoder с аргументами format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает PrimaryEncoderFactory->QueryVideoEncoder(format)
```

<a id="sym-464243"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::FVideoEncoderFactoryLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 18 · prototype

```
UE::PixelStreaming::FVideoEncoderFactoryLayered::FVideoEncoderFactoryLayered()
```

[Разбор связанной реализации](symbols-0465.md#sym-464235)

<a id="sym-464244"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::~FVideoEncoderFactoryLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 19 · prototype

```
UE::PixelStreaming::FVideoEncoderFactoryLayered::~FVideoEncoderFactoryLayered()
```

[Разбор связанной реализации](symbols-0465.md#sym-464236)

<a id="sym-464245"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::GetSupportedFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 20 · prototype

```
std::vector<webrtc::SdpVideoFormat> UE::PixelStreaming::FVideoEncoderFactoryLayered::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464240)

<a id="sym-464246"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryCodecSupport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 22 · prototype

```
CodecSupport UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryCodecSupport(const webrtc::SdpVideoFormat & format,absl::optional<std::string> scalability_mode) const
```

[Разбор связанной реализации](symbols-0465.md#sym-464241)

<a id="sym-464247"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 24 · prototype

```
CodecInfo UE::PixelStreaming::FVideoEncoderFactoryLayered::QueryVideoEncoder(const webrtc::SdpVideoFormat & format) const
```

[Разбор связанной реализации](symbols-0465.md#sym-464242)

<a id="sym-464248"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::CreateVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 26 · prototype

```
std::unique_ptr<webrtc::VideoEncoder> UE::PixelStreaming::FVideoEncoderFactoryLayered::CreateVideoEncoder(const webrtc::SdpVideoFormat & format)
```

[Разбор связанной реализации](symbols-0465.md#sym-464237)

<a id="sym-464249"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::GetEncoderFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 28 · prototype

```
FVideoEncoderFactorySingleLayer * UE::PixelStreaming::FVideoEncoderFactoryLayered::GetEncoderFactory(int StreamIndex)
```

[Разбор связанной реализации](symbols-0465.md#sym-464238)

<a id="sym-464250"></a>

## UE::PixelStreaming::FVideoEncoderFactoryLayered::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactoryLayered.h, строка 30 · prototype

```
void UE::PixelStreaming::FVideoEncoderFactoryLayered::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464239)

<a id="sym-464251"></a>

## UE::PixelStreaming::CreateSupportedEncoderFormatMap

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 30 · function

```
TMap<EPixelStreamingCodec,std::vector<webrtc::SdpVideoFormat>> UE::PixelStreaming::CreateSupportedEncoderFormatMap()
```

AST · строки 30–53

```
32 Объявляет — TMap<EPixelStreamingCodec, std::vector<webrtc::SdpVideoFormat>> Codecs;
33 Перебор — for (auto& Codec : SupportedEncoderCodecList)
35   Вызывает Codecs.Add(Codec)
38 Вызывает Codecs[EPixelStreamingCodec::VP8].push_back(webrtc::SdpVideoFormat(cricket::kVp8CodecName))
39 Вызывает Codecs[EPixelStreamingCodec::VP9].push_back(webrtc::SdpVideoFormat(cricket::kVp9CodecName))
41 Если (IsEncoderSupported<FVideoEncoderConfigH264>())
43   Вызывает Codecs[EPixelStreamingCodec::H264].push_back(UE::PixelStreaming::CreateH264Format(webrtc::H264Profile::kProfileConstrainedBaseline, webrtc::H264Level::kLevel3_1))
44   Вызывает Codecs[EPixelStreamingCodec::H264].push_back(UE::PixelStreaming::CreateH264Format(webrtc::H264Profile::kProfileBaseline, webrtc::H264Level::kLevel3_1))
47 Если (IsEncoderSupported<FVideoEncoderConfigAV1>())
49   Вызывает Codecs[EPixelStreamingCodec::AV1].push_back(webrtc::SdpVideoFormat(cricket::kAv1CodecName))
52 Возвращает Codecs
```

<a id="sym-464252"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetSupportedFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 59 · function

```
std::vector<webrtc::SdpVideoFormat> UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetSupportedFormats() const
```

AST · строки 59–175

```
63 Объявляет — static TMap<EPixelStreamingCodec, std::vector<webrtc::SdpVideoFormat>> CodecMap = CreateSupportedEncoderFormatMap();
68 Объявляет — static std::vector<webrtc::SdpVideoFormat> SupportedFormats;
70 Объявляет — EPixelStreamingCodec SelectedCodec = UE::PixelStreaming::Settings::GetSelectedCodec();
71 Ветка препроцессора — #if (PLATFORM_WINDOWS && PLATFORM_CPU_X86_FAMILY) || PLATFORM_LINUX
72   Если ((SelectedCodec == EPixelStreamingCodec::H264 || SelectedCodec == EPixelStreamingCodec::AV1) && IsRHIDeviceNVIDIA())
76     Объявляет — int32 NumEncoderSessions = NvmlEncoder::GetEncoderSessionCount(0);
77     Объявляет — int32 MaxCVarAllowedSessions = Settings::CVarPixelStreamingEncoderMaxSessions.GetValueOnAnyThread();
78     Объявляет — bool bCanCreateHardwareEncoder = true;
80     Если (MaxCVarAllowedSessions != -1 && NumEncoderSessions != -1)
83       Обновляет bCanCreateHardwareEncoder операцией &= с NumEncoderSessions < MaxCVarAllowedSessions
85     Иначе
85       Если (MaxCVarAllowedSessions == -1)
88         Обновляет bCanCreateHardwareEncoder операцией &= с NvmlEncoder::IsEncoderSessionAvailable(0)
91     Если (!bCanCreateHardwareEncoder)
95       Вызывает DoOnGameThread([]() { Settings::SetCodec(EPixelStreamingCodec::VP8); if (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates()) { Delegates->OnFallbackToSoftwareEncodering.Broadcast(); Delegates->OnFallbackToSoftwareEncoderingNative.Broadcast(); } })
104       Записывает в SelectedCodec значение EPixelStreamingCodec::VP8
105       Вызывает UE_LOGF(LogPixelStreaming, Warning, "No more HW encoders available. Falling back to software encoding")
106       Вызывает CodecMap.Remove(EPixelStreamingCodec::H264)
107       Вызывает CodecMap.Remove(EPixelStreamingCodec::AV1)
113 Если (!Settings::CVarPixelStreamingWebRTCNegotiateCodecs.GetValueOnAnyThread())
115   Вызывает SupportedFormats.clear()
117   Если (CodecMap.Contains(SelectedCodec))
119     Перебор — for (auto& Format : CodecMap[SelectedCodec])
121       Вызывает SupportedFormats.push_back(Format)
124   Иначе
126     Вызывает UE_LOGF(LogPixelStreaming, Error, "Selected codec was not a supported codec.")
130   Если (Settings::CVarPixelStreamingWebRTCEnableFlexFec.GetValueOnAnyThread())
132     Вызывает SupportedFormats.push_back(webrtc::SdpVideoFormat(cricket::kFlexfecCodecName))
135   Возвращает SupportedFormats
138 Объявляет — static EPixelStreamingCodec LastSelectedCodec = EPixelStreamingCodec::Invalid;
139 Если (LastSelectedCodec != SelectedCodec)
142   Записывает в LastSelectedCodec значение SelectedCodec
143   Вызывает SupportedFormats.clear()
146   Объявляет — TArray<EPixelStreamingCodec> OrderedCodecList;
147   Вызывает OrderedCodecList.Add(SelectedCodec)
148   Перебор — for (auto& SupportedCodec : SupportedEncoderCodecList)
150     Если (SupportedCodec != SelectedCodec)
152       Вызывает OrderedCodecList.Add(SupportedCodec)
157   Перебор — for (auto& Codec : OrderedCodecList)
159     Если (CodecMap.Contains(Codec))
161       Перебор — for (auto& Format : CodecMap[Codec])
163         Вызывает SupportedFormats.push_back(Format)
168   Если (Settings::CVarPixelStreamingWebRTCEnableFlexFec.GetValueOnAnyThread())
170     Вызывает SupportedFormats.push_back(webrtc::SdpVideoFormat(cricket::kFlexfecCodecName))
174 Возвращает SupportedFormats
```

<a id="sym-464253"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetSupportedFormats::__anonc5c3b0e40102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 95 · function

```
UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetSupportedFormats::__anonc5c3b0e40102()
```

Лямбда AST · строки 95–102

```
95 Захват лямбды — []
96 Вызывает Settings::SetCodec(EPixelStreamingCodec::VP8)
97 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
99   Вызывает Delegates->OnFallbackToSoftwareEncodering.Broadcast()
100   Вызывает Delegates->OnFallbackToSoftwareEncoderingNative.Broadcast()
```

<a id="sym-464254"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryCodecSupport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 178 · function

```
FVideoEncoderFactorySingleLayer::CodecSupport UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryCodecSupport(const webrtc::SdpVideoFormat & Format,absl::optional<std::string> scalability_mode) const
```

AST · строки 178–182

```
180 Объявляет — webrtc::VideoEncoderFactory::CodecSupport CodecSupport;
181 Возвращает CodecSupport
```

<a id="sym-464255"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 184 · function

```
FVideoEncoderFactorySingleLayer::CodecInfo UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryVideoEncoder(const webrtc::SdpVideoFormat & format) const
```

AST · строки 184–189

```
186 Объявляет — webrtc::VideoEncoderFactory::CodecInfo CodecInfo;
187 Записывает в CodecInfo.has_internal_source значение false
188 Возвращает CodecInfo
```

<a id="sym-464256"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::CreateVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 192 · function

```
std::unique_ptr<webrtc::VideoEncoder> UE::PixelStreaming::FVideoEncoderFactorySingleLayer::CreateVideoEncoder(const webrtc::SdpVideoFormat & format)
```

AST · строки 192–221

```
194 Если (absl::EqualsIgnoreCase(format.name, cricket::kVp8CodecName))
196   Вызывает FStats::Get()->StoreApplicationStat(FStatData(FName(TEXT("Video Codec - VP8")), 1, 0))
197   Возвращает std::make_unique<FVideoEncoderSingleLayerVPX>(8)
199 Иначе
199   Если (absl::EqualsIgnoreCase(format.name, cricket::kVp9CodecName))
201     Вызывает FStats::Get()->StoreApplicationStat(FStatData(FName(TEXT("Video Codec - VP9")), 1, 0))
202     Возвращает std::make_unique<FVideoEncoderSingleLayerVPX>(9)
204   Иначе
204     Если (absl::EqualsIgnoreCase(format.name, cricket::kAv1CodecName))
206       Вызывает FStats::Get()->StoreApplicationStat(FStatData(FName(TEXT("Video Codec - AV1")), 1, 0))
207       Объявляет — FScopeLock Lock(&ActiveEncodersGuard);
208       Объявляет — auto VideoEncoder = std::make_unique<FVideoEncoderSingleLayerHardware>(*this, EPixelStreamingCodec::AV1);
209       Вызывает ActiveEncoders.Add(VideoEncoder.get())
210       Возвращает VideoEncoder
212     Иначе
215       Вызывает FStats::Get()->StoreApplicationStat(FStatData(FName(TEXT("Video Codec - H264")), 1, 0))
216       Объявляет — FScopeLock Lock(&ActiveEncodersGuard);
217       Объявляет — auto VideoEncoder = std::make_unique<FVideoEncoderSingleLayerHardware>(*this, EPixelStreamingCodec::H264);
218       Вызывает ActiveEncoders.Add(VideoEncoder.get())
219       Возвращает VideoEncoder
```

<a id="sym-464257"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::OnEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 223 · function

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::OnEncodedImage(const webrtc::EncodedImage & encoded_image,const webrtc::CodecSpecificInfo * codec_specific_info,uint32 StreamId)
```

AST · строки 223–236

```
226 Объявляет — FScopeLock Lock(&ActiveEncodersGuard);
228 Если (codec_specific_info->codecType == webrtc::kVideoCodecH264 || codec_specific_info->codecType == webrtc::kVideoCodecAV1)
231   Перебор — for (FVideoEncoderSingleLayerHardware* Encoder : ActiveEncoders)
233     Вызывает Encoder->SendEncodedImage(encoded_image, codec_specific_info, StreamId)
```

<a id="sym-464258"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ReleaseVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 238 · function

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ReleaseVideoEncoder(FVideoEncoderSingleLayerHardware * Encoder)
```

AST · строки 238–245

```
241 Объявляет — FScopeLock Lock(&ActiveEncodersGuard);
242 Вызывает ActiveEncoders.Remove(Encoder)
244 Вызывает FreeUnusedEncoders()
```

<a id="sym-464259"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FreeUnusedEncoders

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 247 · function

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FreeUnusedEncoders()
```

AST · строки 247–261

```
250 Объявляет — TArray<uint32> DeleteStreamIds;
251 Вызывает HardwareEncoders.Apply([&DeleteStreamIds](uint32 EncoderStreamId, TSharedPtr<FVideoEncoderHardware>& EncoderPtr) { if (EncoderPtr.IsUnique()) { DeleteStreamIds.Add(EncoderStreamId); } })
257 Перебор — for (uint32 DeleteStreamId : DeleteStreamIds)
259   Вызывает HardwareEncoders.Remove(DeleteStreamId)
```

<a id="sym-464260"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FreeUnusedEncoders::__anonc5c3b0e40202

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 251 · function

```
UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FreeUnusedEncoders::__anonc5c3b0e40202(uint32 EncoderStreamId, TSharedPtr<FVideoEncoderHardware>& EncoderPtr)
```

Лямбда AST · строки 251–256

```
251 Захват лямбды — [&DeleteStreamIds]
252 Если (EncoderPtr.IsUnique())
254   Вызывает DeleteStreamIds.Add(EncoderStreamId)
```

<a id="sym-464261"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 263 · function

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ForceKeyFrame()
```

Выполняет присваивание bForceNextKeyframe из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в bForceNextKeyframe значение true
```

<a id="sym-464262"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ShouldForceKeyframe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 268 · function

```
bool UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ShouldForceKeyframe() const
```

AST · строки 268–271

```
270 Возвращает bForceNextKeyframe
```

<a id="sym-464263"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::UnforceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.cpp, строка 273 · function

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::UnforceKeyFrame()
```

Выполняет присваивание bForceNextKeyframe из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–276

```
275 Записывает в bForceNextKeyframe значение false
```

<a id="sym-464264"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FVideoEncoderFactorySingleLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 26 · prototype

```
UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FVideoEncoderFactorySingleLayer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464265"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::~FVideoEncoderFactorySingleLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 27 · prototype

```
UE::PixelStreaming::FVideoEncoderFactorySingleLayer::~FVideoEncoderFactorySingleLayer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464266"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetSupportedFormats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 29 · prototype

```
std::vector<webrtc::SdpVideoFormat> UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464252)

<a id="sym-464267"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryCodecSupport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 33 · prototype

```
CodecSupport UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryCodecSupport(const webrtc::SdpVideoFormat & Format,absl::optional<std::string> scalability_mode) const
```

[Разбор связанной реализации](symbols-0465.md#sym-464254)

Комментарий исходника

```
Always returns our H264 hardware encoders codec_info for now/
```

<a id="sym-464268"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 35 · prototype

```
CodecInfo UE::PixelStreaming::FVideoEncoderFactorySingleLayer::QueryVideoEncoder(const webrtc::SdpVideoFormat & Format) const
```

[Разбор связанной реализации](symbols-0465.md#sym-464255)

<a id="sym-464269"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::CreateVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 39 · prototype

```
std::unique_ptr<webrtc::VideoEncoder> UE::PixelStreaming::FVideoEncoderFactorySingleLayer::CreateVideoEncoder(const webrtc::SdpVideoFormat & Format)
```

[Разбор связанной реализации](symbols-0465.md#sym-464256)

Комментарий исходника

```
Always returns our H264 hardware encoder for now.
```

<a id="sym-464270"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ReleaseVideoEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 41 · prototype

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ReleaseVideoEncoder(FVideoEncoderSingleLayerHardware * Encoder)
```

[Разбор связанной реализации](symbols-0465.md#sym-464258)

<a id="sym-464271"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 43 · prototype

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464261)

<a id="sym-464272"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ShouldForceKeyframe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 44 · prototype

```
bool UE::PixelStreaming::FVideoEncoderFactorySingleLayer::ShouldForceKeyframe() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464262)

<a id="sym-464273"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::UnforceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 45 · prototype

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::UnforceKeyFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464263)

<a id="sym-464274"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::OnEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 46 · prototype

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::OnEncodedImage(const webrtc::EncodedImage & Encoded_image,const webrtc::CodecSpecificInfo * CodecSpecificInfo,uint32 StreamId)
```

[Разбор связанной реализации](symbols-0465.md#sym-464257)

<a id="sym-464275"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetOrCreateHardwareEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 49 · function

```
TWeakPtr<TVideoEncoder<FVideoResourceRHI>> UE::PixelStreaming::FVideoEncoderFactorySingleLayer::GetOrCreateHardwareEncoder(uint32 StreamId,const ConfigType & VideoConfig)
```

AST · строки 49–74

```
51 Объявляет — FScopeLock InitLock(&InitEncoderGuard);
53 Вызывает FreeUnusedEncoders()
55 Если (auto* ExistingEncoder = HardwareEncoders.Find(StreamId))
57   Возвращает *ExistingEncoder
59 Иначе
62   Объявляет — TSharedPtr<FVideoEncoderHardware> HardwareEncoder = FVideoEncoder::Create<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), VideoConfig);
64   Если (!HardwareEncoder.IsValid())
66     Вызывает UE_LOGF(LogPixelStreaming, Error, "Could not create encoder. Check encoder config or perhaps you used up all your HW encoders.")
68     Возвращает nullptr
71   Вызывает HardwareEncoders.Add(StreamId, HardwareEncoder)
72   Возвращает HardwareEncoder
```

<a id="sym-464276"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FreeUnusedEncoders

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 77 · prototype

```
void UE::PixelStreaming::FVideoEncoderFactorySingleLayer::FreeUnusedEncoders()
```

[Разбор связанной реализации](symbols-0465.md#sym-464259)

<a id="sym-464277"></a>

## UE::PixelStreaming::FVideoEncoderFactorySingleLayer::CheckEncoderSessionAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderFactorySingleLayer.h, строка 78 · prototype

```
bool UE::PixelStreaming::FVideoEncoderFactorySingleLayer::CheckEncoderSessionAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-464278"></a>

## __anonc1ac32130111::SumStreamMaxBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 17 · function

```
uint32_t __anonc1ac32130111::SumStreamMaxBitrate(int Streams,const webrtc::VideoCodec & Codec)
```

AST · строки 17–25

```
19 Объявляет — uint32_t BitrateSum = 0;
20 Цикл — for (int i = 0; i < Streams; ++i)
22   Обновляет BitrateSum операцией += с Codec.simulcastStream[i].maxBitrate
24 Возвращает BitrateSum
```

<a id="sym-464279"></a>

## __anonc1ac32130111::GetNumberOfStreams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 27 · function

```
int __anonc1ac32130111::GetNumberOfStreams(const webrtc::VideoCodec & Codec)
```

AST · строки 27–36

```
29 Объявляет — int Streams = Codec.numberOfSimulcastStreams < 1 ? 1 : Codec.numberOfSimulcastStreams;
30 Объявляет — uint32_t SimulcastMaxBitrate = SumStreamMaxBitrate(Streams, Codec);
31 Если (SimulcastMaxBitrate == 0)
33   Записывает в Streams значение 1
35 Возвращает Streams
```

<a id="sym-464280"></a>

## __anonc1ac32130111::GetNumActiveStreams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 38 · function

```
int __anonc1ac32130111::GetNumActiveStreams(const webrtc::VideoCodec & Codec)
```

AST · строки 38–50

```
40 Объявляет — int NumConfiguredStreams = GetNumberOfStreams(Codec);
41 Объявляет — int NumActiveStreams = 0;
42 Цикл — for (int i = 0; i < NumConfiguredStreams; ++i)
44   Если (Codec.simulcastStream[i].active)
46     Операция — ++NumActiveStreams
49 Возвращает NumActiveStreams
```

<a id="sym-464281"></a>

## __anonc1ac32130111::PopulateStreamCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 52 · function

```
void __anonc1ac32130111::PopulateStreamCodec(const webrtc::VideoCodec & CodecSettings,int StreamIndex,uint32_t StartBitrateKbps,webrtc::VideoCodec * StreamCodec)
```

AST · строки 52–70

```
54 Записывает в *StreamCodec значение CodecSettings
57 Записывает в StreamCodec->numberOfSimulcastStreams значение 0
58 Записывает в StreamCodec->width значение CodecSettings.simulcastStream[StreamIndex].width
59 Записывает в StreamCodec->height значение CodecSettings.simulcastStream[StreamIndex].height
60 Записывает в StreamCodec->maxBitrate значение CodecSettings.simulcastStream[StreamIndex].maxBitrate
61 Записывает в StreamCodec->minBitrate значение CodecSettings.simulcastStream[StreamIndex].minBitrate
62 Записывает в StreamCodec->maxFramerate значение CodecSettings.simulcastStream[StreamIndex].maxFramerate
63 Записывает в StreamCodec->qpMax значение CodecSettings.simulcastStream[StreamIndex].qpMax
64 Записывает в StreamCodec->active значение CodecSettings.simulcastStream[StreamIndex].active
65 Если (CodecSettings.codecType == webrtc::kVideoCodecH264)
67   Записывает в StreamCodec->H264()->numberOfTemporalLayers значение CodecSettings.simulcastStream[StreamIndex].numberOfTemporalLayers
69 Записывает в StreamCodec->startBitrate значение StartBitrateKbps
```

<a id="sym-464282"></a>

## __anonc1ac32130111::AdapterEncodedImageCallback::AdapterEncodedImageCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 78 · function

```
__anonc1ac32130111::AdapterEncodedImageCallback::AdapterEncodedImageCallback(UE::PixelStreaming::FVideoEncoderLayered * adapter,size_t stream_idx)
```

AST · строки 78–82

```
80 Инициализирует — : adapter_(adapter), stream_idx_(stream_idx)
81 Пустое тело функции.
```

<a id="sym-464283"></a>

## __anonc1ac32130111::AdapterEncodedImageCallback::OnEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 84 · function

```
EncodedImageCallback::Result __anonc1ac32130111::AdapterEncodedImageCallback::OnEncodedImage(const webrtc::EncodedImage & encoded_image,const webrtc::CodecSpecificInfo * codec_specific_info)
```

Возвращает результат adapter_->OnEncodedImage с аргументами stream_idx_, encoded_image, codec_specific_info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–89

```
88 Возвращает adapter_->OnEncodedImage(stream_idx_, encoded_image, codec_specific_info)
```

<a id="sym-464284"></a>

## __anonc1ac32130111::AdapterEncodedImageCallback::OnDroppedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 91 · function

```
void __anonc1ac32130111::AdapterEncodedImageCallback::OnDroppedFrame(EncodedImageCallback::DropReason Reason)
```

AST с фрагментами · строки 91–104

```
93 Выбор ветви — switch(Reason)
95   Ветка EncodedImageCallback::DropReason::kDroppedByEncoder
96     Вызывает UE_LOGF(LogPixelStreaming, Warning, "Frame was dropped by the encoder.")
98   Ветка EncodedImageCallback::DropReason::kDroppedByMediaOptimizations
99     Вызывает UE_LOGF(LogPixelStreaming, Warning, "Frame was dropped due to media optimization (perhaps bitrate limits).")
101   Ветка default
102     Вызывает UE_LOGF(LogPixelStreaming, Warning, "Frame was dropped due to unknown drop reason, perhaps we need a new case here.).")
```

<a id="sym-464285"></a>

## UE::PixelStreaming::FVideoEncoderLayered::FVideoEncoderLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 114 · function

```
UE::PixelStreaming::FVideoEncoderLayered::FVideoEncoderLayered(FVideoEncoderFactoryLayered & InSimulcastFactory,const webrtc::SdpVideoFormat & format)
```

AST · строки 114–121

```
115 Инициализирует — : Initialized(false) , SimulcastEncoderFactory(InSimulcastFactory) , VideoFormat(format) , EncodedCompleteCallback(nullptr)
120 Вызывает memset(&CurrentCodec, 0, sizeof(webrtc::VideoCodec))
```

<a id="sym-464286"></a>

## UE::PixelStreaming::FVideoEncoderLayered::~FVideoEncoderLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 123 · function

```
UE::PixelStreaming::FVideoEncoderLayered::~FVideoEncoderLayered()
```

AST · строки 123–126

```
125 Вызывает checkf(!IsInitialized(), TEXT("Encoder adapter being destroyed without being Released!"))
```

<a id="sym-464287"></a>

## UE::PixelStreaming::FVideoEncoderLayered::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 128 · function

```
int UE::PixelStreaming::FVideoEncoderLayered::Release()
```

AST · строки 128–148

```
132 Объявляет — FScopeLock Lock(&StreamInfosGuard);
133 Цикл с условием — while (!StreamInfos.empty())
135   Объявляет — std::unique_ptr<VideoEncoder> Encoder = std::move(StreamInfos.back().Encoder);
139   Вызывает Encoder->RegisterEncodeCompleteCallback(nullptr)
140   Вызывает Encoder->Release()
141   Вызывает StreamInfos.pop_back()
145 Записывает в Initialized значение false
147 Возвращает WEBRTC_VIDEO_CODEC_OK
```

<a id="sym-464288"></a>

## UE::PixelStreaming::FVideoEncoderLayered::InitEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 150 · function

```
int UE::PixelStreaming::FVideoEncoderLayered::InitEncode(const webrtc::VideoCodec * codec_settings,const webrtc::VideoEncoder::Settings & settings)
```

AST · строки 150–222

```
152 Объявляет — const int NumberOfStreams = GetNumberOfStreams(*codec_settings);
153 Объявляет — const int NumActiveStreams = GetNumActiveStreams(*codec_settings);
155 Записывает в CurrentCodec значение *codec_settings
158 Объявляет — const webrtc::SdpVideoFormat Format(CurrentCodec.codecType == webrtc::kVideoCodecVP8 ? "VP8" : CurrentCodec.codecType == webrtc::kVideoCodecVP9 ? "VP9" : CurrentCodec.codecType == webrtc::kVideoCodecAV1 ? "AV1" : "H264", VideoFormat.parameters);
165 Если (NumActiveStreams == 1)
168   Объявляет — const int LastStreamIndex = UE::PixelStreaming::Settings::SimulcastParameters.Layers.Num() - 1;
169   Объявляет — FVideoEncoderFactorySingleLayer* EncoderFactory = SimulcastEncoderFactory.GetEncoderFactory(LastStreamIndex);
170   Объявляет — std::unique_ptr<VideoEncoder> Encoder = EncoderFactory->CreateVideoEncoder(Format);
172   Объявляет — int ReturnCode = Encoder->InitEncode(&CurrentCodec, settings);
173   Если (ReturnCode < 0)
177     Вызывает Encoder.reset()
178     Вызывает Release()
179     Возвращает ReturnCode
182   Объявляет — std::unique_ptr<webrtc::EncodedImageCallback> Callback(new AdapterEncodedImageCallback(this, 0));
183   Вызывает Encoder->RegisterEncodeCompleteCallback(Callback.get())
184   Вызывает StreamInfos.emplace_back( std::move(Encoder), std::move(Callback), std::make_unique<webrtc::FramerateController>(CurrentCodec.maxFramerate), CurrentCodec.width, CurrentCodec.height, true, true)
189 Иначе
191   Цикл — for (int i = 0; i < NumberOfStreams; ++i)
193     Объявляет — webrtc::VideoCodec StreamCodec;
194     Объявляет — uint32_t StartBitrateKbps = CurrentCodec.simulcastStream[i].targetBitrate;
195     Вызывает PopulateStreamCodec(CurrentCodec, i, StartBitrateKbps, &StreamCodec)
197     Объявляет — FVideoEncoderFactorySingleLayer* EncoderFactory = SimulcastEncoderFactory.GetEncoderFactory(i);
198     Объявляет — std::unique_ptr<VideoEncoder> Encoder = EncoderFactory->CreateVideoEncoder(Format);
200     Объявляет — int ReturnCode = Encoder->InitEncode(&StreamCodec, settings);
201     Если (ReturnCode < 0)
205       Вызывает Encoder.reset()
206       Вызывает Release()
207       Возвращает ReturnCode
210     Объявляет — std::unique_ptr<webrtc::EncodedImageCallback> Callback(new AdapterEncodedImageCallback(this, i));
211     Вызывает Encoder->RegisterEncodeCompleteCallback(Callback.get())
212     Вызывает StreamInfos.emplace_back( std::move(Encoder), std::move(Callback), std::make_unique<webrtc::FramerateController>(StreamCodec.maxFramerate), StreamCodec.width, StreamCodec.height, true, true)
219 Записывает в Initialized значение true
221 Возвращает WEBRTC_VIDEO_CODEC_OK
```

<a id="sym-464289"></a>

## UE::PixelStreaming::FVideoEncoderLayered::Encode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 224 · function

```
int UE::PixelStreaming::FVideoEncoderLayered::Encode(const webrtc::VideoFrame & input_image,const std::vector<webrtc::VideoFrameType> * frame_types)
```

AST · строки 224–303

```
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Encoding Layer", PixelStreamingChannel)
227 Если (!IsInitialized())
229   Возвращает WEBRTC_VIDEO_CODEC_UNINITIALIZED
232 Если (EncodedCompleteCallback == nullptr)
234   Возвращает WEBRTC_VIDEO_CODEC_UNINITIALIZED
239 Объявляет — bool bSendKeyFrame = false;
240 Если (frame_types)
242   Цикл — for (size_t i = 0; i < frame_types->size(); ++i)
244     Если (frame_types->at(i) == webrtc::VideoFrameType::kVideoFrameKey)
246       Записывает в bSendKeyFrame значение true
247       Выходит из ближайшего цикла или switch — break;
252 Цикл — for (size_t StreamIdx = 0; StreamIdx < StreamInfos.size(); ++StreamIdx)
254   Если (StreamInfos[StreamIdx].KeyFrameRequest && StreamInfos[StreamIdx].bSendStream)
256     Записывает в bSendKeyFrame значение true
257     Выходит из ближайшего цикла или switch — break;
261 Объявляет — const FFrameBufferMultiFormatLayered* FrameBuffer = static_cast<FFrameBufferMultiFormatLayered*>(input_image.video_frame_buffer().get());
263 Цикл — for (size_t StreamIdx = 0; StreamIdx < StreamInfos.size(); ++StreamIdx)
266   Если (!StreamInfos[StreamIdx].bSendStream)
268     Переходит к следующей итерации — continue;
272   Объявляет — webrtc::VideoFrame NewFrame(input_image);
273   Объявляет — rtc::scoped_refptr<FFrameBufferMultiFormat> LayerFrameBuffer = FrameBuffer->GetLayer({ StreamInfos[StreamIdx].Width, StreamInfos[StreamIdx].Height });
274   Вызывает NewFrame.set_video_frame_buffer(LayerFrameBuffer)
277   Объявляет — webrtc::Timestamp FrameTimestamp = webrtc::Timestamp::Micros((1000 * NewFrame.timestamp()) / 90);
281   Объявляет — std::vector<webrtc::VideoFrameType> StreamFrameTypes(StreamInfos.size() == 1 ? GetNumberOfStreams(CurrentCodec) : 1);
282   Если (bSendKeyFrame)
284     Вызывает std::fill(StreamFrameTypes.begin(), StreamFrameTypes.end(), webrtc::VideoFrameType::kVideoFrameKey)
285     Записывает в StreamInfos[StreamIdx].KeyFrameRequest значение false
287   Иначе
289     Если (StreamInfos[StreamIdx].FramerateController->ShouldDropFrame(FrameTimestamp.us() * 1000))
291       Переходит к следующей итерации — continue;
293     Вызывает std::fill(StreamFrameTypes.begin(), StreamFrameTypes.end(), webrtc::VideoFrameType::kVideoFrameDelta)
295   Объявляет — const int RtcError = StreamInfos[StreamIdx].Encoder->Encode(NewFrame, &StreamFrameTypes);
296   Если (RtcError != WEBRTC_VIDEO_CODEC_OK)
298     Возвращает RtcError
302 Возвращает WEBRTC_VIDEO_CODEC_OK
```

<a id="sym-464290"></a>

## UE::PixelStreaming::FVideoEncoderLayered::RegisterEncodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 305 · function

```
int UE::PixelStreaming::FVideoEncoderLayered::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

AST · строки 305–309

```
307 Записывает в EncodedCompleteCallback значение callback
308 Возвращает WEBRTC_VIDEO_CODEC_OK
```

<a id="sym-464291"></a>

## UE::PixelStreaming::FVideoEncoderLayered::SetRates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 311 · function

```
void UE::PixelStreaming::FVideoEncoderLayered::SetRates(const RateControlParameters & parameters)
```

AST · строки 311–372

```
313 Если (!IsInitialized())
315   Операция — RTC_LOG(LS_WARNING) << "SetRates while not initialized"
316   Завершает вызов без значения
319 Если (parameters.framerate_fps < 1.0)
321   Операция — RTC_LOG(LS_WARNING) << "Invalid framerate: " << parameters.framerate_fps
322   Завершает вызов без значения
325 Записывает в CurrentCodec.maxFramerate значение static_cast<uint32_t>(parameters.framerate_fps + 0.5)
327 Если (StreamInfos.size() == 1)
330   Вызывает StreamInfos[0].Encoder->SetRates(parameters)
331   Завершает вызов без значения
334 Цикл — for (size_t StreamIdx = 0; StreamIdx < StreamInfos.size(); ++StreamIdx)
336   Объявляет — uint32_t StreamBitrateKbps = parameters.bitrate.GetSpatialLayerSum(StreamIdx) / 1000;
339   Если (StreamBitrateKbps > 0 && !StreamInfos[StreamIdx].bSendStream)
341     Записывает в StreamInfos[StreamIdx].KeyFrameRequest значение true
343   Записывает в StreamInfos[StreamIdx].bSendStream значение StreamBitrateKbps > 0
347   Объявляет — RateControlParameters StreamParameters = parameters;
348   Записывает в StreamParameters.bitrate значение webrtc::VideoBitrateAllocation()
349   Цикл — for (int i = 0; i < webrtc::kMaxTemporalStreams; ++i)
351     Если (parameters.bitrate.HasBitrate(StreamIdx, i))
353       Вызывает StreamParameters.bitrate.SetBitrate(0, i, parameters.bitrate.GetBitrate(StreamIdx, i))
358   Если (!parameters.bandwidth_allocation.IsZero() && parameters.bitrate.get_sum_bps() > 0)
360     Записывает в StreamParameters.bandwidth_allocation значение webrtc::DataRate::BitsPerSec((parameters.bandwidth_allocation.bps() * StreamParameters.bitrate.get_sum_bps()) / parameters.bitrate.get_sum_bps())
363     Если (StreamParameters.bandwidth_allocation.bps() < StreamParameters.bitrate.get_sum_bps())
365       Записывает в StreamParameters.bandwidth_allocation значение webrtc::DataRate::BitsPerSec(StreamParameters.bitrate.get_sum_bps())
369   Записывает в StreamParameters.framerate_fps значение std::min<double>(parameters.framerate_fps, StreamInfos[StreamIdx].FramerateController->GetMaxFramerate())
370   Вызывает StreamInfos[StreamIdx].Encoder->SetRates(StreamParameters)
```

<a id="sym-464292"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnPacketLossRateUpdate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 374 · function

```
void UE::PixelStreaming::FVideoEncoderLayered::OnPacketLossRateUpdate(float packet_loss_rate)
```

AST · строки 374–380

```
376 Перебор — for (StreamInfo& Info : StreamInfos)
378   Вызывает Info.Encoder->OnPacketLossRateUpdate(packet_loss_rate)
```

<a id="sym-464293"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnRttUpdate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 382 · function

```
void UE::PixelStreaming::FVideoEncoderLayered::OnRttUpdate(int64_t rtt_ms)
```

AST · строки 382–388

```
384 Перебор — for (StreamInfo& Info : StreamInfos)
386   Вызывает Info.Encoder->OnRttUpdate(rtt_ms)
```

<a id="sym-464294"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnLossNotification

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 390 · function

```
void UE::PixelStreaming::FVideoEncoderLayered::OnLossNotification(const LossNotification & loss_notification)
```

AST · строки 390–396

```
392 Перебор — for (StreamInfo& Info : StreamInfos)
394   Вызывает Info.Encoder->OnLossNotification(loss_notification)
```

<a id="sym-464295"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 398 · function

```
webrtc::EncodedImageCallback::Result UE::PixelStreaming::FVideoEncoderLayered::OnEncodedImage(size_t stream_idx,const webrtc::EncodedImage & encodedImage,const webrtc::CodecSpecificInfo * codecSpecificInfo)
```

AST · строки 398–409

```
403 Объявляет — webrtc::EncodedImage StreamImage(encodedImage);
404 Объявляет — webrtc::CodecSpecificInfo StreamCodecSpecific = *codecSpecificInfo;
406 Вызывает StreamImage.SetSpatialIndex(stream_idx)
408 Возвращает EncodedCompleteCallback->OnEncodedImage(StreamImage, &StreamCodecSpecific)
```

<a id="sym-464296"></a>

## UE::PixelStreaming::FVideoEncoderLayered::IsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 411 · function

```
bool UE::PixelStreaming::FVideoEncoderLayered::IsInitialized() const
```

AST · строки 411–414

```
413 Возвращает Initialized
```

<a id="sym-464297"></a>

## UE::PixelStreaming::FVideoEncoderLayered::GetEncoderInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.cpp, строка 416 · function

```
webrtc::VideoEncoder::EncoderInfo UE::PixelStreaming::FVideoEncoderLayered::GetEncoderInfo() const
```

AST · строки 416–493

```
418 Если (StreamInfos.size() == 1)
421   Возвращает StreamInfos[0].Encoder->GetEncoderInfo()
424 Объявляет — VideoEncoder::EncoderInfo EncoderInfo;
425 Записывает в EncoderInfo.implementation_name значение "PixelStreamingSimulcastEncoderAdapter"
426 Записывает в EncoderInfo.requested_resolution_alignment значение 1
427 Записывает в EncoderInfo.supports_native_handle значение true
428 Записывает в EncoderInfo.scaling_settings.thresholds значение absl::nullopt
429 Если (StreamInfos.empty())
431   Возвращает EncoderInfo
434 Записывает в EncoderInfo.scaling_settings значение VideoEncoder::ScalingSettings::kOff
435 Объявляет — int NumActiveStreams = GetNumActiveStreams(CurrentCodec);
437 Цикл — for (size_t i = 0; i < StreamInfos.size(); ++i)
439   Объявляет — VideoEncoder::EncoderInfo EncoderImplInfo = StreamInfos[i].Encoder->GetEncoderInfo();
441   Если (i == 0)
444     Обновляет EncoderInfo.implementation_name операцией += с " ("
445     Обновляет EncoderInfo.implementation_name операцией += с EncoderImplInfo.implementation_name
447     Записывает в EncoderInfo.supports_native_handle значение EncoderImplInfo.supports_native_handle
448     Записывает в EncoderInfo.has_trusted_rate_controller значение EncoderImplInfo.has_trusted_rate_controller
449     Записывает в EncoderInfo.is_hardware_accelerated значение EncoderImplInfo.is_hardware_accelerated
450     Ветка препроцессора — #if !WEBRTC_5414
451       Записывает в EncoderInfo.has_internal_source значение EncoderImplInfo.has_internal_source
454   Иначе
456     Обновляет EncoderInfo.implementation_name операцией += с ", "
457     Обновляет EncoderInfo.implementation_name операцией += с EncoderImplInfo.implementation_name
460     Обновляет EncoderInfo.supports_native_handle операцией |= с EncoderImplInfo.supports_native_handle
463     Обновляет EncoderInfo.has_trusted_rate_controller операцией &= с EncoderImplInfo.has_trusted_rate_controller
469     Обновляет EncoderInfo.is_hardware_accelerated операцией |= с EncoderImplInfo.is_hardware_accelerated
472     Ветка препроцессора — #if !WEBRTC_5414
473       Обновляет EncoderInfo.has_internal_source операцией &= с EncoderImplInfo.has_internal_source
478   Если (CurrentCodec.codecType == webrtc::kVideoCodecVP8)
480     Записывает в EncoderInfo.supports_native_handle значение true
483   Записывает в EncoderInfo.fps_allocation[i] значение EncoderImplInfo.fps_allocation[0]
484   Записывает в EncoderInfo.requested_resolution_alignment значение cricket::LeastCommonMultiple(EncoderInfo.requested_resolution_alignment, EncoderImplInfo.requested_resolution_alignment)
485   Если (NumActiveStreams == 1 && CurrentCodec.simulcastStream[i].active)
487     Записывает в EncoderInfo.scaling_settings значение EncoderImplInfo.scaling_settings
490 Обновляет EncoderInfo.implementation_name операцией += с ")"
492 Возвращает EncoderInfo
```

<a id="sym-464298"></a>

## UE::PixelStreaming::FVideoEncoderLayered::FVideoEncoderLayered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 24 · prototype

```
UE::PixelStreaming::FVideoEncoderLayered::FVideoEncoderLayered(FVideoEncoderFactoryLayered & InSimulcastFactory,const webrtc::SdpVideoFormat & format)
```

[Разбор связанной реализации](symbols-0465.md#sym-464285)

<a id="sym-464299"></a>

## UE::PixelStreaming::FVideoEncoderLayered::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 28 · prototype

```
int UE::PixelStreaming::FVideoEncoderLayered::Release()
```

[Разбор связанной реализации](symbols-0465.md#sym-464287)

Комментарий исходника

```
Implements VideoEncoder.
```

<a id="sym-464300"></a>

## UE::PixelStreaming::FVideoEncoderLayered::InitEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 29 · prototype

```
int UE::PixelStreaming::FVideoEncoderLayered::InitEncode(const webrtc::VideoCodec * codec_settings,const webrtc::VideoEncoder::Settings & settings)
```

[Разбор связанной реализации](symbols-0465.md#sym-464288)

<a id="sym-464301"></a>

## UE::PixelStreaming::FVideoEncoderLayered::Encode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 30 · prototype

```
int UE::PixelStreaming::FVideoEncoderLayered::Encode(const webrtc::VideoFrame & input_image,const std::vector<webrtc::VideoFrameType> * frame_types)
```

[Разбор связанной реализации](symbols-0465.md#sym-464289)

<a id="sym-464302"></a>

## UE::PixelStreaming::FVideoEncoderLayered::RegisterEncodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 31 · prototype

```
int UE::PixelStreaming::FVideoEncoderLayered::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

[Разбор связанной реализации](symbols-0465.md#sym-464290)

<a id="sym-464303"></a>

## UE::PixelStreaming::FVideoEncoderLayered::SetRates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 33 · prototype

```
void UE::PixelStreaming::FVideoEncoderLayered::SetRates(const RateControlParameters & parameters)
```

[Разбор связанной реализации](symbols-0465.md#sym-464291)

<a id="sym-464304"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnPacketLossRateUpdate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 34 · prototype

```
void UE::PixelStreaming::FVideoEncoderLayered::OnPacketLossRateUpdate(float packet_loss_rate)
```

[Разбор связанной реализации](symbols-0465.md#sym-464292)

<a id="sym-464305"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnRttUpdate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 35 · prototype

```
void UE::PixelStreaming::FVideoEncoderLayered::OnRttUpdate(int64_t rtt_ms)
```

[Разбор связанной реализации](symbols-0465.md#sym-464293)

<a id="sym-464306"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnLossNotification

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 36 · prototype

```
void UE::PixelStreaming::FVideoEncoderLayered::OnLossNotification(const LossNotification & loss_notification)
```

[Разбор связанной реализации](symbols-0465.md#sym-464294)

<a id="sym-464307"></a>

## UE::PixelStreaming::FVideoEncoderLayered::OnEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 41 · prototype

```
webrtc::EncodedImageCallback::Result UE::PixelStreaming::FVideoEncoderLayered::OnEncodedImage(size_t stream_idx,const webrtc::EncodedImage & encoded_image,const webrtc::CodecSpecificInfo * codec_specific_info)
```

[Разбор связанной реализации](symbols-0465.md#sym-464295)

Комментарий исходника

```
Eventual handler for the contained encoders' EncodedImageCallbacks, but
called from an internal helper that also knows the correct stream
index.
```

<a id="sym-464308"></a>

## UE::PixelStreaming::FVideoEncoderLayered::GetEncoderInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 46 · prototype

```
EncoderInfo UE::PixelStreaming::FVideoEncoderLayered::GetEncoderInfo() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464297)

<a id="sym-464309"></a>

## UE::PixelStreaming::FVideoEncoderLayered::StreamInfo::StreamInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 51 · function

```
UE::PixelStreaming::FVideoEncoderLayered::StreamInfo::StreamInfo(std::unique_ptr<webrtc::VideoEncoder> InEncoder,std::unique_ptr<webrtc::EncodedImageCallback> InCallback,std::unique_ptr<webrtc::FramerateController> InFramerateController,uint16_t InWidth,uint16_t InHeight,bool bInKeyFrame,bool bInSendStream)
```

AST · строки 51–66

```
58 Инициализирует — : Encoder(std::move(InEncoder)) , Callback(std::move(InCallback)) , FramerateController(std::move(InFramerateController)) , Width(InWidth) , Height(InHeight) , KeyFrameRequest(bInKeyFrame) , bSendStream(bInSendStream)
65 Пустое тело функции.
```

<a id="sym-464310"></a>

## UE::PixelStreaming::FVideoEncoderLayered::IsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderLayered.h, строка 76 · prototype

```
bool UE::PixelStreaming::FVideoEncoderLayered::IsInitialized() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464296)

<a id="sym-464311"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::FVideoEncoderSingleLayerHardware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 18 · function

```
UE::PixelStreaming::FVideoEncoderSingleLayerHardware::FVideoEncoderSingleLayerHardware(FVideoEncoderFactorySingleLayer & InFactory,EPixelStreamingCodec Codec)
```

AST · строки 18–22

```
19 Инициализирует — : Factory(InFactory) , Codec(Codec)
21 Пустое тело функции.
```

<a id="sym-464312"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::~FVideoEncoderSingleLayerHardware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 24 · function

```
UE::PixelStreaming::FVideoEncoderSingleLayerHardware::~FVideoEncoderSingleLayerHardware()
```

Передаёт управление Factory.ReleaseVideoEncoder с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Factory.ReleaseVideoEncoder(this)
```

<a id="sym-464313"></a>

## UE::PixelStreaming::SetInitialSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 29 · function

```
void UE::PixelStreaming::SetInitialSettings(webrtc::VideoCodec const * InCodecSettings,FVideoEncoderConfig & VideoConfig)
```

AST · строки 29–45

```
31 Записывает в VideoConfig.Preset значение PixelStreaming::Settings::GetEncoderPreset()
32 Записывает в VideoConfig.LatencyMode значение EAVLatencyMode::UltraLowLatency
34 Записывает в VideoConfig.Width значение 0
35 Записывает в VideoConfig.Height значение 0
36 Записывает в VideoConfig.TargetFramerate значение InCodecSettings->maxFramerate
37 Записывает в VideoConfig.TargetBitrate значение InCodecSettings->startBitrate
38 Записывает в VideoConfig.MaxBitrate значение InCodecSettings->maxBitrate
39 Записывает в VideoConfig.MinQuality значение (1.0f - (PixelStreaming::Settings::CVarPixelStreamingEncoderMaxQP.GetValueOnAnyThread() / 100.0f)) * 51.0f
40 Записывает в VideoConfig.MaxQuality значение (1.0f - (PixelStreaming::Settings::CVarPixelStreamingEncoderMinQP.GetValueOnAnyThread() / 100.0f)) * 51.0f
41 Записывает в VideoConfig.RateControlMode значение PixelStreaming::Settings::GetRateControlCVar()
42 Записывает в VideoConfig.bFillData значение PixelStreaming::Settings::CVarPixelStreamingEnableFillerData.GetValueOnAnyThread()
43 Записывает в VideoConfig.KeyframeInterval значение PixelStreaming::Settings::CVarPixelStreamingEncoderKeyframeInterval.GetValueOnAnyThread()
44 Записывает в VideoConfig.MultipassMode значение PixelStreaming::Settings::GetMultipassCVar()
```

<a id="sym-464314"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::InitEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 47 · function

```
int UE::PixelStreaming::FVideoEncoderSingleLayerHardware::InitEncode(webrtc::VideoCodec const * InCodecSettings,VideoEncoder::Settings const & Settings)
```

AST · строки 47–83

```
49 Записывает в WebRtcProposedTargetBitrate значение InCodecSettings->startBitrate
51 Выбор ветви — switch (Codec)
53   Ветка EPixelStreamingCodec::H264
55     Объявляет — TUniquePtr<FVideoEncoderConfigH264> VideoConfig = MakeUnique<FVideoEncoderConfigH264>();
56     Вызывает SetInitialSettings(InCodecSettings, *VideoConfig)
57     Записывает в VideoConfig->Profile значение PixelStreaming::Settings::GetH264Profile()
58     Записывает в VideoConfig->RepeatSPSPPS значение true
59     Записывает в VideoConfig->IntraRefreshPeriodFrames значение PixelStreaming::Settings::CVarPixelStreamingEncoderIntraRefreshPeriodFrames.GetValueOnAnyThread()
60     Записывает в VideoConfig->IntraRefreshCountFrames значение PixelStreaming::Settings::CVarPixelStreamingEncoderIntraRefreshCountFrames.GetValueOnAnyThread()
61     Записывает в VideoConfig->KeyframeInterval значение PixelStreaming::Settings::CVarPixelStreamingEncoderKeyframeInterval.GetValueOnAnyThread()
64     Записывает в VideoConfig->AdaptiveTransformMode значение EH264AdaptiveTransformMode::Enable
65     Записывает в VideoConfig->EntropyCodingMode значение EH264EntropyCodingMode::CABAC
66     Записывает в InitialVideoConfig значение MoveTemp(VideoConfig)
67     Возвращает WEBRTC_VIDEO_CODEC_OK
69   Ветка EPixelStreamingCodec::AV1
71     Объявляет — TUniquePtr<FVideoEncoderConfigAV1> VideoConfig = MakeUnique<FVideoEncoderConfigAV1>();
72     Вызывает SetInitialSettings(InCodecSettings, *VideoConfig)
73     Записывает в VideoConfig->RepeatSeqHdr значение true
74     Записывает в VideoConfig->IntraRefreshPeriodFrames значение PixelStreaming::Settings::CVarPixelStreamingEncoderIntraRefreshPeriodFrames.GetValueOnAnyThread()
75     Записывает в VideoConfig->IntraRefreshCountFrames значение PixelStreaming::Settings::CVarPixelStreamingEncoderIntraRefreshCountFrames.GetValueOnAnyThread()
76     Записывает в VideoConfig->KeyframeInterval значение PixelStreaming::Settings::CVarPixelStreamingEncoderKeyframeInterval.GetValueOnAnyThread()
77     Записывает в InitialVideoConfig значение MoveTemp(VideoConfig)
78     Возвращает WEBRTC_VIDEO_CODEC_OK
80   Ветка default
81     Возвращает WEBRTC_VIDEO_CODEC_ERROR
```

<a id="sym-464315"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::RegisterEncodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 85 · function

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerHardware::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

AST · строки 85–89

```
87 Записывает в OnEncodedImageCallback значение callback
88 Возвращает WEBRTC_VIDEO_CODEC_OK
```

<a id="sym-464316"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 91 · function

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Release()
```

AST · строки 91–95

```
93 Записывает в OnEncodedImageCallback значение nullptr
94 Возвращает WEBRTC_VIDEO_CODEC_OK
```

<a id="sym-464317"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPreEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 97 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPreEncode(IPixelCaptureOutputFrame & Frame)
```

AST · строки 97–106

```
99 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
100 Операция — FrameMetadata.UseCount++
101 Записывает в FrameMetadata.LastEncodeStartTime значение rtc::TimeMillis()
102 Если (FrameMetadata.UseCount == 1)
104   Записывает в FrameMetadata.FirstEncodeStartTime значение FrameMetadata.LastEncodeStartTime
```

<a id="sym-464318"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 108 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostEncode(IPixelCaptureOutputFrame & Frame)
```

AST · строки 108–114

```
110 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
111 Записывает в FrameMetadata.LastEncodeEndTime значение rtc::TimeMillis()
113 Вызывает FStats::Get()->AddFrameTimingStats(FrameMetadata)
```

<a id="sym-464319"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPrePacketization

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 116 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPrePacketization(IPixelCaptureOutputFrame & Frame)
```

AST · строки 116–124

```
118 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
119 Записывает в FrameMetadata.LastPacketizationStartTime значение rtc::TimeMillis()
120 Если (FrameMetadata.UseCount == 1)
122   Записывает в FrameMetadata.FirstPacketizationStartTime значение FrameMetadata.LastPacketizationStartTime
```

<a id="sym-464320"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostPacketization

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 126 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostPacketization(IPixelCaptureOutputFrame & Frame)
```

AST · строки 126–132

```
128 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
129 Записывает в FrameMetadata.LastPacketizationEndTime значение rtc::TimeMillis()
131 Вызывает FStats::Get()->AddFrameTimingStats(FrameMetadata)
```

<a id="sym-464321"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::WrapAdaptedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 134 · function

```
webrtc::VideoFrame UE::PixelStreaming::FVideoEncoderSingleLayerHardware::WrapAdaptedFrame(const webrtc::VideoFrame & ExistingFrame,const IPixelCaptureOutputFrame & AdaptedLayer)
```

AST · строки 134–146

```
136 Объявляет — webrtc::VideoFrame NewFrame(ExistingFrame);
137 Объявляет — const FPixelCaptureOutputFrameRHI& RHILayer = StaticCast<const FPixelCaptureOutputFrameRHI&>(AdaptedLayer);
139 Ветка препроцессора — #if WEBRTC_5414
140   Объявляет — rtc::scoped_refptr<FFrameBufferRHI> RHIBuffer = rtc::make_ref_counted<FFrameBufferRHI>(MakeShared<FVideoResourceRHI>(HardwareEncoder.Pin()->GetDevice().ToSharedRef(), FVideoResourceRHI::FRawData{ RHILayer.GetFrameTexture(), nullptr, 0 }));
141   Ветка препроцессора — #else
142     Объявляет — rtc::scoped_refptr<FFrameBufferRHI> RHIBuffer = new rtc::RefCountedObject<FFrameBufferRHI>(MakeShared<FVideoResourceRHI>(HardwareEncoder.Pin()->GetDevice().ToSharedRef(), FVideoResourceRHI::FRawData{ RHILayer.GetFrameTexture(), nullptr, 0 }));
144 Вызывает NewFrame.set_video_frame_buffer(RHIBuffer)
145 Возвращает NewFrame
```

<a id="sym-464322"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::LateInitHardwareEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 148 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::LateInitHardwareEncoder(uint32 StreamId)
```

AST · строки 148–167

```
150 Вызывает checkf(InitialVideoConfig->Width > 0 && InitialVideoConfig->Height > 0, TEXT("Encoder config must have non-zero width and height."))
152 Выбор ветви — switch (Codec)
154   Ветка EPixelStreamingCodec::H264
156     Объявляет — FVideoEncoderConfigH264& VideoConfig = *StaticCast<FVideoEncoderConfigH264*>(InitialVideoConfig.Get());
157     Записывает в HardwareEncoder значение Factory.GetOrCreateHardwareEncoder(StreamId, VideoConfig)
158     Выходит из ближайшего цикла или switch — break;
160   Ветка EPixelStreamingCodec::AV1
162     Объявляет — FVideoEncoderConfigAV1& VideoConfig = *StaticCast<FVideoEncoderConfigAV1*>(InitialVideoConfig.Get());
163     Записывает в HardwareEncoder значение Factory.GetOrCreateHardwareEncoder(StreamId, VideoConfig)
164     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-464323"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Encode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 169 · function

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Encode(webrtc::VideoFrame const & frame,std::vector<webrtc::VideoFrameType> const * frame_types)
```

AST с фрагментами · строки 169–305

```
171 Объявляет — const FFrameBufferMultiFormat* FrameBuffer = StaticCast<FFrameBufferMultiFormat*>(frame.video_frame_buffer().get());
172 Записывает в EncodingStreamId значение FrameBuffer->GetSourceStreamId()
174 Объявляет — IPixelCaptureOutputFrame* AdaptedLayer = FrameBuffer->RequestFormat(PixelCaptureBufferFormat::FORMAT_RHI);
176 Если (AdaptedLayer == nullptr)
179   Возвращает WEBRTC_VIDEO_CODEC_OK
182 Объявляет — const int32 FrameWidth = AdaptedLayer->GetWidth();
183 Объявляет — const int32 FrameHeight = AdaptedLayer->GetHeight();
187 Если (!HardwareEncoder.IsValid())
189   Записывает в InitialVideoConfig->Width значение FrameWidth
190   Записывает в InitialVideoConfig->Height значение FrameHeight
191   Вызывает LateInitHardwareEncoder(EncodingStreamId)
195 Вызывает UpdateConfig(FrameWidth, FrameHeight)
197 Если (TSharedPtr<FVideoEncoderHardware> const& PinnedHardwareEncoder = HardwareEncoder.Pin())
199   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Hardware Encoding", PixelStreamingChannel)
201   Объявляет — uint64 CurrentFrameId = AdaptedLayer->Metadata.Id;
202   Если (LastEncodedFrameId > 0)
204     Если (CurrentFrameId < LastEncodedFrameId)
206       Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Out of order frame entered hardware encoder.")
208     Иначе
208       Если (CurrentFrameId == LastEncodedFrameId)
210         Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Encoding the same frame.")
212       Иначе
212         Если (CurrentFrameId - LastEncodedFrameId > 1)
214           Вызывает UE_LOGF(LogPixelStreaming, Verbose, "Missed encoding %lld frames", CurrentFrameId - LastEncodedFrameId - 1)
217   Записывает в LastEncodedFrameId значение CurrentFrameId
219   Вызывает UpdateFrameMetadataPreEncode(*AdaptedLayer)
220   Объявляет — const FPixelCaptureOutputFrameRHI& RHILayer = StaticCast<const FPixelCaptureOutputFrameRHI&>(*AdaptedLayer);
221   Объявляет — rtc::scoped_refptr<FFrameBufferRHI> RHIBuffer;
223   Объявляет — FPixelCaptureOutputFrameRHI::WrapperFormatData WrapperData;
224   Если (RHILayer.GetWrapperFormatData(WrapperData))
228     Объявляет — FVideoDescriptor RawDescriptor = FVideoResourceRHI::GetDescriptorFrom(PinnedHardwareEncoder->GetDevice().ToSharedRef(), RHILayer.GetFrameTexture());
231     Записывает в RHIBuffer значение new rtc::RefCountedObject<FFrameBufferRHI>(MakeShared<FVideoResourceRHI>( PinnedHardwareEncoder->GetDevice().ToSharedRef(), FVideoResourceRHI::FRawData{ RHILayer.GetFrameTexture(), nullptr, 0 }, FVideoDescriptor(static_cast<EVideoFormat>(WrapperData.Format), WrapperData.Width, WrapperData.Height, RawDescriptor)))
236   Иначе
238     Записывает в RHIBuffer значение new rtc::RefCountedObject<FFrameBufferRHI>(MakeShared<FVideoResourceRHI>( PinnedHardwareEncoder->GetDevice().ToSharedRef(), FVideoResourceRHI::FRawData{ RHILayer.GetFrameTexture(), nullptr, 0 }))
243   Объявляет — const bool bKeyframe = (frame_types && (*frame_types)[0] == webrtc::VideoFrameType::kVideoFrameKey) || Factory.ShouldForceKeyframe();
245   Вызывает PinnedHardwareEncoder->SendFrame(RHIBuffer->GetVideoResource(), frame.timestamp_us(), bKeyframe)
247   Вызывает Factory.UnforceKeyFrame()
249   Вызывает UpdateFrameMetadataPostEncode(*AdaptedLayer)
251   Объявляет — FVideoPacket Packet;
252   Цикл с условием — while (PinnedHardwareEncoder->ReceivePacket(Packet))
255     Объявляет — webrtc::EncodedImage Image;
257     Записывает в Image.timing_.packetization_finish_ms значение FTimespan::FromSeconds(FPlatformTime::Seconds()).GetTotalMilliseconds()
258     Записывает в Image.timing_.encode_start_ms значение AdaptedLayer->Metadata.LastEncodeStartTime
259     Записывает в Image.timing_.encode_finish_ms значение AdaptedLayer->Metadata.LastEncodeEndTime
260     Записывает в Image.timing_.flags значение webrtc::VideoSendTiming::kTriggeredByTimer
261     Вызывает Image.SetEncodedData(webrtc::EncodedImageBuffer::Create(Packet.DataPtr.Get(), Packet.DataSize))
262     Записывает в Image._encodedWidth значение RHIBuffer->width()
263     Записывает в Image._encodedHeight значение RHIBuffer->height()
264     Записывает в Image._frameType значение Packet.bIsKeyframe ? webrtc::VideoFrameType::kVideoFrameKey : webrtc::VideoFrameType::kVideoFrameDelta
265     Записывает в Image.content_type_ значение webrtc::VideoContentType::UNSPECIFIED
266     Записывает в Image.qp_ значение Packet.QP
267     Вызывает Image.SetSpatialIndex(0)
268     Записывает в Image.rotation_ значение webrtc::VideoRotation::kVideoRotation_0
269     Вызывает Image.SetTimestamp(frame.timestamp())
270     Записывает в Image.capture_time_ms_ значение frame.timestamp_us() / 1000.0
272     Объявляет — webrtc::CodecSpecificInfo CodecInfo;
273     Выбор ветви — switch (Codec)
275       Ветка EPixelStreamingCodec::H264
276         Записывает в CodecInfo.codecType значение webrtc::VideoCodecType::kVideoCodecH264
277         Записывает в CodecInfo.codecSpecific.H264.packetization_mode значение webrtc::H264PacketizationMode::NonInterleaved
278         Записывает в CodecInfo.codecSpecific.H264.temporal_idx значение webrtc::kNoTemporalIdx
279         Записывает в CodecInfo.codecSpecific.H264.idr_frame значение Packet.bIsKeyframe
280         Записывает в CodecInfo.codecSpecific.H264.base_layer_sync значение false
282         Выходит из ближайшего цикла или switch — break;
283       Ветка EPixelStreamingCodec::AV1
284         Записывает в CodecInfo.codecType значение webrtc::VideoCodecType::kVideoCodecAV1
285         Выходит из ближайшего цикла или switch — break;
288     Ветка препроцессора — #if PIXELSTREAMING_DUMP_ENCODING
289       Вызывает Packet.WriteToFile(TEXT("SingleLayerHardware"))
292     Вызывает UpdateFrameMetadataPrePacketization(*AdaptedLayer)
294     Вызывает Factory.OnEncodedImage(Image, &CodecInfo, EncodingStreamId)
296     Вызывает UpdateFrameMetadataPostPacketization(*AdaptedLayer)
299   Возвращает WEBRTC_VIDEO_CODEC_OK
301 Иначе
303   Возвращает WEBRTC_VIDEO_CODEC_ERROR
```

<a id="sym-464324"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SetRates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 309 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SetRates(RateControlParameters const & parameters)
```

Передаёт управление PendingRateChange.Emplace с аргументами parameters. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает PendingRateChange.Emplace(parameters)
```

<a id="sym-464325"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::GetEncoderInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 314 · function

```
webrtc::VideoEncoder::EncoderInfo UE::PixelStreaming::FVideoEncoderSingleLayerHardware::GetEncoderInfo() const
```

AST · строки 314–333

```
316 Объявляет — VideoEncoder::EncoderInfo info;
317 Записывает в info.supports_native_handle значение true
318 Записывает в info.is_hardware_accelerated значение true
319 Ветка препроцессора — #if !WEBRTC_5414
320   Записывает в info.has_internal_source значение false
322 Записывает в info.supports_simulcast значение false
323 Записывает в info.implementation_name значение TCHAR_TO_UTF8(*FString::Printf(TEXT("PIXEL_STREAMING_HW_ENCODER_%s"), GDynamicRHI->GetName()))
325 Объявляет — const int LowQP = UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCLowQpThreshold.GetValueOnAnyThread();
326 Объявляет — const int HighQP = UE::PixelStreaming::Settings::CVarPixelStreamingWebRTCHighQpThreshold.GetValueOnAnyThread();
327 Записывает в info.scaling_settings значение VideoEncoder::ScalingSettings(LowQP, HighQP)
330 Записывает в info.has_trusted_rate_controller значение false
332 Возвращает info
```

<a id="sym-464326"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 335 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateConfig(uint32 width,uint32 height)
```

AST · строки 335–401

```
337 Записывает в InitialVideoConfig->Width значение width
338 Записывает в InitialVideoConfig->Height значение height
340 Если (TSharedPtr<FVideoEncoderHardware> const& PinnedHardwareEncoder = HardwareEncoder.Pin())
342   Объявляет — FVideoEncoderConfig VideoConfigMinimal = PinnedHardwareEncoder->GetMinimalConfig();
343   Объявляет — FVideoEncoderConfig* VideoConfig = &VideoConfigMinimal;
345   Выбор ветви — switch (Codec)
347     Ветка EPixelStreamingCodec::H264
348       Если (PinnedHardwareEncoder->GetInstance()->Has<FVideoEncoderConfigH264>())
350         Объявляет — FVideoEncoderConfigH264& VideoConfigH264 = PinnedHardwareEncoder->GetInstance()->Edit<FVideoEncoderConfigH264>();
351         Записывает в VideoConfig значение &VideoConfigH264
353         Записывает в VideoConfigH264.Profile значение UE::PixelStreaming::Settings::GetH264Profile()
356       Выходит из ближайшего цикла или switch — break;
357     Ветка EPixelStreamingCodec::AV1
358       Если (PinnedHardwareEncoder->GetInstance()->Has<FVideoEncoderConfigAV1>())
360         Объявляет — FVideoEncoderConfigAV1& VideoConfigAV1 = PinnedHardwareEncoder->GetInstance()->Edit<FVideoEncoderConfigAV1>();
361         Записывает в VideoConfig значение &VideoConfigAV1
364       Выходит из ближайшего цикла или switch — break;
367   Если (PendingRateChange.IsSet())
369     Объявляет — const RateControlParameters& RateChangeParams = PendingRateChange.GetValue();
371     Записывает в VideoConfig->TargetFramerate значение RateChangeParams.framerate_fps
374     Записывает в WebRtcProposedTargetBitrate значение RateChangeParams.bitrate.get_sum_kbps() * 1000
377     Вызывает PendingRateChange.Reset()
381   Объявляет — const int32 MaxBitrateCVar = UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMaxBitrate.GetValueOnAnyThread();
382   Объявляет — const int32 TargetBitrateCVar = UE::PixelStreaming::Settings::CVarPixelStreamingEncoderTargetBitrate.GetValueOnAnyThread();
383   Объявляет — const int32 MaxQPCVar = UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMaxQP.GetValueOnAnyThread();
384   Объявляет — const int32 MinQPCVar = UE::PixelStreaming::Settings::CVarPixelStreamingEncoderMinQP.GetValueOnAnyThread();
385   Объявляет — const ERateControlMode RateControlCVar = UE::PixelStreaming::Settings::GetRateControlCVar();
386   Объявляет — const EMultipassMode MultiPassCVar = UE::PixelStreaming::Settings::GetMultipassCVar();
387   Объявляет — const bool bFillerDataCVar = UE::PixelStreaming::Settings::CVarPixelStreamingEnableFillerData.GetValueOnAnyThread();
389   Записывает в VideoConfig->MaxBitrate значение MaxBitrateCVar > -1 ? MaxBitrateCVar : VideoConfig->MaxBitrate
390   Записывает в VideoConfig->TargetBitrate значение TargetBitrateCVar > -1 ? TargetBitrateCVar : WebRtcProposedTargetBitrate
391   Записывает в VideoConfig->MinQuality значение (1.0f - (MaxQPCVar / 51.0f)) * 100.0f
392   Записывает в VideoConfig->MaxQuality значение (1.0f - (MinQPCVar / 51.0f)) * 100.0f
393   Записывает в VideoConfig->RateControlMode значение RateControlCVar
394   Записывает в VideoConfig->MultipassMode значение MultiPassCVar
395   Записывает в VideoConfig->bFillData значение bFillerDataCVar
396   Записывает в VideoConfig->Width значение width
397   Записывает в VideoConfig->Height значение height
399   Вызывает PinnedHardwareEncoder->SetMinimalConfig(*VideoConfig)
```

<a id="sym-464327"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SendEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 403 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SendEncodedImage(webrtc::EncodedImage const & encoded_image,webrtc::CodecSpecificInfo const * codec_specific_info,uint32 StreamId)
```

AST · строки 403–413

```
405 Если (StreamId == EncodingStreamId)
407   Вызывает MaybeDumpFrame(encoded_image)
408   Если (OnEncodedImageCallback)
410     Вызывает OnEncodedImageCallback->OnEncodedImage(encoded_image, codec_specific_info)
```

<a id="sym-464328"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::MaybeDumpFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.cpp, строка 415 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::MaybeDumpFrame(webrtc::EncodedImage const & encoded_image)
```

AST · строки 415–433

```
418 Если (UE::PixelStreaming::Settings::CVarPixelStreamingDebugDumpFrame.GetValueOnAnyThread())
420   Объявляет — static IFileHandle* FileHandle = nullptr;
421   Если (!FileHandle)
423     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
424     Объявляет — FString TempFilePath = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), TEXT("encoded_frame"), TEXT(".raw"));
425     Записывает в FileHandle значение PlatformFile.OpenWrite(*TempFilePath)
426     Вызывает check(FileHandle)
430   Вызывает FileHandle->Write(encoded_image.data(), encoded_image.size())
431   Вызывает FileHandle->Flush()
```

<a id="sym-464329"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::FVideoEncoderSingleLayerHardware

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 19 · prototype

```
UE::PixelStreaming::FVideoEncoderSingleLayerHardware::FVideoEncoderSingleLayerHardware(FVideoEncoderFactorySingleLayer & InFactory,EPixelStreamingCodec Codec)
```

[Разбор связанной реализации](symbols-0465.md#sym-464311)

<a id="sym-464330"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::InitEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 23 · prototype

```
int UE::PixelStreaming::FVideoEncoderSingleLayerHardware::InitEncode(webrtc::VideoCodec const * codec_settings,webrtc::VideoEncoder::Settings const & settings)
```

Комментарий исходника

```
WebRTC Interface
```

<a id="sym-464331"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::RegisterEncodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 24 · prototype

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerHardware::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

[Разбор связанной реализации](symbols-0465.md#sym-464315)

<a id="sym-464332"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 25 · prototype

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Release()
```

[Разбор связанной реализации](symbols-0465.md#sym-464316)

<a id="sym-464333"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Encode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 26 · prototype

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerHardware::Encode(webrtc::VideoFrame const & frame,std::vector<webrtc::VideoFrameType> const * frame_types)
```

[Разбор связанной реализации](symbols-0465.md#sym-464323)

<a id="sym-464334"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SetRates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 27 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SetRates(RateControlParameters const & parameters)
```

[Разбор связанной реализации](symbols-0465.md#sym-464324)

<a id="sym-464335"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::GetEncoderInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 28 · prototype

```
webrtc::VideoEncoder::EncoderInfo UE::PixelStreaming::FVideoEncoderSingleLayerHardware::GetEncoderInfo() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464325)

<a id="sym-464336"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SendEncodedImage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 37 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::SendEncodedImage(webrtc::EncodedImage const & encoded_image,webrtc::CodecSpecificInfo const * codec_specific_info,uint32 StreamId)
```

[Разбор связанной реализации](symbols-0465.md#sym-464327)

<a id="sym-464337"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::LateInitHardwareEncoder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 40 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::LateInitHardwareEncoder(uint32 StreamId)
```

[Разбор связанной реализации](symbols-0465.md#sym-464322)

<a id="sym-464338"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 41 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateConfig(uint32 width,uint32 height)
```

[Разбор связанной реализации](symbols-0465.md#sym-464326)

<a id="sym-464339"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::MaybeDumpFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 42 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::MaybeDumpFrame(webrtc::EncodedImage const & encoded_image)
```

[Разбор связанной реализации](symbols-0465.md#sym-464328)

<a id="sym-464340"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPreEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 44 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPreEncode(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0465.md#sym-464317)

<a id="sym-464341"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 45 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostEncode(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0465.md#sym-464318)

<a id="sym-464342"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPrePacketization

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 46 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPrePacketization(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0465.md#sym-464319)

<a id="sym-464343"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostPacketization

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 47 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerHardware::UpdateFrameMetadataPostPacketization(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0465.md#sym-464320)

<a id="sym-464344"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerHardware::WrapAdaptedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerHardware.h, строка 48 · prototype

```
webrtc::VideoFrame UE::PixelStreaming::FVideoEncoderSingleLayerHardware::WrapAdaptedFrame(const webrtc::VideoFrame & ExistingFrame,const IPixelCaptureOutputFrame & AdaptedLayer)
```

[Разбор связанной реализации](symbols-0465.md#sym-464321)

<a id="sym-464345"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::FVideoEncoderSingleLayerVPX

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 14 · function

```
UE::PixelStreaming::FVideoEncoderSingleLayerVPX::FVideoEncoderSingleLayerVPX(int VPXVersion)
```

AST · строки 14–24

```
16 Если (VPXVersion == 8)
18   Записывает в WebRTCVPXEncoder значение webrtc::VP8Encoder::Create()
20 Иначе
20   Если (VPXVersion == 9)
22     Записывает в WebRTCVPXEncoder значение webrtc::VP9Encoder::Create()
```

<a id="sym-464346"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::InitEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 26 · function

```
int UE::PixelStreaming::FVideoEncoderSingleLayerVPX::InitEncode(webrtc::VideoCodec const * InCodecSettings,VideoEncoder::Settings const & settings)
```

Возвращает результат WebRTCVPXEncoder->InitEncode с аргументами InCodecSettings, settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает WebRTCVPXEncoder->InitEncode(InCodecSettings, settings)
```

<a id="sym-464347"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::RegisterEncodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 31 · function

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerVPX::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

Возвращает результат WebRTCVPXEncoder->RegisterEncodeCompleteCallback с аргументами callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает WebRTCVPXEncoder->RegisterEncodeCompleteCallback(callback)
```

<a id="sym-464348"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 36 · function

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Release()
```

Возвращает результат WebRTCVPXEncoder->Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает WebRTCVPXEncoder->Release()
```

<a id="sym-464349"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPreEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 41 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPreEncode(IPixelCaptureOutputFrame & Frame)
```

AST · строки 41–50

```
43 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
44 Операция — FrameMetadata.UseCount++
45 Записывает в FrameMetadata.LastEncodeStartTime значение rtc::TimeMillis()
46 Если (FrameMetadata.UseCount == 1)
48   Записывает в FrameMetadata.FirstEncodeStartTime значение FrameMetadata.LastEncodeStartTime
```

<a id="sym-464350"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPostEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 52 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPostEncode(IPixelCaptureOutputFrame & Frame)
```

AST · строки 52–58

```
54 Объявляет — FPixelCaptureFrameMetadata& FrameMetadata = Frame.Metadata;
55 Записывает в FrameMetadata.LastEncodeEndTime значение rtc::TimeMillis()
57 Вызывает FStats::Get()->AddFrameTimingStats(FrameMetadata)
```

<a id="sym-464351"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::WrapAdaptedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 60 · function

```
webrtc::VideoFrame UE::PixelStreaming::FVideoEncoderSingleLayerVPX::WrapAdaptedFrame(const webrtc::VideoFrame & ExistingFrame,const IPixelCaptureOutputFrame & AdaptedLayer)
```

AST · строки 60–71

```
62 Объявляет — webrtc::VideoFrame NewFrame(ExistingFrame);
63 Объявляет — const FPixelCaptureOutputFrameI420& AdaptedLayerI420 = StaticCast<const FPixelCaptureOutputFrameI420&>(AdaptedLayer);
64 Ветка препроцессора — #if WEBRTC_5414
65   Объявляет — rtc::scoped_refptr<FFrameBufferI420> I420Buffer = rtc::make_ref_counted<FFrameBufferI420>(AdaptedLayerI420.GetI420Buffer());
66   Ветка препроцессора — #else
67     Объявляет — rtc::scoped_refptr<FFrameBufferI420> I420Buffer = new rtc::RefCountedObject<FFrameBufferI420>(AdaptedLayerI420.GetI420Buffer());
69 Вызывает NewFrame.set_video_frame_buffer(I420Buffer)
70 Возвращает NewFrame
```

<a id="sym-464352"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Encode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 73 · function

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Encode(webrtc::VideoFrame const & frame,std::vector<webrtc::VideoFrameType> const * frame_types)
```

AST · строки 73–94

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming VPX Encoding", PixelStreamingChannel)
76 Вызывает checkf(WebRTCVPXEncoder, TEXT("WebRTCVPXEncoder was null. Should never happen."))
78 Объявляет — const FFrameBufferMultiFormat* FrameBuffer = StaticCast<FFrameBufferMultiFormat*>(frame.video_frame_buffer().get());
79 Объявляет — IPixelCaptureOutputFrame* AdaptedLayer = FrameBuffer->RequestFormat(PixelCaptureBufferFormat::FORMAT_I420);
81 Если (AdaptedLayer == nullptr)
84   Возвращает WEBRTC_VIDEO_CODEC_OK
87 Объявляет — int lidx = AdaptedLayer->Metadata.Layer;
88 Вызывает UpdateFrameMetadataPreEncode(*AdaptedLayer)
89 Объявляет — const webrtc::VideoFrame NewFrame = WrapAdaptedFrame(frame, *AdaptedLayer);
90 Объявляет — const int32 EncodeResult = WebRTCVPXEncoder->Encode(NewFrame, frame_types);
91 Вызывает UpdateFrameMetadataPostEncode(*AdaptedLayer)
93 Возвращает EncodeResult
```

<a id="sym-464353"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::SetRates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 98 · function

```
void UE::PixelStreaming::FVideoEncoderSingleLayerVPX::SetRates(RateControlParameters const & parameters)
```

Передаёт управление WebRTCVPXEncoder->SetRates с аргументами parameters. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает WebRTCVPXEncoder->SetRates(parameters)
```

<a id="sym-464354"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::GetEncoderInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.cpp, строка 103 · function

```
webrtc::VideoEncoder::EncoderInfo UE::PixelStreaming::FVideoEncoderSingleLayerVPX::GetEncoderInfo() const
```

AST · строки 103–108

```
105 Объявляет — VideoEncoder::EncoderInfo info = WebRTCVPXEncoder->GetEncoderInfo();
106 Записывает в info.supports_native_handle значение true
107 Возвращает info
```

<a id="sym-464355"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::FVideoEncoderSingleLayerVPX

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 15 · prototype

```
UE::PixelStreaming::FVideoEncoderSingleLayerVPX::FVideoEncoderSingleLayerVPX(int VPXVersion)
```

[Разбор связанной реализации](symbols-0465.md#sym-464345)

<a id="sym-464356"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::~FVideoEncoderSingleLayerVPX

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 16 · prototype

```
UE::PixelStreaming::FVideoEncoderSingleLayerVPX::~FVideoEncoderSingleLayerVPX()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464357"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::InitEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 19 · prototype

```
int UE::PixelStreaming::FVideoEncoderSingleLayerVPX::InitEncode(webrtc::VideoCodec const * codec_settings,webrtc::VideoEncoder::Settings const & settings)
```

Комментарий исходника

```
WebRTC Interface
```

<a id="sym-464358"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::RegisterEncodeCompleteCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 20 · prototype

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerVPX::RegisterEncodeCompleteCallback(webrtc::EncodedImageCallback * callback)
```

[Разбор связанной реализации](symbols-0465.md#sym-464347)

<a id="sym-464359"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 21 · prototype

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Release()
```

[Разбор связанной реализации](symbols-0465.md#sym-464348)

<a id="sym-464360"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Encode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 22 · prototype

```
int32 UE::PixelStreaming::FVideoEncoderSingleLayerVPX::Encode(webrtc::VideoFrame const & frame,std::vector<webrtc::VideoFrameType> const * frame_types)
```

[Разбор связанной реализации](symbols-0465.md#sym-464352)

<a id="sym-464361"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::SetRates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 23 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerVPX::SetRates(RateControlParameters const & parameters)
```

[Разбор связанной реализации](symbols-0465.md#sym-464353)

<a id="sym-464362"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::GetEncoderInfo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 24 · prototype

```
webrtc::VideoEncoder::EncoderInfo UE::PixelStreaming::FVideoEncoderSingleLayerVPX::GetEncoderInfo() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464354)

<a id="sym-464363"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPreEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 27 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPreEncode(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0465.md#sym-464349)

<a id="sym-464364"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPostEncode

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 28 · prototype

```
void UE::PixelStreaming::FVideoEncoderSingleLayerVPX::UpdateFrameMetadataPostEncode(IPixelCaptureOutputFrame & Frame)
```

[Разбор связанной реализации](symbols-0465.md#sym-464350)

<a id="sym-464365"></a>

## UE::PixelStreaming::FVideoEncoderSingleLayerVPX::WrapAdaptedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoEncoderSingleLayerVPX.h, строка 29 · prototype

```
webrtc::VideoFrame UE::PixelStreaming::FVideoEncoderSingleLayerVPX::WrapAdaptedFrame(const webrtc::VideoFrame & ExistingFrame,const IPixelCaptureOutputFrame & AdaptedLayer)
```

[Разбор связанной реализации](symbols-0465.md#sym-464351)

<a id="sym-464366"></a>

## UE::PixelStreaming::FVideoSource::FVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.cpp, строка 10 · function

```
UE::PixelStreaming::FVideoSource::FVideoSource(bool bInRequireUniqueId,TSharedPtr<FPixelStreamingVideoInput> InVideoInput,const TFunction<bool ()> & InShouldGenerateFramesCheck)
```

AST · строки 10–21

```
11 Инициализирует — : CurrentState(webrtc::MediaSourceInterface::SourceState::kInitializing) , VideoInput(InVideoInput) , ShouldGenerateFramesCheck(InShouldGenerateFramesCheck) , StreamId(0) , bRequireUniqueId(bInRequireUniqueId)
17 Если (bRequireUniqueId)
19   Записывает в StreamId значение FPixelStreamingVideoInput::GetUniqueStreamId()
```

<a id="sym-464367"></a>

## UE::PixelStreaming::FVideoSource::MaybePushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.cpp, строка 23 · function

```
void UE::PixelStreaming::FVideoSource::MaybePushFrame()
```

AST · строки 23–39

```
25 Если (VideoInput->IsReady())
27   Записывает в CurrentState значение webrtc::MediaSourceInterface::SourceState::kLive
29   Если (ShouldGenerateFramesCheck())
31     Вызывает PushFrame()
34   Иначе
36     Вызывает PushEmptyFrame()
```

<a id="sym-464368"></a>

## UE::PixelStreaming::FVideoSource::SetStreamId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.cpp, строка 41 · function

```
void UE::PixelStreaming::FVideoSource::SetStreamId(rtc::scoped_refptr<webrtc::VideoFrameBuffer> FrameBuffer) const
```

AST · строки 41–45

```
43 Объявляет — FFrameBufferMultiFormatBase* FrameBufferMultiFormat = StaticCast<FFrameBufferMultiFormatBase*>(FrameBuffer.get());
44 Вызывает FrameBufferMultiFormat->SetSourceStreamId(StreamId)
```

<a id="sym-464369"></a>

## UE::PixelStreaming::FVideoSource::PushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.cpp, строка 47 · function

```
void UE::PixelStreaming::FVideoSource::PushFrame()
```

AST · строки 47–65

```
49 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Push Video Frame", PixelStreamingChannel)
50 Объявляет — static int32 FrameId = 1;
52 Объявляет — rtc::scoped_refptr<webrtc::VideoFrameBuffer> FrameBuffer = VideoInput->GetFrameBuffer();
53 Если (bRequireUniqueId)
55   Вызывает SetStreamId(FrameBuffer)
57 Вызывает check(FrameBuffer->width() != 0 && FrameBuffer->height() != 0)
58 Объявляет — webrtc::VideoFrame Frame = webrtc::VideoFrame::Builder() .set_video_frame_buffer(FrameBuffer) .set_timestamp_us(rtc::TimeMicros()) .set_rotation(webrtc::VideoRotation::kVideoRotation_0) .set_id(FrameId++) .build();
64 Вызывает OnFrame(Frame)
```

<a id="sym-464370"></a>

## UE::PixelStreaming::FVideoSource::PushEmptyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.cpp, строка 67 · function

```
void UE::PixelStreaming::FVideoSource::PushEmptyFrame()
```

AST · строки 67–84

```
69 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Push Empty Video Frame", PixelStreamingChannel)
70 Объявляет — static int32 EmptyFrameId = 1;
72 Объявляет — rtc::scoped_refptr<webrtc::VideoFrameBuffer> FrameBuffer = VideoInput->GetEmptyFrameBuffer();
73 Если (bRequireUniqueId)
75   Вызывает SetStreamId(FrameBuffer)
77 Объявляет — webrtc::VideoFrame Frame = webrtc::VideoFrame::Builder() .set_video_frame_buffer(FrameBuffer) .set_timestamp_us(rtc::TimeMicros()) .set_rotation(webrtc::VideoRotation::kVideoRotation_0) .set_id(EmptyFrameId++) .build();
83 Вызывает OnFrame(Frame)
```

<a id="sym-464371"></a>

## UE::PixelStreaming::FVideoSource::FVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 24 · prototype

```
UE::PixelStreaming::FVideoSource::FVideoSource(bool bInRequiresUniqueId,TSharedPtr<FPixelStreamingVideoInput> InVideoInput,const TFunction<bool ()> & InShouldGenerateFramesCheck)
```

[Разбор связанной реализации](symbols-0465.md#sym-464366)

<a id="sym-464372"></a>

## UE::PixelStreaming::FVideoSource::~FVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 25 · prototype

```
UE::PixelStreaming::FVideoSource::~FVideoSource()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464373"></a>

## UE::PixelStreaming::FVideoSource::MaybePushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 27 · prototype

```
void UE::PixelStreaming::FVideoSource::MaybePushFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464367)

<a id="sym-464374"></a>

## UE::PixelStreaming::FVideoSource::state

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 30 · function

```
webrtc::MediaSourceInterface::SourceState UE::PixelStreaming::FVideoSource::state() const
```

AST · строки 30–30

```
30 Возвращает CurrentState
```

<a id="sym-464375"></a>

## UE::PixelStreaming::FVideoSource::remote

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 31 · function

```
bool UE::PixelStreaming::FVideoSource::remote() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-464376"></a>

## UE::PixelStreaming::FVideoSource::is_screencast

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 32 · function

```
bool UE::PixelStreaming::FVideoSource::is_screencast() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-464377"></a>

## UE::PixelStreaming::FVideoSource::needs_denoising

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 33 · function

```
absl::optional<bool> UE::PixelStreaming::FVideoSource::needs_denoising() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-464378"></a>

## UE::PixelStreaming::FVideoSource::SetStreamId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 43 · prototype

```
void UE::PixelStreaming::FVideoSource::SetStreamId(rtc::scoped_refptr<webrtc::VideoFrameBuffer> FrameBuffer) const
```

[Разбор связанной реализации](symbols-0465.md#sym-464368)

<a id="sym-464379"></a>

## UE::PixelStreaming::FVideoSource::PushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 44 · prototype

```
void UE::PixelStreaming::FVideoSource::PushFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464369)

<a id="sym-464380"></a>

## UE::PixelStreaming::FVideoSource::PushEmptyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSource.h, строка 45 · prototype

```
void UE::PixelStreaming::FVideoSource::PushEmptyFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464370)

<a id="sym-464381"></a>

## UE::PixelStreaming::FVideoSourceGroup::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 12 · function

```
TSharedPtr<FVideoSourceGroup> UE::PixelStreaming::FVideoSourceGroup::Create()
```

AST · строки 12–15

```
14 Возвращает TSharedPtr<FVideoSourceGroup>(new FVideoSourceGroup())
```

<a id="sym-464382"></a>

## UE::PixelStreaming::FVideoSourceGroup::FVideoSourceGroup

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 17 · function

```
UE::PixelStreaming::FVideoSourceGroup::FVideoSourceGroup()
```

AST · строки 17–21

```
18 Инициализирует — : bCoupleFramerate(Settings::IsCoupledFramerate() || !Settings::CVarPixelStreamingCaptureUseFence.GetValueOnAnyThread()) /* Only couple framerate if not using fence */ , FramesPerSecond(Settings::CVarPixelStreamingWebRTCFps.GetValueOnAnyThread())
20 Пустое тело функции.
```

<a id="sym-464383"></a>

## UE::PixelStreaming::FVideoSourceGroup::~FVideoSourceGroup

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 23 · function

```
UE::PixelStreaming::FVideoSourceGroup::~FVideoSourceGroup()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Stop()
```

<a id="sym-464384"></a>

## UE::PixelStreaming::FVideoSourceGroup::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 28 · function

```
void UE::PixelStreaming::FVideoSourceGroup::SetVideoInput(TSharedPtr<FPixelStreamingVideoInput> InVideoInput)
```

AST · строки 28–41

```
30 Если (VideoInput)
32   Вызывает VideoInput->OnFrameCaptured.Remove(FrameDelegateHandle)
35 Записывает в VideoInput значение InVideoInput
37 Если (VideoInput)
39   Записывает в FrameDelegateHandle значение VideoInput->OnFrameCaptured.AddSP(AsShared(), &FVideoSourceGroup::OnFrameCaptured)
```

<a id="sym-464385"></a>

## UE::PixelStreaming::FVideoSourceGroup::SetFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 43 · function

```
void UE::PixelStreaming::FVideoSourceGroup::SetFPS(int32 InFramesPerSecond)
```

Выполняет присваивание FramesPerSecond из InFramesPerSecond. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в FramesPerSecond значение InFramesPerSecond
```

<a id="sym-464386"></a>

## UE::PixelStreaming::FVideoSourceGroup::GetFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 48 · function

```
int32 UE::PixelStreaming::FVideoSourceGroup::GetFPS()
```

AST · строки 48–51

```
50 Возвращает FramesPerSecond
```

<a id="sym-464387"></a>

## UE::PixelStreaming::FVideoSourceGroup::SetCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 53 · function

```
void UE::PixelStreaming::FVideoSourceGroup::SetCoupleFramerate(bool Couple)
```

Выполняет присваивание bCoupleFramerate из Couple. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bCoupleFramerate значение Couple
```

<a id="sym-464388"></a>

## UE::PixelStreaming::FVideoSourceGroup::CreateVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 58 · function

```
rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> UE::PixelStreaming::FVideoSourceGroup::CreateVideoSource(bool bInRequireUniqueId,const TFunction<bool ()> & InShouldGenerateFramesCheck)
```

AST · строки 58–71

```
60 Ветка препроцессора — #if WEBRTC_5414
61   Объявляет — rtc::scoped_refptr<FVideoSource> NewVideoSource = rtc::scoped_refptr<FVideoSource>(new FVideoSource(bInRequireUniqueId, VideoInput, InShouldGenerateFramesCheck));
62   Ветка препроцессора — #else
63     Объявляет — rtc::scoped_refptr<FVideoSource> NewVideoSource = new FVideoSource(InStreamId, VideoInput, InShouldGenerateFramesCheck);
66 Объявляет — FScopeLock Lock(&CriticalSection);
67 Вызывает VideoSources.Add(NewVideoSource)
69 Вызывает CheckStartStopThread()
70 Возвращает NewVideoSource
```

<a id="sym-464389"></a>

## UE::PixelStreaming::FVideoSourceGroup::RemoveVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 73 · function

```
void UE::PixelStreaming::FVideoSourceGroup::RemoveVideoSource(const webrtc::VideoTrackSourceInterface * ToRemove)
```

AST · строки 73–82

```
76 Объявляет — FScopeLock Lock(&CriticalSection);
77 Вызывает VideoSources.RemoveAll([ToRemove](const rtc::scoped_refptr<FVideoSource>& Target) { return Target.get() == ToRemove; })
81 Вызывает CheckStartStopThread()
```

<a id="sym-464390"></a>

## UE::PixelStreaming::FVideoSourceGroup::RemoveVideoSource::__anonaf6c0b8b0102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 77 · function

```
UE::PixelStreaming::FVideoSourceGroup::RemoveVideoSource::__anonaf6c0b8b0102(const rtc::scoped_refptr<FVideoSource>& Target)
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — [ToRemove]
78 Возвращает Target.get() == ToRemove
```

<a id="sym-464391"></a>

## UE::PixelStreaming::FVideoSourceGroup::RemoveAllVideoSources

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 84 · function

```
void UE::PixelStreaming::FVideoSourceGroup::RemoveAllVideoSources()
```

AST · строки 84–91

```
87 Объявляет — FScopeLock Lock(&CriticalSection);
88 Вызывает VideoSources.Empty()
90 Вызывает CheckStartStopThread()
```

<a id="sym-464392"></a>

## UE::PixelStreaming::FVideoSourceGroup::Start

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 93 · function

```
void UE::PixelStreaming::FVideoSourceGroup::Start()
```

AST · строки 93–103

```
95 Если (!bRunning)
97   Если (VideoSources.Num() > 0)
99     Вызывает StartThread()
101   Записывает в bRunning значение true
```

<a id="sym-464393"></a>

## UE::PixelStreaming::FVideoSourceGroup::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 105 · function

```
void UE::PixelStreaming::FVideoSourceGroup::Stop()
```

AST · строки 105–112

```
107 Если (bRunning)
109   Вызывает StopThread()
110   Записывает в bRunning значение false
```

<a id="sym-464394"></a>

## UE::PixelStreaming::FVideoSourceGroup::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 114 · function

```
void UE::PixelStreaming::FVideoSourceGroup::Tick()
```

AST · строки 114–126

```
116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming Video Source Group Tick", PixelStreamingChannel)
117 Объявляет — FScopeLock Lock(&CriticalSection);
119 Перебор — for (auto& VideoSource : VideoSources)
121   Если (VideoSource)
123     Вызывает VideoSource->MaybePushFrame()
```

<a id="sym-464395"></a>

## UE::PixelStreaming::FVideoSourceGroup::OnFrameCaptured

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 128 · function

```
void UE::PixelStreaming::FVideoSourceGroup::OnFrameCaptured()
```

AST · строки 128–142

```
130 Если (bCoupleFramerate)
132   Вызывает Tick()
134 Иначе
137   Если (FrameRunnable && FrameRunnable->FrameEvent.Get())
139     Вызывает FrameRunnable->FrameEvent.Get()->Trigger()
```

<a id="sym-464396"></a>

## UE::PixelStreaming::FVideoSourceGroup::StartThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 144 · function

```
void UE::PixelStreaming::FVideoSourceGroup::StartThread()
```

AST · строки 144–152

```
146 Если (!bCoupleFramerate && !bThreadRunning)
148   Записывает в FrameRunnable значение MakeUnique<FFrameThread>(AsWeak())
149   Записывает в FrameThread значение FRunnableThread::Create(FrameRunnable.Get(), TEXT("FVideoSourceGroup Thread"), 0, TPri_TimeCritical)
150   Записывает в bThreadRunning значение true
```

<a id="sym-464397"></a>

## UE::PixelStreaming::FVideoSourceGroup::StopThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 154 · function

```
void UE::PixelStreaming::FVideoSourceGroup::StopThread()
```

AST · строки 154–162

```
156 Если (FrameThread != nullptr)
158   Вызывает FrameThread->Kill(true)
160 Записывает в FrameThread значение nullptr
161 Записывает в bThreadRunning значение false
```

<a id="sym-464398"></a>

## UE::PixelStreaming::FVideoSourceGroup::CheckStartStopThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 164 · function

```
void UE::PixelStreaming::FVideoSourceGroup::CheckStartStopThread()
```

AST · строки 164–178

```
166 Если (bRunning)
168   Объявляет — const int32 NumSources = VideoSources.Num();
169   Если (bThreadRunning && NumSources == 0)
171     Вызывает StopThread()
173   Иначе
173     Если (!bThreadRunning && NumSources > 0)
175       Вызывает StartThread()
```

<a id="sym-464399"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 180 · function

```
bool UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Init()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 180–183

```
182 Возвращает true
```

<a id="sym-464400"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Run

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 185 · function

```
uint32 UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Run()
```

Границы Ctags · строки 185–226

```
187 Записывает в bIsRunning значение true
189 Цикл с условием — while (bIsRunning)
191   Если (TSharedPtr<FVideoSourceGroup> VideoSourceGroup = OuterVideoSourceGroup.Pin())
193     Объявляет — const double TimeSinceLastSubmitMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - LastSubmitCycles);
196     Объявляет — const double PrecisionFactor = 0.1;
197     Объявляет — const double WaitFactor = UE::PixelStreaming::Settings::CVarPixelStreamingDecoupleWaitFactor.GetValueOnAnyThread();
200     Объявляет — const double TargetSubmitMs = 1000.0 / VideoSourceGroup->FramesPerSecond;
201     Объявляет — const double TargetSubmitMsWithPadding = TargetSubmitMs * WaitFactor;
202     Объявляет — const double CloseEnoughMs = TargetSubmitMs * PrecisionFactor;
203     Объявляет — const bool bFrameOverdue = TimeSinceLastSubmitMs >= TargetSubmitMsWithPadding;
206     Если (!bFrameOverdue)
209       Объявляет — double WaitTimeRemainingMs = TargetSubmitMsWithPadding - TimeSinceLastSubmitMs;
210       Если (WaitTimeRemainingMs > CloseEnoughMs)
212         Объявляет — bool bGotNewFrame = FrameEvent.Get()->Wait(WaitTimeRemainingMs);
213         Если (!bGotNewFrame)
215           Вызывает UE_LOGF(LogPixelStreaming, VeryVerbose, "Old frame submitted")
221     Вызывает PushFrame(VideoSourceGroup)
225 Возвращает 0
```

<a id="sym-464401"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 228 · function

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Stop()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 228–231

```
230 Записывает в bIsRunning значение false
```

<a id="sym-464402"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Exit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 233 · function

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Exit()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 233–236

```
235 Записывает в bIsRunning значение false
```

<a id="sym-464403"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 242 · function

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Tick()
```

Границы Ctags · строки 242–254

```
244 Если (TSharedPtr<FVideoSourceGroup> VideoSourceGroup = OuterVideoSourceGroup.Pin())
246   Объявляет — const uint64 NowCycles = FPlatformTime::Cycles64();
247   Объявляет — const double DeltaMs = FPlatformTime::ToMilliseconds64(NowCycles - LastSubmitCycles);
248   Объявляет — const double TargetSubmitMs = 1000.0 / VideoSourceGroup->FramesPerSecond;
249   Если (DeltaMs >= TargetSubmitMs)
251     Вызывает PushFrame(VideoSourceGroup)
```

<a id="sym-464404"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::PushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.cpp, строка 256 · function

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::PushFrame(TSharedPtr<FVideoSourceGroup> VideoSourceGroup)
```

Границы Ctags · строки 256–260

```
258 Вызывает VideoSourceGroup->Tick()
259 Записывает в LastSubmitCycles значение FPlatformTime::Cycles64()
```

<a id="sym-464405"></a>

## UE::PixelStreaming::FVideoSourceGroup::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 18 · prototype

```
TSharedPtr<FVideoSourceGroup> UE::PixelStreaming::FVideoSourceGroup::Create()
```

[Разбор связанной реализации](symbols-0465.md#sym-464381)

<a id="sym-464406"></a>

## UE::PixelStreaming::FVideoSourceGroup::~FVideoSourceGroup

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 19 · prototype

```
UE::PixelStreaming::FVideoSourceGroup::~FVideoSourceGroup()
```

[Разбор связанной реализации](symbols-0465.md#sym-464383)

<a id="sym-464407"></a>

## UE::PixelStreaming::FVideoSourceGroup::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 21 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::SetVideoInput(TSharedPtr<FPixelStreamingVideoInput> InVideoInput)
```

[Разбор связанной реализации](symbols-0465.md#sym-464384)

<a id="sym-464408"></a>

## UE::PixelStreaming::FVideoSourceGroup::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 22 · function

```
TSharedPtr<FPixelStreamingVideoInput> UE::PixelStreaming::FVideoSourceGroup::GetVideoInput()
```

AST · строки 22–22

```
22 Возвращает VideoInput
```

<a id="sym-464409"></a>

## UE::PixelStreaming::FVideoSourceGroup::SetFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 23 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::SetFPS(int32 InFramesPerSecond)
```

[Разбор связанной реализации](symbols-0465.md#sym-464385)

<a id="sym-464410"></a>

## UE::PixelStreaming::FVideoSourceGroup::GetFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 24 · prototype

```
int32 UE::PixelStreaming::FVideoSourceGroup::GetFPS()
```

[Разбор связанной реализации](symbols-0465.md#sym-464386)

<a id="sym-464411"></a>

## UE::PixelStreaming::FVideoSourceGroup::SetCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 26 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::SetCoupleFramerate(bool Couple)
```

[Разбор связанной реализации](symbols-0465.md#sym-464387)

<a id="sym-464412"></a>

## UE::PixelStreaming::FVideoSourceGroup::CreateVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 28 · prototype

```
rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> UE::PixelStreaming::FVideoSourceGroup::CreateVideoSource(bool bInRequireUniqueId,const TFunction<bool ()> & InShouldGenerateFramesCheck)
```

[Разбор связанной реализации](symbols-0465.md#sym-464388)

<a id="sym-464413"></a>

## UE::PixelStreaming::FVideoSourceGroup::RemoveVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 29 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::RemoveVideoSource(const webrtc::VideoTrackSourceInterface * ToRemove)
```

[Разбор связанной реализации](symbols-0465.md#sym-464389)

<a id="sym-464414"></a>

## UE::PixelStreaming::FVideoSourceGroup::RemoveAllVideoSources

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 30 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::RemoveAllVideoSources()
```

[Разбор связанной реализации](symbols-0465.md#sym-464391)

<a id="sym-464415"></a>

## UE::PixelStreaming::FVideoSourceGroup::Start

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 32 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::Start()
```

[Разбор связанной реализации](symbols-0465.md#sym-464392)

<a id="sym-464416"></a>

## UE::PixelStreaming::FVideoSourceGroup::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 33 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::Stop()
```

[Разбор связанной реализации](symbols-0465.md#sym-464393)

<a id="sym-464417"></a>

## UE::PixelStreaming::FVideoSourceGroup::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 34 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::Tick()
```

[Разбор связанной реализации](symbols-0465.md#sym-464394)

<a id="sym-464418"></a>

## UE::PixelStreaming::FVideoSourceGroup::IsThreadRunning

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 35 · function

```
bool UE::PixelStreaming::FVideoSourceGroup::IsThreadRunning() const
```

AST · строки 35–35

```
35 Возвращает bRunning
```

<a id="sym-464419"></a>

## UE::PixelStreaming::FVideoSourceGroup::FVideoSourceGroup

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 38 · prototype

```
UE::PixelStreaming::FVideoSourceGroup::FVideoSourceGroup()
```

[Разбор связанной реализации](symbols-0465.md#sym-464382)

<a id="sym-464420"></a>

## UE::PixelStreaming::FVideoSourceGroup::StartThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 40 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::StartThread()
```

[Разбор связанной реализации](symbols-0465.md#sym-464396)

<a id="sym-464421"></a>

## UE::PixelStreaming::FVideoSourceGroup::StopThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 41 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::StopThread()
```

[Разбор связанной реализации](symbols-0465.md#sym-464397)

<a id="sym-464422"></a>

## UE::PixelStreaming::FVideoSourceGroup::CheckStartStopThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 42 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::CheckStartStopThread()
```

[Разбор связанной реализации](symbols-0465.md#sym-464398)

<a id="sym-464423"></a>

## UE::PixelStreaming::FVideoSourceGroup::OnFrameCaptured

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 43 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::OnFrameCaptured()
```

[Разбор связанной реализации](symbols-0465.md#sym-464395)

<a id="sym-464424"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::FFrameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 48 · function

```
UE::PixelStreaming::FVideoSourceGroup::FFrameThread::FFrameThread(TWeakPtr<FVideoSourceGroup> InVideoSourceGroup)
```

AST · строки 48–51

```
49 Инициализирует — : OuterVideoSourceGroup(InVideoSourceGroup)
50 Пустое тело функции.
```

<a id="sym-464425"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::~FFrameThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 52 · prototype

```
UE::PixelStreaming::FVideoSourceGroup::FFrameThread::~FFrameThread()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464426"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 54 · prototype

```
bool UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Init()
```

[Разбор связанной реализации](symbols-0465.md#sym-464399)

<a id="sym-464427"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Run

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 55 · prototype

```
uint32 UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Run()
```

[Разбор связанной реализации](symbols-0465.md#sym-464400)

<a id="sym-464428"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 56 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Stop()
```

[Разбор связанной реализации](symbols-0465.md#sym-464401)

<a id="sym-464429"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Exit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 57 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Exit()
```

[Разбор связанной реализации](symbols-0465.md#sym-464402)

<a id="sym-464430"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::GetSingleThreadInterface

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 59 · function

```
FSingleThreadRunnable * UE::PixelStreaming::FVideoSourceGroup::FFrameThread::GetSingleThreadInterface()
```

AST · строки 59–63

```
61 Записывает в bIsRunning значение true
62 Возвращает this
```

<a id="sym-464431"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 65 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::Tick()
```

[Разбор связанной реализации](symbols-0465.md#sym-464403)

<a id="sym-464432"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::PushFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 67 · prototype

```
void UE::PixelStreaming::FVideoSourceGroup::FFrameThread::PushFrame(TSharedPtr<FVideoSourceGroup> VideoSourceGroup)
```

[Разбор связанной реализации](symbols-0465.md#sym-464404)

<a id="sym-464433"></a>

## UE::PixelStreaming::FVideoSourceGroup::FFrameThread::CalculateSleepOffsetMs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/VideoSourceGroup.h, строка 68 · prototype

```
double UE::PixelStreaming::FVideoSourceGroup::FFrameThread::CalculateSleepOffsetMs(double TargetSubmitMs,uint64 LastCaptureCycles,uint64 CyclesBetweenCaptures,bool & bResetOffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-464434"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingWebRTC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-464435"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingWebRTC)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-464436"></a>

## FWebRtcLogsRedirector::FWebRtcLogsRedirector

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 24 · function

```
FWebRtcLogsRedirector::FWebRtcLogsRedirector(rtc::LoggingSeverity Verbosity)
```

AST · строки 24–34

```
26 Вызывает UE_LOGF(LogPixelStreamingWebRTC, Verbose, "Starting WebRTC logging")
28 Вызывает rtc::LogMessage::AddLogToStream(this, Verbosity)
32 Вызывает rtc::LogMessage::LogToDebug(rtc::LS_NONE)
33 Вызывает rtc::LogMessage::SetLogToStderr(false)
```

<a id="sym-464437"></a>

## FWebRtcLogsRedirector::~FWebRtcLogsRedirector

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 36 · function

```
FWebRtcLogsRedirector::~FWebRtcLogsRedirector()
```

AST · строки 36–41

```
38 Вызывает UE_LOGF(LogPixelStreamingWebRTC, Log, "Stopping WebRTC logging")
40 Вызывает rtc::LogMessage::RemoveLogToStream(this)
```

<a id="sym-464438"></a>

## FWebRtcLogsRedirector::OnLogMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 44 · function

```
void FWebRtcLogsRedirector::OnLogMessage(const std::string & message,rtc::LoggingSeverity severity,const char * tag)
```

AST · строки 44–98

```
47 Ветка препроцессора — #if !NO_LOGGING
48   Объявляет — static const ELogVerbosity::Type RtcToUnrealLogCategoryMap[] = { ELogVerbosity::VeryVerbose, ELogVerbosity::Verbose, ELogVerbosity::Log, ELogVerbosity::Warning, ELogVerbosity::Error };
56   Если (LogPixelStreamingWebRTC.IsSuppressed(RtcToUnrealLogCategoryMap[severity]))
58     Завершает вызов без значения
61   Объявляет — size_t Size = message.size();
62   Если (Size != 0 && message.back() == '\n')
64     Операция — --Size
70   Объявляет — auto StrPtr = StringCast<TCHAR>(message.c_str(), Size);
72   Объявляет — FString Msg = FString::ConstructFromPtrSize( StrPtr.Get(), StrPtr.Length() );
74   Выбор ветви — switch (severity)
76     Ветка rtc::LS_VERBOSE
78       Вызывает UE_LOGF(LogPixelStreamingWebRTC, Verbose, "%ls", *Msg)
79       Выходит из ближайшего цикла или switch — break;
81     Ветка rtc::LS_INFO
83       Вызывает UE_LOGF(LogPixelStreamingWebRTC, Log, "%ls", *Msg)
84       Выходит из ближайшего цикла или switch — break;
86     Ветка rtc::LS_WARNING
88       Вызывает UE_LOGF(LogPixelStreamingWebRTC, Warning, "%ls", *Msg)
89       Выходит из ближайшего цикла или switch — break;
91     Ветка rtc::LS_ERROR
93       Вызывает UE_LOGF(LogPixelStreamingWebRTC, Error, "%ls", *Msg)
94       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-464439"></a>

## FWebRtcLogsRedirector::OnLogMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 100 · function

```
void FWebRtcLogsRedirector::OnLogMessage(const std::string & message)
```

AST · строки 100–104

```
103 Вызывает UE_LOGF(LogPixelStreamingWebRTC, Verbose, "%ls", *FString(message.c_str()))
```

<a id="sym-464440"></a>

## RedirectWebRtcLogsToUnreal

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.cpp, строка 107 · function

```
void RedirectWebRtcLogsToUnreal(rtc::LoggingSeverity Verbosity)
```

AST · строки 107–112

```
109 Ветка препроцессора — #if !UE_BUILD_SHIPPING
110   Объявляет — static FWebRtcLogsRedirector Redirector{ Verbosity };
```

<a id="sym-464441"></a>

## RedirectWebRtcLogsToUnreal

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/WebRTCLogging.h, строка 21 · prototype

```
void RedirectWebRtcLogsToUnreal(rtc::LoggingSeverity Verbosity)
```

[Разбор связанной реализации](symbols-0465.md#sym-464440)

<a id="sym-464442"></a>

## IPixelStreamingAudioConsumer::IPixelStreamingAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioConsumer.h, строка 11 · function

```
IPixelStreamingAudioConsumer::IPixelStreamingAudioConsumer()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-464443"></a>

## IPixelStreamingAudioConsumer::~IPixelStreamingAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioConsumer.h, строка 12 · function

```
IPixelStreamingAudioConsumer::~IPixelStreamingAudioConsumer()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-464444"></a>

## IPixelStreamingAudioConsumer::ConsumeRawPCM

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioConsumer.h, строка 13 · prototype

```
void IPixelStreamingAudioConsumer::ConsumeRawPCM(const int16_t * AudioData,int InSampleRate,size_t NChannels,size_t NFrames)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464445"></a>

## IPixelStreamingAudioConsumer::OnConsumerAdded

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioConsumer.h, строка 14 · prototype

```
void IPixelStreamingAudioConsumer::OnConsumerAdded()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464446"></a>

## IPixelStreamingAudioConsumer::OnConsumerRemoved

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioConsumer.h, строка 15 · prototype

```
void IPixelStreamingAudioConsumer::OnConsumerRemoved()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464447"></a>

## IPixelStreamingAudioInput::IPixelStreamingAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioInput.h, строка 10 · function

```
IPixelStreamingAudioInput::IPixelStreamingAudioInput()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-464448"></a>

## IPixelStreamingAudioInput::~IPixelStreamingAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioInput.h, строка 11 · function

```
IPixelStreamingAudioInput::~IPixelStreamingAudioInput()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-464449"></a>

## IPixelStreamingAudioInput::PushAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioInput.h, строка 14 · prototype

```
void IPixelStreamingAudioInput::PushAudio(const float * InBuffer,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464450"></a>

## IPixelStreamingAudioSink::IPixelStreamingAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioSink.h, строка 13 · function

```
IPixelStreamingAudioSink::IPixelStreamingAudioSink()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-464451"></a>

## IPixelStreamingAudioSink::~IPixelStreamingAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioSink.h, строка 14 · function

```
IPixelStreamingAudioSink::~IPixelStreamingAudioSink()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-464452"></a>

## IPixelStreamingAudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioSink.h, строка 15 · prototype

```
void IPixelStreamingAudioSink::AddAudioConsumer(IPixelStreamingAudioConsumer * AudioConsumer)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464453"></a>

## IPixelStreamingAudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioSink.h, строка 16 · prototype

```
void IPixelStreamingAudioSink::RemoveAudioConsumer(IPixelStreamingAudioConsumer * AudioConsumer)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464454"></a>

## IPixelStreamingAudioSink::HasAudioConsumers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingAudioSink.h, строка 17 · prototype

```
bool IPixelStreamingAudioSink::HasAudioConsumers()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464455"></a>

## IPixelStreamingModule::Get

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 31 · function

```
IPixelStreamingModule & IPixelStreamingModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked<IPixelStreamingModule>("PixelStreaming")
```

<a id="sym-464456"></a>

## IPixelStreamingModule::IsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 41 · function

```
bool IPixelStreamingModule::IsAvailable()
```

AST · строки 41–44

```
43 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreaming")
```

<a id="sym-464457"></a>

## IPixelStreamingModule::SetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 50 · prototype

```
void IPixelStreamingModule::SetCodec(EPixelStreamingCodec Codec)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464458"></a>

## IPixelStreamingModule::GetCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 56 · prototype

```
EPixelStreamingCodec IPixelStreamingModule::GetCodec() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464459"></a>

## IPixelStreamingModule::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 61 · prototype

```
IPixelStreamingModule::DECLARE_EVENT_OneParam(IPixelStreamingModule,FReadyEvent,IPixelStreamingModule &)
```

Явное объявление · строки 61–61

```
Объявляет событие. Аргументы объявления — (IPixelStreamingModule,FReadyEvent,IPixelStreamingModule &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-464460"></a>

## IPixelStreamingModule::OnReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 67 · prototype

```
FReadyEvent & IPixelStreamingModule::OnReady()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464461"></a>

## IPixelStreamingModule::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 73 · prototype

```
bool IPixelStreamingModule::IsReady()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464462"></a>

## IPixelStreamingModule::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 78 · prototype

```
bool IPixelStreamingModule::StartStreaming()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464463"></a>

## IPixelStreamingModule::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 83 · prototype

```
void IPixelStreamingModule::StopStreaming()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464464"></a>

## IPixelStreamingModule::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 89 · prototype

```
TSharedPtr<IPixelStreamingStreamer> IPixelStreamingModule::CreateStreamer(const FString & StreamerId)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464465"></a>

## IPixelStreamingModule::GetStreamerIds

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 95 · prototype

```
TArray<FString> IPixelStreamingModule::GetStreamerIds()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464466"></a>

## IPixelStreamingModule::FindStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 101 · prototype

```
TSharedPtr<IPixelStreamingStreamer> IPixelStreamingModule::FindStreamer(const FString & StreamerId)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464467"></a>

## IPixelStreamingModule::DeleteStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 108 · prototype

```
TSharedPtr<IPixelStreamingStreamer> IPixelStreamingModule::DeleteStreamer(const FString & StreamerId)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464468"></a>

## IPixelStreamingModule::DeleteStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 114 · prototype

```
void IPixelStreamingModule::DeleteStreamer(TSharedPtr<IPixelStreamingStreamer> ToBeDeleted)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464469"></a>

## IPixelStreamingModule::SetExternalVideoSourceFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 120 · prototype

```
void IPixelStreamingModule::SetExternalVideoSourceFPS(uint32 InFPS)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464470"></a>

## IPixelStreamingModule::SetExternalVideoSourceCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 126 · prototype

```
void IPixelStreamingModule::SetExternalVideoSourceCoupleFramerate(bool bShouldCoupleFPS)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464471"></a>

## IPixelStreamingModule::SetExternalVideoSourceInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 131 · prototype

```
void IPixelStreamingModule::SetExternalVideoSourceInput(TSharedPtr<FPixelStreamingVideoInput> InVideoInput)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464472"></a>

## IPixelStreamingModule::CreateExternalVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 136 · prototype

```
rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> IPixelStreamingModule::CreateExternalVideoSource()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464473"></a>

## IPixelStreamingModule::ReleaseExternalVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 141 · prototype

```
void IPixelStreamingModule::ReleaseExternalVideoSource(const webrtc::VideoTrackSourceInterface * InVideoSource)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464474"></a>

## IPixelStreamingModule::AddInputComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 147 · prototype

```
void IPixelStreamingModule::AddInputComponent(UPixelStreamingInput * InInputComponent)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464475"></a>

## IPixelStreamingModule::RemoveInputComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 153 · prototype

```
void IPixelStreamingModule::RemoveInputComponent(UPixelStreamingInput * InInputComponent)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464476"></a>

## IPixelStreamingModule::GetInputComponents

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 159 · prototype

```
const TArray<UPixelStreamingInput * > IPixelStreamingModule::GetInputComponents()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464477"></a>

## IPixelStreamingModule::CreateVideoEncoderFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 165 · prototype

```
TUniquePtr<webrtc::VideoEncoderFactory> IPixelStreamingModule::CreateVideoEncoderFactory()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464478"></a>

## IPixelStreamingModule::GetDefaultStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 171 · prototype

```
FString IPixelStreamingModule::GetDefaultStreamerID()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464479"></a>

## IPixelStreamingModule::GetDefaultSignallingURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 177 · prototype

```
FString IPixelStreamingModule::GetDefaultSignallingURL()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464480"></a>

## IPixelStreamingModule::ForEachStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingModule.h, строка 184 · prototype

```
void IPixelStreamingModule::ForEachStreamer(const TFunction<void (TSharedPtr<IPixelStreamingStreamer>)> & Func)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464481"></a>

## IPixelStreamingSignallingConnection::~IPixelStreamingSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 18 · function

```
IPixelStreamingSignallingConnection::~IPixelStreamingSignallingConnection()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-464482"></a>

## IPixelStreamingSignallingConnection::TryConnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 24 · prototype

```
void IPixelStreamingSignallingConnection::TryConnect(FString URL)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464483"></a>

## IPixelStreamingSignallingConnection::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 30 · prototype

```
void IPixelStreamingSignallingConnection::Disconnect()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464484"></a>

## IPixelStreamingSignallingConnection::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 35 · prototype

```
void IPixelStreamingSignallingConnection::Disconnect(FString Reason)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464485"></a>

## IPixelStreamingSignallingConnection::IsConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 41 · prototype

```
bool IPixelStreamingSignallingConnection::IsConnected() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464486"></a>

## IPixelStreamingSignallingConnection::SendOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 48 · prototype

```
void IPixelStreamingSignallingConnection::SendOffer(FPixelStreamingPlayerId PlayerId,const webrtc::SessionDescriptionInterface & SDP)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464487"></a>

## IPixelStreamingSignallingConnection::SendAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 55 · prototype

```
void IPixelStreamingSignallingConnection::SendAnswer(FPixelStreamingPlayerId PlayerId,const webrtc::SessionDescriptionInterface & SDP)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464488"></a>

## IPixelStreamingSignallingConnection::SendIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 62 · prototype

```
void IPixelStreamingSignallingConnection::SendIceCandidate(FPixelStreamingPlayerId PlayerId,const webrtc::IceCandidateInterface & IceCandidate)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464489"></a>

## IPixelStreamingSignallingConnection::SendDisconnectPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 69 · prototype

```
void IPixelStreamingSignallingConnection::SendDisconnectPlayer(FPixelStreamingPlayerId PlayerId,const FString & Reason)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464490"></a>

## IPixelStreamingSignallingConnection::RequestStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 74 · prototype

```
void IPixelStreamingSignallingConnection::RequestStreamerList()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464491"></a>

## IPixelStreamingSignallingConnection::SendSubscribe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 80 · prototype

```
void IPixelStreamingSignallingConnection::SendSubscribe(const FString & StreamerId)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464492"></a>

## IPixelStreamingSignallingConnection::SendUnsubscribe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 85 · prototype

```
void IPixelStreamingSignallingConnection::SendUnsubscribe()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464493"></a>

## IPixelStreamingSignallingConnection::SendOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 91 · prototype

```
void IPixelStreamingSignallingConnection::SendOffer(const webrtc::SessionDescriptionInterface & SDP)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464494"></a>

## IPixelStreamingSignallingConnection::SendAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 97 · prototype

```
void IPixelStreamingSignallingConnection::SendAnswer(const webrtc::SessionDescriptionInterface & SDP)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464495"></a>

## IPixelStreamingSignallingConnection::SendIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 103 · prototype

```
void IPixelStreamingSignallingConnection::SendIceCandidate(const webrtc::IceCandidateInterface & IceCandidate)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464496"></a>

## IPixelStreamingSignallingConnection::SetKeepAlive

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 111 · prototype

```
void IPixelStreamingSignallingConnection::SetKeepAlive(bool bKeepAlive)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464497"></a>

## IPixelStreamingSignallingConnection::SetAutoReconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 117 · prototype

```
void IPixelStreamingSignallingConnection::SetAutoReconnect(bool bAutoReconnect)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464498"></a>

## IPixelStreamingSignallingConnection::SendMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnection.h, строка 123 · prototype

```
void IPixelStreamingSignallingConnection::SendMessage(const FString & Msg)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464499"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 13 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingConnected()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464500"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 14 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464501"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 15 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingError(const FString & ErrorMsg)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464502"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 16 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464503"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 19 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription(FPixelStreamingPlayerId PlayerId,webrtc::SdpType Type,const FString & Sdp)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464504"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 20 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate(FPixelStreamingPlayerId PlayerId,const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464505"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 21 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464506"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 22 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464507"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 23 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464508"></a>

## IPixelStreamingSignallingConnectionObserver::OnPlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 24 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464509"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 27 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464510"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 28 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464511"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 29 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464512"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 30 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingPlayerCount(uint32 Count)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464513"></a>

## IPixelStreamingSignallingConnectionObserver::OnSignallingPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingSignallingConnectionObserver.h, строка 31 · prototype

```
void IPixelStreamingSignallingConnectionObserver::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464514"></a>

## IPixelStreamingStats::Get

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStats.h, строка 18 · prototype

```
IPixelStreamingStats & IPixelStreamingStats::Get()
```

[Разбор связанной реализации](symbols-0464.md#sym-463697)

Комментарий исходника

```
Singleton-like access to the Pixel Streaming stats public API.
@return Returns singleton instance of Pixel Streaming stats.
```

<a id="sym-464515"></a>

## IPixelStreamingStats::GraphValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStats.h, строка 29 · prototype

```
void IPixelStreamingStats::GraphValue(FName InName,float Value,int InSamples,float InMinRange,float InMaxRange,float InRefValue=0.0f)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464516"></a>

## IPixelStreamingStreamer::~IPixelStreamingStreamer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 23 · prototype

```
IPixelStreamingStreamer::~IPixelStreamingStreamer()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464517"></a>

## IPixelStreamingStreamer::SetStreamFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 29 · prototype

```
void IPixelStreamingStreamer::SetStreamFPS(int32 InFramesPerSecond)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464518"></a>

## IPixelStreamingStreamer::GetStreamFPS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 35 · prototype

```
int32 IPixelStreamingStreamer::GetStreamFPS()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464519"></a>

## IPixelStreamingStreamer::SetCoupleFramerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 43 · prototype

```
void IPixelStreamingStreamer::SetCoupleFramerate(bool bCouple)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464520"></a>

## IPixelStreamingStreamer::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 49 · prototype

```
void IPixelStreamingStreamer::SetVideoInput(TSharedPtr<FPixelStreamingVideoInput> Input)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464521"></a>

## IPixelStreamingStreamer::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 55 · prototype

```
TWeakPtr<FPixelStreamingVideoInput> IPixelStreamingStreamer::GetVideoInput()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464522"></a>

## IPixelStreamingStreamer::SetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 61 · prototype

```
void IPixelStreamingStreamer::SetTargetViewport(TWeakPtr<SViewport> InTargetViewport)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464523"></a>

## IPixelStreamingStreamer::GetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 67 · prototype

```
TWeakPtr<SViewport> IPixelStreamingStreamer::GetTargetViewport()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464524"></a>

## IPixelStreamingStreamer::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 74 · prototype

```
void IPixelStreamingStreamer::SetTargetWindow(TWeakPtr<SWindow> InTargetWindow)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464525"></a>

## IPixelStreamingStreamer::GetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 80 · prototype

```
TWeakPtr<SWindow> IPixelStreamingStreamer::GetTargetWindow()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464526"></a>

## IPixelStreamingStreamer::SetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 87 · prototype

```
void IPixelStreamingStreamer::SetTargetScreenRect(TWeakPtr<FIntRect> InTargetScreenRect)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464527"></a>

## IPixelStreamingStreamer::GetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 93 · prototype

```
TWeakPtr<FIntRect> IPixelStreamingStreamer::GetTargetScreenRect()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464528"></a>

## IPixelStreamingStreamer::SetSignallingServerURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 99 · prototype

```
void IPixelStreamingStreamer::SetSignallingServerURL(const FString & InSignallingServerURL)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464529"></a>

## IPixelStreamingStreamer::GetSignallingServerURL

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 105 · prototype

```
FString IPixelStreamingStreamer::GetSignallingServerURL()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464530"></a>

## IPixelStreamingStreamer::GetId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 111 · prototype

```
FString IPixelStreamingStreamer::GetId()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464531"></a>

## IPixelStreamingStreamer::IsSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 116 · prototype

```
bool IPixelStreamingStreamer::IsSignallingConnected()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464532"></a>

## IPixelStreamingStreamer::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 121 · prototype

```
void IPixelStreamingStreamer::StartStreaming()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464533"></a>

## IPixelStreamingStreamer::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 126 · prototype

```
void IPixelStreamingStreamer::StopStreaming()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464534"></a>

## IPixelStreamingStreamer::IsStreaming

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 133 · prototype

```
bool IPixelStreamingStreamer::IsStreaming() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464535"></a>

## IPixelStreamingStreamer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 138 · prototype

```
IPixelStreamingStreamer::DECLARE_EVENT_OneParam(IPixelStreamingStreamer,FPreConnectionEvent,IPixelStreamingStreamer *)
```

Явное объявление · строки 138–138

```
Объявляет событие. Аргументы объявления — (IPixelStreamingStreamer,FPreConnectionEvent,IPixelStreamingStreamer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-464536"></a>

## IPixelStreamingStreamer::OnPreConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 144 · prototype

```
FPreConnectionEvent & IPixelStreamingStreamer::OnPreConnection()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464537"></a>

## IPixelStreamingStreamer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 149 · prototype

```
IPixelStreamingStreamer::DECLARE_EVENT_OneParam(IPixelStreamingStreamer,FStreamingStartedEvent,IPixelStreamingStreamer *)
```

Явное объявление · строки 149–149

```
Объявляет событие. Аргументы объявления — (IPixelStreamingStreamer,FStreamingStartedEvent,IPixelStreamingStreamer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-464538"></a>

## IPixelStreamingStreamer::OnStreamingStarted

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 155 · prototype

```
FStreamingStartedEvent & IPixelStreamingStreamer::OnStreamingStarted()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464539"></a>

## IPixelStreamingStreamer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 160 · prototype

```
IPixelStreamingStreamer::DECLARE_EVENT_OneParam(IPixelStreamingStreamer,FStreamingStoppedEvent,IPixelStreamingStreamer *)
```

Явное объявление · строки 160–160

```
Объявляет событие. Аргументы объявления — (IPixelStreamingStreamer,FStreamingStoppedEvent,IPixelStreamingStreamer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-464540"></a>

## IPixelStreamingStreamer::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 165 · prototype

```
IPixelStreamingStreamer::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnInputReceived,FPixelStreamingPlayerId,uint8,TArray<uint8>)
```

Явное объявление · строки 165–165

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputReceived,FPixelStreamingPlayerId,uint8,TArray<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-464541"></a>

## IPixelStreamingStreamer::OnStreamingStopped

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 172 · prototype

```
FStreamingStoppedEvent & IPixelStreamingStreamer::OnStreamingStopped()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464542"></a>

## IPixelStreamingStreamer::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 177 · prototype

```
void IPixelStreamingStreamer::ForceKeyFrame()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464543"></a>

## IPixelStreamingStreamer::FreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 183 · prototype

```
void IPixelStreamingStreamer::FreezeStream(UTexture2D * Texture)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464544"></a>

## IPixelStreamingStreamer::UnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 188 · prototype

```
void IPixelStreamingStreamer::UnfreezeStream()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464545"></a>

## IPixelStreamingStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 195 · prototype

```
void IPixelStreamingStreamer::SendPlayerMessage(uint8 Type,const FString & Descriptor)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464546"></a>

## IPixelStreamingStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 203 · prototype

```
void IPixelStreamingStreamer::SendPlayerMessage(FPixelStreamingPlayerId PlayerId,uint8 Type,const FString & Descriptor)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464547"></a>

## IPixelStreamingStreamer::SendFileData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 211 · prototype

```
void IPixelStreamingStreamer::SendFileData(const TArray64<uint8> & ByteData,FString & MimeType,FString & FileExtension)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464548"></a>

## IPixelStreamingStreamer::KickPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 217 · prototype

```
void IPixelStreamingStreamer::KickPlayer(FPixelStreamingPlayerId PlayerId)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464549"></a>

## IPixelStreamingStreamer::SetPlayerLayerPreference

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 225 · prototype

```
void IPixelStreamingStreamer::SetPlayerLayerPreference(FPixelStreamingPlayerId PlayerId,int SpatialLayerId,int TemporalLayerId)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464550"></a>

## IPixelStreamingStreamer::GetConnectedPlayers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 232 · prototype

```
TArray<FPixelStreamingPlayerId> IPixelStreamingStreamer::GetConnectedPlayers()
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464551"></a>

## IPixelStreamingStreamer::SetInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 238 · prototype

```
void IPixelStreamingStreamer::SetInputHandler(TSharedPtr<IPixelStreamingInputHandler> InInputHandler)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464552"></a>

## IPixelStreamingStreamer::GetInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 244 · prototype

```
TWeakPtr<IPixelStreamingInputHandler> IPixelStreamingStreamer::GetInputHandler()
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464553"></a>

## IPixelStreamingStreamer::GetSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 250 · prototype

```
TWeakPtr<IPixelStreamingSignallingConnection> IPixelStreamingStreamer::GetSignallingConnection()
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464554"></a>

## IPixelStreamingStreamer::SetSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 257 · prototype

```
void IPixelStreamingStreamer::SetSignallingConnection(TSharedPtr<IPixelStreamingSignallingConnection> InSignallingConnection)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464555"></a>

## IPixelStreamingStreamer::GetSignallingConnectionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 264 · prototype

```
TWeakPtr<IPixelStreamingSignallingConnectionObserver> IPixelStreamingStreamer::GetSignallingConnectionObserver()
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464556"></a>

## IPixelStreamingStreamer::SetInputHandlerType

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 269 · prototype

```
void IPixelStreamingStreamer::SetInputHandlerType(EPixelStreamingInputType InputType)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464557"></a>

## IPixelStreamingStreamer::GetPeerAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 274 · prototype

```
IPixelStreamingAudioSink * IPixelStreamingStreamer::GetPeerAudioSink(FPixelStreamingPlayerId PlayerId)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464558"></a>

## IPixelStreamingStreamer::GetUnlistenedAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 279 · prototype

```
IPixelStreamingAudioSink * IPixelStreamingStreamer::GetUnlistenedAudioSink()
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464559"></a>

## IPixelStreamingStreamer::CreateAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 286 · prototype

```
TSharedPtr<IPixelStreamingAudioInput> IPixelStreamingStreamer::CreateAudioInput()
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464560"></a>

## IPixelStreamingStreamer::RemoveAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 291 · prototype

```
void IPixelStreamingStreamer::RemoveAudioInput(TSharedPtr<IPixelStreamingAudioInput> AudioInput)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464561"></a>

## IPixelStreamingStreamer::SetConfigOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 298 · prototype

```
void IPixelStreamingStreamer::SetConfigOption(const FName & OptionName,const FString & Value)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464562"></a>

## IPixelStreamingStreamer::GetConfigOption

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 299 · prototype

```
bool IPixelStreamingStreamer::GetConfigOption(const FName & OptionName,FString & OutValue)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464563"></a>

## IPixelStreamingStreamer::PlayerRequestsBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 303 · prototype

```
void IPixelStreamingStreamer::PlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464564"></a>

## IPixelStreamingStreamer::RefreshStreamBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/IPixelStreamingStreamer.h, строка 305 · prototype

```
void IPixelStreamingStreamer::RefreshStreamBitrate()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464565"></a>

## FWebRTCSoundGenerator::FWebRTCSoundGenerator

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 19 · prototype

```
FWebRTCSoundGenerator::FWebRTCSoundGenerator()
```

[Разбор связанной реализации](symbols-0464.md#sym-463094)

<a id="sym-464566"></a>

## FWebRTCSoundGenerator::OnGenerateAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 22 · prototype

```
int32 FWebRTCSoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0464.md#sym-463099)

Комментарий исходника

```
Called when a new buffer is required.
```

<a id="sym-464567"></a>

## FWebRTCSoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 25 · prototype

```
int32 FWebRTCSoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463096)

Комментарий исходника

```
Returns the number of samples to render per callback
```

<a id="sym-464568"></a>

## FWebRTCSoundGenerator::OnBeginGenerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 28 · function

```
void FWebRTCSoundGenerator::OnBeginGenerate()
```

Выполняет присваивание bGeneratingAudio из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bGeneratingAudio значение true
```

<a id="sym-464569"></a>

## FWebRTCSoundGenerator::OnEndGenerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 31 · function

```
void FWebRTCSoundGenerator::OnEndGenerate()
```

Выполняет присваивание bGeneratingAudio из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bGeneratingAudio значение false
```

<a id="sym-464570"></a>

## FWebRTCSoundGenerator::IsFinished

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 34 · function

```
bool FWebRTCSoundGenerator::IsFinished() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-464571"></a>

## FWebRTCSoundGenerator::AddAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 36 · prototype

```
void FWebRTCSoundGenerator::AddAudio(const int16_t * AudioData,int InSampleRate,size_t NChannels,size_t NFrames)
```

[Разбор связанной реализации](symbols-0464.md#sym-463098)

<a id="sym-464572"></a>

## FWebRTCSoundGenerator::GetSampleRate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 38 · function

```
int32 FWebRTCSoundGenerator::GetSampleRate()
```

AST · строки 38–38

```
38 Возвращает Params.SampleRate
```

<a id="sym-464573"></a>

## FWebRTCSoundGenerator::GetNumChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 39 · function

```
int32 FWebRTCSoundGenerator::GetNumChannels() const
```

AST · строки 39–39

```
39 Возвращает Params.NumChannels
```

<a id="sym-464574"></a>

## FWebRTCSoundGenerator::EmptyBuffers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 40 · prototype

```
void FWebRTCSoundGenerator::EmptyBuffers()
```

[Разбор связанной реализации](symbols-0464.md#sym-463097)

<a id="sym-464575"></a>

## FWebRTCSoundGenerator::SetParameters

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 41 · prototype

```
void FWebRTCSoundGenerator::SetParameters(const FSoundGeneratorInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0464.md#sym-463095)

<a id="sym-464576"></a>

## UPixelStreamingAudioComponent::UPixelStreamingAudioComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 63 · prototype

```
UPixelStreamingAudioComponent::UPixelStreamingAudioComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463080)

<a id="sym-464577"></a>

## UPixelStreamingAudioComponent::OnBeginGenerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 66 · prototype

```
void UPixelStreamingAudioComponent::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-0464.md#sym-463082)

Комментарий исходника

```
~ Begin USynthComponent interface
```

<a id="sym-464578"></a>

## UPixelStreamingAudioComponent::OnEndGenerate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 67 · prototype

```
void UPixelStreamingAudioComponent::OnEndGenerate()
```

[Разбор связанной реализации](symbols-0464.md#sym-463083)

<a id="sym-464579"></a>

## UPixelStreamingAudioComponent::CreateSoundGenerator

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 68 · prototype

```
ISoundGeneratorPtr UPixelStreamingAudioComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-0464.md#sym-463081)

<a id="sym-464580"></a>

## UPixelStreamingAudioComponent::BeginDestroy

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 72 · prototype

```
void UPixelStreamingAudioComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0464.md#sym-463084)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-464581"></a>

## UPixelStreamingAudioComponent::TickComponent

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 76 · prototype

```
void UPixelStreamingAudioComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0464.md#sym-463093)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-464582"></a>

## UPixelStreamingAudioComponent::ListenTo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 108 · prototype

```
bool UPixelStreamingAudioComponent::ListenTo(FString PlayerToListenTo)
```

[Разбор связанной реализации](symbols-0464.md#sym-463085)

Комментарий исходника

```
Listen to a specific player on the default streamer. If the player is not found this component will be silent.
```

<a id="sym-464583"></a>

## UPixelStreamingAudioComponent::StreamerListenTo

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 112 · prototype

```
bool UPixelStreamingAudioComponent::StreamerListenTo(FString StreamerId,FString PlayerToListenTo)
```

[Разбор связанной реализации](symbols-0464.md#sym-463086)

Комментарий исходника

```
Listen to a specific player. If the player is not found this component will be silent.
```

<a id="sym-464584"></a>

## UPixelStreamingAudioComponent::IsListeningToPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 116 · prototype

```
bool UPixelStreamingAudioComponent::IsListeningToPlayer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463088)

Комментарий исходника

```
True if listening to a connected WebRTC peer through Pixel Streaming.
```

<a id="sym-464585"></a>

## UPixelStreamingAudioComponent::WillListenToAnyPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 118 · prototype

```
bool UPixelStreamingAudioComponent::WillListenToAnyPlayer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463089)

<a id="sym-464586"></a>

## UPixelStreamingAudioComponent::Reset

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 122 · prototype

```
void UPixelStreamingAudioComponent::Reset()
```

[Разбор связанной реализации](symbols-0464.md#sym-463087)

Комментарий исходника

```
Stops listening to any connected player/peer and resets internal state so component is ready to listen again.
```

<a id="sym-464587"></a>

## UPixelStreamingAudioComponent::ConsumeRawPCM

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 125 · prototype

```
void UPixelStreamingAudioComponent::ConsumeRawPCM(const int16_t * AudioData,int InSampleRate,size_t NChannels,size_t NFrames)
```

[Разбор связанной реализации](symbols-0464.md#sym-463090)

Комментарий исходника

```
~ Begin IPixelStreamingAudioConsumer interface
```

<a id="sym-464588"></a>

## UPixelStreamingAudioComponent::OnConsumerAdded

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 126 · prototype

```
void UPixelStreamingAudioComponent::OnConsumerAdded()
```

[Разбор связанной реализации](symbols-0464.md#sym-463091)

<a id="sym-464589"></a>

## UPixelStreamingAudioComponent::OnConsumerRemoved

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingAudioComponent.h, строка 127 · prototype

```
void UPixelStreamingAudioComponent::OnConsumerRemoved()
```

[Разбор связанной реализации](symbols-0464.md#sym-463092)

<a id="sym-464590"></a>

## UE::PixelStreaming::ValueSize

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingBufferBuilder.h, строка 14 · function

```
size_t UE::PixelStreaming::ValueSize(T && Value)
```

Возвращает результат sizeof с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает sizeof(Value)
```

<a id="sym-464591"></a>

## UE::PixelStreaming::ValueLoc

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingBufferBuilder.h, строка 20 · function

```
const void * UE::PixelStreaming::ValueLoc(T && Value)
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 20–23

```
22 Возвращает &Value
```

<a id="sym-464592"></a>

## UE::PixelStreaming::ValueSize

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingBufferBuilder.h, строка 25 · function

```
size_t UE::PixelStreaming::ValueSize(FString && Value)
```

AST · строки 25–28

```
27 Возвращает Value.Len() * sizeof(TCHAR)
```

<a id="sym-464593"></a>

## UE::PixelStreaming::ValueLoc

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingBufferBuilder.h, строка 30 · function

```
const void * UE::PixelStreaming::ValueLoc(FString && Value)
```

AST · строки 30–33

```
32 Возвращает *Value
```

<a id="sym-464594"></a>

## UE::PixelStreaming::BufferBuilder::BufferBuilder

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingBufferBuilder.h, строка 40 · function

```
UE::PixelStreaming::BufferBuilder::BufferBuilder(size_t size)
```

AST · строки 40–41

```
41 Инициализирует — : Buffer(size), Pos(0)
41 Пустое тело функции.
```

<a id="sym-464595"></a>

## UE::PixelStreaming::BufferBuilder::Insert

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingBufferBuilder.h, строка 44 · function

```
void UE::PixelStreaming::BufferBuilder::Insert(T && Value)
```

AST · строки 44–50

```
46 Объявляет — const size_t VSize = ValueSize(Forward<T>(Value));
47 Объявляет — const void* VLoc = ValueLoc(Forward<T>(Value));
48 Вызывает FMemory::Memcpy(Buffer.MutableData() + Pos, VLoc, VSize)
49 Обновляет Pos операцией += с VSize
```

<a id="sym-464596"></a>

## FPixelStreamingDataChannel::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 16 · prototype

```
TSharedPtr<FPixelStreamingDataChannel> FPixelStreamingDataChannel::Create(rtc::scoped_refptr<webrtc::DataChannelInterface> InChannel)
```

[Разбор связанной реализации](symbols-0464.md#sym-463255)

<a id="sym-464597"></a>

## FPixelStreamingDataChannel::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 17 · prototype

```
TSharedPtr<FPixelStreamingDataChannel> FPixelStreamingDataChannel::Create(FPixelStreamingPeerConnection & Connection,int32 SendStreamId,int32 RecvStreamId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463256)

<a id="sym-464598"></a>

## FPixelStreamingDataChannel::~FPixelStreamingDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 18 · prototype

```
FPixelStreamingDataChannel::~FPixelStreamingDataChannel()
```

[Разбор связанной реализации](symbols-0464.md#sym-463259)

<a id="sym-464599"></a>

## FPixelStreamingDataChannel::SendMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 26 · function

```
bool FPixelStreamingDataChannel::SendMessage(uint8 Type,Args...VarArgs)
```

AST · строки 26–37

```
28 Если (SendChannel->state() != webrtc::DataChannelInterface::DataState::kOpen)
30   Возвращает false
33 Объявляет — UE::PixelStreaming::BufferBuilder Builder(sizeof(Type) + (0 + ... + UE::PixelStreaming::ValueSize(Forward<Args>(VarArgs))));
34 Вызывает Builder.Insert(Type)
35 Операция — (Builder.Insert(Forward<Args>(VarArgs)), ...)
36 Возвращает SendChannel->Send(webrtc::DataBuffer(Builder.Buffer, true))
```

<a id="sym-464600"></a>

## FPixelStreamingDataChannel::SendArbitraryData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 45 · prototype

```
bool FPixelStreamingDataChannel::SendArbitraryData(uint8 Type,const TArray64<uint8> & DataBytes) const
```

[Разбор связанной реализации](symbols-0464.md#sym-463260)

Комментарий исходника

```
Sends a large buffer of data to the data channel.
@param Type See SendMessage. The type of the message.
@param DataBytes The raw byte buffer to send.
@returns True when all data was successfully sent.
```

<a id="sym-464601"></a>

## FPixelStreamingDataChannel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 50 · prototype

```
FPixelStreamingDataChannel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOpen,FPixelStreamingDataChannel &)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpen,FPixelStreamingDataChannel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-464602"></a>

## FPixelStreamingDataChannel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 56 · prototype

```
FPixelStreamingDataChannel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnClosed,FPixelStreamingDataChannel &)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClosed,FPixelStreamingDataChannel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-464603"></a>

## FPixelStreamingDataChannel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 62 · prototype

```
FPixelStreamingDataChannel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMessage,uint8,const webrtc::DataBuffer &)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessage,uint8,const webrtc::DataBuffer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-464604"></a>

## FPixelStreamingDataChannel::OnStateChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 67 · prototype

```
void FPixelStreamingDataChannel::OnStateChange()
```

[Разбор связанной реализации](symbols-0464.md#sym-463261)

Комментарий исходника

```
webrtc::DataChannelObserver implementation.
```

<a id="sym-464605"></a>

## FPixelStreamingDataChannel::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 68 · prototype

```
void FPixelStreamingDataChannel::OnMessage(const webrtc::DataBuffer & Buffer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463263)

<a id="sym-464606"></a>

## FPixelStreamingDataChannel::FPixelStreamingDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 74 · prototype

```
FPixelStreamingDataChannel::FPixelStreamingDataChannel(rtc::scoped_refptr<webrtc::DataChannelInterface> InChannel)
```

[Разбор связанной реализации](symbols-0464.md#sym-463257)

<a id="sym-464607"></a>

## FPixelStreamingDataChannel::FPixelStreamingDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDataChannel.h, строка 75 · prototype

```
FPixelStreamingDataChannel::FPixelStreamingDataChannel(FPixelStreamingPeerConnection & Connection,int32 SendStreamId,int32 RecvStreamId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463258)

<a id="sym-464608"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 26 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FConnectedToSignallingServer)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FConnectedToSignallingServer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464609"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 30 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE(FConnectedToSignallingServerNative)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FConnectedToSignallingServerNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464610"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 37 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FDisconnectedFromSignallingServer)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FDisconnectedFromSignallingServer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464611"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 41 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE(FDisconnectedFromSignallingServerNative)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FDisconnectedFromSignallingServerNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464612"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 48 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FNewConnection,FString,StreamerId,FString,PlayerId,bool,QualityController)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FNewConnection,FString,StreamerId,FString,PlayerId,bool,QualityController). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-464613"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 52 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FNewConnectionNative,FString,FPixelStreamingPlayerId,bool)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FNewConnectionNative,FString,FPixelStreamingPlayerId,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-464614"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 59 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FClosedConnection,FString,StreamerId,FString,PlayerId,bool,WasQualityController)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FClosedConnection,FString,StreamerId,FString,PlayerId,bool,WasQualityController). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-464615"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 63 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FClosedConnectionNative,FString,FPixelStreamingPlayerId,bool)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FClosedConnectionNative,FString,FPixelStreamingPlayerId,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-464616"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 71 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAllConnectionsClosed,FString,StreamerId)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FAllConnectionsClosed,FString,StreamerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-464617"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 75 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FAllConnectionsClosedNative,FString)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FAllConnectionsClosedNative,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-464618"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 82 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FQualityControllerChanged,FString,FPixelStreamingPlayerId)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FQualityControllerChanged,FString,FPixelStreamingPlayerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-464619"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 89 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FDataChannelOpen,FString,FPixelStreamingPlayerId,FPixelStreamingDataChannel *)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataChannelOpen,FString,FPixelStreamingPlayerId,FPixelStreamingDataChannel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-464620"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 96 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FDataChannelClosed,FString,FPixelStreamingPlayerId)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataChannelClosed,FString,FPixelStreamingPlayerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-464621"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 103 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FStatsChanged,FString,PlayerId,FName,StatName,float,StatValue)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FStatsChanged,FString,PlayerId,FName,StatName,float,StatValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-464622"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 107 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FStatChangedNative,FPixelStreamingPlayerId,FName,float)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FStatChangedNative,FPixelStreamingPlayerId,FName,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-464623"></a>

## UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 114 · prototype

```
UPixelStreamingDelegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FFallbackToSoftwareEncodering)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FFallbackToSoftwareEncodering). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464624"></a>

## UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 118 · prototype

```
UPixelStreamingDelegates::DECLARE_MULTICAST_DELEGATE(FFallbackToSoftwareEncoderingNative)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FFallbackToSoftwareEncoderingNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464625"></a>

## UPixelStreamingDelegates::CreateInstance

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 124 · prototype

```
UPixelStreamingDelegates * UPixelStreamingDelegates::CreateInstance()
```

[Разбор связанной реализации](symbols-0464.md#sym-463265)

Комментарий исходника

```
Create the singleton.
```

<a id="sym-464626"></a>

## UPixelStreamingDelegates::GetPixelStreamingDelegates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 126 · function

```
UPixelStreamingDelegates * UPixelStreamingDelegates::GetPixelStreamingDelegates()
```

Возвращает результат CreateInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает CreateInstance()
```

<a id="sym-464627"></a>

## UPixelStreamingDelegates::~UPixelStreamingDelegates

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingDelegates.h, строка 131 · function

```
UPixelStreamingDelegates::~UPixelStreamingDelegates()
```

AST · строки 131–135

```
133 Записывает в Singleton значение nullptr
134 Записывает в bIsExiting значение true
```

<a id="sym-464628"></a>

## UPixelStreamingInput::UPixelStreamingInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 20 · prototype

```
UPixelStreamingInput::UPixelStreamingInput(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0464.md#sym-463266)

<a id="sym-464629"></a>

## UPixelStreamingInput::BeginPlay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 21 · prototype

```
void UPixelStreamingInput::BeginPlay()
```

[Разбор связанной реализации](symbols-0464.md#sym-463267)

<a id="sym-464630"></a>

## UPixelStreamingInput::EndPlay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 22 · prototype

```
void UPixelStreamingInput::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0464.md#sym-463268)

<a id="sym-464631"></a>

## UPixelStreamingInput::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 25 · prototype

```
UPixelStreamingInput::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnInput,const FString &,Descriptor)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInput,const FString &,Descriptor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-464632"></a>

## UPixelStreamingInput::SendPixelStreamingResponse

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 34 · prototype

```
void UPixelStreamingInput::SendPixelStreamingResponse(const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0464.md#sym-463269)

Комментарий исходника

```
Send a response back to the source of the UI interactions.
@param Descriptor - A generic descriptor string.
```

<a id="sym-464633"></a>

## UPixelStreamingInput::GetJsonStringValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 48 · prototype

```
void UPixelStreamingInput::GetJsonStringValue(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

[Разбор связанной реализации](symbols-0464.md#sym-463271)

Комментарий исходника

```
Helper function to extract a string field from a JSON descriptor of a
UI interaction given its field name.
The field name may be hierarchical, delimited by a period. For example,
to access the Width value of a Resolution command above you should use
"Resolution.Width" to get the width value.
@param Descriptor - The UI interaction JSON descriptor.
@param FieldName - The name of the field to look for in the JSON.
@param StringValue - The string value associated with the field name.
@param Success - True if the field exists in the JSON data.
```

<a id="sym-464634"></a>

## UPixelStreamingInput::AddJsonStringValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingInputComponent.h, строка 60 · prototype

```
void UPixelStreamingInput::AddJsonStringValue(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

[Разбор связанной реализации](symbols-0464.md#sym-463272)

Комментарий исходника

```
Helper function to add a string field to a JSON descriptor. This produces
a new descriptor which may then be chained to add further string fields.
@param Descriptor - The initial JSON descriptor which may be blank initially.
@param FieldName - The name of the field to add to the JSON.
@param StringValue - The string value associated with the field name.
@param NewDescriptor - The JSON descriptor with the string field added.
@param Success - True if the string field could be added successfully.
```

<a id="sym-464635"></a>

## IPixelStreamingStatsSource::~IPixelStreamingStatsSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 23 · prototype

```
IPixelStreamingStatsSource::~IPixelStreamingStatsSource()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464636"></a>

## IPixelStreamingStatsSource::PollStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 25 · prototype

```
void IPixelStreamingStatsSource::PollStats() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-464637"></a>

## FPixelStreamingPeerConnection::~FPixelStreamingPeerConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 34 · prototype

```
FPixelStreamingPeerConnection::~FPixelStreamingPeerConnection()
```

[Разбор связанной реализации](symbols-0464.md#sym-463369)

<a id="sym-464638"></a>

## FPixelStreamingPeerConnection::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 44 · prototype

```
TUniquePtr<FPixelStreamingPeerConnection> FPixelStreamingPeerConnection::Create(const FRTCConfig & RTCConfig,bool IsSFU=false)
```

[Разбор связанной реализации](symbols-0464.md#sym-463370)

Комментарий исходника

```
Creates a new peer connection using the given RTC configuration.
@param Config The RTC configuration for the connection. Usually provided from the signalling server.
@param IsSFU Set to true to create a peer connection to an SFU. Controls whether it recieves simulcast and some audio settings are affected.
@returns A new peer connection ready to be used.
```

<a id="sym-464639"></a>

## FPixelStreamingPeerConnection::Shutdown

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 49 · prototype

```
void FPixelStreamingPeerConnection::Shutdown()
```

[Разбор связанной реализации](symbols-0464.md#sym-463371)

Комментарий исходника

```
Shuts down the WebRTC thread and destroys the peer connection factory. No peer connections should be in use after this call.
```

<a id="sym-464640"></a>

## FPixelStreamingPeerConnection::CreateOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 80 · prototype

```
void FPixelStreamingPeerConnection::CreateOffer(EReceiveMediaOption ReceiveOption,const SDPCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463372)

Комментарий исходника

```
Asynchronously creates an offer session description for this local peer connection.
@param ReceiveOption Indicates what kind of media this connection intends to receive.
@param SuccessCallback A callback to be called when the offer is ready.
@param ErrorCallback A callback to be called on the event of an error.
```

<a id="sym-464641"></a>

## FPixelStreamingPeerConnection::CreateAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 88 · prototype

```
void FPixelStreamingPeerConnection::CreateAnswer(EReceiveMediaOption ReceiveOption,const SDPCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463373)

Комментарий исходника

```
Asynchronously creates an answer session description for this local peer connection.
@param ReceiveOption Indicates what kind of media this connection intends to receive.
@param SuccessCallback A callback to be called when the offer is ready.
@param ErrorCallback A callback to be called on the event of an error.
```

<a id="sym-464642"></a>

## FPixelStreamingPeerConnection::ReceiveOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 96 · prototype

```
void FPixelStreamingPeerConnection::ReceiveOffer(const FString & SDP,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463374)

Комментарий исходника

```
Asynchronously sets the remote description from a session description string offered from a signalling server.
@param SDP The string representation of the remote session description.
@param SuccessCallback A callback to be called when the remote description was successfully set.
@param ErrorCallback A callback to be called on the event of an error.
```

<a id="sym-464643"></a>

## FPixelStreamingPeerConnection::ReceiveAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 104 · prototype

```
void FPixelStreamingPeerConnection::ReceiveAnswer(const FString & SDP,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463375)

Комментарий исходника

```
Asynchronously sets the remote description from a session description string answered from a signalling server.
@param SDP The string representation of the remote session description.
@param SuccessCallback A callback to be called when the remote description was successfully set.
@param ErrorCallback A callback to be called on the event of an error.
```

<a id="sym-464644"></a>

## FPixelStreamingPeerConnection::SetLocalDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 112 · prototype

```
void FPixelStreamingPeerConnection::SetLocalDescription(webrtc::SessionDescriptionInterface * SDP,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463376)

Комментарий исходника

```
Asynchronously sets the local description using the given session description object.
@param SDP The WebRTC session description object.
@param SuccessCallback A callback to be called when the local description was successfully set.
@param ErrorCallback A callback to be called on the event of an error.
```

<a id="sym-464645"></a>

## FPixelStreamingPeerConnection::SetRemoteDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 120 · prototype

```
void FPixelStreamingPeerConnection::SetRemoteDescription(webrtc::SessionDescriptionInterface * SDP,const VoidCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463379)

Комментарий исходника

```
Asynchronously sets the remote description using the given session description object.
@param SDP The WebRTC session description object.
@param SuccessCallback A callback to be called when the remote description was successfully set.
@param ErrorCallback A callback to be called on the event of an error.
```

<a id="sym-464646"></a>

## FPixelStreamingPeerConnection::GetLocalDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 126 · prototype

```
const webrtc::SessionDescriptionInterface * FPixelStreamingPeerConnection::GetLocalDescription() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463382)

Комментарий исходника

```
Gets the current local description.
@returns The session description object representing the local description. Can be nullptr.
```

<a id="sym-464647"></a>

## FPixelStreamingPeerConnection::GetRemoteDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 132 · prototype

```
const webrtc::SessionDescriptionInterface * FPixelStreamingPeerConnection::GetRemoteDescription() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463383)

Комментарий исходника

```
Gets the current remote description.
@returns The session description object representing the remote description. Can be nullptr.
```

<a id="sym-464648"></a>

## FPixelStreamingPeerConnection::SetVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 138 · prototype

```
void FPixelStreamingPeerConnection::SetVideoSource(rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> InVideoSource)
```

[Разбор связанной реализации](symbols-0464.md#sym-463385)

Комментарий исходника

```
Sets a video source that can supply this connection with frame data.
@params InVideoSource The source of frame data.
```

<a id="sym-464649"></a>

## FPixelStreamingPeerConnection::SetAudioSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 144 · prototype

```
void FPixelStreamingPeerConnection::SetAudioSource(rtc::scoped_refptr<webrtc::AudioSourceInterface> InAudioSource)
```

[Разбор связанной реализации](symbols-0464.md#sym-463387)

Комментарий исходника

```
Sets an audio source that can supply this connection with audio data.
@params InAudioSource The source of audio data.
```

<a id="sym-464650"></a>

## FPixelStreamingPeerConnection::GetVideoSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 150 · function

```
rtc::scoped_refptr<webrtc::VideoTrackSourceInterface> FPixelStreamingPeerConnection::GetVideoSource() const
```

AST · строки 150–150

```
150 Возвращает VideoSource
```

<a id="sym-464651"></a>

## FPixelStreamingPeerConnection::GetAudioSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 156 · function

```
rtc::scoped_refptr<webrtc::AudioSourceInterface> FPixelStreamingPeerConnection::GetAudioSource() const
```

AST · строки 156–156

```
156 Возвращает AudioSource
```

<a id="sym-464652"></a>

## FPixelStreamingPeerConnection::SetVideoSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 162 · prototype

```
void FPixelStreamingPeerConnection::SetVideoSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * InSink)
```

[Разбор связанной реализации](symbols-0464.md#sym-463388)

Комментарий исходника

```
Sets a video sink on this connection that will receive frame data from this connection.
@param InSink The sink that will receive the frame data.
```

<a id="sym-464653"></a>

## FPixelStreamingPeerConnection::SetAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 168 · prototype

```
void FPixelStreamingPeerConnection::SetAudioSink(TSharedPtr<IPixelStreamingAudioSink> InSink)
```

[Разбор связанной реализации](symbols-0464.md#sym-463389)

Комментарий исходника

```
Sets an audio sink on this connection that will receive audio data from this connection.
@param InSink The sink that will receive the audio data.
```

<a id="sym-464654"></a>

## FPixelStreamingPeerConnection::GetVideoSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 174 · function

```
rtc::VideoSinkInterface<webrtc::VideoFrame> * FPixelStreamingPeerConnection::GetVideoSink()
```

AST · строки 174–174

```
174 Возвращает VideoSink
```

<a id="sym-464655"></a>

## FPixelStreamingPeerConnection::GetAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 180 · function

```
TSharedPtr<IPixelStreamingAudioSink> FPixelStreamingPeerConnection::GetAudioSink()
```

AST · строки 180–180

```
180 Возвращает AudioSink
```

<a id="sym-464656"></a>

## FPixelStreamingPeerConnection::ForEachTransceiver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 187 · prototype

```
void FPixelStreamingPeerConnection::ForEachTransceiver(const TFunction<void (rtc::scoped_refptr<webrtc::RtpTransceiverInterface>)> & Func)
```

[Разбор связанной реализации](symbols-0464.md#sym-463390)

Комментарий исходника

```
@brief A method for iterating through all of the tranceivers on the peer connection. You could use this to check for the existence of an audio/video transceiver

@param Func The lambda to execute with each transceiver
```

<a id="sym-464657"></a>

## FPixelStreamingPeerConnection::AddRemoteIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 195 · prototype

```
void FPixelStreamingPeerConnection::AddRemoteIceCandidate(const FString & SDPMid,int SDPMLineIndex,const FString & SDP)
```

[Разбор связанной реализации](symbols-0464.md#sym-463391)

Комментарий исходника

```
Adds ICE candidate data to the peer connection. Usually supplied from the signalling server.
@param SDPMid
@param SDPMLineIndex
@param SDP
```

<a id="sym-464658"></a>

## FPixelStreamingPeerConnection::CreateDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 203 · prototype

```
TSharedPtr<FPixelStreamingDataChannel> FPixelStreamingPeerConnection::CreateDataChannel(int Id,bool Negotiated)
```

[Разбор связанной реализации](symbols-0464.md#sym-463393)

Комментарий исходника

```
Creates a data connection associated with this peer connection.
@param Id The channel id to be used. 0 - 1023
@param Negotiated Whether the connection is negoriated or not. Id is ignored if Negotiated is false
#returns The data channel object created.
```

<a id="sym-464659"></a>

## FPixelStreamingPeerConnection::SetWebRTCStatsCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 209 · prototype

```
void FPixelStreamingPeerConnection::SetWebRTCStatsCallback(rtc::scoped_refptr<webrtc::RTCStatsCollectorCallback> InCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463394)

Комментарий исходника

```
Sets the callback to be used when the stats collector comes knocking. Decides how stats should be collected.
@param InCallback The callback object.
```

<a id="sym-464660"></a>

## FPixelStreamingPeerConnection::RefreshStreamBitrate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 211 · prototype

```
void FPixelStreamingPeerConnection::RefreshStreamBitrate()
```

[Разбор связанной реализации](symbols-0464.md#sym-463386)

<a id="sym-464661"></a>

## FPixelStreamingPeerConnection::GetNegotiatedVideoCodec

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 217 · prototype

```
EPixelStreamingCodec FPixelStreamingPeerConnection::GetNegotiatedVideoCodec() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463384)

Комментарий исходника

```
@return The negotiated video codec as parsed from the SDP offer/answer.
Note: This changes as new offer/answers come in potentially.
```

<a id="sym-464662"></a>

## FPixelStreamingPeerConnection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 222 · prototype

```
FPixelStreamingPeerConnection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnIceCandidate,const webrtc::IceCandidateInterface *)
```

Явное объявление · строки 222–222

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIceCandidate,const webrtc::IceCandidateInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-464663"></a>

## FPixelStreamingPeerConnection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 228 · prototype

```
FPixelStreamingPeerConnection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDataChannel,TSharedPtr<FPixelStreamingDataChannel>)
```

Явное объявление · строки 228–228

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataChannel,TSharedPtr<FPixelStreamingDataChannel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-464664"></a>

## FPixelStreamingPeerConnection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 234 · prototype

```
FPixelStreamingPeerConnection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnIceStateChanged,webrtc::PeerConnectionInterface::IceConnectionState)
```

Явное объявление · строки 234–234

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIceStateChanged,webrtc::PeerConnectionInterface::IceConnectionState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-464665"></a>

## FPixelStreamingPeerConnection::GetApplicationAudioSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 241 · prototype

```
rtc::scoped_refptr<webrtc::AudioSourceInterface> FPixelStreamingPeerConnection::GetApplicationAudioSource()
```

[Разбор связанной реализации](symbols-0464.md#sym-463395)

Комментарий исходника

```
Gets the global audio source.
@returns The global audio source.
```

<a id="sym-464666"></a>

## FPixelStreamingPeerConnection::ForceVideoKeyframe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 246 · prototype

```
void FPixelStreamingPeerConnection::ForceVideoKeyframe()
```

[Разбор связанной реализации](symbols-0464.md#sym-463396)

Комментарий исходника

```
Causes the video stream to generate a keyframe
```

<a id="sym-464667"></a>

## FPixelStreamingPeerConnection::PostSignalingTask

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 252 · function

```
void FPixelStreamingPeerConnection::PostSignalingTask(FunctorT && InFunc)
```

AST · строки 252–263

```
255 Если (SignallingThread != nullptr)
257   Ветка препроцессора — #if WEBRTC_5414
258     Вызывает SignallingThread->PostTask(Forward<FunctorT>(InFunc))
259     Ветка препроцессора — #else
260       Вызывает SignallingThread->PostTask(RTC_FROM_HERE, Forward<FunctorT>(InFunc))
```

<a id="sym-464668"></a>

## FPixelStreamingPeerConnection::CreateAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 265 · prototype

```
TSharedPtr<IPixelStreamingAudioInput> FPixelStreamingPeerConnection::CreateAudioInput()
```

[Разбор связанной реализации](symbols-0464.md#sym-463414)

<a id="sym-464669"></a>

## FPixelStreamingPeerConnection::RemoveAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 266 · prototype

```
void FPixelStreamingPeerConnection::RemoveAudioInput(TSharedPtr<IPixelStreamingAudioInput> AudioInput)
```

[Разбор связанной реализации](symbols-0464.md#sym-463415)

<a id="sym-464670"></a>

## FPixelStreamingPeerConnection::OnSignalingChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 272 · prototype

```
void FPixelStreamingPeerConnection::OnSignalingChange(webrtc::PeerConnectionInterface::SignalingState NewState)
```

[Разбор связанной реализации](symbols-0464.md#sym-463397)

Комментарий исходника

```

webrtc::PeerConnectionObserver implementation.
```

<a id="sym-464671"></a>

## FPixelStreamingPeerConnection::OnAddStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 273 · prototype

```
void FPixelStreamingPeerConnection::OnAddStream(rtc::scoped_refptr<webrtc::MediaStreamInterface> Stream)
```

[Разбор связанной реализации](symbols-0464.md#sym-463398)

<a id="sym-464672"></a>

## FPixelStreamingPeerConnection::OnRemoveStream

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 274 · prototype

```
void FPixelStreamingPeerConnection::OnRemoveStream(rtc::scoped_refptr<webrtc::MediaStreamInterface> Stream)
```

[Разбор связанной реализации](symbols-0464.md#sym-463399)

<a id="sym-464673"></a>

## FPixelStreamingPeerConnection::OnDataChannel

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 275 · prototype

```
void FPixelStreamingPeerConnection::OnDataChannel(rtc::scoped_refptr<webrtc::DataChannelInterface> Channel)
```

[Разбор связанной реализации](symbols-0464.md#sym-463400)

<a id="sym-464674"></a>

## FPixelStreamingPeerConnection::OnRenegotiationNeeded

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 276 · prototype

```
void FPixelStreamingPeerConnection::OnRenegotiationNeeded()
```

[Разбор связанной реализации](symbols-0464.md#sym-463401)

<a id="sym-464675"></a>

## FPixelStreamingPeerConnection::OnIceConnectionChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 277 · prototype

```
void FPixelStreamingPeerConnection::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState NewState)
```

[Разбор связанной реализации](symbols-0464.md#sym-463402)

<a id="sym-464676"></a>

## FPixelStreamingPeerConnection::OnIceGatheringChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 278 · prototype

```
void FPixelStreamingPeerConnection::OnIceGatheringChange(webrtc::PeerConnectionInterface::IceGatheringState NewState)
```

[Разбор связанной реализации](symbols-0464.md#sym-463403)

<a id="sym-464677"></a>

## FPixelStreamingPeerConnection::OnIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 279 · prototype

```
void FPixelStreamingPeerConnection::OnIceCandidate(const webrtc::IceCandidateInterface * Candidate)
```

[Разбор связанной реализации](symbols-0464.md#sym-463404)

<a id="sym-464678"></a>

## FPixelStreamingPeerConnection::OnIceCandidatesRemoved

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 280 · prototype

```
void FPixelStreamingPeerConnection::OnIceCandidatesRemoved(const std::vector<cricket::Candidate> & candidates)
```

[Разбор связанной реализации](symbols-0464.md#sym-463405)

<a id="sym-464679"></a>

## FPixelStreamingPeerConnection::OnIceConnectionReceivingChange

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 281 · prototype

```
void FPixelStreamingPeerConnection::OnIceConnectionReceivingChange(bool Receiving)
```

[Разбор связанной реализации](symbols-0464.md#sym-463406)

<a id="sym-464680"></a>

## FPixelStreamingPeerConnection::OnTrack

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 282 · prototype

```
void FPixelStreamingPeerConnection::OnTrack(rtc::scoped_refptr<webrtc::RtpTransceiverInterface> Transceiver)
```

[Разбор связанной реализации](symbols-0464.md#sym-463407)

<a id="sym-464681"></a>

## FPixelStreamingPeerConnection::OnRemoveTrack

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 283 · prototype

```
void FPixelStreamingPeerConnection::OnRemoveTrack(rtc::scoped_refptr<webrtc::RtpReceiverInterface> receiver)
```

[Разбор связанной реализации](symbols-0464.md#sym-463408)

<a id="sym-464682"></a>

## FPixelStreamingPeerConnection::FPixelStreamingPeerConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 286 · prototype

```
FPixelStreamingPeerConnection::FPixelStreamingPeerConnection()
```

Вхождение вызова · строки 286–286

```
286 В теле другой функции вызывается FPixelStreamingPeerConnection(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-464683"></a>

## FPixelStreamingPeerConnection::CreateSDP

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 294 · prototype

```
void FPixelStreamingPeerConnection::CreateSDP(ESDPType SDPType,EReceiveMediaOption ReceiveOption,const SDPCallback & SuccessCallback,const ErrorCallback & ErrorCallback)
```

[Разбор связанной реализации](symbols-0464.md#sym-463409)

<a id="sym-464684"></a>

## FPixelStreamingPeerConnection::CreatePeerConnectionFactory

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPeerConnection.h, строка 314 · prototype

```
void FPixelStreamingPeerConnection::CreatePeerConnectionFactory()
```

[Разбор связанной реализации](symbols-0464.md#sym-463417)

Комментарий исходника

```
TODO these static methods can probably be moved off into a singleton or something
```

<a id="sym-464685"></a>

## ToPlayerId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPlayerId.h, строка 9 · function

```
FPixelStreamingPlayerId ToPlayerId(FString PlayerIdString)
```

Возвращает результат FPixelStreamingPlayerId с аргументами PlayerIdString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FPixelStreamingPlayerId(PlayerIdString)
```

<a id="sym-464686"></a>

## ToPlayerId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPlayerId.h, строка 14 · function

```
FPixelStreamingPlayerId ToPlayerId(int32 PlayerIdInteger)
```

Возвращает результат FString::FromInt с аргументами PlayerIdInteger. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FString::FromInt(PlayerIdInteger)
```

<a id="sym-464687"></a>

## PlayerIdToInt

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingPlayerId.h, строка 19 · function

```
int32 PlayerIdToInt(FPixelStreamingPlayerId PlayerId)
```

Возвращает результат FCString::Atoi с аргументами *PlayerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FCString::Atoi(*PlayerId)
```

<a id="sym-464688"></a>

## FPixelStreamingSetSessionDescriptionObserver::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 24 · function

```
FPixelStreamingSetSessionDescriptionObserver * FPixelStreamingSetSessionDescriptionObserver::Create(const FSuccessCallback & successCallback,const FFailureCallback & failureCallback)
```

AST · строки 24–27

```
26 Возвращает new rtc::RefCountedObject<FPixelStreamingSetSessionDescriptionObserver>(successCallback, failureCallback)
```

<a id="sym-464689"></a>

## FPixelStreamingSetSessionDescriptionObserver::FPixelStreamingSetSessionDescriptionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 29 · function

```
FPixelStreamingSetSessionDescriptionObserver::FPixelStreamingSetSessionDescriptionObserver(const FSuccessCallback & successCallback,const FFailureCallback & failureCallback)
```

AST · строки 29–33

```
30 Инициализирует — : SuccessCallback(successCallback) , FailureCallback(failureCallback)
32 Пустое тело функции.
```

<a id="sym-464690"></a>

## FPixelStreamingSetSessionDescriptionObserver::OnSuccess

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 36 · function

```
void FPixelStreamingSetSessionDescriptionObserver::OnSuccess()
```

Передаёт управление SuccessCallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает SuccessCallback()
```

<a id="sym-464691"></a>

## FPixelStreamingSetSessionDescriptionObserver::OnFailure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 43 · function

```
void FPixelStreamingSetSessionDescriptionObserver::OnFailure(webrtc::RTCError Error)
```

AST · строки 43–46

```
45 Вызывает FailureCallback(FString(UTF8_TO_TCHAR(Error.message())))
```

<a id="sym-464692"></a>

## FPixelStreamingCreateSessionDescriptionObserver::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 59 · function

```
FPixelStreamingCreateSessionDescriptionObserver * FPixelStreamingCreateSessionDescriptionObserver::Create(const FSuccessCallback & successCallback,const FFailureCallback & failureCallback)
```

AST · строки 59–62

```
61 Возвращает new rtc::RefCountedObject<FPixelStreamingCreateSessionDescriptionObserver>(successCallback, failureCallback)
```

<a id="sym-464693"></a>

## FPixelStreamingCreateSessionDescriptionObserver::FPixelStreamingCreateSessionDescriptionObserver

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 64 · function

```
FPixelStreamingCreateSessionDescriptionObserver::FPixelStreamingCreateSessionDescriptionObserver(const FSuccessCallback & successCallback,const FFailureCallback & failureCallback)
```

AST · строки 64–68

```
65 Инициализирует — : SuccessCallback(successCallback) , FailureCallback(failureCallback)
67 Пустое тело функции.
```

<a id="sym-464694"></a>

## FPixelStreamingCreateSessionDescriptionObserver::OnSuccess

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 70 · function

```
void FPixelStreamingCreateSessionDescriptionObserver::OnSuccess(webrtc::SessionDescriptionInterface * SDP)
```

Передаёт управление SuccessCallback с аргументами SDP. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает SuccessCallback(SDP)
```

<a id="sym-464695"></a>

## FPixelStreamingCreateSessionDescriptionObserver::OnFailure

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSessionDescriptionObservers.h, строка 75 · function

```
void FPixelStreamingCreateSessionDescriptionObserver::OnFailure(webrtc::RTCError Error)
```

AST · строки 75–78

```
77 Вызывает FailureCallback(ANSI_TO_TCHAR(Error.message()))
```

<a id="sym-464696"></a>

## FPixelStreamingSettings::GetSimulcastParameters

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSettings.h, строка 32 · prototype

```
FPixelStreamingSimulcastParameters FPixelStreamingSettings::GetSimulcastParameters()
```

[Разбор связанной реализации](symbols-0464.md#sym-463419)

<a id="sym-464697"></a>

## FPixelStreamingSettings::GetCaptureUseFence

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSettings.h, строка 33 · prototype

```
bool FPixelStreamingSettings::GetCaptureUseFence()
```

[Разбор связанной реализации](symbols-0464.md#sym-463420)

<a id="sym-464698"></a>

## FPixelStreamingSettings::GetVPXUseCompute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSettings.h, строка 34 · prototype

```
bool FPixelStreamingSettings::GetVPXUseCompute()
```

[Разбор связанной реализации](symbols-0464.md#sym-463421)

<a id="sym-464699"></a>

## FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 20 · prototype

```
FPixelStreamingSignallingConnection::FPixelStreamingSignallingConnection(TSharedPtr<IPixelStreamingSignallingConnectionObserver> InObserver,FString InStreamerId="",TSharedPtr<IWebSocket> InWebSocket=nullptr)
```

[Разбор связанной реализации](symbols-0464.md#sym-463428)

<a id="sym-464700"></a>

## FPixelStreamingSignallingConnection::~FPixelStreamingSignallingConnection

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 21 · prototype

```
FPixelStreamingSignallingConnection::~FPixelStreamingSignallingConnection()
```

[Разбор связанной реализации](symbols-0464.md#sym-463442)

<a id="sym-464701"></a>

## FPixelStreamingSignallingConnection::TryConnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 24 · prototype

```
void FPixelStreamingSignallingConnection::TryConnect(FString URL)
```

[Разбор связанной реализации](symbols-0464.md#sym-463449)

Комментарий исходника

```
IPixelStreamingSignallingConnection Interface
```

<a id="sym-464702"></a>

## FPixelStreamingSignallingConnection::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 26 · prototype

```
void FPixelStreamingSignallingConnection::Disconnect()
```

[Разбор связанной реализации](symbols-0464.md#sym-463450)

<a id="sym-464703"></a>

## FPixelStreamingSignallingConnection::Disconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 27 · prototype

```
void FPixelStreamingSignallingConnection::Disconnect(FString Reason)
```

[Разбор связанной реализации](symbols-0464.md#sym-463451)

<a id="sym-464704"></a>

## FPixelStreamingSignallingConnection::IsConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 28 · prototype

```
bool FPixelStreamingSignallingConnection::IsConnected() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463452)

<a id="sym-464705"></a>

## FPixelStreamingSignallingConnection::SendOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 29 · prototype

```
void FPixelStreamingSignallingConnection::SendOffer(FPixelStreamingPlayerId PlayerId,const webrtc::SessionDescriptionInterface & SDP)
```

[Разбор связанной реализации](symbols-0464.md#sym-463453)

<a id="sym-464706"></a>

## FPixelStreamingSignallingConnection::SendAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 30 · prototype

```
void FPixelStreamingSignallingConnection::SendAnswer(FPixelStreamingPlayerId PlayerId,const webrtc::SessionDescriptionInterface & SDP)
```

[Разбор связанной реализации](symbols-0464.md#sym-463454)

<a id="sym-464707"></a>

## FPixelStreamingSignallingConnection::SendIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 31 · prototype

```
void FPixelStreamingSignallingConnection::SendIceCandidate(FPixelStreamingPlayerId PlayerId,const webrtc::IceCandidateInterface & IceCandidate)
```

[Разбор связанной реализации](symbols-0464.md#sym-463455)

<a id="sym-464708"></a>

## FPixelStreamingSignallingConnection::SendDisconnectPlayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 32 · prototype

```
void FPixelStreamingSignallingConnection::SendDisconnectPlayer(FPixelStreamingPlayerId PlayerId,const FString & Reason)
```

[Разбор связанной реализации](symbols-0464.md#sym-463456)

<a id="sym-464709"></a>

## FPixelStreamingSignallingConnection::RequestStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 33 · prototype

```
void FPixelStreamingSignallingConnection::RequestStreamerList()
```

[Разбор связанной реализации](symbols-0464.md#sym-463457)

<a id="sym-464710"></a>

## FPixelStreamingSignallingConnection::SendSubscribe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 34 · prototype

```
void FPixelStreamingSignallingConnection::SendSubscribe(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463458)

<a id="sym-464711"></a>

## FPixelStreamingSignallingConnection::SendUnsubscribe

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 35 · prototype

```
void FPixelStreamingSignallingConnection::SendUnsubscribe()
```

[Разбор связанной реализации](symbols-0464.md#sym-463459)

<a id="sym-464712"></a>

## FPixelStreamingSignallingConnection::SendOffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 36 · prototype

```
void FPixelStreamingSignallingConnection::SendOffer(const webrtc::SessionDescriptionInterface & SDP)
```

[Разбор связанной реализации](symbols-0464.md#sym-463460)

<a id="sym-464713"></a>

## FPixelStreamingSignallingConnection::SendAnswer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 37 · prototype

```
void FPixelStreamingSignallingConnection::SendAnswer(const webrtc::SessionDescriptionInterface & SDP)
```

[Разбор связанной реализации](symbols-0464.md#sym-463461)

<a id="sym-464714"></a>

## FPixelStreamingSignallingConnection::SendIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 38 · prototype

```
void FPixelStreamingSignallingConnection::SendIceCandidate(const webrtc::IceCandidateInterface & IceCandidate)
```

[Разбор связанной реализации](symbols-0464.md#sym-463462)

<a id="sym-464715"></a>

## FPixelStreamingSignallingConnection::SetKeepAlive

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 39 · prototype

```
void FPixelStreamingSignallingConnection::SetKeepAlive(bool bKeepAlive)
```

[Разбор связанной реализации](symbols-0464.md#sym-463464)

<a id="sym-464716"></a>

## FPixelStreamingSignallingConnection::SetAutoReconnect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 40 · prototype

```
void FPixelStreamingSignallingConnection::SetAutoReconnect(bool bAutoReconnect)
```

[Разбор связанной реализации](symbols-0464.md#sym-463463)

<a id="sym-464717"></a>

## FPixelStreamingSignallingConnection::SendMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 41 · prototype

```
void FPixelStreamingSignallingConnection::SendMessage(const FString & Msg)
```

[Разбор связанной реализации](symbols-0464.md#sym-463496)

<a id="sym-464718"></a>

## FPixelStreamingSignallingConnection::Connect

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 44 · prototype

```
void FPixelStreamingSignallingConnection::Connect(FString Url,bool bIsReconnect)
```

[Разбор связанной реализации](symbols-0464.md#sym-463443)

<a id="sym-464719"></a>

## FPixelStreamingSignallingConnection::OnConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 45 · prototype

```
void FPixelStreamingSignallingConnection::OnConnected()
```

[Разбор связанной реализации](symbols-0464.md#sym-463465)

<a id="sym-464720"></a>

## FPixelStreamingSignallingConnection::OnConnectionError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 46 · prototype

```
void FPixelStreamingSignallingConnection::OnConnectionError(const FString & Error)
```

[Разбор связанной реализации](symbols-0464.md#sym-463468)

<a id="sym-464721"></a>

## FPixelStreamingSignallingConnection::OnClosed

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 47 · prototype

```
void FPixelStreamingSignallingConnection::OnClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

[Разбор связанной реализации](symbols-0464.md#sym-463469)

<a id="sym-464722"></a>

## FPixelStreamingSignallingConnection::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 48 · prototype

```
void FPixelStreamingSignallingConnection::OnMessage(const FString & Msg)
```

[Разбор связанной реализации](symbols-0464.md#sym-463470)

<a id="sym-464723"></a>

## FPixelStreamingSignallingConnection::OnBinaryMessage

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 49 · prototype

```
void FPixelStreamingSignallingConnection::OnBinaryMessage(const uint8 * Data,int32 Length,bool bIsLastFragment)
```

[Разбор связанной реализации](symbols-0464.md#sym-463471)

<a id="sym-464724"></a>

## FPixelStreamingSignallingConnection::RegisterHandler

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 52 · prototype

```
void FPixelStreamingSignallingConnection::RegisterHandler(const FString & messageType,const TFunction<void (FJsonObjectPtr)> & handler)
```

[Разбор связанной реализации](symbols-0464.md#sym-463472)

<a id="sym-464725"></a>

## FPixelStreamingSignallingConnection::OnIdRequested

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 54 · prototype

```
void FPixelStreamingSignallingConnection::OnIdRequested()
```

[Разбор связанной реализации](symbols-0464.md#sym-463473)

<a id="sym-464726"></a>

## FPixelStreamingSignallingConnection::OnConfig

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 55 · prototype

```
void FPixelStreamingSignallingConnection::OnConfig(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463474)

<a id="sym-464727"></a>

## FPixelStreamingSignallingConnection::OnPing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 56 · prototype

```
void FPixelStreamingSignallingConnection::OnPing(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463466)

<a id="sym-464728"></a>

## FPixelStreamingSignallingConnection::OnPong

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 57 · prototype

```
void FPixelStreamingSignallingConnection::OnPong(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463467)

<a id="sym-464729"></a>

## FPixelStreamingSignallingConnection::OnSessionDescription

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 58 · prototype

```
void FPixelStreamingSignallingConnection::OnSessionDescription(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463475)

<a id="sym-464730"></a>

## FPixelStreamingSignallingConnection::OnIceCandidate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 59 · prototype

```
void FPixelStreamingSignallingConnection::OnIceCandidate(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463476)

<a id="sym-464731"></a>

## FPixelStreamingSignallingConnection::OnPlayerCount

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 60 · prototype

```
void FPixelStreamingSignallingConnection::OnPlayerCount(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463477)

<a id="sym-464732"></a>

## FPixelStreamingSignallingConnection::OnPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 61 · prototype

```
void FPixelStreamingSignallingConnection::OnPlayerConnected(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463478)

<a id="sym-464733"></a>

## FPixelStreamingSignallingConnection::OnPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 62 · prototype

```
void FPixelStreamingSignallingConnection::OnPlayerDisconnected(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463479)

<a id="sym-464734"></a>

## FPixelStreamingSignallingConnection::OnSFUPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 63 · prototype

```
void FPixelStreamingSignallingConnection::OnSFUPeerDataChannels(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463480)

<a id="sym-464735"></a>

## FPixelStreamingSignallingConnection::OnPeerDataChannels

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 64 · prototype

```
void FPixelStreamingSignallingConnection::OnPeerDataChannels(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463481)

<a id="sym-464736"></a>

## FPixelStreamingSignallingConnection::OnStreamerList

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 65 · prototype

```
void FPixelStreamingSignallingConnection::OnStreamerList(const FJsonObjectPtr & Json)
```

[Разбор связанной реализации](symbols-0464.md#sym-463482)

<a id="sym-464737"></a>

## FPixelStreamingSignallingConnection::SetPlayerIdJson

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 66 · prototype

```
void FPixelStreamingSignallingConnection::SetPlayerIdJson(FJsonObjectPtr & JsonObject,FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0464.md#sym-463483)

<a id="sym-464738"></a>

## FPixelStreamingSignallingConnection::GetPlayerIdJson

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 67 · prototype

```
bool FPixelStreamingSignallingConnection::GetPlayerIdJson(const FJsonObjectPtr & Json,FPixelStreamingPlayerId & OutPlayerId,const FString & FieldId=TEXT ("playerId"))
```

[Разбор связанной реализации](symbols-0464.md#sym-463484)

<a id="sym-464739"></a>

## FPixelStreamingSignallingConnection::StartKeepAliveTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 69 · prototype

```
void FPixelStreamingSignallingConnection::StartKeepAliveTimer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463486)

<a id="sym-464740"></a>

## FPixelStreamingSignallingConnection::StopKeepAliveTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 70 · prototype

```
void FPixelStreamingSignallingConnection::StopKeepAliveTimer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463489)

<a id="sym-464741"></a>

## FPixelStreamingSignallingConnection::StartReconnectTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 72 · prototype

```
void FPixelStreamingSignallingConnection::StartReconnectTimer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463491)

<a id="sym-464742"></a>

## FPixelStreamingSignallingConnection::StopReconnectTimer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 73 · prototype

```
void FPixelStreamingSignallingConnection::StopReconnectTimer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463494)

<a id="sym-464743"></a>

## FPixelStreamingSignallingConnection::PlayerError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 76 · function

```
void FPixelStreamingSignallingConnection::PlayerError(FPixelStreamingPlayerId PlayerId,UE::Core::TCheckedFormatString<FString::FmtCharType,T...> Msg,T...args)
```

AST · строки 76–80

```
78 Объявляет — const FString FormattedMsg = FString::Printf(Msg, args...);
79 Вызывает PlayerError(PlayerId, FormattedMsg)
```

<a id="sym-464744"></a>

## FPixelStreamingSignallingConnection::PlayerError

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 81 · prototype

```
void FPixelStreamingSignallingConnection::PlayerError(FPixelStreamingPlayerId PlayerId,const FString & Msg)
```

[Разбор связанной реализации](symbols-0464.md#sym-463497)

<a id="sym-464745"></a>

## FPixelStreamingSignallingConnection::SafeGameThreadExecute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 115 · prototype

```
void FPixelStreamingSignallingConnection::SafeGameThreadExecute(T && Func)
```

[Разбор связанной реализации](symbols-0464.md#sym-463424)

Комментарий исходника

```
These templates are defined in the cpp since theyre private and we dont want to include the private
include file "Utils.h" here in this public header.
```

<a id="sym-464746"></a>

## FPixelStreamingSignallingConnection::SafeGameThreadExecuteAndWait

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingSignallingConnection.h, строка 116 · prototype

```
void FPixelStreamingSignallingConnection::SafeGameThreadExecuteAndWait(uint32 Timeout,T && Func)
```

[Разбор связанной реализации](symbols-0464.md#sym-463426)

Комментарий исходника

```
These templates are defined in the cpp since theyre private and we dont want to include the private
include file "Utils.h" here in this public header.
```

<a id="sym-464747"></a>

## UE::PixelStreaming::ExtendJsonWithField

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingUtils.h, строка 17 · prototype

```
void UE::PixelStreaming::ExtendJsonWithField(const FString & Descriptor,FString FieldName,FString StringValue,FString & OutNewDescriptor,bool & OutSuccess)
```

[Разбор связанной реализации](symbols-0464.md#sym-463498)

Комментарий исходника

```
Extends an existing JSON string with a new name: value property.
@param Descriptor The JSON string.
@param FieldName The field name to add the json string.
@param StringValue The value to set in the new field.
@param OutNewDescriptor The new JSON string.
@param OutSuccess True if we were able to extend the JSON string.
```

<a id="sym-464748"></a>

## UE::PixelStreaming::ExtractJsonFromDescriptor

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingUtils.h, строка 26 · prototype

```
void UE::PixelStreaming::ExtractJsonFromDescriptor(FString Descriptor,FString FieldName,FString & OutStringValue,bool & OutSuccess)
```

[Разбор связанной реализации](symbols-0464.md#sym-463499)

Комментарий исходника

```
Extract a field's value from a JSON string.
@param Descriptor The JSON string.
@param FieldName The field name to extract a value from.
@param OutStringValue The value from the extracted field.
@param OutSuccess True if we were able to extract the value.
```

<a id="sym-464749"></a>

## FPixelStreamingVideoInput::FPixelStreamingVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 25 · prototype

```
FPixelStreamingVideoInput::FPixelStreamingVideoInput()
```

[Разбор связанной реализации](symbols-0464.md#sym-463500)

<a id="sym-464750"></a>

## FPixelStreamingVideoInput::~FPixelStreamingVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 26 · prototype

```
FPixelStreamingVideoInput::~FPixelStreamingVideoInput()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464751"></a>

## FPixelStreamingVideoInput::AddOutputFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 28 · prototype

```
void FPixelStreamingVideoInput::AddOutputFormat(int32 Format)
```

[Разбор связанной реализации](symbols-0464.md#sym-463501)

<a id="sym-464752"></a>

## FPixelStreamingVideoInput::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 34 · prototype

```
void FPixelStreamingVideoInput::OnFrame(const IPixelCaptureInputFrame & InputFrame)
```

[Разбор связанной реализации](symbols-0464.md#sym-463502)

Комментарий исходника

```
Feed the input with a new captured frame.
@param InputFrame The raw input frame.
```

<a id="sym-464753"></a>

## FPixelStreamingVideoInput::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 39 · prototype

```
FString FPixelStreamingVideoInput::ToString()
```

[Разбор связанной реализации](symbols-0464.md#sym-463508)

Комментарий исходника

```
A human readable identifier used when displaying what the streamer is streaming in the toolbar
```

<a id="sym-464754"></a>

## FPixelStreamingVideoInput::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 41 · function

```
bool FPixelStreamingVideoInput::IsReady() const
```

AST · строки 41–41

```
41 Возвращает Ready
```

<a id="sym-464755"></a>

## FPixelStreamingVideoInput::GetFrameBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 46 · prototype

```
rtc::scoped_refptr<webrtc::VideoFrameBuffer> FPixelStreamingVideoInput::GetFrameBuffer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463503)

Комментарий исходника

```
Used internally by the encode process.
```

<a id="sym-464756"></a>

## FPixelStreamingVideoInput::GetEmptyFrameBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 52 · prototype

```
rtc::scoped_refptr<webrtc::VideoFrameBuffer> FPixelStreamingVideoInput::GetEmptyFrameBuffer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463504)

Комментарий исходника

```
Used internally by the encode process.
@return A frame buffer that has a null capturer.
```

<a id="sym-464757"></a>

## FPixelStreamingVideoInput::RequestFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 57 · prototype

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelStreamingVideoInput::RequestFormat(int32 Format,TOptional<FIntPoint> Resolution=TOptional<FIntPoint> ())
```

[Разбор связанной реализации](symbols-0464.md#sym-463505)

<a id="sym-464758"></a>

## FPixelStreamingVideoInput::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 63 · prototype

```
FPixelStreamingVideoInput::DECLARE_MULTICAST_DELEGATE(FOnFrameCaptured)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameCaptured). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-464759"></a>

## FPixelStreamingVideoInput::CreateFrameCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 75 · prototype

```
void FPixelStreamingVideoInput::CreateFrameCapturer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463506)

<a id="sym-464760"></a>

## FPixelStreamingVideoInput::OnCaptureComplete

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 76 · prototype

```
void FPixelStreamingVideoInput::OnCaptureComplete()
```

[Разбор связанной реализации](symbols-0464.md#sym-463507)

<a id="sym-464761"></a>

## FPixelStreamingVideoInput::GetUniqueStreamId

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInput.h, строка 78 · prototype

```
uint32 FPixelStreamingVideoInput::GetUniqueStreamId()
```

[Разбор связанной реализации](symbols-0464.md#sym-463509)

<a id="sym-464762"></a>

## FPixelStreamingVideoInputBackBuffer::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputBackBuffer.h, строка 17 · prototype

```
TSharedPtr<FPixelStreamingVideoInputBackBuffer> FPixelStreamingVideoInputBackBuffer::Create()
```

[Разбор связанной реализации](symbols-0464.md#sym-463510)

<a id="sym-464763"></a>

## FPixelStreamingVideoInputBackBuffer::~FPixelStreamingVideoInputBackBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputBackBuffer.h, строка 18 · prototype

```
FPixelStreamingVideoInputBackBuffer::~FPixelStreamingVideoInputBackBuffer()
```

[Разбор связанной реализации](symbols-0464.md#sym-463512)

<a id="sym-464764"></a>

## FPixelStreamingVideoInputBackBuffer::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputBackBuffer.h, строка 20 · prototype

```
FString FPixelStreamingVideoInputBackBuffer::ToString()
```

[Разбор связанной реализации](symbols-0464.md#sym-463515)

<a id="sym-464765"></a>

## FPixelStreamingVideoInputBackBuffer::FPixelStreamingVideoInputBackBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputBackBuffer.h, строка 22 · prototype

```
FPixelStreamingVideoInputBackBuffer::FPixelStreamingVideoInputBackBuffer()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464766"></a>

## FPixelStreamingVideoInputBackBuffer::OnBackBufferReady

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputBackBuffer.h, строка 24 · prototype

```
void FPixelStreamingVideoInputBackBuffer::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0464.md#sym-463514)

<a id="sym-464767"></a>

## FPixelStreamingVideoInputI420::FPixelStreamingVideoInputI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputI420.h, строка 13 · prototype

```
FPixelStreamingVideoInputI420::FPixelStreamingVideoInputI420()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464768"></a>

## FPixelStreamingVideoInputI420::~FPixelStreamingVideoInputI420

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputI420.h, строка 14 · prototype

```
FPixelStreamingVideoInputI420::~FPixelStreamingVideoInputI420()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464769"></a>

## FPixelStreamingVideoInputI420::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputI420.h, строка 17 · prototype

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputI420::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-0464.md#sym-463516)

<a id="sym-464770"></a>

## FPixelStreamingVideoInputNV12::FPixelStreamingVideoInputNV12

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputNV12.h, строка 13 · prototype

```
FPixelStreamingVideoInputNV12::FPixelStreamingVideoInputNV12()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464771"></a>

## FPixelStreamingVideoInputNV12::~FPixelStreamingVideoInputNV12

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputNV12.h, строка 14 · prototype

```
FPixelStreamingVideoInputNV12::~FPixelStreamingVideoInputNV12()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464772"></a>

## FPixelStreamingVideoInputNV12::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputNV12.h, строка 17 · prototype

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputNV12::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-0464.md#sym-463527)

<a id="sym-464773"></a>

## FPixelStreamingVideoInputPIEViewport::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputPIEViewport.h, строка 15 · prototype

```
TSharedPtr<FPixelStreamingVideoInputPIEViewport> FPixelStreamingVideoInputPIEViewport::Create()
```

[Разбор связанной реализации](symbols-0464.md#sym-463528)

<a id="sym-464774"></a>

## FPixelStreamingVideoInputPIEViewport::~FPixelStreamingVideoInputPIEViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputPIEViewport.h, строка 16 · prototype

```
FPixelStreamingVideoInputPIEViewport::~FPixelStreamingVideoInputPIEViewport()
```

[Разбор связанной реализации](symbols-0464.md#sym-463530)

<a id="sym-464775"></a>

## FPixelStreamingVideoInputPIEViewport::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputPIEViewport.h, строка 18 · prototype

```
FString FPixelStreamingVideoInputPIEViewport::ToString()
```

[Разбор связанной реализации](symbols-0464.md#sym-463533)

<a id="sym-464776"></a>

## FPixelStreamingVideoInputPIEViewport::FPixelStreamingVideoInputPIEViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputPIEViewport.h, строка 21 · prototype

```
FPixelStreamingVideoInputPIEViewport::FPixelStreamingVideoInputPIEViewport()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464777"></a>

## FPixelStreamingVideoInputPIEViewport::OnViewportRendered

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputPIEViewport.h, строка 23 · prototype

```
void FPixelStreamingVideoInputPIEViewport::OnViewportRendered(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0464.md#sym-463531)

<a id="sym-464778"></a>

## FPixelStreamingVideoInputRHI::FPixelStreamingVideoInputRHI

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRHI.h, строка 13 · prototype

```
FPixelStreamingVideoInputRHI::FPixelStreamingVideoInputRHI()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464779"></a>

## FPixelStreamingVideoInputRHI::~FPixelStreamingVideoInputRHI

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRHI.h, строка 14 · prototype

```
FPixelStreamingVideoInputRHI::~FPixelStreamingVideoInputRHI()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464780"></a>

## FPixelStreamingVideoInputRHI::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRHI.h, строка 17 · prototype

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputRHI::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-0464.md#sym-463534)

<a id="sym-464781"></a>

## FPixelStreamingVideoInputRenderTarget::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRenderTarget.h, строка 18 · prototype

```
TSharedPtr<FPixelStreamingVideoInputRenderTarget> FPixelStreamingVideoInputRenderTarget::Create(UTextureRenderTarget2D * Target)
```

[Разбор связанной реализации](symbols-0464.md#sym-463535)

<a id="sym-464782"></a>

## FPixelStreamingVideoInputRenderTarget::~FPixelStreamingVideoInputRenderTarget

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRenderTarget.h, строка 19 · prototype

```
FPixelStreamingVideoInputRenderTarget::~FPixelStreamingVideoInputRenderTarget()
```

[Разбор связанной реализации](symbols-0464.md#sym-463536)

<a id="sym-464783"></a>

## FPixelStreamingVideoInputRenderTarget::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRenderTarget.h, строка 21 · prototype

```
FString FPixelStreamingVideoInputRenderTarget::ToString()
```

[Разбор связанной реализации](symbols-0464.md#sym-463539)

<a id="sym-464784"></a>

## FPixelStreamingVideoInputRenderTarget::FPixelStreamingVideoInputRenderTarget

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRenderTarget.h, строка 23 · prototype

```
FPixelStreamingVideoInputRenderTarget::FPixelStreamingVideoInputRenderTarget(UTextureRenderTarget2D * InTarget)
```

[Разбор связанной реализации](symbols-0464.md#sym-463537)

<a id="sym-464785"></a>

## FPixelStreamingVideoInputRenderTarget::OnEndFrameRenderThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoInputRenderTarget.h, строка 24 · prototype

```
void FPixelStreamingVideoInputRenderTarget::OnEndFrameRenderThread()
```

[Разбор связанной реализации](symbols-0464.md#sym-463538)

<a id="sym-464786"></a>

## FPixelStreamingVideoSink::FPixelStreamingVideoSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoSink.h, строка 12 · prototype

```
FPixelStreamingVideoSink::FPixelStreamingVideoSink()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464787"></a>

## FPixelStreamingVideoSink::~FPixelStreamingVideoSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoSink.h, строка 13 · prototype

```
FPixelStreamingVideoSink::~FPixelStreamingVideoSink()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-464788"></a>

## FPixelStreamingVideoSink::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoSink.h, строка 17 · prototype

```
void FPixelStreamingVideoSink::OnFrame(const webrtc::VideoFrame & Frame)
```

[Разбор связанной реализации](symbols-0464.md#sym-463540)

Комментарий исходника

```
Begin VideoSinkInterface interface
This method handles the conversion from a WebRTC frame to a UE texture
```

<a id="sym-464789"></a>

## FPixelStreamingVideoSink::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Public/PixelStreamingVideoSink.h, строка 22 · function

```
void FPixelStreamingVideoSink::OnFrame(FTextureRHIRef Frame)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает unimplemented()
```

<a id="sym-464790"></a>

## UPixelStreamingStreamerVideoInput::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Internal/PixelStreamingStreamerVideoInput.h, строка 15 · function

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInput::GetVideoInput()
```

AST · строки 15–15

```
15 Возвращает VideoInput
```

<a id="sym-464791"></a>

## UPixelStreamingStreamerVideoInputBackBuffer::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Internal/PixelStreamingStreamerVideoInputBackBuffer.h, строка 14 · prototype

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInputBackBuffer::GetVideoInput()
```

[Разбор связанной реализации](symbols-0465.md#sym-464837)

<a id="sym-464792"></a>

## UPixelStreamingStreamerVideoInputMediaCapture::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Internal/PixelStreamingStreamerVideoInputMediaCapture.h, строка 15 · prototype

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInputMediaCapture::GetVideoInput()
```

[Разбор связанной реализации](symbols-0465.md#sym-464839)

<a id="sym-464793"></a>

## UPixelStreamingStreamerVideoInputRenderTarget::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Internal/PixelStreamingStreamerVideoInputRenderTarget.h, строка 18 · prototype

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInputRenderTarget::GetVideoInput()
```

[Разбор связанной реализации](symbols-0465.md#sym-464841)

<a id="sym-464794"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingBlueprintModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-464795"></a>

## FPixelStreamingBlueprintModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingBlueprintModule.cpp, строка 13 · function

```
void FPixelStreamingBlueprintModule::StartupModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-464796"></a>

## FPixelStreamingBlueprintModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingBlueprintModule.cpp, строка 14 · function

```
void FPixelStreamingBlueprintModule::ShutdownModule()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-464797"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingBlueprintPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingBlueprint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-464798"></a>

## UPixelStreamingStreamerComponent::UPixelStreamingStreamerComponent

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 9 · function

```
UPixelStreamingStreamerComponent::UPixelStreamingStreamerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this]() { OnPostEngineInit(); })
```

<a id="sym-464799"></a>

## UPixelStreamingStreamerComponent::UPixelStreamingStreamerComponent::__anone3aac64d0102

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 12 · function

```
UPixelStreamingStreamerComponent::UPixelStreamingStreamerComponent::__anone3aac64d0102()
```

Лямбда AST · строки 12–14

```
12 Захват лямбды — [this]
13 Вызывает OnPostEngineInit()
```

<a id="sym-464800"></a>

## UPixelStreamingStreamerComponent::~UPixelStreamingStreamerComponent

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 17 · function

```
UPixelStreamingStreamerComponent::~UPixelStreamingStreamerComponent()
```

AST · строки 17–23

```
19 Если (Streamer)
21   Вызывает IPixelStreamingModule::Get().DeleteStreamer(Streamer)
```

<a id="sym-464801"></a>

## UPixelStreamingStreamerComponent::GetId

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 25 · function

```
FString UPixelStreamingStreamerComponent::GetId()
```

AST · строки 25–32

```
27 Если (Streamer)
29   Возвращает Streamer->GetId()
31 Возвращает ""
```

<a id="sym-464802"></a>

## UPixelStreamingStreamerComponent::IsSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 34 · function

```
bool UPixelStreamingStreamerComponent::IsSignallingConnected()
```

AST · строки 34–37

```
36 Возвращает Streamer && Streamer->IsSignallingConnected()
```

<a id="sym-464803"></a>

## UPixelStreamingStreamerComponent::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 39 · function

```
void UPixelStreamingStreamerComponent::StartStreaming()
```

AST · строки 39–68

```
41 Если (!Streamer)
43   Вызывает CreateStreamer()
46 Если (VideoInput && VideoInput->GetVideoInput())
48   Вызывает Streamer->SetVideoInput(VideoInput->GetVideoInput())
50 Иначе
52   Вызывает Streamer->SetVideoInput(FPixelStreamingVideoInputBackBuffer::Create())
55 Вызывает Streamer->SetCoupleFramerate(CoupleFramerate)
56 Вызывает Streamer->SetStreamFPS(StreamFPS)
57 Если (UsePixelStreamingURL)
59   Объявляет — FString ServerURL;
60   Вызывает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingURL="), ServerURL)
61   Вызывает Streamer->SetSignallingServerURL(ServerURL)
63 Иначе
65   Вызывает Streamer->SetSignallingServerURL(SignallingServerURL)
67 Вызывает Streamer->StartStreaming()
```

<a id="sym-464804"></a>

## UPixelStreamingStreamerComponent::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 70 · function

```
void UPixelStreamingStreamerComponent::StopStreaming()
```

AST · строки 70–76

```
72 Если (Streamer)
74   Вызывает Streamer->StopStreaming()
```

<a id="sym-464805"></a>

## UPixelStreamingStreamerComponent::IsStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 78 · function

```
bool UPixelStreamingStreamerComponent::IsStreaming()
```

AST · строки 78–81

```
80 Возвращает Streamer && Streamer->IsStreaming()
```

<a id="sym-464806"></a>

## UPixelStreamingStreamerComponent::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 83 · function

```
void UPixelStreamingStreamerComponent::ForceKeyFrame()
```

AST · строки 83–89

```
85 Если (Streamer)
87   Вызывает Streamer->ForceKeyFrame()
```

<a id="sym-464807"></a>

## UPixelStreamingStreamerComponent::FreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 91 · function

```
void UPixelStreamingStreamerComponent::FreezeStream(UTexture2D * Texture)
```

AST · строки 91–97

```
93 Если (Streamer)
95   Вызывает Streamer->FreezeStream(Texture)
```

<a id="sym-464808"></a>

## UPixelStreamingStreamerComponent::UnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 99 · function

```
void UPixelStreamingStreamerComponent::UnfreezeStream()
```

AST · строки 99–105

```
101 Если (Streamer)
103   Вызывает Streamer->UnfreezeStream()
```

<a id="sym-464809"></a>

## UPixelStreamingStreamerComponent::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 107 · function

```
void UPixelStreamingStreamerComponent::SendPlayerMessage(uint8 Type,const FString & Descriptor)
```

AST · строки 107–113

```
109 Если (Streamer)
111   Вызывает Streamer->SendPlayerMessage(Type, Descriptor)
```

<a id="sym-464810"></a>

## UPixelStreamingStreamerComponent::OnPostEngineInit

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 115 · function

```
void UPixelStreamingStreamerComponent::OnPostEngineInit()
```

AST · строки 115–123

```
117 Если (Streamer)
119   Вызывает SetupStreamerInput()
122 Записывает в bEngineStarted значение true
```

<a id="sym-464811"></a>

## UPixelStreamingStreamerComponent::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 125 · function

```
void UPixelStreamingStreamerComponent::CreateStreamer()
```

AST · строки 125–136

```
127 Записывает в Streamer значение IPixelStreamingModule::Get().CreateStreamer(StreamerId)
128 Вызывает Streamer->OnStreamingStarted().AddUObject(this, &UPixelStreamingStreamerComponent::StreamingStarted)
129 Вызывает Streamer->OnStreamingStopped().AddUObject(this, &UPixelStreamingStreamerComponent::StreamingStopped)
130 Вызывает Streamer->OnInputReceived.AddUObject(this, &UPixelStreamingStreamerComponent::StreamingInput)
132 Если (bEngineStarted)
134   Вызывает SetupStreamerInput()
```

<a id="sym-464812"></a>

## UPixelStreamingStreamerComponent::StreamingStarted

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 138 · function

```
void UPixelStreamingStreamerComponent::StreamingStarted(IPixelStreamingStreamer *)
```

Передаёт управление OnStreamingStarted.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает OnStreamingStarted.Broadcast()
```

<a id="sym-464813"></a>

## UPixelStreamingStreamerComponent::StreamingStopped

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 143 · function

```
void UPixelStreamingStreamerComponent::StreamingStopped(IPixelStreamingStreamer *)
```

Передаёт управление OnStreamingStopped.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OnStreamingStopped.Broadcast()
```

<a id="sym-464814"></a>

## UPixelStreamingStreamerComponent::StreamingInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 148 · function

```
void UPixelStreamingStreamerComponent::StreamingInput(FPixelStreamingPlayerId PlayerId,uint8 Type,TArray<uint8> Data)
```

Передаёт управление OnInputReceived.Broadcast с аргументами PlayerId, Type, Data. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OnInputReceived.Broadcast(PlayerId, Type, Data)
```

<a id="sym-464815"></a>

## UPixelStreamingStreamerComponent::SetupStreamerInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.cpp, строка 153 · function

```
void UPixelStreamingStreamerComponent::SetupStreamerInput()
```

AST · строки 153–168

```
155 Если (!GIsEditor)
158   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
160     Объявляет — TSharedPtr<FSceneViewport> TargetViewport = GameEngine->SceneViewport;
161     Если (TargetViewport.IsValid())
163       Вызывает Streamer->SetTargetViewport(TargetViewport->GetViewportWidget())
164       Вызывает Streamer->SetTargetWindow(TargetViewport->FindWindow())
```

<a id="sym-464816"></a>

## UPixelStreamingStreamerComponent::~UPixelStreamingStreamerComponent

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 17 · prototype

```
UPixelStreamingStreamerComponent::~UPixelStreamingStreamerComponent()
```

[Разбор связанной реализации](symbols-0465.md#sym-464800)

<a id="sym-464817"></a>

## UPixelStreamingStreamerComponent::GetId

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 20 · prototype

```
FString UPixelStreamingStreamerComponent::GetId()
```

[Разбор связанной реализации](symbols-0465.md#sym-464801)

<a id="sym-464818"></a>

## UPixelStreamingStreamerComponent::IsSignallingConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 23 · prototype

```
bool UPixelStreamingStreamerComponent::IsSignallingConnected()
```

[Разбор связанной реализации](symbols-0465.md#sym-464802)

<a id="sym-464819"></a>

## UPixelStreamingStreamerComponent::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 26 · prototype

```
void UPixelStreamingStreamerComponent::StartStreaming()
```

[Разбор связанной реализации](symbols-0465.md#sym-464803)

<a id="sym-464820"></a>

## UPixelStreamingStreamerComponent::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 29 · prototype

```
void UPixelStreamingStreamerComponent::StopStreaming()
```

[Разбор связанной реализации](symbols-0465.md#sym-464804)

<a id="sym-464821"></a>

## UPixelStreamingStreamerComponent::IsStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 32 · prototype

```
bool UPixelStreamingStreamerComponent::IsStreaming()
```

[Разбор связанной реализации](symbols-0465.md#sym-464805)

<a id="sym-464822"></a>

## UPixelStreamingStreamerComponent::DECLARE_EVENT

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 34 · prototype

```
UPixelStreamingStreamerComponent::DECLARE_EVENT(UPixelStreamingStreamerComponent,FStreamingStartedEvent)
```

Явное объявление · строки 34–34

```
Объявляет событие. Аргументы объявления — (UPixelStreamingStreamerComponent,FStreamingStartedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-464823"></a>

## UPixelStreamingStreamerComponent::DECLARE_EVENT

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 37 · prototype

```
UPixelStreamingStreamerComponent::DECLARE_EVENT(UPixelStreamingStreamerComponent,FStreamingStoppedEvent)
```

Явное объявление · строки 37–37

```
Объявляет событие. Аргументы объявления — (UPixelStreamingStreamerComponent,FStreamingStoppedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-464824"></a>

## UPixelStreamingStreamerComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 40 · prototype

```
UPixelStreamingStreamerComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnInputReceived,FPixelStreamingPlayerId,uint8,TArray<uint8>)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputReceived,FPixelStreamingPlayerId,uint8,TArray<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-464825"></a>

## UPixelStreamingStreamerComponent::ForceKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 44 · prototype

```
void UPixelStreamingStreamerComponent::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0465.md#sym-464806)

<a id="sym-464826"></a>

## UPixelStreamingStreamerComponent::FreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 47 · prototype

```
void UPixelStreamingStreamerComponent::FreezeStream(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0465.md#sym-464807)

<a id="sym-464827"></a>

## UPixelStreamingStreamerComponent::UnfreezeStream

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 50 · prototype

```
void UPixelStreamingStreamerComponent::UnfreezeStream()
```

[Разбор связанной реализации](symbols-0465.md#sym-464808)

<a id="sym-464828"></a>

## UPixelStreamingStreamerComponent::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 53 · prototype

```
void UPixelStreamingStreamerComponent::SendPlayerMessage(uint8 Type,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0465.md#sym-464809)

<a id="sym-464829"></a>

## UPixelStreamingStreamerComponent::OnPostEngineInit

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 77 · prototype

```
void UPixelStreamingStreamerComponent::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0465.md#sym-464810)

<a id="sym-464830"></a>

## UPixelStreamingStreamerComponent::CreateStreamer

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 78 · prototype

```
void UPixelStreamingStreamerComponent::CreateStreamer()
```

[Разбор связанной реализации](symbols-0465.md#sym-464811)

<a id="sym-464831"></a>

## UPixelStreamingStreamerComponent::SetupStreamerInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 79 · prototype

```
void UPixelStreamingStreamerComponent::SetupStreamerInput()
```

[Разбор связанной реализации](symbols-0465.md#sym-464815)

<a id="sym-464832"></a>

## UPixelStreamingStreamerComponent::StreamingStarted

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 81 · prototype

```
void UPixelStreamingStreamerComponent::StreamingStarted(IPixelStreamingStreamer *)
```

[Разбор связанной реализации](symbols-0465.md#sym-464812)

<a id="sym-464833"></a>

## UPixelStreamingStreamerComponent::StreamingStopped

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 82 · prototype

```
void UPixelStreamingStreamerComponent::StreamingStopped(IPixelStreamingStreamer *)
```

[Разбор связанной реализации](symbols-0465.md#sym-464813)

<a id="sym-464834"></a>

## UPixelStreamingStreamerComponent::StreamingInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerComponent.h, строка 83 · prototype

```
void UPixelStreamingStreamerComponent::StreamingInput(FPixelStreamingPlayerId PlayerId,uint8 Type,TArray<uint8> Data)
```

[Разбор связанной реализации](symbols-0465.md#sym-464814)

<a id="sym-464835"></a>

## UPixelStreamingStreamerVideoInput::UPixelStreamingStreamerVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInput.cpp, строка 5 · function

```
UPixelStreamingStreamerVideoInput::UPixelStreamingStreamerVideoInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–8

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-464836"></a>

## UPixelStreamingStreamerVideoInputBackBuffer::UPixelStreamingStreamerVideoInputBackBuffer

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInputBackBuffer.cpp, строка 7 · function

```
UPixelStreamingStreamerVideoInputBackBuffer::UPixelStreamingStreamerVideoInputBackBuffer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-464837"></a>

## UPixelStreamingStreamerVideoInputBackBuffer::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInputBackBuffer.cpp, строка 12 · function

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInputBackBuffer::GetVideoInput()
```

AST · строки 12–29

```
14 Если (!VideoInput)
17   Объявляет — bool IsGame = false;
18   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("game"), IsGame)
19   Если (GIsEditor && !IsGame)
21     Записывает в VideoInput значение FPixelStreamingVideoInputPIEViewport::Create()
23   Иначе
25     Записывает в VideoInput значение FPixelStreamingVideoInputBackBuffer::Create()
28 Возвращает VideoInput
```

<a id="sym-464838"></a>

## UPixelStreamingStreamerVideoInputMediaCapture::UPixelStreamingStreamerVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInputMediaCapture.cpp, строка 7 · function

```
UPixelStreamingStreamerVideoInputMediaCapture::UPixelStreamingStreamerVideoInputMediaCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-464839"></a>

## UPixelStreamingStreamerVideoInputMediaCapture::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInputMediaCapture.cpp, строка 12 · function

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInputMediaCapture::GetVideoInput()
```

AST · строки 12–29

```
14 Если (!VideoInput)
17   Объявляет — bool IsGame = false;
18   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("game"), IsGame)
19   Если (GIsEditor && !IsGame)
21     Записывает в VideoInput значение FPixelStreamingVideoInputPIEViewport::Create()
23   Иначе
25     Записывает в VideoInput значение FPixelStreamingVideoInputMediaCapture::CreateActiveViewportCapture()
28 Возвращает VideoInput
```

<a id="sym-464840"></a>

## UPixelStreamingStreamerVideoInputRenderTarget::UPixelStreamingStreamerVideoInputRenderTarget

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInputRenderTarget.cpp, строка 6 · function

```
UPixelStreamingStreamerVideoInputRenderTarget::UPixelStreamingStreamerVideoInputRenderTarget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-464841"></a>

## UPixelStreamingStreamerVideoInputRenderTarget::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprint/Private/PixelStreamingStreamerVideoInputRenderTarget.cpp, строка 11 · function

```
TSharedPtr<FPixelStreamingVideoInput> UPixelStreamingStreamerVideoInputRenderTarget::GetVideoInput()
```

AST · строки 11–18

```
13 Если (!VideoInput)
15   Записывает в VideoInput значение FPixelStreamingVideoInputRenderTarget::Create(Target)
17 Возвращает VideoInput
```

<a id="sym-464842"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.cpp, строка 9 · function

```
FText UAssetDefinition_StreamerVideoInput::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "StreamerVideoInput_AssetName", "Streamer Video Input Actions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("StreamerVideoInput_AssetName", "Streamer Video Input Actions")
```

<a id="sym-464843"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetClass

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.cpp, строка 14 · function

```
TSoftClassPtr<UObject> UAssetDefinition_StreamerVideoInput::GetAssetClass() const
```

Возвращает результат UPixelStreamingStreamerVideoInput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UPixelStreamingStreamerVideoInput::StaticClass()
```

<a id="sym-464844"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetColor

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.cpp, строка 19 · function

```
FLinearColor UAssetDefinition_StreamerVideoInput::GetAssetColor() const
```

Возвращает результат FColor с аргументами 192,64,64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(192,64,64)
```

<a id="sym-464845"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StreamerVideoInput::GetAssetCategories() const
```

AST · строки 24–28

```
26 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Misc, LOCTEXT("StreamerVideoInput_CategorySection", "Pixel Streaming"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-464846"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.h, строка 15 · prototype

```
FText UAssetDefinition_StreamerVideoInput::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464842)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-464847"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetClass

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_StreamerVideoInput::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464843)

<a id="sym-464848"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetColor

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_StreamerVideoInput::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464844)

<a id="sym-464849"></a>

## UAssetDefinition_StreamerVideoInput::GetAssetCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StreamerVideoInput::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464845)

<a id="sym-464850"></a>

## UAssetDefinition_StreamerVideoInput::BuildFilters

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/AssetDefinition_StreamerVideoInput.h, строка 19 · function

```
void UAssetDefinition_StreamerVideoInput::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-464851"></a>

## FPixelStreamingBlueprintEditorModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingBlueprintEditorModule.cpp, строка 13 · function

```
void FPixelStreamingBlueprintEditorModule::StartupModule()
```

AST · строки 13–26

```
15 Объявляет — FSlateStyleSet& StyleInstance = UE::EditorPixelStreaming::FPixelStreamingStyle::Get();
17 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
18 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
20 Вызывает StyleInstance.Set("ClassThumbnail.PixelStreamingStreamerVideoInputBackBuffer", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming_64", Icon64x64))
21 Вызывает StyleInstance.Set("ClassIcon.PixelStreamingStreamerVideoInputBackBuffer", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming_20", Icon20x20))
22 Вызывает StyleInstance.Set("ClassThumbnail.PixelStreamingStreamerVideoInputRenderTarget",new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming_64", Icon64x64))
23 Вызывает StyleInstance.Set("ClassIcon.PixelStreamingStreamerVideoInputRenderTarget", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming_20", Icon20x20))
24 Вызывает StyleInstance.Set("ClassThumbnail.PixelStreamingStreamerVideoInputMediaCapture",new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming_64", Icon64x64))
25 Вызывает StyleInstance.Set("ClassIcon.PixelStreamingStreamerVideoInputMediaCapture", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming_20", Icon20x20))
```

<a id="sym-464852"></a>

## FPixelStreamingBlueprintEditorModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingBlueprintEditorModule.cpp, строка 28 · function

```
void FPixelStreamingBlueprintEditorModule::ShutdownModule()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-464853"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::UPixelStreamingStreamerVideoInputBackBufferFactory

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.cpp, строка 13 · function

```
UPixelStreamingStreamerVideoInputBackBufferFactory::UPixelStreamingStreamerVideoInputBackBufferFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UPixelStreamingStreamerVideoInputBackBuffer::StaticClass()
```

<a id="sym-464854"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::GetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.cpp, строка 21 · function

```
FText UPixelStreamingStreamerVideoInputBackBufferFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoInputBackBufferDisplayName", "Back Buffer Streamer Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("VideoInputBackBufferDisplayName", "Back Buffer Streamer Video Input")
```

<a id="sym-464855"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::GetMenuCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.cpp, строка 26 · function

```
uint32 UPixelStreamingStreamerVideoInputBackBufferFactory::GetMenuCategories() const
```

AST · строки 26–29

```
28 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-464856"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::FactoryCreateNew

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.cpp, строка 31 · function

```
UObject * UPixelStreamingStreamerVideoInputBackBufferFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 31–39

```
33 Если (UPixelStreamingStreamerVideoInputBackBuffer* Resource = NewObject<UPixelStreamingStreamerVideoInputBackBuffer>(InParent, InName, Flags | RF_Transactional))
35   Возвращает Resource
38 Возвращает nullptr
```

<a id="sym-464857"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::GetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.h, строка 17 · prototype

```
FText UPixelStreamingStreamerVideoInputBackBufferFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464854)

<a id="sym-464858"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::GetMenuCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.h, строка 18 · prototype

```
uint32 UPixelStreamingStreamerVideoInputBackBufferFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464855)

<a id="sym-464859"></a>

## UPixelStreamingStreamerVideoInputBackBufferFactory::FactoryCreateNew

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputBackBufferFactory.h, строка 19 · prototype

```
UObject * UPixelStreamingStreamerVideoInputBackBufferFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0465.md#sym-464856)

<a id="sym-464860"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::UPixelStreamingStreamerVideoInputMediaCaptureFactory

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.cpp, строка 13 · function

```
UPixelStreamingStreamerVideoInputMediaCaptureFactory::UPixelStreamingStreamerVideoInputMediaCaptureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UPixelStreamingStreamerVideoInputMediaCapture::StaticClass()
```

<a id="sym-464861"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.cpp, строка 21 · function

```
FText UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoInputMediaCaptureDisplayName", "Media Capture Streamer Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("VideoInputMediaCaptureDisplayName", "Media Capture Streamer Video Input")
```

<a id="sym-464862"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetMenuCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.cpp, строка 26 · function

```
uint32 UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetMenuCategories() const
```

AST · строки 26–29

```
28 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-464863"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::FactoryCreateNew

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.cpp, строка 31 · function

```
UObject * UPixelStreamingStreamerVideoInputMediaCaptureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 31–39

```
33 Если (UPixelStreamingStreamerVideoInputMediaCapture* Resource = NewObject<UPixelStreamingStreamerVideoInputMediaCapture>(InParent, InName, Flags | RF_Transactional))
35   Возвращает Resource
38 Возвращает nullptr
```

<a id="sym-464864"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.h, строка 17 · prototype

```
FText UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464861)

<a id="sym-464865"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetMenuCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.h, строка 18 · prototype

```
uint32 UPixelStreamingStreamerVideoInputMediaCaptureFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464862)

<a id="sym-464866"></a>

## UPixelStreamingStreamerVideoInputMediaCaptureFactory::FactoryCreateNew

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputMediaCaptureFactory.h, строка 19 · prototype

```
UObject * UPixelStreamingStreamerVideoInputMediaCaptureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0465.md#sym-464863)

<a id="sym-464867"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::UPixelStreamingStreamerVideoInputRenderTargetFactory

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.cpp, строка 13 · function

```
UPixelStreamingStreamerVideoInputRenderTargetFactory::UPixelStreamingStreamerVideoInputRenderTargetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–20

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
19 Записывает в SupportedClass значение UPixelStreamingStreamerVideoInputRenderTarget::StaticClass()
```

<a id="sym-464868"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::GetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.cpp, строка 22 · function

```
FText UPixelStreamingStreamerVideoInputRenderTargetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoInputRenderTargetDisplayName", "Render Target Streamer Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("VideoInputRenderTargetDisplayName", "Render Target Streamer Video Input")
```

<a id="sym-464869"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::GetMenuCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.cpp, строка 27 · function

```
uint32 UPixelStreamingStreamerVideoInputRenderTargetFactory::GetMenuCategories() const
```

AST · строки 27–30

```
29 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-464870"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::FactoryCreateNew

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.cpp, строка 32 · function

```
UObject * UPixelStreamingStreamerVideoInputRenderTargetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 32–40

```
34 Если (UPixelStreamingStreamerVideoInputRenderTarget* Resource = NewObject<UPixelStreamingStreamerVideoInputRenderTarget>(InParent, InName, Flags | RF_Transactional))
36   Возвращает Resource
39 Возвращает nullptr
```

<a id="sym-464871"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::GetDisplayName

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.h, строка 17 · prototype

```
FText UPixelStreamingStreamerVideoInputRenderTargetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464868)

<a id="sym-464872"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::GetMenuCategories

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.h, строка 18 · prototype

```
uint32 UPixelStreamingStreamerVideoInputRenderTargetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464869)

<a id="sym-464873"></a>

## UPixelStreamingStreamerVideoInputRenderTargetFactory::FactoryCreateNew

Plugins/Media/PixelStreaming/Source/PixelStreamingBlueprintEditor/Private/PixelStreamingStreamerVideoInputRenderTargetFactory.h, строка 19 · prototype

```
UObject * UPixelStreamingStreamerVideoInputRenderTargetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0465.md#sym-464870)

<a id="sym-464874"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::FEditorSubmixListener::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.cpp, строка 10 · function

```
TSharedRef<FEditorSubmixListener,ESPMode::ThreadSafe> UE::EditorPixelStreaming::FEditorSubmixListener::FEditorSubmixListener::Create(const FAudioDeviceHandle & AudioDevice)
```

Границы Ctags · строки 10–19

```
12 Объявляет — TSharedRef<FEditorSubmixListener, ESPMode::ThreadSafe> NewListener = MakeShared<FEditorSubmixListener, ESPMode::ThreadSafe>(AudioDevice);
13 Если (AudioDevice.IsValid())
15   Вызывает AudioDevice.GetAudioDevice()->RegisterSubmixBufferListener(NewListener, AudioDevice->GetMainSubmixObject())
18 Возвращает NewListener
```

<a id="sym-464875"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::FEditorSubmixListener

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.cpp, строка 21 · function

```
UE::EditorPixelStreaming::FEditorSubmixListener::FEditorSubmixListener(const FAudioDeviceHandle & AudioDevice)
```

AST · строки 21–25

```
22 Инициализирует — : AudioDeviceId(AudioDevice.GetDeviceID()) , AudioInput(FPixelStreamingPeerConnection::CreateAudioInput())
24 Пустое тело функции.
```

<a id="sym-464876"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::~FEditorSubmixListener

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.cpp, строка 27 · function

```
UE::EditorPixelStreaming::FEditorSubmixListener::~FEditorSubmixListener()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-464877"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::GetListenerName

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.cpp, строка 31 · function

```
const FString & UE::EditorPixelStreaming::FEditorSubmixListener::GetListenerName() const
```

Границы Ctags · строки 31–35

```
33 Объявляет — static const FString ListenerName(TEXT("PixelStreamingEditorListener"));
34 Возвращает ListenerName
```

<a id="sym-464878"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::Shutdown

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.cpp, строка 37 · function

```
void UE::EditorPixelStreaming::FEditorSubmixListener::Shutdown()
```

AST · строки 37–43

```
39 Если (FAudioDevice* AudioDevice = FAudioDeviceManager::Get()->GetAudioDeviceRaw(AudioDeviceId))
41   Вызывает AudioDevice->UnregisterSubmixBufferListener(AsShared(), AudioDevice->GetMainSubmixObject())
```

<a id="sym-464879"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.cpp, строка 45 · function

```
void UE::EditorPixelStreaming::FEditorSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

Передаёт управление AudioInput->PushAudio с аргументами AudioData, NumSamples, NumChannels, SampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 45–50

```
49 Вызывает AudioInput->PushAudio(AudioData, NumSamples, NumChannels, SampleRate)
```

<a id="sym-464880"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.h, строка 14 · prototype

```
TSharedRef<FEditorSubmixListener,ESPMode::ThreadSafe> UE::EditorPixelStreaming::FEditorSubmixListener::Create(const FAudioDeviceHandle & DeviceHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-464881"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::~FEditorSubmixListener

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.h, строка 15 · prototype

```
UE::EditorPixelStreaming::FEditorSubmixListener::~FEditorSubmixListener()
```

[Разбор связанной реализации](symbols-0465.md#sym-464876)

<a id="sym-464882"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.h, строка 18 · prototype

```
void UE::EditorPixelStreaming::FEditorSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-0465.md#sym-464879)

Комментарий исходника

```
ISubmixBufferListener interface
```

<a id="sym-464883"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::Shutdown

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.h, строка 22 · prototype

```
void UE::EditorPixelStreaming::FEditorSubmixListener::Shutdown()
```

[Разбор связанной реализации](symbols-0465.md#sym-464878)

<a id="sym-464884"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::GetListenerName

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.h, строка 24 · prototype

```
const FString & UE::EditorPixelStreaming::FEditorSubmixListener::GetListenerName() const
```

[Разбор связанной реализации](symbols-0465.md#sym-464877)

<a id="sym-464885"></a>

## UE::EditorPixelStreaming::FEditorSubmixListener::FEditorSubmixListener

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/EditorSubmixListener.h, строка 30 · prototype

```
UE::EditorPixelStreaming::FEditorSubmixListener::FEditorSubmixListener(const FAudioDeviceHandle & AudioDevice)
```

[Разбор связанной реализации](symbols-0465.md#sym-464875)

<a id="sym-464886"></a>

## UE::EditorPixelStreaming::FPixelStreamingCommands::RegisterCommands

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingCommands.cpp, строка 8 · function

```
void UE::EditorPixelStreaming::FPixelStreamingCommands::RegisterCommands()
```

AST · строки 8–19

```
10 Вызывает UI_COMMAND(ExternalSignalling, "Use Remote Signalling Server", "Check this option if you wish to use a remote Signalling Server", EUserInterfaceActionType::RadioButton, FInputChord())
11 Вызывает UI_COMMAND(StartSignalling, "Launch Signalling Server", "Launch a Signalling Server that will listen for connections on the ports specified above", EUserInterfaceActionType::Button, FInputChord())
12 Вызывает UI_COMMAND(StopSignalling, "Stop Signalling Server", "Stop Signalling Server", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(StreamLevelEditor, "Stream Level Editor", "Stream the Level Editor viewport", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(StreamEditor, "Stream Full Editor", "Stream the Full Editor", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(VP8, "VP8", "VP8", EUserInterfaceActionType::RadioButton, FInputChord())
16 Вызывает UI_COMMAND(VP9, "VP9", "VP9", EUserInterfaceActionType::RadioButton, FInputChord())
17 Вызывает UI_COMMAND(H264, "H264", "H264", EUserInterfaceActionType::RadioButton, FInputChord())
18 Вызывает UI_COMMAND(AV1, "AV1", "AV1 (Requires an Nvidia \"Ada Lovelace\" family GPU)", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-464887"></a>

## UE::EditorPixelStreaming::FPixelStreamingCommands::FPixelStreamingCommands

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingCommands.h, строка 17 · function

```
UE::EditorPixelStreaming::FPixelStreamingCommands::FPixelStreamingCommands()
```

AST · строки 17–20

```
18 Инициализирует — : TCommands<FPixelStreamingCommands>(TEXT("PixelStreaming"), NSLOCTEXT("Contexts", "PixelStreaming", "PixelStreaming Plugin"), NAME_None, FName(TEXT("PixelStreamingStyle")))
19 Пустое тело функции.
```

<a id="sym-464888"></a>

## UE::EditorPixelStreaming::FPixelStreamingCommands::RegisterCommands

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingCommands.h, строка 22 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0465.md#sym-464886)

<a id="sym-464889"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-464890"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-464891"></a>

## FPixelStreamingEditorModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 38 · function

```
void FPixelStreamingEditorModule::StartupModule()
```

AST · строки 38–71

```
40 Объявляет — using namespace UE::EditorPixelStreaming;
42 Вызывает FPixelStreamingStyle::Initialize()
43 Вызывает FPixelStreamingStyle::ReloadTextures()
44 Записывает в Toolbar значение MakeShared<FPixelStreamingToolbar>()
46 Вызывает Settings::InitialiseSettings()
47 Записывает в bUseExternalSignallingServer значение Settings::CVarEditorPixelStreamingUseRemoteSignallingServer.GetValueOnAnyThread()
50 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.ExperimentalAudioInput"));
51 Вызывает CVar->Set(true)
53 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddLambda([&](Audio::FDeviceId AudioDeviceId) { FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager(); FAudioDeviceHandle Device = DeviceManager->GetAudioDevice(AudioDeviceId); AudioInputs.Add(AudioDeviceId, FEditorSubmixListener::Create(Device)); })
59 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddLambda([&](Audio::FDeviceId AudioDeviceId) { TSharedPtr<UE::EditorPixelStreaming::FEditorSubmixListener, ESPMode::ThreadSafe> Input = AudioInputs.FindRef(AudioDeviceId); if (Input.IsValid()) { Input->Shutdown(); AudioInputs.Remove(AudioDeviceId); } })
69 Объявляет — IPixelStreamingModule& Module = IPixelStreamingModule::Get();
70 Вызывает Module.OnReady().AddRaw(this, &FPixelStreamingEditorModule::InitEditorStreaming)
```

<a id="sym-464892"></a>

## FPixelStreamingEditorModule::StartupModule::__anon91fb6af60102

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 54 · function

```
FPixelStreamingEditorModule::StartupModule::__anon91fb6af60102(Audio::FDeviceId AudioDeviceId)
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — [&]
55 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
56 Объявляет — FAudioDeviceHandle Device = DeviceManager->GetAudioDevice(AudioDeviceId);
57 Вызывает AudioInputs.Add(AudioDeviceId, FEditorSubmixListener::Create(Device))
```

<a id="sym-464893"></a>

## FPixelStreamingEditorModule::StartupModule::__anon91fb6af60202

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 60 · function

```
FPixelStreamingEditorModule::StartupModule::__anon91fb6af60202(Audio::FDeviceId AudioDeviceId)
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — [&]
61 Объявляет — TSharedPtr<UE::EditorPixelStreaming::FEditorSubmixListener, ESPMode::ThreadSafe> Input = AudioInputs.FindRef(AudioDeviceId);
62 Если (Input.IsValid())
64   Вызывает Input->Shutdown()
65   Вызывает AudioInputs.Remove(AudioDeviceId)
```

<a id="sym-464894"></a>

## FPixelStreamingEditorModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 73 · function

```
void FPixelStreamingEditorModule::ShutdownModule()
```

Передаёт управление StopStreaming без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает StopStreaming()
```

<a id="sym-464895"></a>

## FPixelStreamingEditorModule::InitEditorStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 78 · function

```
void FPixelStreamingEditorModule::InitEditorStreaming(IPixelStreamingModule & Module)
```

AST · строки 78–171

```
80 Если (!FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingID="), EditorStreamerID))
82   Записывает в EditorStreamerID значение "Editor"
85 Записывает в EditorStreamer значение Module.CreateStreamer(EditorStreamerID)
88 Вызывает EditorStreamer->OnStreamingStarted().AddLambda([this](IPixelStreamingStreamer* Streamer) { DisableCPUThrottlingSetting(); })
92 Вызывает EditorStreamer->OnStreamingStopped().AddLambda([this](IPixelStreamingStreamer* Streamer) { if(!IsEngineExitRequested()) { RestoreCPUThrottlingSetting(); } })
103 Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([this]() { RestoreCPUThrottlingSetting(); })
108 Если (EditorStreamer->GetSignallingServerURL().IsEmpty())
111   Записывает в StreamerPort значение 8888
112   Записывает в SignallingDomain значение TEXT("ws://127.0.0.1")
114   Вызывает EditorStreamer->SetSignallingServerURL(FString::Printf(TEXT("%s:%d"), *SignallingDomain, StreamerPort))
116 Иначе
118   Объявляет — FString SpecifiedSignallingURL = EditorStreamer->GetSignallingServerURL();
119   Объявляет — TOptional<uint16> ExtractedStreamerPort = FGenericPlatformHttp::GetUrlPort(SpecifiedSignallingURL);
120   Записывает в StreamerPort значение (int32)ExtractedStreamerPort.Get(8888)
122   Объявляет — FString ExtractedSignallingDomain = FGenericPlatformHttp::GetUrlDomain(SpecifiedSignallingURL);
123   Если (FGenericPlatformHttp::IsSecureProtocol(SpecifiedSignallingURL).Get(false))
125     Записывает в SignallingDomain значение FString::Printf(TEXT("wss://%s"), *ExtractedSignallingDomain)
127   Иначе
129     Записывает в SignallingDomain значение FString::Printf(TEXT("ws://%s"), *ExtractedSignallingDomain)
133 Вызывает EditorStreamer->SetConfigOption(FName(*FString(TEXT("DefaultToHover"))), TEXT("true"))
135 Если (GIsEditor)
137   Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().AddLambda([&](TSharedPtr<SWindow> RootWindow, bool bIsRunningStartupDialog) { MaybeResizeEditor(RootWindow); if (UE::EditorPixelStreaming::Settings::CVarEditorPixelStreamingStartOnLaunch.GetValueOnAnyThread()) { // Default our source to the full editor UE::EditorPixelStreaming::EStreamTypes Source = UE::EditorPixelStreaming::EStreamTypes::Editor; FString SourceStr = UE::EditorPixelStreaming::Settings::CVarEditorPixelStreamingSource.GetValueOnAnyThread(); if(SourceStr == TEXT("Editor") || SourceStr == TEXT("editor")) { Source = UE::EditorPixelStreaming::EStreamTypes::Editor; } else if(SourceStr == TEXT("LevelEditor") || SourceStr == TEXT("leveleditor")) { Source = UE::EditorPixelStreaming::EStreamTypes::LevelEditorViewport; } StartStreaming(Source); } })
160 Если (UPixelStreamingDelegates* Delegates = UPixelStreamingDelegates::GetPixelStreamingDelegates())
162   Вызывает Delegates->OnFallbackToSoftwareEncoderingNative.AddLambda([]() { // Creates a new notification info, we pass in our text as the parameter. FNotificationInfo Info(LOCTEXT("PixelStreamingEditorModule_Notification", "Pixel Streaming: All hardware encoders in use, falling back to VP8 software encoding.")); // Set a default expire duration Info.ExpireDuration = 5.0f; // And call Add Notification FSlateNotificationManager::Get().AddNotification(Info); })
```

<a id="sym-464896"></a>

## FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60302

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 89 · function

```
FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60302(IPixelStreamingStreamer* Streamer)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Вызывает DisableCPUThrottlingSetting()
```

<a id="sym-464897"></a>

## FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60402

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 93 · function

```
FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60402(IPixelStreamingStreamer* Streamer)
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — [this]
94 Если (!IsEngineExitRequested())
96   Вызывает RestoreCPUThrottlingSetting()
```

<a id="sym-464898"></a>

## FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60502

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 103 · function

```
FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60502()
```

Лямбда AST · строки 103–105

```
103 Захват лямбды — [this]
104 Вызывает RestoreCPUThrottlingSetting()
```

<a id="sym-464899"></a>

## FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60602

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 137 · function

```
FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60602(TSharedPtr<SWindow> RootWindow, bool bIsRunningStartupDialog)
```

Лямбда AST · строки 137–157

```
137 Захват лямбды — [&]
138 Вызывает MaybeResizeEditor(RootWindow)
140 Если (UE::EditorPixelStreaming::Settings::CVarEditorPixelStreamingStartOnLaunch.GetValueOnAnyThread())
143   Объявляет — UE::EditorPixelStreaming::EStreamTypes Source = UE::EditorPixelStreaming::EStreamTypes::Editor;
145   Объявляет — FString SourceStr = UE::EditorPixelStreaming::Settings::CVarEditorPixelStreamingSource.GetValueOnAnyThread();
146   Если (SourceStr == TEXT("Editor") || SourceStr == TEXT("editor"))
148     Записывает в Source значение UE::EditorPixelStreaming::EStreamTypes::Editor
150   Иначе
150     Если (SourceStr == TEXT("LevelEditor") || SourceStr == TEXT("leveleditor"))
152       Записывает в Source значение UE::EditorPixelStreaming::EStreamTypes::LevelEditorViewport
155   Вызывает StartStreaming(Source)
```

<a id="sym-464900"></a>

## FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60702

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 162 · function

```
FPixelStreamingEditorModule::InitEditorStreaming::__anon91fb6af60702()
```

Лямбда AST · строки 162–169

```
162 Захват лямбды — []
164 Объявляет — FNotificationInfo Info(LOCTEXT("PixelStreamingEditorModule_Notification", "Pixel Streaming: All hardware encoders in use, falling back to VP8 software encoding."));
166 Записывает в Info.ExpireDuration значение 5.0f
168 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-464901"></a>

## FPixelStreamingEditorModule::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 173 · function

```
void FPixelStreamingEditorModule::StartStreaming(UE::EditorPixelStreaming::EStreamTypes InStreamType)
```

AST · строки 173–255

```
176 Если (!EditorStreamer.IsValid())
178   Завершает вызов без значения
183 Если (TSharedPtr<IPixelStreamingInputHandler> InputHandler = EditorStreamer->GetInputHandler().Pin())
185   Вызывает InputHandler->SetCommandHandler("Resolution.Width", [](FString, FString Descriptor, FString WidthString) { bool bSuccess; FString HeightString; UE::PixelStreaming::ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess); int Width = FCString::Atoi(*WidthString); int Height = FCString::Atoi(*HeightString); if (Width < 1 || Height < 1) { return; } if (GIsEditor) { TSharedPtr<SWindow> ParentWindow = IMainFrameModule::Get().GetParentWindow(); ParentWindow->Resize(FVector2D(Width, Height)); FSlateApplication::Get().OnSizeChanged(ParentWindow->GetNativeWindow().ToSharedRef(), Width, Height); // Triggers the NullApplication to rebuild its DisplayMetrics with the new resolution and inform slate // about the updated virtual desktop size FSystemResolution::RequestResolutionChange(Width, Height, GSystemResolution.WindowMode); IConsoleManager::Get().CallAllConsoleVariableSinks(); } })
210 Выбор ветви — switch (InStreamType)
212   Ветка UE::EditorPixelStreaming::EStreamTypes::LevelEditorViewport
214     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
215     Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
216     Если (!ActiveLevelViewport.IsValid())
218       Завершает вызов без значения
221     Объявляет — FLevelEditorViewportClient& LevelViewportClient = ActiveLevelViewport->GetLevelViewportClient();
222     Объявляет — FSceneViewport* SceneViewport = static_cast<FSceneViewport*>(LevelViewportClient.Viewport);
223     Вызывает EditorStreamer->SetTargetViewport(SceneViewport->GetViewportWidget())
224     Вызывает EditorStreamer->SetTargetWindow(SceneViewport->FindWindow())
225     Вызывает EditorStreamer->SetInputHandlerType(EPixelStreamingInputType::RouteToWindow)
226     Вызывает EditorStreamer->SetVideoInput(FPixelStreamingVideoInputViewport::Create(EditorStreamer))
228     Выходит из ближайшего цикла или switch — break;
229   Ветка UE::EditorPixelStreaming::EStreamTypes::Editor
231     Вызывает EditorStreamer->SetTargetViewport(nullptr)
232     Вызывает EditorStreamer->SetTargetWindow(nullptr)
233     Вызывает EditorStreamer->SetInputHandlerType(EPixelStreamingInputType::RouteToWindow)
235     Объявляет — TSharedPtr<FPixelStreamingVideoInputBackBufferComposited> VideoInput = FPixelStreamingVideoInputBackBufferComposited::Create();
236     Вызывает VideoInput->OnFrameSizeChanged.AddSP(EditorStreamer.ToSharedRef(), &IPixelStreamingStreamer::SetTargetScreenRect)
237     Вызывает EditorStreamer->SetVideoInput(VideoInput)
239     Выходит из ближайшего цикла или switch — break;
240   Ветка default
242     Вызывает UE_LOGF(LogPixelStreamingEditor, Warning, "Specified Stream Type doesn't have an associated FPixelStreamingVideoInput")
245     Завершает вызов без значения
248 Если (!bUseExternalSignallingServer)
250   Вызывает EditorStreamer->SetSignallingServerURL(FString::Printf(TEXT("%s:%d"), *SignallingDomain, StreamerPort))
251   Вызывает StartSignalling()
254 Вызывает EditorStreamer->StartStreaming()
```

<a id="sym-464902"></a>

## FPixelStreamingEditorModule::StartStreaming::__anon91fb6af60802

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 186 · function

```
FPixelStreamingEditorModule::StartStreaming::__anon91fb6af60802(FString, FString Descriptor, FString WidthString)
```

Лямбда AST · строки 186–207

```
186 Захват лямбды — []
187 Объявляет — bool bSuccess;
188 Объявляет — FString HeightString;
189 Вызывает UE::PixelStreaming::ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess)
190 Объявляет — int Width = FCString::Atoi(*WidthString);
191 Объявляет — int Height = FCString::Atoi(*HeightString);
192 Если (Width < 1 || Height < 1)
194   Завершает вызов без значения
197 Если (GIsEditor)
199   Объявляет — TSharedPtr<SWindow> ParentWindow = IMainFrameModule::Get().GetParentWindow();
200   Вызывает ParentWindow->Resize(FVector2D(Width, Height))
201   Вызывает FSlateApplication::Get().OnSizeChanged(ParentWindow->GetNativeWindow().ToSharedRef(), Width, Height)
204   Вызывает FSystemResolution::RequestResolutionChange(Width, Height, GSystemResolution.WindowMode)
205   Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-464903"></a>

## FPixelStreamingEditorModule::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 257 · function

```
void FPixelStreamingEditorModule::StopStreaming()
```

AST · строки 257–273

```
259 Если (!EditorStreamer.IsValid())
261   Завершает вызов без значения
264 Если (!bUseExternalSignallingServer)
266   Вызывает StopSignalling()
269 Вызывает EditorStreamer->SetTargetViewport(nullptr)
270 Вызывает EditorStreamer->SetTargetWindow(nullptr)
272 Вызывает EditorStreamer->StopStreaming()
```

<a id="sym-464904"></a>

## FPixelStreamingEditorModule::StartSignalling

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 275 · function

```
void FPixelStreamingEditorModule::StartSignalling()
```

AST · строки 275–310

```
277 Объявляет — bool bAlreadyLaunched = SignallingServer.IsValid() && SignallingServer->HasLaunched();
278 Если (bAlreadyLaunched)
280   Завершает вызов без значения
285 Если (!DownloadProcess.IsValid())
288   Записывает в DownloadProcess значение UE::PixelStreamingServers::DownloadPixelStreamingServers(/*bSkipIfPresent*/ false)
289   Если (DownloadProcess.IsValid())
291     Вызывает DownloadProcess->OnCompleted().BindLambda([this](int ExitCode) { StopSignalling(); StartSignalling(); })
296     Завершает вызов без значения
301 Записывает в SignallingServer значение UE::PixelStreamingServers::MakeSignallingServer()
303 Объявляет — UE::PixelStreamingServers::FLaunchArgs LaunchArgs;
304 Записывает в LaunchArgs.bPollUntilReady значение false
305 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
306 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
307 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), ViewerPort, StreamerPort)
309 Вызывает SignallingServer->Launch(LaunchArgs)
```

<a id="sym-464905"></a>

## FPixelStreamingEditorModule::StartSignalling::__anon91fb6af60902

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 291 · function

```
FPixelStreamingEditorModule::StartSignalling::__anon91fb6af60902(int ExitCode)
```

Лямбда AST · строки 291–294

```
291 Захват лямбды — [this]
292 Вызывает StopSignalling()
293 Вызывает StartSignalling()
```

<a id="sym-464906"></a>

## FPixelStreamingEditorModule::StopSignalling

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 312 · function

```
void FPixelStreamingEditorModule::StopSignalling()
```

AST · строки 312–319

```
314 Если (SignallingServer.IsValid())
316   Вызывает SignallingServer->Stop()
317   Вызывает SignallingServer.Reset()
```

<a id="sym-464907"></a>

## FPixelStreamingEditorModule::GetSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 321 · function

```
TSharedPtr<UE::PixelStreamingServers::IServer> FPixelStreamingEditorModule::GetSignallingServer()
```

AST · строки 321–328

```
323 Если (SignallingServer.IsValid())
325   Возвращает SignallingServer
327 Возвращает nullptr
```

<a id="sym-464908"></a>

## FPixelStreamingEditorModule::SetSignallingDomain

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 330 · function

```
void FPixelStreamingEditorModule::SetSignallingDomain(const FString & InSignallingDomain)
```

Выполняет присваивание SignallingDomain из InSignallingDomain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в SignallingDomain значение InSignallingDomain
```

<a id="sym-464909"></a>

## FPixelStreamingEditorModule::SetStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 335 · function

```
void FPixelStreamingEditorModule::SetStreamerPort(int32 InStreamerPort)
```

Выполняет присваивание StreamerPort из InStreamerPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в StreamerPort значение InStreamerPort
```

<a id="sym-464910"></a>

## FPixelStreamingEditorModule::SetViewerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 340 · function

```
void FPixelStreamingEditorModule::SetViewerPort(int32 InViewerPort)
```

Выполняет присваивание ViewerPort из InViewerPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в ViewerPort значение InViewerPort
```

<a id="sym-464911"></a>

## FPixelStreamingEditorModule::UseExternalSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 345 · function

```
bool FPixelStreamingEditorModule::UseExternalSignallingServer()
```

AST · строки 345–348

```
347 Возвращает bUseExternalSignallingServer
```

<a id="sym-464912"></a>

## FPixelStreamingEditorModule::UseExternalSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 349 · function

```
void FPixelStreamingEditorModule::UseExternalSignallingServer(bool bInUseExternalSignallingServer)
```

Выполняет присваивание bUseExternalSignallingServer из bInUseExternalSignallingServer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–352

```
351 Записывает в bUseExternalSignallingServer значение bInUseExternalSignallingServer
```

<a id="sym-464913"></a>

## FPixelStreamingEditorModule::ParseResolution

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 354 · function

```
bool FPixelStreamingEditorModule::ParseResolution(const TCHAR * InResolution,uint32 & OutX,uint32 & OutY)
```

AST · строки 354–391

```
356 Если (*InResolution)
358   Объявляет — FString CmdString(InResolution);
359   Записывает в CmdString значение CmdString.TrimStartAndEnd().ToLower()
362   Объявляет — const uint32 X = FMath::Max(FCString::Atof(*CmdString), 0.0f);
365   Объявляет — FString YString;
368   Объявляет — const TCHAR* YValue = NULL;
369   Если (FCString::Strchr(*CmdString, 'x'))
371     Записывает в YValue значение const_cast<TCHAR*>(FCString::Strchr(*CmdString, 'x') + 1)
372     Записывает в YString значение YValue
374     Записывает в YString значение YString.TrimStartAndEnd()
378   Объявляет — uint32 Y = 0;
379   Если (YValue && YString.Len() > 0)
381     Если (YString.IsNumeric())
383       Записывает в Y значение FMath::Max(FCString::Atof(YValue), 0.0f)
384       Записывает в OutX значение X
385       Записывает в OutY значение Y
386       Возвращает true
390 Возвращает false
```

<a id="sym-464914"></a>

## FPixelStreamingEditorModule::MaybeResizeEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 393 · function

```
void FPixelStreamingEditorModule::MaybeResizeEditor(TSharedPtr<SWindow> RootWindow)
```

AST · строки 393–429

```
395 Объявляет — uint32 ResolutionX, ResolutionY = 0;
396 Объявляет — FString ResolutionStr;
397 Объявляет — bool bSuccess = FParse::Value(FCommandLine::Get(), TEXT("EditorPixelStreamingRes="), ResolutionStr);
398 Если (bSuccess)
400   Записывает в bSuccess значение ParseResolution(*ResolutionStr, ResolutionX, ResolutionY)
402 Иначе
404   Объявляет — bool UserSpecifiedWidth = FParse::Value(FCommandLine::Get(), TEXT("EditorPixelStreamingResX="), ResolutionX);
405   Объявляет — bool UserSpecifiedHeight = FParse::Value(FCommandLine::Get(), TEXT("EditorPixelStreamingResY="), ResolutionY);
406   Записывает в bSuccess значение UserSpecifiedWidth | UserSpecifiedHeight
408   Объявляет — const float AspectRatio = 16.0f / 9.0f;
409   Если (UserSpecifiedWidth && !UserSpecifiedHeight)
411     Записывает в ResolutionY значение int32(ResolutionX / AspectRatio)
413   Иначе
413     Если (UserSpecifiedHeight && !UserSpecifiedWidth)
415       Записывает в ResolutionX значение int32(ResolutionY * AspectRatio)
419 Если (bSuccess)
422   Вызывает RootWindow->Resize(FVector2D(ResolutionX, ResolutionY))
423   Вызывает FSlateApplication::Get().OnSizeChanged(RootWindow->GetNativeWindow().ToSharedRef(), ResolutionX, ResolutionY)
426   Вызывает FSystemResolution::RequestResolutionChange(ResolutionX, ResolutionY, GSystemResolution.WindowMode)
427   Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-464915"></a>

## FPixelStreamingEditorModule::RestoreCPUThrottlingSetting

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 431 · function

```
void FPixelStreamingEditorModule::RestoreCPUThrottlingSetting()
```

AST · строки 431–436

```
433 Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
434 Записывает в Settings->bThrottleCPUWhenNotForeground значение bOldCPUThrottlingSetting
435 Вызывает Settings->PostEditChange()
```

<a id="sym-464916"></a>

## FPixelStreamingEditorModule::DisableCPUThrottlingSetting

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.cpp, строка 438 · function

```
void FPixelStreamingEditorModule::DisableCPUThrottlingSetting()
```

AST · строки 438–456

```
441 Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
444 Записывает в bOldCPUThrottlingSetting значение Settings->bThrottleCPUWhenNotForeground
446 Если (Settings->bThrottleCPUWhenNotForeground)
448   Записывает в Settings->bThrottleCPUWhenNotForeground значение false
449   Вызывает Settings->PostEditChange()
452   Объявляет — FNotificationInfo Info(LOCTEXT("PixelStreamingEditorModule_CPUThrottlingNotification", "Pixel Streaming: Disabling setting \"Use less CPU in background\" for streaming performance."));
453   Записывает в Info.ExpireDuration значение 5.0f
454   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-464917"></a>

## FPixelStreamingEditorModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 22 · prototype

```
void FPixelStreamingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0465.md#sym-464891)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-464918"></a>

## FPixelStreamingEditorModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 23 · prototype

```
void FPixelStreamingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0465.md#sym-464894)

<a id="sym-464919"></a>

## FPixelStreamingEditorModule::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 25 · prototype

```
void FPixelStreamingEditorModule::StartStreaming(UE::EditorPixelStreaming::EStreamTypes InStreamType)
```

[Разбор связанной реализации](symbols-0465.md#sym-464901)

<a id="sym-464920"></a>

## FPixelStreamingEditorModule::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 26 · prototype

```
void FPixelStreamingEditorModule::StopStreaming()
```

[Разбор связанной реализации](symbols-0465.md#sym-464903)

<a id="sym-464921"></a>

## FPixelStreamingEditorModule::StartSignalling

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 28 · prototype

```
void FPixelStreamingEditorModule::StartSignalling()
```

[Разбор связанной реализации](symbols-0465.md#sym-464904)

<a id="sym-464922"></a>

## FPixelStreamingEditorModule::StopSignalling

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 29 · prototype

```
void FPixelStreamingEditorModule::StopSignalling()
```

[Разбор связанной реализации](symbols-0465.md#sym-464906)

<a id="sym-464923"></a>

## FPixelStreamingEditorModule::GetSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 30 · prototype

```
TSharedPtr<UE::PixelStreamingServers::IServer> FPixelStreamingEditorModule::GetSignallingServer()
```

[Разбор связанной реализации](symbols-0465.md#sym-464907)

<a id="sym-464924"></a>

## FPixelStreamingEditorModule::SetSignallingDomain

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 32 · prototype

```
void FPixelStreamingEditorModule::SetSignallingDomain(const FString & InSignallingDomain)
```

[Разбор связанной реализации](symbols-0465.md#sym-464908)

<a id="sym-464925"></a>

## FPixelStreamingEditorModule::GetSignallingDomain

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 33 · function

```
FString FPixelStreamingEditorModule::GetSignallingDomain()
```

AST · строки 33–33

```
33 Возвращает SignallingDomain
```

<a id="sym-464926"></a>

## FPixelStreamingEditorModule::SetStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 34 · prototype

```
void FPixelStreamingEditorModule::SetStreamerPort(int32 InStreamerPort)
```

[Разбор связанной реализации](symbols-0465.md#sym-464909)

<a id="sym-464927"></a>

## FPixelStreamingEditorModule::GetStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 35 · function

```
int32 FPixelStreamingEditorModule::GetStreamerPort()
```

AST · строки 35–35

```
35 Возвращает StreamerPort
```

<a id="sym-464928"></a>

## FPixelStreamingEditorModule::SetViewerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 36 · prototype

```
void FPixelStreamingEditorModule::SetViewerPort(int32 InViewerPort)
```

[Разбор связанной реализации](symbols-0465.md#sym-464910)

<a id="sym-464929"></a>

## FPixelStreamingEditorModule::GetViewerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 37 · function

```
int32 FPixelStreamingEditorModule::GetViewerPort()
```

AST · строки 37–37

```
37 Возвращает ViewerPort
```

<a id="sym-464930"></a>

## FPixelStreamingEditorModule::UseExternalSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 39 · prototype

```
bool FPixelStreamingEditorModule::UseExternalSignallingServer()
```

[Разбор связанной реализации](symbols-0465.md#sym-464911)

<a id="sym-464931"></a>

## FPixelStreamingEditorModule::UseExternalSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 40 · prototype

```
void FPixelStreamingEditorModule::UseExternalSignallingServer(bool bInUseExternalSignallingServer)
```

[Разбор связанной реализации](symbols-0465.md#sym-464912)

<a id="sym-464932"></a>

## FPixelStreamingEditorModule::GetEditorStreamerID

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 43 · function

```
FString FPixelStreamingEditorModule::GetEditorStreamerID() const
```

AST · строки 43–43

```
43 Возвращает EditorStreamerID
```

<a id="sym-464933"></a>

## FPixelStreamingEditorModule::InitEditorStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 46 · prototype

```
void FPixelStreamingEditorModule::InitEditorStreaming(IPixelStreamingModule & Module)
```

[Разбор связанной реализации](symbols-0465.md#sym-464895)

<a id="sym-464934"></a>

## FPixelStreamingEditorModule::ParseResolution

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 47 · prototype

```
bool FPixelStreamingEditorModule::ParseResolution(const TCHAR * InResolution,uint32 & OutX,uint32 & OutY)
```

[Разбор связанной реализации](symbols-0465.md#sym-464913)

<a id="sym-464935"></a>

## FPixelStreamingEditorModule::MaybeResizeEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 48 · prototype

```
void FPixelStreamingEditorModule::MaybeResizeEditor(TSharedPtr<SWindow> RootWindow)
```

[Разбор связанной реализации](symbols-0465.md#sym-464914)

<a id="sym-464936"></a>

## FPixelStreamingEditorModule::OnFrameSizeChanged

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 49 · prototype

```
void FPixelStreamingEditorModule::OnFrameSizeChanged(TWeakPtr<FIntRect> NewTargetRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-464937"></a>

## FPixelStreamingEditorModule::DisableCPUThrottlingSetting

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 50 · prototype

```
void FPixelStreamingEditorModule::DisableCPUThrottlingSetting()
```

[Разбор связанной реализации](symbols-0465.md#sym-464916)

<a id="sym-464938"></a>

## FPixelStreamingEditorModule::RestoreCPUThrottlingSetting

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorModule.h, строка 51 · prototype

```
void FPixelStreamingEditorModule::RestoreCPUThrottlingSetting()
```

[Разбор связанной реализации](symbols-0465.md#sym-464915)

<a id="sym-464939"></a>

## UE::EditorPixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorUtils.cpp, строка 10 · function

```
FString UE::EditorPixelStreaming::ToString(EStreamTypes StreamType)
```

AST · строки 10–21

```
12 Выбор ветви — switch (StreamType)
14   Ветка EStreamTypes::LevelEditorViewport
15     Возвращает TEXT("the Level Editor")
16   Ветка EStreamTypes::Editor
17     Возвращает TEXT("the Full Editor")
18   Ветка default
19     Возвращает TEXT("Unknown stream type!")
```

<a id="sym-464940"></a>

## UE::EditorPixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorUtils.cpp, строка 23 · function

```
const TCHAR * UE::EditorPixelStreaming::ToString(EWindowType Type)
```

AST с фрагментами · строки 23–50

```
25 Выбор ветви — switch (Type)
27   Ветка EWindowType::Normal
28     Возвращает TEXT("Normal")
30   Ветка EWindowType::Menu
31     Возвращает TEXT("Menu")
33   Ветка EWindowType::ToolTip
34     Возвращает TEXT("ToolTip")
36   Ветка EWindowType::Notification
37     Возвращает TEXT("Notification")
39   Ветка EWindowType::CursorDecorator
40     Возвращает TEXT("CursorDecorator")
42     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case EWindowType::GameWindow: return TEXT("GameWindow");
45     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS default: return TEXT("Unknown Window Type!");
```

<a id="sym-464941"></a>

## UE::EditorPixelStreaming::HashWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingEditorUtils.cpp, строка 52 · function

```
const FString UE::EditorPixelStreaming::HashWindow(SWindow & SlateWindow,const FTextureRHIRef & FrameBuffer)
```

AST · строки 52–55

```
54 Возвращает FString::Printf(TEXT("%s-%s-%dx%d"), ToString(SlateWindow.GetType()), *SlateWindow.GetTitle().ToString(), FrameBuffer->GetSizeXY().X, FrameBuffer->GetSizeXY().Y)
```

<a id="sym-464942"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Initialize

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingStyle.cpp, строка 16 · function

```
void UE::EditorPixelStreaming::FPixelStreamingStyle::Initialize()
```

AST · строки 16–23

```
18 Если (!StyleInstance.IsValid())
20   Записывает в StyleInstance значение Create()
21   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-464943"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Shutdown

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingStyle.cpp, строка 25 · function

```
void UE::EditorPixelStreaming::FPixelStreamingStyle::Shutdown()
```

AST · строки 25–30

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
28 Вызывает ensure(StyleInstance.IsUnique())
29 Вызывает StyleInstance.Reset()
```

<a id="sym-464944"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::GetStyleSetName

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingStyle.cpp, строка 32 · function

```
FName UE::EditorPixelStreaming::FPixelStreamingStyle::GetStyleSetName()
```

AST · строки 32–36

```
34 Объявляет — static FName StyleSetName(TEXT("PixelStreamingStyle"));
35 Возвращает StyleSetName
```

<a id="sym-464945"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingStyle.cpp, строка 42 · function

```
TSharedRef<FSlateStyleSet> UE::EditorPixelStreaming::FPixelStreamingStyle::Create()
```

AST · строки 42–48

```
44 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("PixelStreamingStyle"));
45 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("PixelStreaming")->GetBaseDir() / TEXT("Resources"))
46 Вызывает Style->Set("PixelStreaming.Icon", new IMAGE_BRUSH_SVG("PixelStreaming_16", Icon16x16))
47 Возвращает Style
```

<a id="sym-464946"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::ReloadTextures

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingStyle.cpp, строка 50 · function

```
void UE::EditorPixelStreaming::FPixelStreamingStyle::ReloadTextures()
```

AST · строки 50–56

```
52 Если (FSlateApplication::IsInitialized())
54   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-464947"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingStyle.cpp, строка 58 · function

```
FSlateStyleSet & UE::EditorPixelStreaming::FPixelStreamingStyle::Get()
```

Границы Ctags · строки 58–61

```
60 Возвращает *StyleInstance
```

<a id="sym-464948"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 45 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingToolbar,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-464949"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingToolbar)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-464950"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 50 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar()
```

AST · строки 50–199

```
52 Вызывает FPixelStreamingCommands::Register()
54 Записывает в PluginCommands значение MakeShared<FUICommandList>()
56 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().ExternalSignalling, FExecuteAction::CreateLambda([]() { IPixelStreamingEditorModule::Get().UseExternalSignallingServer(!IPixelStreamingEditorModule::Get().UseExternalSignallingServer()); IPixelStreamingEditorModule::Get().StopSignalling(); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer(); if (!SignallingServer.IsValid() || !SignallingServer->HasLaunched()) { return true; } return false; }), FIsActionChecked::CreateLambda([]() { return IPixelStreamingEditorModule::Get().UseExternalSignallingServer(); }))
74 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().StreamLevelEditor, FExecuteAction::CreateLambda([]() { IPixelStreamingEditorModule::Get().StartStreaming(EStreamTypes::LevelEditorViewport); }), FCanExecuteAction::CreateLambda([] { FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get()); if (TSharedPtr<IPixelStreamingStreamer> Streamer = IPixelStreamingModule::Get().FindStreamer(EditorModule.GetEditorStreamerID())) { return !Streamer->IsStreaming(); } return false; }))
88 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().StreamEditor, FExecuteAction::CreateLambda([]() { IPixelStreamingEditorModule::Get().StartStreaming(EStreamTypes::Editor); }), FCanExecuteAction::CreateLambda([] { FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get()); if (TSharedPtr<IPixelStreamingStreamer> Streamer = IPixelStreamingModule::Get().FindStreamer(EditorModule.GetEditorStreamerID())) { return !Streamer->IsStreaming(); } return false; }))
102 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().StartSignalling, FExecuteAction::CreateLambda([]() { IPixelStreamingEditorModule::Get().StartSignalling(); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer(); if (!SignallingServer.IsValid() || !SignallingServer->HasLaunched()) { return true; } return false; }))
116 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().StopSignalling, FExecuteAction::CreateLambda([]() { IPixelStreamingEditorModule::Get().StopSignalling(); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer(); if (SignallingServer.IsValid() && SignallingServer->HasLaunched()) { return true; } return false; }))
130 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().VP8, FExecuteAction::CreateLambda([]() { IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::VP8); }), FCanExecuteAction::CreateLambda([] { bool bCanChangeCodec = true; IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); }); return bCanChangeCodec; }), FIsActionChecked::CreateLambda([]() { return IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::VP8; }))
147 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().VP9, FExecuteAction::CreateLambda([]() { IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::VP9); }), FCanExecuteAction::CreateLambda([] { bool bCanChangeCodec = true; IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); }); return bCanChangeCodec; }), FIsActionChecked::CreateLambda([]() { return IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::VP9; }))
164 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().H264, FExecuteAction::CreateLambda([]() { IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::H264); }), FCanExecuteAction::CreateLambda([] { bool bCanChangeCodec = UE::PixelStreaming::IsEncoderSupported<FVideoEncoderConfigH264>(); IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); }); return bCanChangeCodec; }), FIsActionChecked::CreateLambda([]() { return IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::H264; }))
181 Вызывает PluginCommands->MapAction( FPixelStreamingCommands::Get().AV1, FExecuteAction::CreateLambda([]() { IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::AV1); }), FCanExecuteAction::CreateLambda([] { bool bCanChangeCodec = UE::PixelStreaming::IsEncoderSupported<FVideoEncoderConfigAV1>(); IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); }); return bCanChangeCodec; }), FIsActionChecked::CreateLambda([]() { return IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::AV1; }))
198 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPixelStreamingToolbar::RegisterMenus))
```

<a id="sym-464951"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0102

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 58 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0102()
```

Лямбда AST · строки 58–61

```
58 Захват лямбды — []
59 Вызывает IPixelStreamingEditorModule::Get().UseExternalSignallingServer(!IPixelStreamingEditorModule::Get().UseExternalSignallingServer())
60 Вызывает IPixelStreamingEditorModule::Get().StopSignalling()
```

<a id="sym-464952"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0202

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 62 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0202
```

Лямбда AST · строки 62–69

```
62 Захват лямбды — []
63 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer();
64 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
66   Возвращает true
68 Возвращает false
```

<a id="sym-464953"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0302

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 70 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0302()
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — []
71 Возвращает IPixelStreamingEditorModule::Get().UseExternalSignallingServer()
```

<a id="sym-464954"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0402

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 76 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0402()
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — []
77 Вызывает IPixelStreamingEditorModule::Get().StartStreaming(EStreamTypes::LevelEditorViewport)
```

<a id="sym-464955"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0502

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 79 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0502
```

Лямбда AST · строки 79–86

```
79 Захват лямбды — []
80 Объявляет — FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get());
81 Если (TSharedPtr<IPixelStreamingStreamer> Streamer = IPixelStreamingModule::Get().FindStreamer(EditorModule.GetEditorStreamerID()))
83   Возвращает !Streamer->IsStreaming()
85 Возвращает false
```

<a id="sym-464956"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0602

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 90 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0602()
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — []
91 Вызывает IPixelStreamingEditorModule::Get().StartStreaming(EStreamTypes::Editor)
```

<a id="sym-464957"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0702

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 93 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0702
```

Лямбда AST · строки 93–100

```
93 Захват лямбды — []
94 Объявляет — FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get());
95 Если (TSharedPtr<IPixelStreamingStreamer> Streamer = IPixelStreamingModule::Get().FindStreamer(EditorModule.GetEditorStreamerID()))
97   Возвращает !Streamer->IsStreaming()
99 Возвращает false
```

<a id="sym-464958"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0802

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 104 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0802()
```

Лямбда AST · строки 104–106

```
104 Захват лямбды — []
105 Вызывает IPixelStreamingEditorModule::Get().StartSignalling()
```

<a id="sym-464959"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0902

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 107 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0902
```

Лямбда AST · строки 107–114

```
107 Захват лямбды — []
108 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer();
109 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
111   Возвращает true
113 Возвращает false
```

<a id="sym-464960"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0a02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 118 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0a02()
```

Лямбда AST · строки 118–120

```
118 Захват лямбды — []
119 Вызывает IPixelStreamingEditorModule::Get().StopSignalling()
```

<a id="sym-464961"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0b02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 121 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0b02
```

Лямбда AST · строки 121–128

```
121 Захват лямбды — []
122 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer();
123 Если (SignallingServer.IsValid() && SignallingServer->HasLaunched())
125   Возвращает true
127 Возвращает false
```

<a id="sym-464962"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0c02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 132 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0c02()
```

Лямбда AST · строки 132–134

```
132 Захват лямбды — []
133 Вызывает IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::VP8)
```

<a id="sym-464963"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0d02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 135 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0d02
```

Лямбда AST · строки 135–142

```
135 Захват лямбды — []
136 Объявляет — bool bCanChangeCodec = true;
137 Вызывает IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); })
141 Возвращает bCanChangeCodec
```

<a id="sym-464964"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0d02::__anonf402a17c0e02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 137 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0d02::__anonf402a17c0e02(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 137–139

```
137 Захват лямбды — [&bCanChangeCodec]
138 Обновляет bCanChangeCodec операцией &= с !Streamer->IsStreaming()
```

<a id="sym-464965"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0f02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 143 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c0f02()
```

Лямбда AST · строки 143–145

```
143 Захват лямбды — []
144 Возвращает IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::VP8
```

<a id="sym-464966"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1002

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 149 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1002()
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — []
150 Вызывает IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::VP9)
```

<a id="sym-464967"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1102

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 152 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1102
```

Лямбда AST · строки 152–159

```
152 Захват лямбды — []
153 Объявляет — bool bCanChangeCodec = true;
154 Вызывает IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); })
158 Возвращает bCanChangeCodec
```

<a id="sym-464968"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1102::__anonf402a17c1202

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 154 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1102::__anonf402a17c1202(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 154–156

```
154 Захват лямбды — [&bCanChangeCodec]
155 Обновляет bCanChangeCodec операцией &= с !Streamer->IsStreaming()
```

<a id="sym-464969"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1302

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 160 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1302()
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — []
161 Возвращает IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::VP9
```

<a id="sym-464970"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1402

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 166 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1402()
```

Лямбда AST · строки 166–168

```
166 Захват лямбды — []
167 Вызывает IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::H264)
```

<a id="sym-464971"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1502

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 169 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1502
```

Лямбда AST · строки 169–176

```
169 Захват лямбды — []
170 Объявляет — bool bCanChangeCodec = UE::PixelStreaming::IsEncoderSupported<FVideoEncoderConfigH264>();
171 Вызывает IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); })
175 Возвращает bCanChangeCodec
```

<a id="sym-464972"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1502::__anonf402a17c1602

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 171 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1502::__anonf402a17c1602(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 171–173

```
171 Захват лямбды — [&bCanChangeCodec]
172 Обновляет bCanChangeCodec операцией &= с !Streamer->IsStreaming()
```

<a id="sym-464973"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1702

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 177 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1702()
```

Лямбда AST · строки 177–179

```
177 Захват лямбды — []
178 Возвращает IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::H264
```

<a id="sym-464974"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1802

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 183 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1802()
```

Лямбда AST · строки 183–185

```
183 Захват лямбды — []
184 Вызывает IPixelStreamingModule::Get().SetCodec(EPixelStreamingCodec::AV1)
```

<a id="sym-464975"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1902

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 186 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1902
```

Лямбда AST · строки 186–193

```
186 Захват лямбды — []
187 Объявляет — bool bCanChangeCodec = UE::PixelStreaming::IsEncoderSupported<FVideoEncoderConfigAV1>();
188 Вызывает IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeCodec](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeCodec &= !Streamer->IsStreaming(); })
192 Возвращает bCanChangeCodec
```

<a id="sym-464976"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1902::__anonf402a17c1a02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 188 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1902::__anonf402a17c1a02(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 188–190

```
188 Захват лямбды — [&bCanChangeCodec]
189 Обновляет bCanChangeCodec операцией &= с !Streamer->IsStreaming()
```

<a id="sym-464977"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1b02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 194 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar::__anonf402a17c1b02()
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — []
195 Возвращает IPixelStreamingModule::Get().GetCodec() == EPixelStreamingCodec::AV1
```

<a id="sym-464978"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::~FPixelStreamingToolbar

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 201 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::~FPixelStreamingToolbar()
```

Передаёт управление FPixelStreamingCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает FPixelStreamingCommands::Unregister()
```

<a id="sym-464979"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterMenus

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 206 · function

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterMenus()
```

AST · строки 206–270

```
208 Если (!GetDefault<UPixelStreamingSettings>()->EnablePixelStreamingToolbar)
210   Завершает вызов без значения
213 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
215 Объявляет — UToolMenu* CustomToolBar = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
217 Объявляет — FToolMenuSection& Section = CustomToolBar->AddSection("PixelStreaming");
218 Вызывает Section.AddSeparator("PixelStreamingSeperator")
221 Объявляет — FToolMenuEntry SettingsEntry = FToolMenuEntry::InitComboButton( "PixelStreamingMenus", FUIAction(), FOnGetContent::CreateLambda( [&]() { FMenuBuilder MenuBuilder(true, PluginCommands); // Use external signalling server option MenuBuilder.BeginSection("Signalling Server Location", LOCTEXT("PixelStreamingSSLocation", "Signalling Server Location")); MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().ExternalSignalling); MenuBuilder.EndSection(); if (!IPixelStreamingEditorModule::Get().UseExternalSignallingServer()) { // Embedded Signalling Server Config (streamer port & http port) RegisterEmbeddedSignallingServerConfig(MenuBuilder); // Signalling Server Viewer URLs TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer(); if (SignallingServer.IsValid() && SignallingServer->HasLaunched()) { RegisterSignallingServerURLs(MenuBuilder); } } else { // Remote Signalling Server Config (URL) RegisterRemoteSignallingServerConfig(MenuBuilder); } // Pixel Streaming streamer controls RegisterStreamerControls(MenuBuilder); // Codec Config RegisterCodecConfig(MenuBuilder); return MenuBuilder.MakeWidget(); }), LOCTEXT("PixelStreamingMenu", "Pixel Streaming"), LOCTEXT("PixelStreamingMenuTooltip", "Configure Pixel Streaming"), FSlateIcon(FPixelStreamingStyle::GetStyleSetName(), "PixelStreaming.Icon"), false, "PixelStreamingMenu");
264 Записывает в SettingsEntry.StyleNameOverride значение "CalloutToolbar"
265 Вызывает SettingsEntry.SetCommandList(PluginCommands)
266 Вызывает Section.AddEntry(SettingsEntry)
```

<a id="sym-464980"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterMenus::__anonf402a17c1c02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 225 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterMenus::__anonf402a17c1c02()
```

Лямбда AST · строки 225–258

```
225 Захват лямбды — [&]
226 Объявляет — FMenuBuilder MenuBuilder(true, PluginCommands);
229 Вызывает MenuBuilder.BeginSection("Signalling Server Location", LOCTEXT("PixelStreamingSSLocation", "Signalling Server Location"))
230 Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().ExternalSignalling)
231 Вызывает MenuBuilder.EndSection()
233 Если (!IPixelStreamingEditorModule::Get().UseExternalSignallingServer())
236   Вызывает RegisterEmbeddedSignallingServerConfig(MenuBuilder)
239   Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer();
240   Если (SignallingServer.IsValid() && SignallingServer->HasLaunched())
242     Вызывает RegisterSignallingServerURLs(MenuBuilder)
245 Иначе
248   Вызывает RegisterRemoteSignallingServerConfig(MenuBuilder)
252 Вызывает RegisterStreamerControls(MenuBuilder)
255 Вызывает RegisterCodecConfig(MenuBuilder)
257 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-464981"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 272 · function

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

AST · строки 272–331

```
274 Вызывает MenuBuilder.BeginSection("Signalling Server Options", LOCTEXT("PixelStreamingEmbeddedSSOptions", "Embedded Signalling Server Options"))
276 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer();
277 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
279   Объявляет — TSharedRef<SWidget> StreamerPortInputBlock = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [SNew(STextBlock) .Text(FText::FromString(TEXT("Streamer Port: "))) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f)))] + SHorizontalBox::Slot() .AutoWidth() [SNew(SNumericEntryBox<int32>) .MinValue(1) .Value_Lambda([]() { return IPixelStreamingEditorModule::Get().GetStreamerPort(); }) .OnValueChanged_Lambda([](int32 InStreamerPort) { IPixelStreamingEditorModule::Get().SetStreamerPort(InStreamerPort); }) .OnValueCommitted_Lambda([](int32 InStreamerPort, ETextCommit::Type InCommitType) { IPixelStreamingEditorModule::Get().SetStreamerPort(InStreamerPort); })];
300   Вызывает MenuBuilder.AddWidget(StreamerPortInputBlock, FText(), true)
301   Объявляет — TSharedRef<SWidget> ViewerPortInputBlock = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [SNew(STextBlock) .Text(FText::FromString(TEXT("Viewer Port: "))) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f)))] + SHorizontalBox::Slot() .AutoWidth() [SNew(SNumericEntryBox<int32>) .MinValue(1) .Value_Lambda([]() { return IPixelStreamingEditorModule::Get().GetViewerPort(); }) .OnValueChanged_Lambda([](int32 InViewerPort) { IPixelStreamingEditorModule::Get().SetViewerPort(InViewerPort); }) .OnValueCommitted_Lambda([](int32 InViewerPort, ETextCommit::Type InCommitType) { IPixelStreamingEditorModule::Get().SetViewerPort(InViewerPort); })];
322   Вызывает MenuBuilder.AddWidget(ViewerPortInputBlock, FText(), true)
323   Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().StartSignalling)
325 Иначе
327   Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().StopSignalling)
330 Вызывает MenuBuilder.EndSection()
```

<a id="sym-464982"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c1d02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 291 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c1d02()
```

Лямбда AST · строки 291–293

```
291 Захват лямбды — []
292 Возвращает IPixelStreamingEditorModule::Get().GetStreamerPort()
```

<a id="sym-464983"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c1e02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 294 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c1e02(int32 InStreamerPort)
```

Лямбда AST · строки 294–296

```
294 Захват лямбды — []
295 Вызывает IPixelStreamingEditorModule::Get().SetStreamerPort(InStreamerPort)
```

<a id="sym-464984"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c1f02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 297 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c1f02(int32 InStreamerPort, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 297–299

```
297 Захват лямбды — []
298 Вызывает IPixelStreamingEditorModule::Get().SetStreamerPort(InStreamerPort)
```

<a id="sym-464985"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c2002

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 313 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c2002()
```

Лямбда AST · строки 313–315

```
313 Захват лямбды — []
314 Возвращает IPixelStreamingEditorModule::Get().GetViewerPort()
```

<a id="sym-464986"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c2102

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 316 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c2102(int32 InViewerPort)
```

Лямбда AST · строки 316–318

```
316 Захват лямбды — []
317 Вызывает IPixelStreamingEditorModule::Get().SetViewerPort(InViewerPort)
```

<a id="sym-464987"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c2202

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 319 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig::__anonf402a17c2202(int32 InViewerPort, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 319–321

```
319 Захват лямбды — []
320 Вызывает IPixelStreamingEditorModule::Get().SetViewerPort(InViewerPort)
```

<a id="sym-464988"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 333 · function

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

AST · строки 333–374

```
335 Объявляет — TSharedPtr<UE::PixelStreamingServers::IServer> SignallingServer = IPixelStreamingEditorModule::Get().GetSignallingServer();
336 Вызывает MenuBuilder.BeginSection("Remote Signalling Server Options", LOCTEXT("PixelStreamingRemoteSSOptions", "Remote Signalling Server Options"))
338 Объявляет — TSharedRef<SWidget> URLInputBlock = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [SNew(STextBlock) .Text(FText::FromString(TEXT("Remote Signalling Server URL"))) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f)))] + SHorizontalBox::Slot() .AutoWidth() [SNew(SEditableTextBox) .Text_Lambda([]() { FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get()); TSharedPtr<IPixelStreamingStreamer> Streamer = IPixelStreamingModule::Get().FindStreamer(EditorModule.GetEditorStreamerID()); return FText::FromString(Streamer->GetSignallingServerURL()); }) .OnTextChanged_Lambda([](const FText& InText) { IPixelStreamingModule::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->SetSignallingServerURL(InText.ToString()); }); }) .OnTextCommitted_Lambda([](const FText& InText, ETextCommit::Type InTextCommit) { IPixelStreamingModule::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->SetSignallingServerURL(InText.ToString()); }); }) .IsEnabled_Lambda([]() { bool bCanChangeURL = true; IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeURL](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeURL &= !Streamer->IsStreaming(); }); return bCanChangeURL; })];
371 Вызывает MenuBuilder.AddWidget(URLInputBlock, FText(), true)
373 Вызывает MenuBuilder.EndSection()
```

<a id="sym-464989"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2302

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 349 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2302()
```

Лямбда AST · строки 349–353

```
349 Захват лямбды — []
350 Объявляет — FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get());
351 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = IPixelStreamingModule::Get().FindStreamer(EditorModule.GetEditorStreamerID());
352 Возвращает FText::FromString(Streamer->GetSignallingServerURL())
```

<a id="sym-464990"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2402

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 354 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2402(const FText& InText)
```

Лямбда AST · строки 354–358

```
354 Захват лямбды — []
355 Вызывает IPixelStreamingModule::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->SetSignallingServerURL(InText.ToString()); })
```

<a id="sym-464991"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2402::__anonf402a17c2502

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 355 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2402::__anonf402a17c2502(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 355–357

```
355 Захват лямбды — [InText]
356 Вызывает Streamer->SetSignallingServerURL(InText.ToString())
```

<a id="sym-464992"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2602

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 359 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2602(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 359–363

```
359 Захват лямбды — []
360 Вызывает IPixelStreamingModule::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreamingStreamer> Streamer) { Streamer->SetSignallingServerURL(InText.ToString()); })
```

<a id="sym-464993"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2602::__anonf402a17c2702

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 360 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2602::__anonf402a17c2702(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 360–362

```
360 Захват лямбды — [InText]
361 Вызывает Streamer->SetSignallingServerURL(InText.ToString())
```

<a id="sym-464994"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2802

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 364 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2802()
```

Лямбда AST · строки 364–370

```
364 Захват лямбды — []
365 Объявляет — bool bCanChangeURL = true;
366 Вызывает IPixelStreamingModule::Get().ForEachStreamer([&bCanChangeURL](TSharedPtr<IPixelStreamingStreamer> Streamer) { bCanChangeURL &= !Streamer->IsStreaming(); })
369 Возвращает bCanChangeURL
```

<a id="sym-464995"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2802::__anonf402a17c2902

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 366 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig::__anonf402a17c2802::__anonf402a17c2902(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 366–368

```
366 Захват лямбды — [&bCanChangeURL]
367 Обновляет bCanChangeURL операцией &= с !Streamer->IsStreaming()
```

<a id="sym-464996"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterSignallingServerURLs

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 376 · function

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterSignallingServerURLs(FMenuBuilder & MenuBuilder)
```

AST · строки 376–410

```
378 Вызывает MenuBuilder.BeginSection("Signalling Server URLs", LOCTEXT("PixelStreamingSignallingURLs", "Signalling Server URLs"))
380 Вызывает MenuBuilder.AddWidget(SNew(SBox) .Padding(FMargin(16.0f, 3.0f)) [SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("SignallingTip", "The Signalling Server is running and may be accessed via the following URLs (network settings permitting):")) .WrapTextAt(400)], FText())
388 Вызывает MenuBuilder.AddWidget(SNew(SBox) .Padding(FMargin(32.0f, 3.0f)) [SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(FText::FromString(FString::Printf(TEXT("127.0.0.1:%d"), IPixelStreamingEditorModule::Get().GetViewerPort())))], FText())
395 Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
396 Если (ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(AdapterAddresses))
398   Перебор — for (TSharedPtr<FInternetAddr> AdapterAddress : AdapterAddresses)
400     Вызывает MenuBuilder.AddWidget(SNew(SBox) .Padding(FMargin(32.0f, 3.0f)) [SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(FText::FromString(FString::Printf(TEXT("%s:%d"), *AdapterAddress->ToString(false), IPixelStreamingEditorModule::Get().GetViewerPort())))], FText())
409 Вызывает MenuBuilder.EndSection()
```

<a id="sym-464997"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 412 · function

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls(FMenuBuilder & MenuBuilder)
```

AST · строки 412–465

```
414 Вызывает IPixelStreamingModule::Get().ForEachStreamer([&](TSharedPtr<IPixelStreamingStreamer> Streamer) { FString StreamerId = Streamer->GetId(); MenuBuilder.BeginSection(FName(*StreamerId), FText::FromString(FString::Printf(TEXT("Streamer - %s"), *StreamerId))); { if (Streamer->IsStreaming()) { FString VideoInput = TEXT("nothing (no video input)"); if (TSharedPtr<FPixelStreamingVideoInput> Video = Streamer->GetVideoInput().Pin()) { VideoInput = Video->ToString(); } MenuBuilder.AddWidget(SNew(SBox) .Padding(FMargin(16.0f, 3.0f)) [SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(FText::FromString(FString::Printf(TEXT("Streaming %s"), *VideoInput))) .WrapTextAt(400)], FText()); MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming_StopStreaming", "Stop Streaming"), LOCTEXT("PixelStreaming_StopStreamingToolTip", "Stop this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StopStreaming(); })); } else { FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get()); if (Streamer->GetId() == EditorModule.GetEditorStreamerID()) { MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().StreamLevelEditor); MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().StreamEditor); } else { MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming_StartStreaming", "Start Streaming"), LOCTEXT("PixelStreaming_StartStreamingToolTip", "Start this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StartStreaming(); })); } } } MenuBuilder.EndSection(); })
```

<a id="sym-464998"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls::__anonf402a17c2a02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 414 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls::__anonf402a17c2a02(TSharedPtr<IPixelStreamingStreamer> Streamer)
```

Лямбда AST · строки 414–464

```
414 Захват лямбды — [&]
415 Объявляет — FString StreamerId = Streamer->GetId();
416 Вызывает MenuBuilder.BeginSection(FName(*StreamerId), FText::FromString(FString::Printf(TEXT("Streamer - %s"), *StreamerId)))
419 Если (Streamer->IsStreaming())
421   Объявляет — FString VideoInput = TEXT("nothing (no video input)");
422   Если (TSharedPtr<FPixelStreamingVideoInput> Video = Streamer->GetVideoInput().Pin())
424     Записывает в VideoInput значение Video->ToString()
427   Вызывает MenuBuilder.AddWidget(SNew(SBox) .Padding(FMargin(16.0f, 3.0f)) [SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(FText::FromString(FString::Printf(TEXT("Streaming %s"), *VideoInput))) .WrapTextAt(400)], FText())
435   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming_StopStreaming", "Stop Streaming"), LOCTEXT("PixelStreaming_StopStreamingToolTip", "Stop this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StopStreaming(); }))
443 Иначе
445   Объявляет — FPixelStreamingEditorModule& EditorModule = static_cast<FPixelStreamingEditorModule&>(IPixelStreamingEditorModule::Get());
446   Если (Streamer->GetId() == EditorModule.GetEditorStreamerID())
448     Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().StreamLevelEditor)
449     Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().StreamEditor)
451   Иначе
453     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming_StartStreaming", "Start Streaming"), LOCTEXT("PixelStreaming_StartStreamingToolTip", "Start this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StartStreaming(); }))
463 Вызывает MenuBuilder.EndSection()
```

<a id="sym-464999"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls::__anonf402a17c2a02::__anonf402a17c2b02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 439 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls::__anonf402a17c2a02::__anonf402a17c2b02()
```

Лямбда AST · строки 439–441

```
439 Захват лямбды — [Streamer]
440 Вызывает Streamer->StopStreaming()
```

<a id="sym-465000"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls::__anonf402a17c2a02::__anonf402a17c2c02

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 457 · function

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls::__anonf402a17c2a02::__anonf402a17c2c02()
```

Лямбда AST · строки 457–459

```
457 Захват лямбды — [Streamer]
458 Вызывает Streamer->StartStreaming()
```

