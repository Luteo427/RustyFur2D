# Записи 907001–908000

[По модулям](README.md) · [Предыдущий том](symbols-0907.md) · [Следующий том](symbols-0909.md)

<a id="sym-907001"></a>

## FStormSyncTransportServerModule::ConditionalStartHeartBeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 34 · prototype

```
void FStormSyncTransportServerModule::ConditionalStartHeartBeatEmitter()
```

[Разбор связанной реализации](symbols-0907.md#sym-906978)

Комментарий исходника

```
Starts the heart beat emitter if it was not started already.
```

<a id="sym-907002"></a>

## FStormSyncTransportServerModule::ConditionalStartDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 37 · prototype

```
void FStormSyncTransportServerModule::ConditionalStartDiscoveryManager()
```

[Разбор связанной реализации](symbols-0907.md#sym-906979)

Комментарий исходника

```
Starts the discovery manager if it was not started already.
```

<a id="sym-907003"></a>

## FStormSyncTransportServerModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 40 · prototype

```
void FStormSyncTransportServerModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0907.md#sym-906980)

Комментарий исходника

```
Called from StartupModule and sets up console commands for the plugin via IConsoleManager
```

<a id="sym-907004"></a>

## FStormSyncTransportServerModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 43 · prototype

```
void FStormSyncTransportServerModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0907.md#sym-906983)

Комментарий исходника

```
Called from ShutdownModule and clears out previously registered console commands
```

<a id="sym-907005"></a>

## FStormSyncTransportServerModule::OnPostEngineInit

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 46 · prototype

```
void FStormSyncTransportServerModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0907.md#sym-906984)

Комментарий исходника

```
Event handler to kick in operations once engine is fully initialized (to publish a connect message)
```

<a id="sym-907006"></a>

## FStormSyncTransportServerModule::PublishConnectMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 49 · prototype

```
void FStormSyncTransportServerModule::PublishConnectMessage() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906985)

Комментарий исходника

```
Notify network this client is ready by sending a connect message and starting heartbeats
```

<a id="sym-907007"></a>

## FStormSyncTransportServerModule::PublishPingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 52 · prototype

```
void FStormSyncTransportServerModule::PublishPingMessage() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906986)

Комментарий исходника

```
Publishes the ping message for the server endpoint.
```

<a id="sym-907008"></a>

## FStormSyncTransportServerModule::ExecuteStartServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 55 · prototype

```
void FStormSyncTransportServerModule::ExecuteStartServer(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906987)

Комментарий исходника

```
Command handler for "StormSync.Server.Start"
```

<a id="sym-907009"></a>

## FStormSyncTransportServerModule::ExecuteStopServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 58 · prototype

```
void FStormSyncTransportServerModule::ExecuteStopServer(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906988)

Комментарий исходника

```
Command handler for "StormSync.Server.Stop"
```

<a id="sym-907010"></a>

## FStormSyncTransportServerModule::ExecuteServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 61 · prototype

```
void FStormSyncTransportServerModule::ExecuteServerStatus(const TArray<FString> & InArgs) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906989)

Комментарий исходника

```
Command handler for "StormSync.Server.Status"
```

<a id="sym-907011"></a>

## FMockDiscoveryManager::FMockDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 19 · function

```
FMockDiscoveryManager::FMockDiscoveryManager()
```

AST · строки 19–24

```
21 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(TEXT("StormSyncMessageHeartbeatManager (MockDiscoveryManager)")) .ReceivingOnThread(ENamedThreads::GameThread) .Handling<FStormSyncTransportHeartbeatMessage>(this, &FMockDiscoveryManager::HandleHeartbeatMessage)
```

<a id="sym-907012"></a>

## FMockDiscoveryManager::~FMockDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 26 · function

```
FMockDiscoveryManager::~FMockDiscoveryManager()
```

AST · строки 26–34

```
29 Если (MessageEndpoint)
31   Вызывает MessageEndpoint->Disable()
32   Вызывает MessageEndpoint.Reset()
```

<a id="sym-907013"></a>

## FMockDiscoveryManager::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 36 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FMockDiscoveryManager::GetMessageEndpoint() const
```

AST · строки 36–39

```
38 Возвращает MessageEndpoint
```

<a id="sym-907014"></a>

## FMockDiscoveryManager::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 41 · prototype

```
FMockDiscoveryManager::DECLARE_DELEGATE_TwoParams(FOnHeartbeatMessage,const FStormSyncTransportHeartbeatMessage &,const FMessageAddress &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHeartbeatMessage,const FStormSyncTransportHeartbeatMessage &,const FMessageAddress &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-907015"></a>

## FMockDiscoveryManager::HandleHeartbeatMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 48 · function

```
void FMockDiscoveryManager::HandleHeartbeatMessage(const FStormSyncTransportHeartbeatMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 48–54

```
50 Если (OnHeartbeatMessage.IsBound())
52   Вызывает OnHeartbeatMessage.Execute(InMessage, MessageContext->GetSender())
```

<a id="sym-907016"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 89 · function

```
END_DEFINE_SPEC(FStormSyncServiceDiscoverySpec)
```

Границы Ctags · строки 89–280

```
93 Записывает в ErrorTolerance значение GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatPeriod() + 1.f
95 Вызывает Describe(TEXT("StormSyncHeartbeatEmitter"), [this]() { BeforeEach([this]() { MockDiscoveryManager = MakeUnique<FMockDiscoveryManager>(); HeartbeatEmitter = MakeUnique<FStormSyncHeartbeatEmitter>(); StartTime = FApp::GetCurrentTime(); }); // Wait for 2 heartbeats before exiting this test LatentIt(TEXT("should emit heartbeats at a regular interval"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MockEndpoint = MockDiscoveryManager->GetMessageEndpoint(); AddInfo(FString::Printf(TEXT("Test starting Heartbeat for %s"), *MockEndpoint->GetAddress().ToString())); HeartbeatEmitter->StartHeartbeat(MockEndpoint->GetAddress(), MockEndpoint); AddInfo(FString::Printf(TEXT("Test started Heartbeat for %s"), *MockEndpoint->GetAddress().ToString())); float HeartbeatPeriod = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatPeriod(); MockDiscoveryManager->OnHeartbeatMessage.BindLambda([MockEndpoint, HeartbeatPeriod, Done, this](const FStormSyncTransportHeartbeatMessage& InMessage, const FMessageAddress& InAddress) { ++HeartbeatCounts; const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; AddInfo(FString::Printf(TEXT("Got Lambda Heartbeat from %s (Time: %f)"), *InAddress.ToString(), ElapsedTime)); AddInfo(FString::Printf(TEXT("Total Heartbeats %d"), HeartbeatCounts)); if (HeartbeatCounts == MaxHeartbeats) { HeartbeatEmitter->StopHeartbeat(MockEndpoint->GetAddress(), MockEndpoint); const float MinValue = (MaxHeartbeats - 1) * HeartbeatPeriod; const float MaxValue = (MaxHeartbeats + 1) * HeartbeatPeriod; // With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s const bool bIsWithin = FMath::IsWithin(ElapsedTime, MinValue, MaxValue); AddInfo(FString::Printf(TEXT("Test %f is within %f and %f"), ElapsedTime, MinValue, MaxValue)); TestTrue(TEXT("With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s"), bIsWithin); Done.Execute(); } }); }); AfterEach([this]() { HeartbeatCounts = 0; MockDiscoveryManager->OnHeartbeatMessage.Unbind(); MockDiscoveryManager.Reset(); HeartbeatEmitter->Exit(); HeartbeatEmitter.Reset(); }); })
159 Вызывает Describe(TEXT("StormSyncDiscoveryManager"), [this]() { // I wish there was a simple "Before" hook, we just want to publish the connect message once for all these tests in this suite BeforeEach([this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); DiscoveryManager = MakeUnique<FStormSyncDiscoveryManager>( Settings->GetMessageBusHeartbeatTimeout(), TestInactiveTimeout, Settings->GetDiscoveryManagerTickInterval(), Settings->IsDiscoveryPeriodicPublishEnabled() ); MockMessageEndpoint = FMessageEndpoint::Builder(TEXT("MockMessageEndpoint (StormSyncDiscoveryManager Test Suite)")); StartTime = FApp::GetCurrentTime(); FStormSyncTransportConnectMessage* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportConnectMessage>(); MockMessageEndpoint->Send(Message, DiscoveryManager->GetMessageEndpoint()->GetAddress()); AddInfo(FString::Printf(TEXT("Publish before each"))); }); LatentIt(TEXT("Should detect new connection, state change and disconnection"), [this](const FDoneDelegate& Done) { { FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress(); AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString())); const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryConnection.AddLambda([this, Done, MockMessageAddress](const FString InAddress, const FStormSyncConnectedDevice& ConnectedDevice) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } bConnectionDetected = true; AddInfo(FString::Printf(TEXT("Incoming connection from %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); TestEqual(TEXT("Should detect incoming connections"), InAddress, MockMessageAddress.ToString()); }); DelegateHandles.Add(Handle); } { FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress(); AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString())); const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.AddLambda([this, Done, MockMessageAddress](const FString InAddress, const EStormSyncConnectedDeviceState InState) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } bConnectionStateChangeDetected = true; AddInfo(FString::Printf(TEXT("Detected state change for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); TestEqual(TEXT("Should detect unresponsive state"), InState, EStormSyncConnectedDeviceState::State_Unresponsive); const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; // With a default timeout value of 2s in settings, elapsed time should be around this value const double HeartbeatTimeout = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatTimeout(); const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, HeartbeatTimeout, ErrorTolerance); AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, HeartbeatTimeout)); TestTrue(TEXT("With a default heartbeat tiemout of 2s in settings, elapsed time should be around this value"), bIsNearlyEqual); }); DelegateHandles.Add(Handle); } { FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress(); AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString())); const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.AddLambda([this, Done, MockMessageAddress](const FString InAddress) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } AddInfo(FString::Printf(TEXT("Detected disconnection for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, TestInactiveTimeout, ErrorTolerance); AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, TestInactiveTimeout)); TestTrue(TEXT("With a default inactive tiemout of 15s in settings, elapsed time should be around this value"), bIsNearlyEqual); TestTrue(TEXT("Connection was detected"), bConnectionDetected); TestTrue(TEXT("State change was detected"), bConnectionStateChangeDetected); Done.Execute(); }); DelegateHandles.Add(Handle); } }); AfterEach([this]() { for (const FDelegateHandle& DelegateHandle : DelegateHandles) { FStormSyncCoreDelegates::OnServiceDiscoveryConnection.Remove(DelegateHandle); FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.Remove(DelegateHandle); FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.Remove(DelegateHandle); } DelegateHandles.Empty(); DiscoveryManager.Reset(); MockMessageEndpoint->Disable(); MockMessageEndpoint.Reset(); }); })
```

<a id="sym-907017"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 96 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0102()
```

Лямбда AST · строки 96–151

```
95 Захват лямбды — [this]
97 Вызывает BeforeEach([this]() { MockDiscoveryManager = MakeUnique<FMockDiscoveryManager>(); HeartbeatEmitter = MakeUnique<FStormSyncHeartbeatEmitter>(); StartTime = FApp::GetCurrentTime(); })
106 Вызывает LatentIt(TEXT("should emit heartbeats at a regular interval"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MockEndpoint = MockDiscoveryManager->GetMessageEndpoint(); AddInfo(FString::Printf(TEXT("Test starting Heartbeat for %s"), *MockEndpoint->GetAddress().ToString())); HeartbeatEmitter->StartHeartbeat(MockEndpoint->GetAddress(), MockEndpoint); AddInfo(FString::Printf(TEXT("Test started Heartbeat for %s"), *MockEndpoint->GetAddress().ToString())); float HeartbeatPeriod = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatPeriod(); MockDiscoveryManager->OnHeartbeatMessage.BindLambda([MockEndpoint, HeartbeatPeriod, Done, this](const FStormSyncTransportHeartbeatMessage& InMessage, const FMessageAddress& InAddress) { ++HeartbeatCounts; const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; AddInfo(FString::Printf(TEXT("Got Lambda Heartbeat from %s (Time: %f)"), *InAddress.ToString(), ElapsedTime)); AddInfo(FString::Printf(TEXT("Total Heartbeats %d"), HeartbeatCounts)); if (HeartbeatCounts == MaxHeartbeats) { HeartbeatEmitter->StopHeartbeat(MockEndpoint->GetAddress(), MockEndpoint); const float MinValue = (MaxHeartbeats - 1) * HeartbeatPeriod; const float MaxValue = (MaxHeartbeats + 1) * HeartbeatPeriod; // With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s const bool bIsWithin = FMath::IsWithin(ElapsedTime, MinValue, MaxValue); AddInfo(FString::Printf(TEXT("Test %f is within %f and %f"), ElapsedTime, MinValue, MaxValue)); TestTrue(TEXT("With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s"), bIsWithin); Done.Execute(); } }); })
143 Вызывает AfterEach([this]() { HeartbeatCounts = 0; MockDiscoveryManager->OnHeartbeatMessage.Unbind(); MockDiscoveryManager.Reset(); HeartbeatEmitter->Exit(); HeartbeatEmitter.Reset(); })
```

<a id="sym-907018"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 98 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0202()
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this]
99 Записывает в MockDiscoveryManager значение MakeUnique<FMockDiscoveryManager>()
100 Записывает в HeartbeatEmitter значение MakeUnique<FStormSyncHeartbeatEmitter>()
102 Записывает в StartTime значение FApp::GetCurrentTime()
```

<a id="sym-907019"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 107 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0302(const FDoneDelegate& Done)
```

Лямбда AST · строки 107–141

```
106 Захват лямбды — [this]
108 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MockEndpoint = MockDiscoveryManager->GetMessageEndpoint();
110 Вызывает AddInfo(FString::Printf(TEXT("Test starting Heartbeat for %s"), *MockEndpoint->GetAddress().ToString()))
111 Вызывает HeartbeatEmitter->StartHeartbeat(MockEndpoint->GetAddress(), MockEndpoint)
112 Вызывает AddInfo(FString::Printf(TEXT("Test started Heartbeat for %s"), *MockEndpoint->GetAddress().ToString()))
114 Объявляет — float HeartbeatPeriod = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatPeriod();
116 Вызывает MockDiscoveryManager->OnHeartbeatMessage.BindLambda([MockEndpoint, HeartbeatPeriod, Done, this](const FStormSyncTransportHeartbeatMessage& InMessage, const FMessageAddress& InAddress) { ++HeartbeatCounts; const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; AddInfo(FString::Printf(TEXT("Got Lambda Heartbeat from %s (Time: %f)"), *InAddress.ToString(), ElapsedTime)); AddInfo(FString::Printf(TEXT("Total Heartbeats %d"), HeartbeatCounts)); if (HeartbeatCounts == MaxHeartbeats) { HeartbeatEmitter->StopHeartbeat(MockEndpoint->GetAddress(), MockEndpoint); const float MinValue = (MaxHeartbeats - 1) * HeartbeatPeriod; const float MaxValue = (MaxHeartbeats + 1) * HeartbeatPeriod; // With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s const bool bIsWithin = FMath::IsWithin(ElapsedTime, MinValue, MaxValue); AddInfo(FString::Printf(TEXT("Test %f is within %f and %f"), ElapsedTime, MinValue, MaxValue)); TestTrue(TEXT("With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s"), bIsWithin); Done.Execute(); } })
```

<a id="sym-907020"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0302::__anonebfbc2ca0402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 117 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0302::__anonebfbc2ca0402(const FStormSyncTransportHeartbeatMessage& InMessage, const FMessageAddress& InAddress)
```

Лямбда AST · строки 117–140

```
116 Захват лямбды — [MockEndpoint, HeartbeatPeriod, Done, this]
118 Операция — ++HeartbeatCounts
120 Объявляет — const double CurrentTime = FApp::GetCurrentTime();
121 Объявляет — const double ElapsedTime = CurrentTime - StartTime;
123 Вызывает AddInfo(FString::Printf(TEXT("Got Lambda Heartbeat from %s (Time: %f)"), *InAddress.ToString(), ElapsedTime))
124 Вызывает AddInfo(FString::Printf(TEXT("Total Heartbeats %d"), HeartbeatCounts))
126 Если (HeartbeatCounts == MaxHeartbeats)
128   Вызывает HeartbeatEmitter->StopHeartbeat(MockEndpoint->GetAddress(), MockEndpoint)
130   Объявляет — const float MinValue = (MaxHeartbeats - 1) * HeartbeatPeriod;
131   Объявляет — const float MaxValue = (MaxHeartbeats + 1) * HeartbeatPeriod;
134   Объявляет — const bool bIsWithin = FMath::IsWithin(ElapsedTime, MinValue, MaxValue);
135   Вызывает AddInfo(FString::Printf(TEXT("Test %f is within %f and %f"), ElapsedTime, MinValue, MaxValue))
136   Вызывает TestTrue(TEXT("With a default interval value of 1s in settings, it should be higher than 5s but lower than 6s"), bIsWithin)
138   Вызывает Done.Execute()
```

<a id="sym-907021"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0102::__anonebfbc2ca0502()
```

Лямбда AST · строки 144–150

```
143 Захват лямбды — [this]
145 Записывает в HeartbeatCounts значение 0
146 Вызывает MockDiscoveryManager->OnHeartbeatMessage.Unbind()
147 Вызывает MockDiscoveryManager.Reset()
148 Вызывает HeartbeatEmitter->Exit()
149 Вызывает HeartbeatEmitter.Reset()
```

<a id="sym-907022"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602()
```

Лямбда AST · строки 160–279

```
159 Захват лямбды — [this]
162 Вызывает BeforeEach([this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); DiscoveryManager = MakeUnique<FStormSyncDiscoveryManager>( Settings->GetMessageBusHeartbeatTimeout(), TestInactiveTimeout, Settings->GetDiscoveryManagerTickInterval(), Settings->IsDiscoveryPeriodicPublishEnabled() ); MockMessageEndpoint = FMessageEndpoint::Builder(TEXT("MockMessageEndpoint (StormSyncDiscoveryManager Test Suite)")); StartTime = FApp::GetCurrentTime(); FStormSyncTransportConnectMessage* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportConnectMessage>(); MockMessageEndpoint->Send(Message, DiscoveryManager->GetMessageEndpoint()->GetAddress()); AddInfo(FString::Printf(TEXT("Publish before each"))); })
180 Вызывает LatentIt(TEXT("Should detect new connection, state change and disconnection"), [this](const FDoneDelegate& Done) { { FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress(); AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString())); const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryConnection.AddLambda([this, Done, MockMessageAddress](const FString InAddress, const FStormSyncConnectedDevice& ConnectedDevice) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } bConnectionDetected = true; AddInfo(FString::Printf(TEXT("Incoming connection from %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); TestEqual(TEXT("Should detect incoming connections"), InAddress, MockMessageAddress.ToString()); }); DelegateHandles.Add(Handle); } { FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress(); AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString())); const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.AddLambda([this, Done, MockMessageAddress](const FString InAddress, const EStormSyncConnectedDeviceState InState) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } bConnectionStateChangeDetected = true; AddInfo(FString::Printf(TEXT("Detected state change for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); TestEqual(TEXT("Should detect unresponsive state"), InState, EStormSyncConnectedDeviceState::State_Unresponsive); const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; // With a default timeout value of 2s in settings, elapsed time should be around this value const double HeartbeatTimeout = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatTimeout(); const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, HeartbeatTimeout, ErrorTolerance); AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, HeartbeatTimeout)); TestTrue(TEXT("With a default heartbeat tiemout of 2s in settings, elapsed time should be around this value"), bIsNearlyEqual); }); DelegateHandles.Add(Handle); } { FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress(); AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString())); const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.AddLambda([this, Done, MockMessageAddress](const FString InAddress) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } AddInfo(FString::Printf(TEXT("Detected disconnection for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, TestInactiveTimeout, ErrorTolerance); AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, TestInactiveTimeout)); TestTrue(TEXT("With a default inactive tiemout of 15s in settings, elapsed time should be around this value"), bIsNearlyEqual); TestTrue(TEXT("Connection was detected"), bConnectionDetected); TestTrue(TEXT("State change was detected"), bConnectionStateChangeDetected); Done.Execute(); }); DelegateHandles.Add(Handle); } })
263 Вызывает AfterEach([this]() { for (const FDelegateHandle& DelegateHandle : DelegateHandles) { FStormSyncCoreDelegates::OnServiceDiscoveryConnection.Remove(DelegateHandle); FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.Remove(DelegateHandle); FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.Remove(DelegateHandle); } DelegateHandles.Empty(); DiscoveryManager.Reset(); MockMessageEndpoint->Disable(); MockMessageEndpoint.Reset(); })
```

<a id="sym-907023"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0702

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 163 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0702()
```

Лямбда AST · строки 163–178

```
162 Захват лямбды — [this]
164 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
165 Записывает в DiscoveryManager значение MakeUnique<FStormSyncDiscoveryManager>( Settings->GetMessageBusHeartbeatTimeout(), TestInactiveTimeout, Settings->GetDiscoveryManagerTickInterval(), Settings->IsDiscoveryPeriodicPublishEnabled() )
171 Записывает в MockMessageEndpoint значение FMessageEndpoint::Builder(TEXT("MockMessageEndpoint (StormSyncDiscoveryManager Test Suite)"))
172 Записывает в StartTime значение FApp::GetCurrentTime()
174 Объявляет — FStormSyncTransportConnectMessage* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportConnectMessage>();
175 Вызывает MockMessageEndpoint->Send(Message, DiscoveryManager->GetMessageEndpoint()->GetAddress())
177 Вызывает AddInfo(FString::Printf(TEXT("Publish before each")))
```

<a id="sym-907024"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 181 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802(const FDoneDelegate& Done)
```

Лямбда AST · строки 181–261

```
180 Захват лямбды — [this]
183 Объявляет — FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress();
184 Вызывает AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString()))
186 Объявляет — const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryConnection.AddLambda([this, Done, MockMessageAddress](const FString InAddress, const FStormSyncConnectedDevice& ConnectedDevice) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } bConnectionDetected = true; AddInfo(FString::Printf(TEXT("Incoming connection from %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); TestEqual(TEXT("Should detect incoming connections"), InAddress, MockMessageAddress.ToString()); });
200 Вызывает DelegateHandles.Add(Handle)
204 Объявляет — FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress();
205 Вызывает AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString()))
207 Объявляет — const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.AddLambda([this, Done, MockMessageAddress](const FString InAddress, const EStormSyncConnectedDeviceState InState) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } bConnectionStateChangeDetected = true; AddInfo(FString::Printf(TEXT("Detected state change for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); TestEqual(TEXT("Should detect unresponsive state"), InState, EStormSyncConnectedDeviceState::State_Unresponsive); const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; // With a default timeout value of 2s in settings, elapsed time should be around this value const double HeartbeatTimeout = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatTimeout(); const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, HeartbeatTimeout, ErrorTolerance); AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, HeartbeatTimeout)); TestTrue(TEXT("With a default heartbeat tiemout of 2s in settings, elapsed time should be around this value"), bIsNearlyEqual); });
230 Вызывает DelegateHandles.Add(Handle)
234 Объявляет — FMessageAddress MockMessageAddress = MockMessageEndpoint->GetAddress();
235 Вызывает AddInfo(FString::Printf(TEXT("Mock Address is %s"), *MockMessageAddress.ToString()))
237 Объявляет — const FDelegateHandle Handle = FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.AddLambda([this, Done, MockMessageAddress](const FString InAddress) { if (InAddress != MockMessageAddress.ToString()) { // Just ignore those that are not from our mock endpoint return; } AddInfo(FString::Printf(TEXT("Detected disconnection for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString())); const double CurrentTime = FApp::GetCurrentTime(); const double ElapsedTime = CurrentTime - StartTime; const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, TestInactiveTimeout, ErrorTolerance); AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, TestInactiveTimeout)); TestTrue(TEXT("With a default inactive tiemout of 15s in settings, elapsed time should be around this value"), bIsNearlyEqual); TestTrue(TEXT("Connection was detected"), bConnectionDetected); TestTrue(TEXT("State change was detected"), bConnectionStateChangeDetected); Done.Execute(); });
259 Вызывает DelegateHandles.Add(Handle)
```

<a id="sym-907025"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802::__anonebfbc2ca0902

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 187 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802::__anonebfbc2ca0902(const FString InAddress, const FStormSyncConnectedDevice& ConnectedDevice)
```

Лямбда AST · строки 187–198

```
186 Захват лямбды — [this, Done, MockMessageAddress]
188 Если (InAddress != MockMessageAddress.ToString())
191   Завершает вызов без значения
194 Записывает в bConnectionDetected значение true
196 Вызывает AddInfo(FString::Printf(TEXT("Incoming connection from %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString()))
197 Вызывает TestEqual(TEXT("Should detect incoming connections"), InAddress, MockMessageAddress.ToString())
```

<a id="sym-907026"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802::__anonebfbc2ca0a02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802::__anonebfbc2ca0a02(const FString InAddress, const EStormSyncConnectedDeviceState InState)
```

Лямбда AST · строки 208–228

```
207 Захват лямбды — [this, Done, MockMessageAddress]
209 Если (InAddress != MockMessageAddress.ToString())
212   Завершает вызов без значения
215 Записывает в bConnectionStateChangeDetected значение true
217 Вызывает AddInfo(FString::Printf(TEXT("Detected state change for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString()))
218 Вызывает TestEqual(TEXT("Should detect unresponsive state"), InState, EStormSyncConnectedDeviceState::State_Unresponsive)
220 Объявляет — const double CurrentTime = FApp::GetCurrentTime();
221 Объявляет — const double ElapsedTime = CurrentTime - StartTime;
224 Объявляет — const double HeartbeatTimeout = GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatTimeout();
225 Объявляет — const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, HeartbeatTimeout, ErrorTolerance);
226 Вызывает AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, HeartbeatTimeout))
227 Вызывает TestTrue(TEXT("With a default heartbeat tiemout of 2s in settings, elapsed time should be around this value"), bIsNearlyEqual)
```

<a id="sym-907027"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802::__anonebfbc2ca0b02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 238 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0802::__anonebfbc2ca0b02(const FString InAddress)
```

Лямбда AST · строки 238–257

```
237 Захват лямбды — [this, Done, MockMessageAddress]
239 Если (InAddress != MockMessageAddress.ToString())
242   Завершает вызов без значения
245 Вызывает AddInfo(FString::Printf(TEXT("Detected disconnection for %s (Mock Address is %s)"), *InAddress, *MockMessageAddress.ToString()))
247 Объявляет — const double CurrentTime = FApp::GetCurrentTime();
248 Объявляет — const double ElapsedTime = CurrentTime - StartTime;
250 Объявляет — const bool bIsNearlyEqual = FMath::IsNearlyEqual(ElapsedTime, TestInactiveTimeout, ErrorTolerance);
251 Вызывает AddInfo(FString::Printf(TEXT("Test %f is roughly %f"), ElapsedTime, TestInactiveTimeout))
252 Вызывает TestTrue(TEXT("With a default inactive tiemout of 15s in settings, elapsed time should be around this value"), bIsNearlyEqual)
253 Вызывает TestTrue(TEXT("Connection was detected"), bConnectionDetected)
254 Вызывает TestTrue(TEXT("State change was detected"), bConnectionStateChangeDetected)
256 Вызывает Done.Execute()
```

<a id="sym-907028"></a>

## END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0c02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncServiceDiscovery.spec.cpp, строка 264 · function

```
END_DEFINE_SPEC::__anonebfbc2ca0602::__anonebfbc2ca0c02()
```

Лямбда AST · строки 264–278

```
263 Захват лямбды — [this]
265 Перебор — for (const FDelegateHandle& DelegateHandle : DelegateHandles)
267   Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryConnection.Remove(DelegateHandle)
268   Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.Remove(DelegateHandle)
269   Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.Remove(DelegateHandle)
272 Вызывает DelegateHandles.Empty()
274 Вызывает DiscoveryManager.Reset()
276 Вызывает MockMessageEndpoint->Disable()
277 Вызывает MockMessageEndpoint.Reset()
```

<a id="sym-907029"></a>

## HandlePongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 35 · function

```
void HandlePongMessage(const FStormSyncTransportPongMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> &)
```

Передаёт управление OnPongMessage.ExecuteIfBound с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает OnPongMessage.ExecuteIfBound(InMessage)
```

<a id="sym-907030"></a>

## HandlePushResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 40 · function

```
void HandlePushResponse(const FStormSyncTransportPushResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> &)
```

Передаёт управление OnPushResponse.ExecuteIfBound с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает OnPushResponse.ExecuteIfBound(InMessage)
```

<a id="sym-907031"></a>

## GetMockFileSize

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 45 · function

```
uint64 GetMockFileSize(const FName & InPackageName)
```

AST · строки 45–59

```
47 Объявляет — uint64 FileSize = 0;
48 Объявляет — FString PackageFilepath;
49 Если (FPackageName::DoesPackageExist(InPackageName.ToString(), &PackageFilepath))
51   Если (const TUniquePtr<FArchive> FileHandle = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*PackageFilepath)))
53     Записывает в FileSize значение FileHandle->TotalSize()
54     Вызывает FileHandle->Close()
58 Возвращает FileSize
```

<a id="sym-907032"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 61 · function

```
END_DEFINE_SPEC(FStormSyncTransportServerEndpointSpec)
```

Границы Ctags · строки 61–332

```
65 Вызывает Describe(TEXT("Server Endpoint initialization"), [this]() { It(TEXT("should initialize properly using endpoint ServerModule interface CreateServerLocalEndpoint"), [this]() { const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1; const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort); ServerEndpoint = IStormSyncTransportServerModule::Get().CreateServerLocalEndpoint(EndpointFriendlyName); ServerEndpoint->StartTcpListener(Endpoint); TestTrue(TEXT("is running"), ServerEndpoint->IsRunning()); TestTrue(TEXT("tcp server is active"), ServerEndpoint->IsTcpServerActive()); }); AfterEach([this]() { if (ServerEndpoint.IsValid()) { ServerEndpoint.Reset(); } }); })
89 Вызывает Describe(TEXT("Message System"), [this]() { BeforeEach([this]() { ServerEndpoint = IStormSyncTransportServerModule::Get().CreateServerLocalEndpoint(EndpointFriendlyName); const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1; const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort); ServerEndpoint->StartTcpListener(Endpoint); LocalMessageEndpoint = FMessageEndpoint::Builder(EndpointFriendlyName) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FStormSyncTransportPushResponse>(this, &FStormSyncTransportServerEndpointSpec::HandlePushResponse) .Handling<FStormSyncTransportPongMessage>(this, &FStormSyncTransportServerEndpointSpec::HandlePongMessage); }); It(TEXT("should be running"), [this]() { TestTrue(TEXT("is running"), ServerEndpoint->IsRunning()); TestTrue(TEXT("tcp server is active"), ServerEndpoint->IsTcpServerActive()); }); It(TEXT("has correct endpoint friendly name"), [this]() { const TSharedPtr<FMessageEndpoint> MessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!MessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); return; } const FString DebugName = MessageEndpoint->GetDebugName().ToString(); TestTrue(TEXT("Message Endpoint includes expected friendly name"), DebugName.Contains(EndpointFriendlyName)); }); LatentIt(TEXT("should reply with a pong message"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!ServerMessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); Done.Execute(); return; } LocalMessageEndpoint->Send(FMessageEndpoint::MakeMessage<FStormSyncTransportPingMessage>(), ServerMessageEndpoint->GetAddress()); OnPongMessage.BindLambda([this, Done] (const FStormSyncTransportPongMessage& Message) { TestEqual(TEXT("Should have hostname"), Message.Hostname, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have username"), Message.Username, FPlatformProcess::UserName()); Done.Execute(); }); }); LatentIt(TEXT("should send back sync response"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!ServerMessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); Done.Execute(); return; } TArray<FName> PackageNames; FStormSyncPackageDescriptor PackageDescriptor; FStormSyncTransportSyncRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor); check(Message); LocalMessageEndpoint->Send(Message, ServerMessageEndpoint->GetAddress()); OnPushResponse.BindLambda([this, Done](const FStormSyncTransportPushResponse& Response) { const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress); // Since we don't send any file dependencies to check against
				TestEqual(TEXT("Should have no modifiers"), Response.Modifiers.Num(), 0);
				Done.Execute();
			});
		});

		LatentIt(TEXT("should send back sync response with proper file modifier"), [this](const FDoneDelegate& Done)
		{
			const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint();
			if (!ServerMessageEndpoint.IsValid())
			{
				AddError(FString::Printf(TEXT("Message endpoint is invalid")));
				Done.Execute();
				return;
			}
			
			// Setup some mock dependency remote will have to check against
			// Only PackageName, FileSize and FileHash are relevant when computing diff
			FStormSyncFileDependency FileDependency;
			FileDependency.PackageName = TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background");
			FileDependency.FileSize = GetMockFileSize(FileDependency.PackageName);
			FileDependency.FileHash = TEXT("__dirty__");
			
			TArray<FName> PackageNames;
			FStormSyncPackageDescriptor PackageDescriptor;
			PackageNames.Add(FileDependency.PackageName);
			PackageDescriptor.Dependencies.Add(FileDependency);
			
			FStormSyncTransportSyncRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor);
			check(Message);

			LocalMessageEndpoint->Send(Message, ServerMessageEndpoint->GetAddress());

			OnPushResponse.BindLambda([this, FileDependency, Done](const FStormSyncTransportPushResponse& Response)
			{
				const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint();
				TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName());
				TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress);
				TestEqual(TEXT("Should have one modifiers"), Response.Modifiers.Num(), 1);

				if (!Response.Modifiers.IsValidIndex(0))
				{
					AddError(TEXT("Invalid modifier"));
					Done.Execute();
					return;
				}

				const FStormSyncFileModifierInfo ModifierInfo = Response.Modifiers[0];
				TestEqual(TEXT("Modifier info operation"), ModifierInfo.ModifierOperation, EStormSyncModifierOperation::Overwrite);
				TestEqual(TEXT("Modifier info PackageName"), ModifierInfo.FileDependency.PackageName, FileDependency.PackageName);
				TestEqual(TEXT("Modifier info FileSize"), ModifierInfo.FileDependency.FileSize, FileDependency.FileSize);

				// Hash should be different since it's what we purposely changed on mock TestNotEqual(TEXT("Modifier info FileHash"), ModifierInfo.FileDependency.FileHash, FileDependency.FileHash); // Timestamp should be valid since it should match the actual file on disk (and mock didn't initialized) const FDateTime Timestamp = FDateTime::FromUnixTimestamp(ModifierInfo.FileDependency.Timestamp); TestTrue(TEXT("Modifier info Timestamp is initialized"), ModifierInfo.FileDependency.Timestamp != 0); TestTrue(TEXT("Modifier info Timestamp is not min value"), Timestamp != FDateTime::MinValue()); TestTrue(TEXT("Modifier info Timestamp is between min value and now"), Timestamp > FDateTime::MinValue() && Timestamp < FDateTime::Now()); Done.Execute(); }); }); AfterEach([this]() { ServerEndpoint.Reset(); LocalMessageEndpoint->Disable(); LocalMessageEndpoint.Reset(); }); })
239 Вызывает Describe(TEXT("TCP Server"), [this]() { BeforeEach([this]() { ServerEndpoint = MakeShared<FStormSyncTransportServerEndpoint>(); const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1; const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort); ServerEndpoint->StartTcpListener(Endpoint); LocalSocket = FTcpSocketBuilder(TEXT("MockSocket.StormSyncTransportServerEndpoint")) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize); // Force address to be localhost TestServerEndpoint.Address = FIPv4Address::InternalLoopback; TestServerEndpoint.Port = TestServerPort; }); It(TEXT("Should have tcp server running and active"), [this]() { TestTrue(TEXT("tcp server is running"), ServerEndpoint->IsTcpServerActive()); }); It(TEXT("Should receive incoming connections and respond state packet back"), [this]() { TestTrue(TEXT("tcp server is running"), ServerEndpoint->IsTcpServerActive()); const bool bConnectStatus = LocalSocket->Connect(TestServerEndpoint.ToInternetAddr().Get()); TestTrue(TEXT("local socket connect ok"), bConnectStatus); TestNotEqual(TEXT("Connection State is ok"), LocalSocket->GetConnectionState(), SCS_ConnectionError); // Block waiting for some data if (!LocalSocket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(1.0))) { AddError(TEXT("Connect wait for state packet failed.")); return; } uint32 PendingDataSize = 0; if (LocalSocket->HasPendingData(PendingDataSize)) { TArray<uint8> Buffer; Buffer.AddUninitialized(PendingDataSize); int32 BytesRead = 0; if (!LocalSocket->Recv(Buffer.GetData(), PendingDataSize, BytesRead, ESocketReceiveFlags::None)) { AddError(TEXT("Error while receiving data via mock endpoint")); return; } TArray<uint8> MessageBuffer; for (int32 i = 0; i < BytesRead; ++i) { MessageBuffer.Add(Buffer[i]); if (Buffer[i] == '\x00') { const FString Message(UTF8_TO_TCHAR(MessageBuffer.GetData())); AddInfo(FString::Printf(TEXT("IncomingMessage from %s - Message: %s"), *TestServerEndpoint.ToString(), *Message)); MessageBuffer.Empty(); TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(Message); TSharedPtr<FJsonObject> JsonData; if (!FJsonSerializer::Deserialize(Reader, JsonData)) { AddError(TEXT("Error parsing incoming message")); return; } TSharedPtr<FJsonValue> CommandField = JsonData->TryGetField(TEXT("command")); if (!CommandField.IsValid()) { AddError(TEXT("Error parsing incoming message - invalid format")); return; } TestEqual(TEXT("Command is the correct one"), CommandField->AsString(), TEXT("state")); } } } }); AfterEach([this]() { ServerEndpoint.Reset(); LocalSocket->Close(); ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(LocalSocket); }); })
```

<a id="sym-907033"></a>

## END_DEFINE_SPEC::__anoneafc3c860102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anoneafc3c860102()
```

Лямбда AST · строки 66–87

```
65 Захват лямбды — [this]
67 Вызывает It(TEXT("should initialize properly using endpoint ServerModule interface CreateServerLocalEndpoint"), [this]() { const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1; const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort); ServerEndpoint = IStormSyncTransportServerModule::Get().CreateServerLocalEndpoint(EndpointFriendlyName); ServerEndpoint->StartTcpListener(Endpoint); TestTrue(TEXT("is running"), ServerEndpoint->IsRunning()); TestTrue(TEXT("tcp server is active"), ServerEndpoint->IsTcpServerActive()); })
79 Вызывает AfterEach([this]() { if (ServerEndpoint.IsValid()) { ServerEndpoint.Reset(); } })
```

<a id="sym-907034"></a>

## END_DEFINE_SPEC::__anoneafc3c860102::__anoneafc3c860202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anoneafc3c860102::__anoneafc3c860202()
```

Лямбда AST · строки 68–77

```
67 Захват лямбды — [this]
69 Объявляет — const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1;
70 Объявляет — const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort);
72 Записывает в ServerEndpoint значение IStormSyncTransportServerModule::Get().CreateServerLocalEndpoint(EndpointFriendlyName)
73 Вызывает ServerEndpoint->StartTcpListener(Endpoint)
75 Вызывает TestTrue(TEXT("is running"), ServerEndpoint->IsRunning())
76 Вызывает TestTrue(TEXT("tcp server is active"), ServerEndpoint->IsTcpServerActive())
```

<a id="sym-907035"></a>

## END_DEFINE_SPEC::__anoneafc3c860102::__anoneafc3c860302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 80 · function

```
END_DEFINE_SPEC::__anoneafc3c860102::__anoneafc3c860302()
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [this]
81 Если (ServerEndpoint.IsValid())
83   Вызывает ServerEndpoint.Reset()
```

<a id="sym-907036"></a>

## END_DEFINE_SPEC::__anoneafc3c860402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anoneafc3c860402()
```

Лямбда AST · строки 90–237

```
89 Захват лямбды — [this]
91 Вызывает BeforeEach([this]() { ServerEndpoint = IStormSyncTransportServerModule::Get().CreateServerLocalEndpoint(EndpointFriendlyName); const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1; const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort); ServerEndpoint->StartTcpListener(Endpoint); LocalMessageEndpoint = FMessageEndpoint::Builder(EndpointFriendlyName) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FStormSyncTransportPushResponse>(this, &FStormSyncTransportServerEndpointSpec::HandlePushResponse) .Handling<FStormSyncTransportPongMessage>(this, &FStormSyncTransportServerEndpointSpec::HandlePongMessage); })
105 Вызывает It(TEXT("should be running"), [this]() { TestTrue(TEXT("is running"), ServerEndpoint->IsRunning()); TestTrue(TEXT("tcp server is active"), ServerEndpoint->IsTcpServerActive()); })
111 Вызывает It(TEXT("has correct endpoint friendly name"), [this]() { const TSharedPtr<FMessageEndpoint> MessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!MessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); return; } const FString DebugName = MessageEndpoint->GetDebugName().ToString(); TestTrue(TEXT("Message Endpoint includes expected friendly name"), DebugName.Contains(EndpointFriendlyName)); })
124 Вызывает LatentIt(TEXT("should reply with a pong message"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!ServerMessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); Done.Execute(); return; } LocalMessageEndpoint->Send(FMessageEndpoint::MakeMessage<FStormSyncTransportPingMessage>(), ServerMessageEndpoint->GetAddress()); OnPongMessage.BindLambda([this, Done] (const FStormSyncTransportPongMessage& Message) { TestEqual(TEXT("Should have hostname"), Message.Hostname, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have username"), Message.Username, FPlatformProcess::UserName()); Done.Execute(); }); })
144 Вызывает LatentIt(TEXT("should send back sync response"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!ServerMessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); Done.Execute(); return; } TArray<FName> PackageNames; FStormSyncPackageDescriptor PackageDescriptor; FStormSyncTransportSyncRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor); check(Message); LocalMessageEndpoint->Send(Message, ServerMessageEndpoint->GetAddress()); OnPushResponse.BindLambda([this, Done](const FStormSyncTransportPushResponse& Response) { const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress); // Since we don't send any file dependencies to check against TestEqual(TEXT("Should have no modifiers"), Response.Modifiers.Num(), 0); Done.Execute(); }); })
172 Вызывает LatentIt(TEXT("should send back sync response with proper file modifier"), [this](const FDoneDelegate& Done) { const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint(); if (!ServerMessageEndpoint.IsValid()) { AddError(FString::Printf(TEXT("Message endpoint is invalid"))); Done.Execute(); return; } // Setup some mock dependency remote will have to check against // Only PackageName, FileSize and FileHash are relevant when computing diff FStormSyncFileDependency FileDependency; FileDependency.PackageName = TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"); FileDependency.FileSize = GetMockFileSize(FileDependency.PackageName); FileDependency.FileHash = TEXT("__dirty__"); TArray<FName> PackageNames; FStormSyncPackageDescriptor PackageDescriptor; PackageNames.Add(FileDependency.PackageName); PackageDescriptor.Dependencies.Add(FileDependency); FStormSyncTransportSyncRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor); check(Message); LocalMessageEndpoint->Send(Message, ServerMessageEndpoint->GetAddress()); OnPushResponse.BindLambda([this, FileDependency, Done](const FStormSyncTransportPushResponse& Response) { const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress); TestEqual(TEXT("Should have one modifiers"), Response.Modifiers.Num(), 1); if (!Response.Modifiers.IsValidIndex(0)) { AddError(TEXT("Invalid modifier")); Done.Execute(); return; } const FStormSyncFileModifierInfo ModifierInfo = Response.Modifiers[0]; TestEqual(TEXT("Modifier info operation"), ModifierInfo.ModifierOperation, EStormSyncModifierOperation::Overwrite); TestEqual(TEXT("Modifier info PackageName"), ModifierInfo.FileDependency.PackageName, FileDependency.PackageName); TestEqual(TEXT("Modifier info FileSize"), ModifierInfo.FileDependency.FileSize, FileDependency.FileSize); // Hash should be different since it's what we purposely changed on mock
				TestNotEqual(TEXT("Modifier info FileHash"), ModifierInfo.FileDependency.FileHash, FileDependency.FileHash);

				// Timestamp should be valid since it should match the actual file on disk (and mock didn't initialized) const FDateTime Timestamp = FDateTime::FromUnixTimestamp(ModifierInfo.FileDependency.Timestamp); TestTrue(TEXT("Modifier info Timestamp is initialized"), ModifierInfo.FileDependency.Timestamp != 0); TestTrue(TEXT("Modifier info Timestamp is not min value"), Timestamp != FDateTime::MinValue()); TestTrue(TEXT("Modifier info Timestamp is between min value and now"), Timestamp > FDateTime::MinValue() && Timestamp < FDateTime::Now()); Done.Execute(); }); })
231 Вызывает AfterEach([this]() { ServerEndpoint.Reset(); LocalMessageEndpoint->Disable(); LocalMessageEndpoint.Reset(); })
```

<a id="sym-907037"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860502()
```

Лямбда AST · строки 92–103

```
91 Захват лямбды — [this]
93 Записывает в ServerEndpoint значение IStormSyncTransportServerModule::Get().CreateServerLocalEndpoint(EndpointFriendlyName)
95 Объявляет — const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1;
96 Объявляет — const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort);
97 Вызывает ServerEndpoint->StartTcpListener(Endpoint)
99 Записывает в LocalMessageEndpoint значение FMessageEndpoint::Builder(EndpointFriendlyName) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FStormSyncTransportPushResponse>(this, &FStormSyncTransportServerEndpointSpec::HandlePushResponse) .Handling<FStormSyncTransportPongMessage>(this, &FStormSyncTransportServerEndpointSpec::HandlePongMessage)
```

<a id="sym-907038"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860602()
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [this]
107 Вызывает TestTrue(TEXT("is running"), ServerEndpoint->IsRunning())
108 Вызывает TestTrue(TEXT("tcp server is active"), ServerEndpoint->IsTcpServerActive())
```

<a id="sym-907039"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860702

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 112 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860702()
```

Лямбда AST · строки 112–122

```
111 Захват лямбды — [this]
113 Объявляет — const TSharedPtr<FMessageEndpoint> MessageEndpoint = ServerEndpoint->GetMessageEndpoint();
114 Если (!MessageEndpoint.IsValid())
116   Вызывает AddError(FString::Printf(TEXT("Message endpoint is invalid")))
117   Завершает вызов без значения
120 Объявляет — const FString DebugName = MessageEndpoint->GetDebugName().ToString();
121 Вызывает TestTrue(TEXT("Message Endpoint includes expected friendly name"), DebugName.Contains(EndpointFriendlyName))
```

<a id="sym-907040"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860802

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860802(const FDoneDelegate& Done)
```

Лямбда AST · строки 125–142

```
124 Захват лямбды — [this]
126 Объявляет — const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint();
127 Если (!ServerMessageEndpoint.IsValid())
129   Вызывает AddError(FString::Printf(TEXT("Message endpoint is invalid")))
130   Вызывает Done.Execute()
131   Завершает вызов без значения
134 Вызывает LocalMessageEndpoint->Send(FMessageEndpoint::MakeMessage<FStormSyncTransportPingMessage>(), ServerMessageEndpoint->GetAddress())
136 Вызывает OnPongMessage.BindLambda([this, Done] (const FStormSyncTransportPongMessage& Message) { TestEqual(TEXT("Should have hostname"), Message.Hostname, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have username"), Message.Username, FPlatformProcess::UserName()); Done.Execute(); })
```

<a id="sym-907041"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860802::__anoneafc3c860902

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 137 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860802::__anoneafc3c860902(const FStormSyncTransportPongMessage& Message)
```

Лямбда AST · строки 137–141

```
136 Захват лямбды — [this, Done]
138 Вызывает TestEqual(TEXT("Should have hostname"), Message.Hostname, FPlatformProcess::ComputerName())
139 Вызывает TestEqual(TEXT("Should have username"), Message.Username, FPlatformProcess::UserName())
140 Вызывает Done.Execute()
```

<a id="sym-907042"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860a02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 145 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860a02(const FDoneDelegate& Done)
```

Лямбда AST · строки 145–170

```
144 Захват лямбды — [this]
146 Объявляет — const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint();
147 Если (!ServerMessageEndpoint.IsValid())
149   Вызывает AddError(FString::Printf(TEXT("Message endpoint is invalid")))
150   Вызывает Done.Execute()
151   Завершает вызов без значения
154 Объявляет — TArray<FName> PackageNames;
155 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
156 Объявляет — FStormSyncTransportSyncRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor);
157 Вызывает check(Message)
159 Вызывает LocalMessageEndpoint->Send(Message, ServerMessageEndpoint->GetAddress())
161 Вызывает OnPushResponse.BindLambda([this, Done](const FStormSyncTransportPushResponse& Response) { const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress); // Since we don't send any file dependencies to check against TestEqual(TEXT("Should have no modifiers"), Response.Modifiers.Num(), 0); Done.Execute(); })
```

<a id="sym-907043"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860a02::__anoneafc3c860b02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 162 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860a02::__anoneafc3c860b02(const FStormSyncTransportPushResponse& Response)
```

Лямбда AST · строки 162–169

```
161 Захват лямбды — [this, Done]
163 Объявляет — const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint();
164 Вызывает TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName())
165 Вызывает TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress)
167 Вызывает TestEqual(TEXT("Should have no modifiers"), Response.Modifiers.Num(), 0)
168 Вызывает Done.Execute()
```

<a id="sym-907044"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860c02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 173 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860c02(const FDoneDelegate& Done)
```

Лямбда AST · строки 173–229

```
172 Захват лямбды — [this]
174 Объявляет — const TSharedPtr<FMessageEndpoint> ServerMessageEndpoint = ServerEndpoint->GetMessageEndpoint();
175 Если (!ServerMessageEndpoint.IsValid())
177   Вызывает AddError(FString::Printf(TEXT("Message endpoint is invalid")))
178   Вызывает Done.Execute()
179   Завершает вызов без значения
184 Объявляет — FStormSyncFileDependency FileDependency;
185 Записывает в FileDependency.PackageName значение TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background")
186 Записывает в FileDependency.FileSize значение GetMockFileSize(FileDependency.PackageName)
187 Записывает в FileDependency.FileHash значение TEXT("__dirty__")
189 Объявляет — TArray<FName> PackageNames;
190 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
191 Вызывает PackageNames.Add(FileDependency.PackageName)
192 Вызывает PackageDescriptor.Dependencies.Add(FileDependency)
194 Объявляет — FStormSyncTransportSyncRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor);
195 Вызывает check(Message)
197 Вызывает LocalMessageEndpoint->Send(Message, ServerMessageEndpoint->GetAddress())
199 Вызывает OnPushResponse.BindLambda([this, FileDependency, Done](const FStormSyncTransportPushResponse& Response) { const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress); TestEqual(TEXT("Should have one modifiers"), Response.Modifiers.Num(), 1); if (!Response.Modifiers.IsValidIndex(0)) { AddError(TEXT("Invalid modifier")); Done.Execute(); return; } const FStormSyncFileModifierInfo ModifierInfo = Response.Modifiers[0]; TestEqual(TEXT("Modifier info operation"), ModifierInfo.ModifierOperation, EStormSyncModifierOperation::Overwrite); TestEqual(TEXT("Modifier info PackageName"), ModifierInfo.FileDependency.PackageName, FileDependency.PackageName); TestEqual(TEXT("Modifier info FileSize"), ModifierInfo.FileDependency.FileSize, FileDependency.FileSize); // Hash should be different since it's what we purposely changed on mock
				TestNotEqual(TEXT("Modifier info FileHash"), ModifierInfo.FileDependency.FileHash, FileDependency.FileHash);

				// Timestamp should be valid since it should match the actual file on disk (and mock didn't initialized) const FDateTime Timestamp = FDateTime::FromUnixTimestamp(ModifierInfo.FileDependency.Timestamp); TestTrue(TEXT("Modifier info Timestamp is initialized"), ModifierInfo.FileDependency.Timestamp != 0); TestTrue(TEXT("Modifier info Timestamp is not min value"), Timestamp != FDateTime::MinValue()); TestTrue(TEXT("Modifier info Timestamp is between min value and now"), Timestamp > FDateTime::MinValue() && Timestamp < FDateTime::Now()); Done.Execute(); })
```

<a id="sym-907045"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860c02::__anoneafc3c860d02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 200 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860c02::__anoneafc3c860d02(const FStormSyncTransportPushResponse& Response)
```

Лямбда AST · строки 200–228

```
199 Захват лямбды — [this, FileDependency, Done]
201 Объявляет — const FString ServerEndpointAddress = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint();
202 Вызывает TestEqual(TEXT("Should have hostname"), Response.HostName, FPlatformProcess::ComputerName())
203 Вызывает TestEqual(TEXT("Should have address"), Response.HostAddress, ServerEndpointAddress)
204 Вызывает TestEqual(TEXT("Should have one modifiers"), Response.Modifiers.Num(), 1)
206 Если (!Response.Modifiers.IsValidIndex(0))
208   Вызывает AddError(TEXT("Invalid modifier"))
209   Вызывает Done.Execute()
210   Завершает вызов без значения
213 Объявляет — const FStormSyncFileModifierInfo ModifierInfo = Response.Modifiers[0];
214 Вызывает TestEqual(TEXT("Modifier info operation"), ModifierInfo.ModifierOperation, EStormSyncModifierOperation::Overwrite)
215 Вызывает TestEqual(TEXT("Modifier info PackageName"), ModifierInfo.FileDependency.PackageName, FileDependency.PackageName)
216 Вызывает TestEqual(TEXT("Modifier info FileSize"), ModifierInfo.FileDependency.FileSize, FileDependency.FileSize)
219 Вызывает TestNotEqual(TEXT("Modifier info FileHash"), ModifierInfo.FileDependency.FileHash, FileDependency.FileHash)
222 Объявляет — const FDateTime Timestamp = FDateTime::FromUnixTimestamp(ModifierInfo.FileDependency.Timestamp);
223 Вызывает TestTrue(TEXT("Modifier info Timestamp is initialized"), ModifierInfo.FileDependency.Timestamp != 0)
224 Вызывает TestTrue(TEXT("Modifier info Timestamp is not min value"), Timestamp != FDateTime::MinValue())
225 Вызывает TestTrue(TEXT("Modifier info Timestamp is between min value and now"), Timestamp > FDateTime::MinValue() && Timestamp < FDateTime::Now())
227 Вызывает Done.Execute()
```

<a id="sym-907046"></a>

## END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860e02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 232 · function

```
END_DEFINE_SPEC::__anoneafc3c860402::__anoneafc3c860e02()
```

Лямбда AST · строки 232–236

```
231 Захват лямбды — [this]
233 Вызывает ServerEndpoint.Reset()
234 Вызывает LocalMessageEndpoint->Disable()
235 Вызывает LocalMessageEndpoint.Reset()
```

<a id="sym-907047"></a>

## END_DEFINE_SPEC::__anoneafc3c860f02

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 240 · function

```
END_DEFINE_SPEC::__anoneafc3c860f02()
```

Лямбда AST · строки 240–331

```
239 Захват лямбды — [this]
241 Вызывает BeforeEach([this]() { ServerEndpoint = MakeShared<FStormSyncTransportServerEndpoint>(); const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1; const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort); ServerEndpoint->StartTcpListener(Endpoint); LocalSocket = FTcpSocketBuilder(TEXT("MockSocket.StormSyncTransportServerEndpoint")) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize); // Force address to be localhost TestServerEndpoint.Address = FIPv4Address::InternalLoopback; TestServerEndpoint.Port = TestServerPort; })
257 Вызывает It(TEXT("Should have tcp server running and active"), [this]() { TestTrue(TEXT("tcp server is running"), ServerEndpoint->IsTcpServerActive()); })
262 Вызывает It(TEXT("Should receive incoming connections and respond state packet back"), [this]() { TestTrue(TEXT("tcp server is running"), ServerEndpoint->IsTcpServerActive()); const bool bConnectStatus = LocalSocket->Connect(TestServerEndpoint.ToInternetAddr().Get()); TestTrue(TEXT("local socket connect ok"), bConnectStatus); TestNotEqual(TEXT("Connection State is ok"), LocalSocket->GetConnectionState(), SCS_ConnectionError); // Block waiting for some data if (!LocalSocket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(1.0))) { AddError(TEXT("Connect wait for state packet failed.")); return; } uint32 PendingDataSize = 0; if (LocalSocket->HasPendingData(PendingDataSize)) { TArray<uint8> Buffer; Buffer.AddUninitialized(PendingDataSize); int32 BytesRead = 0; if (!LocalSocket->Recv(Buffer.GetData(), PendingDataSize, BytesRead, ESocketReceiveFlags::None)) { AddError(TEXT("Error while receiving data via mock endpoint")); return; } TArray<uint8> MessageBuffer; for (int32 i = 0; i < BytesRead; ++i) { MessageBuffer.Add(Buffer[i]); if (Buffer[i] == '\x00') { const FString Message(UTF8_TO_TCHAR(MessageBuffer.GetData())); AddInfo(FString::Printf(TEXT("IncomingMessage from %s - Message: %s"), *TestServerEndpoint.ToString(), *Message)); MessageBuffer.Empty(); TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(Message); TSharedPtr<FJsonObject> JsonData; if (!FJsonSerializer::Deserialize(Reader, JsonData)) { AddError(TEXT("Error parsing incoming message")); return; } TSharedPtr<FJsonValue> CommandField = JsonData->TryGetField(TEXT("command")); if (!CommandField.IsValid()) { AddError(TEXT("Error parsing incoming message - invalid format")); return; } TestEqual(TEXT("Command is the correct one"), CommandField->AsString(), TEXT("state")); } } } })
324 Вызывает AfterEach([this]() { ServerEndpoint.Reset(); LocalSocket->Close(); ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(LocalSocket); })
```

<a id="sym-907048"></a>

## END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861002

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861002()
```

Лямбда AST · строки 242–255

```
241 Захват лямбды — [this]
243 Записывает в ServerEndpoint значение MakeShared<FStormSyncTransportServerEndpoint>()
244 Объявляет — const uint16 TestServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort() + 1;
245 Объявляет — const FIPv4Endpoint Endpoint = FIPv4Endpoint(FIPv4Address::InternalLoopback, TestServerPort);
246 Вызывает ServerEndpoint->StartTcpListener(Endpoint)
248 Записывает в LocalSocket значение FTcpSocketBuilder(TEXT("MockSocket.StormSyncTransportServerEndpoint")) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize)
253 Записывает в TestServerEndpoint.Address значение FIPv4Address::InternalLoopback
254 Записывает в TestServerEndpoint.Port значение TestServerPort
```

<a id="sym-907049"></a>

## END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 258 · function

```
END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861102()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [this]
259 Вызывает TestTrue(TEXT("tcp server is running"), ServerEndpoint->IsTcpServerActive())
```

<a id="sym-907050"></a>

## END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 263 · function

```
END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861202()
```

Лямбда AST · строки 263–322

```
262 Захват лямбды — [this]
264 Вызывает TestTrue(TEXT("tcp server is running"), ServerEndpoint->IsTcpServerActive())
266 Объявляет — const bool bConnectStatus = LocalSocket->Connect(TestServerEndpoint.ToInternetAddr().Get());
267 Вызывает TestTrue(TEXT("local socket connect ok"), bConnectStatus)
269 Вызывает TestNotEqual(TEXT("Connection State is ok"), LocalSocket->GetConnectionState(), SCS_ConnectionError)
272 Если (!LocalSocket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(1.0)))
274   Вызывает AddError(TEXT("Connect wait for state packet failed."))
275   Завершает вызов без значения
278 Объявляет — uint32 PendingDataSize = 0;
279 Если (LocalSocket->HasPendingData(PendingDataSize))
281   Объявляет — TArray<uint8> Buffer;
282   Вызывает Buffer.AddUninitialized(PendingDataSize)
283   Объявляет — int32 BytesRead = 0;
284   Если (!LocalSocket->Recv(Buffer.GetData(), PendingDataSize, BytesRead, ESocketReceiveFlags::None))
286     Вызывает AddError(TEXT("Error while receiving data via mock endpoint"))
287     Завершает вызов без значения
290   Объявляет — TArray<uint8> MessageBuffer;
291   Цикл — for (int32 i = 0; i < BytesRead; ++i)
293     Вызывает MessageBuffer.Add(Buffer[i])
294     Если (Buffer[i] == '\x00')
296       Объявляет — const FString Message(UTF8_TO_TCHAR(MessageBuffer.GetData()));
297       Вызывает AddInfo(FString::Printf(TEXT("IncomingMessage from %s - Message: %s"), *TestServerEndpoint.ToString(), *Message))
298       Вызывает MessageBuffer.Empty()
300       Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(Message);
302       Объявляет — TSharedPtr<FJsonObject> JsonData;
304       Если (!FJsonSerializer::Deserialize(Reader, JsonData))
306         Вызывает AddError(TEXT("Error parsing incoming message"))
307         Завершает вызов без значения
310       Объявляет — TSharedPtr<FJsonValue> CommandField = JsonData->TryGetField(TEXT("command"));
312       Если (!CommandField.IsValid())
314         Вызывает AddError(TEXT("Error parsing incoming message - invalid format"))
315         Завершает вызов без значения
318       Вызывает TestEqual(TEXT("Command is the correct one"), CommandField->AsString(), TEXT("state"))
```

<a id="sym-907051"></a>

## END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportServerEndpoint.spec.cpp, строка 325 · function

```
END_DEFINE_SPEC::__anoneafc3c860f02::__anoneafc3c861302()
```

Лямбда AST · строки 325–329

```
324 Захват лямбды — [this]
326 Вызывает ServerEndpoint.Reset()
327 Вызывает LocalSocket->Close()
328 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(LocalSocket)
```

<a id="sym-907052"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 20 · function

```
END_DEFINE_SPEC(FStormSyncTransportTcpServerSpec)
```

Границы Ctags · строки 20–102

```
24 Вызывает Describe(TEXT("Should receive buffers and notify back when fully received"), [this]() { BeforeEach([this]() { const FString ServerEndpoint = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); const uint32 InactiveTimeoutSeconds = GetDefault<UStormSyncTransportSettings>()->GetInactiveTimeoutSeconds(); if (!FIPv4Endpoint::Parse(ServerEndpoint, MockEndpoint)) { AddError(TEXT("Failed to parse endpoint")); return; } // Our local socket for sending buffers MockLocalSocket = FTcpSocketBuilder(TEXT("MockSocket.StormSyncTransportTcpServer")) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize); // Force address to be localhost MockEndpoint.Address = FIPv4Address::InternalLoopback; // Create mock server and start listening MockTcpServer = MakeUnique<FStormSyncTransportTcpServer>(MockEndpoint.Address, MockEndpoint.Port, InactiveTimeoutSeconds); if (!MockTcpServer->StartListening()) { AddError(TEXT("StormSyncTransportTcpServer init failure")); } }); It(TEXT("Should be listening for incoming connections"), [this]() { TestTrue(TEXT("IsActive()"), MockTcpServer->IsActive()); TestEqual(TEXT("GetEndpointAddress()"), MockTcpServer->GetEndpointAddress(), FString::Printf(TEXT("127.0.0.1:%d"), MockEndpoint.Port)); }); LatentIt(TEXT("Should handle incoming buffer and notify back when fully received"), [this](const FDoneDelegate& Done) { MockTcpServer->OnReceivedBuffer().AddLambda([this, Done](const FIPv4Endpoint& InEndpoint, const TSharedPtr<FSocket>& InSocket, const FStormSyncBufferPtr& InBuffer) { AddInfo(FString::Printf(TEXT("Received Buffer from %s - Buffer Size: %lld"), *InEndpoint.ToString(), InBuffer->Num())); Done.Execute(); }); const bool bConnectStatus = MockLocalSocket->Connect(MockEndpoint.ToInternetAddr().Get()); TestTrue(TEXT("local socket connect ok"), bConnectStatus); // See if we're writable if (!MockLocalSocket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(2.0))) { AddError(TEXT("Local mock socket not writable")); Done.Execute(); return; } uint32 DummyBufferSize = 1024; TArray<uint8> DummyBuffer; DummyBuffer.Reserve(sizeof(uint32) + DummyBufferSize); // Prepend size to the buffer DummyBuffer.Append(reinterpret_cast<uint8*>(&DummyBufferSize), sizeof(uint32)); DummyBuffer.AddUninitialized(DummyBufferSize); AddInfo(FString::Printf(TEXT("About to send to buffer of size %d to %s"), DummyBuffer.Num(), *MockEndpoint.ToString())); int32 BytesSent = 0; if (!MockLocalSocket->Send(DummyBuffer.GetData(), DummyBuffer.Num(), BytesSent)) { AddError(TEXT("Local mock socket failed to send dummy buffer")); Done.Execute(); } }); AfterEach([this]() { MockTcpServer->OnReceivedBuffer().RemoveAll(this); MockTcpServer.Reset(); }); })
```

<a id="sym-907053"></a>

## END_DEFINE_SPEC::__anonc63b574c0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anonc63b574c0102()
```

Лямбда AST · строки 25–101

```
24 Захват лямбды — [this]
26 Вызывает BeforeEach([this]() { const FString ServerEndpoint = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(); const uint32 InactiveTimeoutSeconds = GetDefault<UStormSyncTransportSettings>()->GetInactiveTimeoutSeconds(); if (!FIPv4Endpoint::Parse(ServerEndpoint, MockEndpoint)) { AddError(TEXT("Failed to parse endpoint")); return; } // Our local socket for sending buffers MockLocalSocket = FTcpSocketBuilder(TEXT("MockSocket.StormSyncTransportTcpServer")) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize); // Force address to be localhost MockEndpoint.Address = FIPv4Address::InternalLoopback; // Create mock server and start listening MockTcpServer = MakeUnique<FStormSyncTransportTcpServer>(MockEndpoint.Address, MockEndpoint.Port, InactiveTimeoutSeconds); if (!MockTcpServer->StartListening()) { AddError(TEXT("StormSyncTransportTcpServer init failure")); } })
53 Вызывает It(TEXT("Should be listening for incoming connections"), [this]() { TestTrue(TEXT("IsActive()"), MockTcpServer->IsActive()); TestEqual(TEXT("GetEndpointAddress()"), MockTcpServer->GetEndpointAddress(), FString::Printf(TEXT("127.0.0.1:%d"), MockEndpoint.Port)); })
59 Вызывает LatentIt(TEXT("Should handle incoming buffer and notify back when fully received"), [this](const FDoneDelegate& Done) { MockTcpServer->OnReceivedBuffer().AddLambda([this, Done](const FIPv4Endpoint& InEndpoint, const TSharedPtr<FSocket>& InSocket, const FStormSyncBufferPtr& InBuffer) { AddInfo(FString::Printf(TEXT("Received Buffer from %s - Buffer Size: %lld"), *InEndpoint.ToString(), InBuffer->Num())); Done.Execute(); }); const bool bConnectStatus = MockLocalSocket->Connect(MockEndpoint.ToInternetAddr().Get()); TestTrue(TEXT("local socket connect ok"), bConnectStatus); // See if we're writable if (!MockLocalSocket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(2.0))) { AddError(TEXT("Local mock socket not writable")); Done.Execute(); return; } uint32 DummyBufferSize = 1024; TArray<uint8> DummyBuffer; DummyBuffer.Reserve(sizeof(uint32) + DummyBufferSize); // Prepend size to the buffer DummyBuffer.Append(reinterpret_cast<uint8*>(&DummyBufferSize), sizeof(uint32)); DummyBuffer.AddUninitialized(DummyBufferSize); AddInfo(FString::Printf(TEXT("About to send to buffer of size %d to %s"), DummyBuffer.Num(), *MockEndpoint.ToString())); int32 BytesSent = 0; if (!MockLocalSocket->Send(DummyBuffer.GetData(), DummyBuffer.Num(), BytesSent)) { AddError(TEXT("Local mock socket failed to send dummy buffer")); Done.Execute(); } })
96 Вызывает AfterEach([this]() { MockTcpServer->OnReceivedBuffer().RemoveAll(this); MockTcpServer.Reset(); })
```

<a id="sym-907054"></a>

## END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 27 · function

```
END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0202()
```

Лямбда AST · строки 27–51

```
26 Захват лямбды — [this]
28 Объявляет — const FString ServerEndpoint = GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint();
29 Объявляет — const uint32 InactiveTimeoutSeconds = GetDefault<UStormSyncTransportSettings>()->GetInactiveTimeoutSeconds();
31 Если (!FIPv4Endpoint::Parse(ServerEndpoint, MockEndpoint))
33   Вызывает AddError(TEXT("Failed to parse endpoint"))
34   Завершает вызов без значения
38 Записывает в MockLocalSocket значение FTcpSocketBuilder(TEXT("MockSocket.StormSyncTransportTcpServer")) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize)
43 Записывает в MockEndpoint.Address значение FIPv4Address::InternalLoopback
46 Записывает в MockTcpServer значение MakeUnique<FStormSyncTransportTcpServer>(MockEndpoint.Address, MockEndpoint.Port, InactiveTimeoutSeconds)
47 Если (!MockTcpServer->StartListening())
49   Вызывает AddError(TEXT("StormSyncTransportTcpServer init failure"))
```

<a id="sym-907055"></a>

## END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0302()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [this]
55 Вызывает TestTrue(TEXT("IsActive()"), MockTcpServer->IsActive())
56 Вызывает TestEqual(TEXT("GetEndpointAddress()"), MockTcpServer->GetEndpointAddress(), FString::Printf(TEXT("127.0.0.1:%d"), MockEndpoint.Port))
```

<a id="sym-907056"></a>

## END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 60 · function

```
END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0402(const FDoneDelegate& Done)
```

Лямбда AST · строки 60–94

```
59 Захват лямбды — [this]
61 Вызывает MockTcpServer->OnReceivedBuffer().AddLambda([this, Done](const FIPv4Endpoint& InEndpoint, const TSharedPtr<FSocket>& InSocket, const FStormSyncBufferPtr& InBuffer) { AddInfo(FString::Printf(TEXT("Received Buffer from %s - Buffer Size: %lld"), *InEndpoint.ToString(), InBuffer->Num())); Done.Execute(); })
67 Объявляет — const bool bConnectStatus = MockLocalSocket->Connect(MockEndpoint.ToInternetAddr().Get());
68 Вызывает TestTrue(TEXT("local socket connect ok"), bConnectStatus)
71 Если (!MockLocalSocket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(2.0)))
73   Вызывает AddError(TEXT("Local mock socket not writable"))
74   Вызывает Done.Execute()
75   Завершает вызов без значения
78 Объявляет — uint32 DummyBufferSize = 1024;
79 Объявляет — TArray<uint8> DummyBuffer;
80 Вызывает DummyBuffer.Reserve(sizeof(uint32) + DummyBufferSize)
83 Вызывает DummyBuffer.Append(reinterpret_cast<uint8*>(&DummyBufferSize), sizeof(uint32))
84 Вызывает DummyBuffer.AddUninitialized(DummyBufferSize)
86 Вызывает AddInfo(FString::Printf(TEXT("About to send to buffer of size %d to %s"), DummyBuffer.Num(), *MockEndpoint.ToString()))
88 Объявляет — int32 BytesSent = 0;
89 Если (!MockLocalSocket->Send(DummyBuffer.GetData(), DummyBuffer.Num(), BytesSent))
91   Вызывает AddError(TEXT("Local mock socket failed to send dummy buffer"))
92   Вызывает Done.Execute()
```

<a id="sym-907057"></a>

## END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0402::__anonc63b574c0502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0402::__anonc63b574c0502(const FIPv4Endpoint& InEndpoint, const TSharedPtr<FSocket>& InSocket, const FStormSyncBufferPtr& InBuffer)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [this, Done]
63 Вызывает AddInfo(FString::Printf(TEXT("Received Buffer from %s - Buffer Size: %lld"), *InEndpoint.ToString(), InBuffer->Num()))
64 Вызывает Done.Execute()
```

<a id="sym-907058"></a>

## END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Tests/StormSyncTransportTcpServer.spec.cpp, строка 97 · function

```
END_DEFINE_SPEC::__anonc63b574c0102::__anonc63b574c0602()
```

Лямбда AST · строки 97–100

```
96 Захват лямбды — [this]
98 Вызывает MockTcpServer->OnReceivedBuffer().RemoveAll(this)
99 Вызывает MockTcpServer.Reset()
```

<a id="sym-907059"></a>

## IStormSyncTransportServerLocalEndpoint::GetTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerLocalEndpoint.h, строка 14 · prototype

```
FString IStormSyncTransportServerLocalEndpoint::GetTcpServerEndpointAddress() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907060"></a>

## IStormSyncTransportServerLocalEndpoint::IsTcpServerActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerLocalEndpoint.h, строка 17 · prototype

```
bool IStormSyncTransportServerLocalEndpoint::IsTcpServerActive() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907061"></a>

## IStormSyncTransportServerLocalEndpoint::StartTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerLocalEndpoint.h, строка 20 · prototype

```
bool IStormSyncTransportServerLocalEndpoint::StartTcpListener(const FIPv4Endpoint & InEndpoint)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907062"></a>

## IStormSyncTransportServerLocalEndpoint::StartTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerLocalEndpoint.h, строка 23 · prototype

```
bool IStormSyncTransportServerLocalEndpoint::StartTcpListener()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907063"></a>

## IStormSyncTransportServerModule::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 20 · function

```
IStormSyncTransportServerModule & IStormSyncTransportServerModule::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static const FName ModuleName = "StormSyncTransportServer";
23 Возвращает FModuleManager::LoadModuleChecked<IStormSyncTransportServerModule>(ModuleName)
```

<a id="sym-907064"></a>

## IStormSyncTransportServerModule::IsAvailable

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 31 · function

```
bool IStormSyncTransportServerModule::IsAvailable()
```

AST · строки 31–35

```
33 Объявляет — static const FName ModuleName = "StormSyncTransportServer";
34 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-907065"></a>

## IStormSyncTransportServerModule::StartDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 42 · prototype

```
void IStormSyncTransportServerModule::StartDiscoveryManager()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907066"></a>

## IStormSyncTransportServerModule::StartServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 48 · prototype

```
void IStormSyncTransportServerModule::StartServerEndpoint(const FString & InEndpointFriendlyName)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907067"></a>

## IStormSyncTransportServerModule::CreateServerLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 54 · prototype

```
TSharedPtr<IStormSyncTransportServerLocalEndpoint> IStormSyncTransportServerModule::CreateServerLocalEndpoint(const FString & InEndpointFriendlyName) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907068"></a>

## IStormSyncTransportServerModule::GetServerEndpointMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 57 · prototype

```
FString IStormSyncTransportServerModule::GetServerEndpointMessageAddressId() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907069"></a>

## IStormSyncTransportServerModule::GetDiscoveryManagerMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 60 · prototype

```
FString IStormSyncTransportServerModule::GetDiscoveryManagerMessageAddressId() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907070"></a>

## IStormSyncTransportServerModule::GetHeartbeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 63 · prototype

```
FStormSyncHeartbeatEmitter & IStormSyncTransportServerModule::GetHeartbeatEmitter() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907071"></a>

## IStormSyncTransportServerModule::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 66 · prototype

```
bool IStormSyncTransportServerModule::IsRunning() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907072"></a>

## IStormSyncTransportServerModule::GetServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Public/IStormSyncTransportServerModule.h, строка 69 · prototype

```
bool IStormSyncTransportServerModule::GetServerStatus(FText & OutStatusText) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907073"></a>

## FStormSyncAvaSyncProvider::FStormSyncAvaSyncProvider

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 15 · function

```
FStormSyncAvaSyncProvider::FStormSyncAvaSyncProvider()
```

Передаёт управление FStormSyncCoreDelegates::OnPakAssetExtracted.AddRaw с аргументами this, &FStormSyncAvaSyncProvider::OnPakAssetExtracted. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FStormSyncCoreDelegates::OnPakAssetExtracted.AddRaw(this, &FStormSyncAvaSyncProvider::OnPakAssetExtracted)
```

<a id="sym-907074"></a>

## FStormSyncAvaSyncProvider::~FStormSyncAvaSyncProvider

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 20 · function

```
FStormSyncAvaSyncProvider::~FStormSyncAvaSyncProvider()
```

Передаёт управление FStormSyncCoreDelegates::OnPakAssetExtracted.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FStormSyncCoreDelegates::OnPakAssetExtracted.RemoveAll(this)
```

<a id="sym-907075"></a>

## FStormSyncAvaSyncProvider::GetName

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 25 · function

```
FName FStormSyncAvaSyncProvider::GetName() const
```

Возвращает результат TEXT с аргументами "StormSyncAvaSyncProvider". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("StormSyncAvaSyncProvider")
```

<a id="sym-907076"></a>

## FStormSyncAvaSyncProvider::SyncToAll

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 30 · function

```
void FStormSyncAvaSyncProvider::SyncToAll(const TArray<FName> & InPackageNames)
```

AST · строки 30–36

```
32 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::SyncToAll InPackageNames: %d", InPackageNames.Num())
34 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
35 Вызывает IStormSyncTransportClientModule::Get().SynchronizePackages(PackageDescriptor, InPackageNames)
```

<a id="sym-907077"></a>

## FStormSyncAvaSyncProvider::PushToRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 38 · function

```
void FStormSyncAvaSyncProvider::PushToRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncResponse & DoneDelegate)
```

AST · строки 38–71

```
40 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::PushToRemote InRemoteName: %ls, InPackageNames: %d", *InRemoteName, InPackageNames.Num())
42 Объявляет — FText ErrorText;
43 Объявляет — FMessageAddress MessageAddress;
45 Если (!GetAddressFromUserData(InRemoteName, UE::StormSync::AvaBridgeCommon::StormSyncClientAddressKey, MessageAddress, &ErrorText))
47   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "FStormSyncAvaSyncProvider::PushToRemote - %ls", *ErrorText.ToString())
48   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(ErrorText))
49   Завершает вызов без значения
52 Объявляет — const FOnStormSyncPushComplete Delegate = FOnStormSyncPushComplete::CreateLambda([DoneDelegate](const TSharedPtr<FStormSyncTransportPushResponse>& Response) { if (!Response.IsValid()) { DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_PushInvalidResponse", "Received invalid shared ptr response"))); return; } UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::PushToRemote - Response: %ls", *Response->ToString()); if (DoneDelegate.IsBound()) { FAvaMediaSyncResponse SyncResponse = ConvertSyncResponse(Response); DoneDelegate.Execute(MakeShared<FAvaMediaSyncResponse>(SyncResponse)); } });
69 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
70 Вызывает IStormSyncTransportClientModule::Get().PushPackages(PackageDescriptor, InPackageNames, MessageAddress, Delegate)
```

<a id="sym-907078"></a>

## FStormSyncAvaSyncProvider::PushToRemote::__anon13f02aa60102

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 53 · function

```
FStormSyncAvaSyncProvider::PushToRemote::__anon13f02aa60102(const TSharedPtr<FStormSyncTransportPushResponse>& Response)
```

Лямбда AST · строки 53–67

```
52 Захват лямбды — [DoneDelegate]
54 Если (!Response.IsValid())
56   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_PushInvalidResponse", "Received invalid shared ptr response")))
57   Завершает вызов без значения
60 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::PushToRemote - Response: %ls", *Response->ToString())
62 Если (DoneDelegate.IsBound())
64   Объявляет — FAvaMediaSyncResponse SyncResponse = ConvertSyncResponse(Response);
65   Вызывает DoneDelegate.Execute(MakeShared<FAvaMediaSyncResponse>(SyncResponse))
```

<a id="sym-907079"></a>

## FStormSyncAvaSyncProvider::PullFromRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 73 · function

```
void FStormSyncAvaSyncProvider::PullFromRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncResponse & DoneDelegate)
```

AST · строки 73–106

```
75 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::PullFromRemote InRemoteName: %ls, InPackageNames: %d", *InRemoteName, InPackageNames.Num())
77 Объявляет — FText ErrorText;
78 Объявляет — FMessageAddress MessageAddress;
80 Если (!GetAddressFromUserData(InRemoteName, UE::StormSync::AvaBridgeCommon::StormSyncClientAddressKey, MessageAddress, &ErrorText))
82   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "FStormSyncAvaSyncProvider::PullFromRemote - %ls", *ErrorText.ToString())
83   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(ErrorText))
84   Завершает вызов без значения
87 Объявляет — const FOnStormSyncPullComplete Delegate = FOnStormSyncPullComplete::CreateLambda([DoneDelegate](const TSharedPtr<FStormSyncTransportPullResponse>& Response) { if (!Response.IsValid()) { DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_PullInvalidResponse", "Received invalid shared ptr response"))); return; } UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::PullFromRemote - Response: %ls", *Response->ToString()); if (DoneDelegate.IsBound()) { FAvaMediaSyncResponse SyncResponse = ConvertSyncResponse(Response); DoneDelegate.Execute(MakeShared<FAvaMediaSyncResponse>(SyncResponse)); } });
104 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
105 Вызывает IStormSyncTransportClientModule::Get().PullPackages(PackageDescriptor, InPackageNames, MessageAddress, Delegate)
```

<a id="sym-907080"></a>

## FStormSyncAvaSyncProvider::PullFromRemote::__anon13f02aa60202

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 88 · function

```
FStormSyncAvaSyncProvider::PullFromRemote::__anon13f02aa60202(const TSharedPtr<FStormSyncTransportPullResponse>& Response)
```

Лямбда AST · строки 88–102

```
87 Захват лямбды — [DoneDelegate]
89 Если (!Response.IsValid())
91   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_PullInvalidResponse", "Received invalid shared ptr response")))
92   Завершает вызов без значения
95 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::PullFromRemote - Response: %ls", *Response->ToString())
97 Если (DoneDelegate.IsBound())
99   Объявляет — FAvaMediaSyncResponse SyncResponse = ConvertSyncResponse(Response);
100   Вызывает DoneDelegate.Execute(MakeShared<FAvaMediaSyncResponse>(SyncResponse))
```

<a id="sym-907081"></a>

## FStormSyncAvaSyncProvider::CompareWithRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 108 · function

```
void FStormSyncAvaSyncProvider::CompareWithRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncCompareResponse & DoneDelegate)
```

AST · строки 108–141

```
110 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::CompareWithRemote InRemoteName: %ls, InPackageNames: %d", *InRemoteName, InPackageNames.Num())
112 Объявляет — const bool bIsClient = IsPlaybackClient();
113 Объявляет — const bool bIsServer = IsPlaybackServer();
114 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "\t bIsClient: %ls, bIsServer: %ls", bIsClient ? TEXT("true") : TEXT("false"), bIsServer ? TEXT("true") : TEXT("false"))
117 Если (InRemoteName.IsEmpty())
119   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_TypeError_EmptyRemoteName", "Compare with remote called with an empty remote name")))
120   Завершает вызов без значения
123 Если (InPackageNames.IsEmpty())
125   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_TypeError_EmptyPackageNames", "Compare with remote called with an empty list of package names")))
126   Завершает вызов без значения
129 Объявляет — FText ErrorText;
130 Объявляет — FMessageAddress MessageAddress;
132 Если (!GetAddressFromUserData(InRemoteName, UE::StormSync::AvaBridgeCommon::StormSyncClientAddressKey, MessageAddress, &ErrorText))
134   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "FStormSyncAvaSyncProvider::CompareWithRemote - %ls", *ErrorText.ToString())
135   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(ErrorText))
136   Завершает вызов без значения
140 Вызывает CompareWith(MessageAddress, InPackageNames, DoneDelegate)
```

<a id="sym-907082"></a>

## FStormSyncAvaSyncProvider::GetOnAvaSyncPackageModified

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 143 · function

```
FOnAvaMediaSyncPackageModified & FStormSyncAvaSyncProvider::GetOnAvaSyncPackageModified()
```

Границы Ctags · строки 143–146

```
145 Возвращает OnAvaSyncPackageModified
```

<a id="sym-907083"></a>

## FStormSyncAvaSyncProvider::CompareWith

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 148 · function

```
void FStormSyncAvaSyncProvider::CompareWith(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncCompareResponse & DoneDelegate)
```

AST · строки 148–176

```
150 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::CompareWith InPackageNames: %d (Remote Address: %ls)", InPackageNames.Num(), *InRemoteAddress.ToString())
152 Перебор — for (const FName& PackageName : InPackageNames)
154   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "\t PackageNames: %ls", *PackageName.ToString())
157 Вызывает IStormSyncTransportClientModule::Get().RequestPackagesStatus(InRemoteAddress, InPackageNames, FOnStormSyncRequestStatusComplete::CreateLambda([DoneDelegate](const TSharedPtr<FStormSyncTransportStatusResponse>& Response) { if (!Response.IsValid()) { DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_CompareInvalidResponse", "Received invalid shared ptr response"))); return; } UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::CompareWith - Response: %ls", *Response->ToString()); if (DoneDelegate.IsBound()) { FAvaMediaSyncCompareResponse CompareResponse; CompareResponse.Status = EAvaMediaSyncResponseResult::Success; CompareResponse.ConnectionInfo = ConvertConnectionInfo(Response->ConnectionInfo); CompareResponse.bNeedsSynchronization = Response->bNeedsSynchronization; DoneDelegate.Execute(MakeShared<FAvaMediaSyncCompareResponse>(CompareResponse)); } }))
```

<a id="sym-907084"></a>

## FStormSyncAvaSyncProvider::CompareWith::__anon13f02aa60302

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 158 · function

```
FStormSyncAvaSyncProvider::CompareWith::__anon13f02aa60302(const TSharedPtr<FStormSyncTransportStatusResponse>& Response)
```

Лямбда AST · строки 158–175

```
157 Захват лямбды — [DoneDelegate]
159 Если (!Response.IsValid())
161   Вызывает DoneDelegate.ExecuteIfBound(CreateErrorResponse(LOCTEXT("Error_CompareInvalidResponse", "Received invalid shared ptr response")))
162   Завершает вызов без значения
165 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::CompareWith - Response: %ls", *Response->ToString())
167 Если (DoneDelegate.IsBound())
169   Объявляет — FAvaMediaSyncCompareResponse CompareResponse;
170   Записывает в CompareResponse.Status значение EAvaMediaSyncResponseResult::Success
171   Записывает в CompareResponse.ConnectionInfo значение ConvertConnectionInfo(Response->ConnectionInfo)
172   Записывает в CompareResponse.bNeedsSynchronization значение Response->bNeedsSynchronization
173   Вызывает DoneDelegate.Execute(MakeShared<FAvaMediaSyncCompareResponse>(CompareResponse))
```

<a id="sym-907085"></a>

## FStormSyncAvaSyncProvider::OnPakAssetExtracted

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 178 · function

```
void FStormSyncAvaSyncProvider::OnPakAssetExtracted(const FName & InPackageName,const FString & InDestFilepath)
```

Передаёт управление OnAvaSyncPackageModified.Broadcast с аргументами InPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает OnAvaSyncPackageModified.Broadcast(InPackageName)
```

<a id="sym-907086"></a>

## FStormSyncAvaSyncProvider::GetAddressFromUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 183 · function

```
bool FStormSyncAvaSyncProvider::GetAddressFromUserData(const FString & InRemoteName,const FString & InUserDataKey,FMessageAddress & OutAddress,FText * OutErrorMessage)
```

AST · строки 183–217

```
185 Объявляет — const bool bIsClient = IsPlaybackClient();
186 Объявляет — const bool bIsServer = IsPlaybackServer();
188 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaSyncProvider::GetAddressFromUserData InRemoteName: %ls, bIsClient: %ls, bIsServer: %ls", *InRemoteName, bIsClient ? TEXT("true") : TEXT("false"), bIsServer ? TEXT("true") : TEXT("false") )
196 Если (bIsClient)
199   Возвращает GetAddressFromServerUserData(InRemoteName, InUserDataKey, OutAddress, OutErrorMessage)
202 Если (bIsServer)
204   Возвращает GetAddressFromClientUserData(InRemoteName, InUserDataKey, OutAddress, OutErrorMessage)
208 Если (OutErrorMessage)
210   Записывает в *OutErrorMessage значение LOCTEXT("Error_NoClientOrServer", "Local editor instance is not a valid client or server (not started)")
213 Объявляет — FMessageAddress Address;
214 Вызывает Address.Invalidate()
215 Записывает в OutAddress значение Address
216 Возвращает false
```

<a id="sym-907087"></a>

## FStormSyncAvaSyncProvider::GetAddressFromServerUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 219 · function

```
bool FStormSyncAvaSyncProvider::GetAddressFromServerUserData(const FString & InServerName,const FString & InUserDataKey,FMessageAddress & OutAddress,FText * OutErrorMessage)
```

AST · строки 219–246

```
221 Если (!IAvaMediaModule::Get().IsPlaybackClientStarted())
223   Если (OutErrorMessage)
225     Записывает в *OutErrorMessage значение LOCTEXT("Error_ReadingServerData_ClientNotStarted", "Trying to read server data from client but client is not started")
227   Возвращает false
230 Объявляет — const IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
231 Объявляет — const FString AddressId = PlaybackClient.GetServerUserData(InServerName, InUserDataKey);
232 Если (AddressId.IsEmpty())
234   Если (OutErrorMessage)
236     Записывает в *OutErrorMessage значение FText::Format( LOCTEXT("Error_ReadingServerData_Empty", "Server user data Address Id is empty (ServerName: {0}, Key: {1})"), FText::FromString(InServerName), FText::FromString(InUserDataKey) )
242   Возвращает false
245 Возвращает FMessageAddress::Parse(AddressId, OutAddress)
```

<a id="sym-907088"></a>

## FStormSyncAvaSyncProvider::GetAddressFromClientUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 248 · function

```
bool FStormSyncAvaSyncProvider::GetAddressFromClientUserData(const FString & InClientName,const FString & InUserDataKey,FMessageAddress & OutAddress,FText * OutErrorMessage)
```

AST · строки 248–285

```
250 Если (!IAvaMediaModule::Get().IsPlaybackServerStarted())
252   Если (OutErrorMessage)
254     Записывает в *OutErrorMessage значение LOCTEXT("Error_ReadingClientData_ServerNotStarted", "Trying to read client data from server but server is not started")
256   Возвращает false
259 Объявляет — const IAvaPlaybackServer* PlaybackServer = IAvaMediaModule::Get().GetPlaybackServer();
261 Если (!PlaybackServer)
263   Если (OutErrorMessage)
265     Записывает в *OutErrorMessage значение LOCTEXT("Error_ReadingClientData_InvalidPlaybackServer", "Trying to read client data from server but server is not valid")
267   Возвращает false
270 Объявляет — const FString AddressId = PlaybackServer->GetClientUserData(InClientName, InUserDataKey);
271 Если (AddressId.IsEmpty())
273   Если (OutErrorMessage)
275     Записывает в *OutErrorMessage значение FText::Format( LOCTEXT("Error_ReadingClientData_Empty", "Client user data Address Id is empty (ClientName: {0}, Key: {1})"), FText::FromString(InClientName), FText::FromString(InUserDataKey) )
281   Возвращает false
284 Возвращает FMessageAddress::Parse(AddressId, OutAddress)
```

<a id="sym-907089"></a>

## FStormSyncAvaSyncProvider::IsPlaybackServer

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 287 · function

```
bool FStormSyncAvaSyncProvider::IsPlaybackServer()
```

AST · строки 287–290

```
289 Возвращает IAvaMediaModule::Get().IsPlaybackServerStarted()
```

<a id="sym-907090"></a>

## FStormSyncAvaSyncProvider::IsPlaybackClient

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 292 · function

```
bool FStormSyncAvaSyncProvider::IsPlaybackClient()
```

AST · строки 292–295

```
294 Возвращает IAvaMediaModule::Get().IsPlaybackClientStarted()
```

<a id="sym-907091"></a>

## FStormSyncAvaSyncProvider::CreateErrorResponse

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 297 · function

```
TSharedPtr<FAvaMediaSyncCompareResponse> FStormSyncAvaSyncProvider::CreateErrorResponse(const FText & InText)
```

AST · строки 297–303

```
299 Объявляет — FAvaMediaSyncCompareResponse Response;
300 Записывает в Response.Status значение EAvaMediaSyncResponseResult::Error
301 Записывает в Response.ErrorText значение InText
302 Возвращает MakeShared<FAvaMediaSyncCompareResponse>(Response)
```

<a id="sym-907092"></a>

## FStormSyncAvaSyncProvider::ConvertSyncResponse

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 305 · function

```
FAvaMediaSyncResponse FStormSyncAvaSyncProvider::ConvertSyncResponse(const TSharedPtr<FStormSyncTransportSyncResponse> & InResponse)
```

AST · строки 305–323

```
307 Вызывает check(InResponse.IsValid())
309 Объявляет — FAvaMediaSyncResponse AvaSyncResponse;
310 Если (InResponse->Status == EStormSyncResponseResult::Success)
312   Записывает в AvaSyncResponse.Status значение EAvaMediaSyncResponseResult::Success
313   Записывает в AvaSyncResponse.StatusText значение InResponse->StatusText
315 Иначе
315   Если (InResponse->Status == EStormSyncResponseResult::Error)
317     Записывает в AvaSyncResponse.Status значение EAvaMediaSyncResponseResult::Error
318     Записывает в AvaSyncResponse.ErrorText значение InResponse->StatusText
321 Записывает в AvaSyncResponse.ConnectionInfo значение ConvertConnectionInfo(InResponse->ConnectionInfo)
322 Возвращает AvaSyncResponse
```

<a id="sym-907093"></a>

## FStormSyncAvaSyncProvider::ConvertConnectionInfo

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 325 · function

```
FAvaMediaSyncConnectionInfo FStormSyncAvaSyncProvider::ConvertConnectionInfo(const FStormSyncConnectionInfo & InConnectionInfo)
```

AST · строки 325–338

```
327 Объявляет — FAvaMediaSyncConnectionInfo ConnectionInfo;
328 Записывает в ConnectionInfo.EngineVersion значение InConnectionInfo.EngineVersion
329 Записывает в ConnectionInfo.InstanceId значение InConnectionInfo.InstanceId
330 Записывает в ConnectionInfo.SessionId значение InConnectionInfo.SessionId
331 Записывает в ConnectionInfo.HostName значение InConnectionInfo.HostName
332 Записывает в ConnectionInfo.ProjectName значение InConnectionInfo.ProjectName
333 Записывает в ConnectionInfo.ProjectDir значение InConnectionInfo.ProjectDir
336 Записывает в ConnectionInfo.InstanceType значение ConvertInstanceType(InConnectionInfo.InstanceType)
337 Возвращает ConnectionInfo
```

<a id="sym-907094"></a>

## FStormSyncAvaSyncProvider::ConvertInstanceType

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.cpp, строка 340 · function

```
EAvaMediaSyncEngineType FStormSyncAvaSyncProvider::ConvertInstanceType(const EStormSyncEngineType InInstanceType)
```

AST · строки 340–369

```
342 Объявляет — EAvaMediaSyncEngineType Result;
343 Выбор ветви — switch (InInstanceType)
345   Ветка EStormSyncEngineType::Server
346     Записывает в Result значение EAvaMediaSyncEngineType::Server
347     Выходит из ближайшего цикла или switch — break;
348   Ветка EStormSyncEngineType::Commandlet
349     Записывает в Result значение EAvaMediaSyncEngineType::Commandlet
350     Выходит из ближайшего цикла или switch — break;
351   Ветка EStormSyncEngineType::Editor
352     Записывает в Result значение EAvaMediaSyncEngineType::Editor
353     Выходит из ближайшего цикла или switch — break;
354   Ветка EStormSyncEngineType::Game
355     Записывает в Result значение EAvaMediaSyncEngineType::Game
356     Выходит из ближайшего цикла или switch — break;
357   Ветка EStormSyncEngineType::Other
358     Записывает в Result значение EAvaMediaSyncEngineType::Other
359     Выходит из ближайшего цикла или switch — break;
360   Ветка EStormSyncEngineType::Unknown
361     Записывает в Result значение EAvaMediaSyncEngineType::Unknown
362     Выходит из ближайшего цикла или switch — break;
363   Ветка default
364     Записывает в Result значение EAvaMediaSyncEngineType::Unknown
365     Выходит из ближайшего цикла или switch — break;
368 Возвращает Result
```

<a id="sym-907095"></a>

## FStormSyncAvaSyncProvider::FStormSyncAvaSyncProvider

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 21 · prototype

```
FStormSyncAvaSyncProvider::FStormSyncAvaSyncProvider()
```

[Разбор связанной реализации](symbols-0908.md#sym-907073)

<a id="sym-907096"></a>

## FStormSyncAvaSyncProvider::GetName

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 25 · prototype

```
FName FStormSyncAvaSyncProvider::GetName() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907075)

Комментарий исходника

```
~ Begin IAvaMediaSyncProvider interface
```

<a id="sym-907097"></a>

## FStormSyncAvaSyncProvider::SyncToAll

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 26 · prototype

```
void FStormSyncAvaSyncProvider::SyncToAll(const TArray<FName> & InPackageNames)
```

[Разбор связанной реализации](symbols-0908.md#sym-907076)

<a id="sym-907098"></a>

## FStormSyncAvaSyncProvider::PushToRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 27 · prototype

```
void FStormSyncAvaSyncProvider::PushToRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncResponse & DoneDelegate)
```

[Разбор связанной реализации](symbols-0908.md#sym-907077)

<a id="sym-907099"></a>

## FStormSyncAvaSyncProvider::PullFromRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 28 · prototype

```
void FStormSyncAvaSyncProvider::PullFromRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncResponse & DoneDelegate)
```

[Разбор связанной реализации](symbols-0908.md#sym-907079)

<a id="sym-907100"></a>

## FStormSyncAvaSyncProvider::CompareWithRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 29 · prototype

```
void FStormSyncAvaSyncProvider::CompareWithRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncCompareResponse & DoneDelegate)
```

[Разбор связанной реализации](symbols-0908.md#sym-907081)

<a id="sym-907101"></a>

## FStormSyncAvaSyncProvider::GetOnAvaSyncPackageModified

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 30 · prototype

```
FOnAvaMediaSyncPackageModified & FStormSyncAvaSyncProvider::GetOnAvaSyncPackageModified()
```

[Разбор связанной реализации](symbols-0908.md#sym-907082)

<a id="sym-907102"></a>

## FStormSyncAvaSyncProvider::CompareWith

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 35 · prototype

```
void FStormSyncAvaSyncProvider::CompareWith(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncCompareResponse & DoneDelegate)
```

[Разбор связанной реализации](symbols-0908.md#sym-907083)

Комментарий исходника

```
Low lvl API using direct message address destination
```

<a id="sym-907103"></a>

## FStormSyncAvaSyncProvider::OnPakAssetExtracted

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 41 · prototype

```
void FStormSyncAvaSyncProvider::OnPakAssetExtracted(const FName & InPackageName,const FString & InDestFilepath)
```

[Разбор связанной реализации](symbols-0908.md#sym-907085)

Комментарий исходника

```
Handler called when a file is extracted from an incoming storm sync pak
and relay to the OnAvaSyncPackageModified event
```

<a id="sym-907104"></a>

## FStormSyncAvaSyncProvider::GetAddressFromUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 56 · prototype

```
bool FStormSyncAvaSyncProvider::GetAddressFromUserData(const FString & InRemoteName,const FString & InUserDataKey,FMessageAddress & OutAddress,FText * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0908.md#sym-907086)

Комментарий исходника

```
Helper to get either client or server user data depending on local playback client / server state

eg.

1. If client, we get user data from server
2. If server, we get user data from client
3. In case we are neither a client of server, returns invalid address and false
4. If an instance is both a client and server, the client takes priority and server side is ignored
```

<a id="sym-907105"></a>

## FStormSyncAvaSyncProvider::GetAddressFromServerUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 59 · prototype

```
bool FStormSyncAvaSyncProvider::GetAddressFromServerUserData(const FString & InServerName,const FString & InUserDataKey,FMessageAddress & OutAddress,FText * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0908.md#sym-907087)

Комментарий исходника

```
Helper to get server user data from playback client
```

<a id="sym-907106"></a>

## FStormSyncAvaSyncProvider::GetAddressFromClientUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 62 · prototype

```
bool FStormSyncAvaSyncProvider::GetAddressFromClientUserData(const FString & InClientName,const FString & InUserDataKey,FMessageAddress & OutAddress,FText * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0908.md#sym-907088)

Комментарий исходника

```
Helper to get client user data from playback server
```

<a id="sym-907107"></a>

## FStormSyncAvaSyncProvider::IsPlaybackServer

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 65 · prototype

```
bool FStormSyncAvaSyncProvider::IsPlaybackServer()
```

[Разбор связанной реализации](symbols-0908.md#sym-907089)

Комментарий исходника

```
Returns whether local editor instance has a playback server started
```

<a id="sym-907108"></a>

## FStormSyncAvaSyncProvider::IsPlaybackClient

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 68 · prototype

```
bool FStormSyncAvaSyncProvider::IsPlaybackClient()
```

[Разбор связанной реализации](symbols-0908.md#sym-907090)

Комментарий исходника

```
Returns whether local editor instance has a playback client started
```

<a id="sym-907109"></a>

## FStormSyncAvaSyncProvider::CreateErrorResponse

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 71 · prototype

```
TSharedPtr<FAvaMediaSyncCompareResponse> FStormSyncAvaSyncProvider::CreateErrorResponse(const FText & InText)
```

[Разбор связанной реализации](symbols-0908.md#sym-907091)

Комментарий исходника

```
Helper to create a new error response (used when calling back DoneDelegate to indicate an error)
```

<a id="sym-907110"></a>

## FStormSyncAvaSyncProvider::ConvertSyncResponse

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 74 · prototype

```
FAvaMediaSyncResponse FStormSyncAvaSyncProvider::ConvertSyncResponse(const TSharedPtr<FStormSyncTransportSyncResponse> & InResponse)
```

[Разбор связанной реализации](symbols-0908.md#sym-907092)

Комментарий исходника

```
Helper to convert a FStormSyncTransportSyncResponse struct to the modular feature equivalent
```

<a id="sym-907111"></a>

## FStormSyncAvaSyncProvider::ConvertConnectionInfo

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 77 · prototype

```
FAvaMediaSyncConnectionInfo FStormSyncAvaSyncProvider::ConvertConnectionInfo(const FStormSyncConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0908.md#sym-907093)

Комментарий исходника

```
Helper to convert a FStormSyncConnectionInfo struct to the modular feature equivalent
```

<a id="sym-907112"></a>

## FStormSyncAvaSyncProvider::ConvertInstanceType

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/ModularFeature/StormSyncAvaSyncProvider.h, строка 80 · prototype

```
EAvaMediaSyncEngineType FStormSyncAvaSyncProvider::ConvertInstanceType(const EStormSyncEngineType InInstanceType)
```

[Разбор связанной реализации](symbols-0908.md#sym-907094)

Комментарий исходника

```
Helper to convert instance type enum specific to this implementation to the interface one (for connection info)
```

<a id="sym-907113"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncAvaBridge)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-907114"></a>

## FStormSyncAvaBridgeModule::StartupModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 22 · function

```
void FStormSyncAvaBridgeModule::StartupModule()
```

AST · строки 22–32

```
24 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStormSyncAvaBridgeModule::OnPostEngineInit)
25 Вызывает FStormSyncCoreDelegates::OnStormSyncServerStarted.AddRaw(this, &FStormSyncAvaBridgeModule::OnStormSyncServerStarted)
26 Вызывает FStormSyncCoreDelegates::OnStormSyncServerStopped.AddRaw(this, &FStormSyncAvaBridgeModule::OnStormSyncServerStopped)
29 Записывает в SyncProvider значение MakeUnique<FStormSyncAvaSyncProvider>()
31 Вызывает RegisterConsoleCommands()
```

<a id="sym-907115"></a>

## FStormSyncAvaBridgeModule::ShutdownModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 34 · function

```
void FStormSyncAvaBridgeModule::ShutdownModule()
```

AST · строки 34–47

```
36 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
37 Вызывает FStormSyncCoreDelegates::OnStormSyncServerStarted.RemoveAll(this)
38 Вызывает FStormSyncCoreDelegates::OnStormSyncServerStopped.RemoveAll(this)
40 Вызывает UnregisterConsoleCommands()
43 Если (SyncProvider.IsValid())
45   Вызывает IModularFeatures::Get().UnregisterModularFeature(IAvaMediaSyncProvider::GetModularFeatureName(), SyncProvider.Get())
```

<a id="sym-907116"></a>

## FStormSyncAvaBridgeModule::OnPostEngineInit

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 49 · function

```
void FStormSyncAvaBridgeModule::OnPostEngineInit()
```

AST · строки 49–77

```
51 Если (IAvaMediaModule::IsModuleLoaded())
53   Если (IAvaMediaModule::Get().IsPlaybackServerStarted())
55     Вызывает RegisterUserDataForPlaybackServer()
58   Если (IAvaMediaModule::Get().IsPlaybackClientStarted())
60     Вызывает RegisterUserDataForPlaybackClient()
63   Вызывает IAvaMediaModule::Get().GetOnAvaPlaybackServerStarted().AddStatic(&FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer)
64   Вызывает IAvaMediaModule::Get().GetOnAvaPlaybackClientStarted().AddStatic(&FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient)
67 Если (IStormSyncTransportServerModule::IsAvailable())
69   Вызывает RegisterUserDataForPlaybackServer()
73 Если (SyncProvider.IsValid())
75   Вызывает IModularFeatures::Get().RegisterModularFeature(IAvaMediaSyncProvider::GetModularFeatureName(), SyncProvider.Get())
```

<a id="sym-907117"></a>

## FStormSyncAvaBridgeModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 79 · function

```
void FStormSyncAvaBridgeModule::RegisterConsoleCommands()
```

AST · строки 79–87

```
81 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSyncAvaBridge.Debug.GetUserData"), TEXT("Returns the associated value in Playback Server for ChannelName and Data Key"), FConsoleCommandWithArgsDelegate::CreateStatic(&FStormSyncAvaBridgeModule::ExecuteGetUserData), ECVF_Default ))
```

<a id="sym-907118"></a>

## FStormSyncAvaBridgeModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 89 · function

```
void FStormSyncAvaBridgeModule::UnregisterConsoleCommands()
```

AST · строки 89–97

```
91 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
93   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
96 Вызывает ConsoleCommands.Empty()
```

<a id="sym-907119"></a>

## FStormSyncAvaBridgeModule::ExecuteGetUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 99 · function

```
void FStormSyncAvaBridgeModule::ExecuteGetUserData(const TArray<FString> & Args)
```

AST · строки 99–144

```
101 Объявляет — const FString Arguments = FString::Join(Args, TEXT(" "));
102 Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::ExecuteGetUserData - Args: %ls", *Arguments)
104 Если (!Args.IsValidIndex(0) || Args[0].IsEmpty())
106   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "Missing first parameter \"ChannelName\"")
107   Завершает вызов без значения
110 Если (!Args.IsValidIndex(1) || Args[1].IsEmpty())
112   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "Missing second parameter \"Key\"")
113   Завершает вызов без значения
116 Если (!IAvaMediaModule::IsModuleLoaded())
118   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "Ava Media Module is not available")
119   Завершает вызов без значения
122 Если (!IAvaMediaModule::Get().IsPlaybackClientStarted())
124   Вызывает UE_LOGF(LogStormSyncAvaBridge, Error, "Ava Playback Client stopped")
125   Завершает вызов без значения
128 Объявляет — const FString ChannelName = Args[0];
129 Объявляет — const FString Key = Args[1];
131 Объявляет — TArray<FString> ServerNames = FStormSyncAvaBridgeUtils::GetServerNamesForChannel(ChannelName);
132 Если (ServerNames.IsEmpty())
134   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "Ava Broadcast profile for channel %ls has no remotes", *ChannelName)
135   Завершает вызов без значения
138 Объявляет — const IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
139 Перебор — for (const FString& ServerName : ServerNames)
141   Объявляет — FString ServerValue = PlaybackClient.GetServerUserData(ServerName, Key);
142   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "\t Media Playback Client User Data for server %ls - %ls:%ls", *ServerName, *Key, *ServerValue)
```

<a id="sym-907120"></a>

## FStormSyncAvaBridgeModule::OnStormSyncServerStarted

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 146 · function

```
void FStormSyncAvaBridgeModule::OnStormSyncServerStarted()
```

AST · строки 146–150

```
148 Вызывает UE_LOGF(LogStormSyncAvaBridge, Verbose, "FStormSyncAvaBridgeModule::OnStormSyncServerStarted")
149 Вызывает RegisterUserDataForPlaybackServer()
```

<a id="sym-907121"></a>

## FStormSyncAvaBridgeModule::OnStormSyncServerStopped

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 152 · function

```
void FStormSyncAvaBridgeModule::OnStormSyncServerStopped()
```

AST · строки 152–156

```
154 Вызывает UE_LOGF(LogStormSyncAvaBridge, Verbose, "FStormSyncAvaBridgeModule::OnStormSyncServerStopped")
155 Вызывает RegisterUserDataForPlaybackServer()
```

<a id="sym-907122"></a>

## FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 158 · function

```
void FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer()
```

AST · строки 158–180

```
161 Если (!ValidateModulesAreAvailable())
163   Завершает вызов без значения
166 Если (IAvaPlaybackServer* PlaybackServer = IAvaMediaModule::Get().GetPlaybackServer())
168   Объявляет — const FString StormSyncServerAddress = IStormSyncTransportServerModule::Get().GetServerEndpointMessageAddressId();
169   Объявляет — const FString DiscoveryManagerAddress = IStormSyncTransportServerModule::Get().GetDiscoveryManagerMessageAddressId();
170   Объявляет — const FString StormSyncClientAddress = IStormSyncTransportClientModule::Get().GetClientEndpointMessageAddressId();
172   Вызывает PlaybackServer->SetUserData(UE::StormSync::AvaBridgeCommon::StormSyncServerAddressKey, StormSyncServerAddress)
173   Вызывает PlaybackServer->SetUserData(UE::StormSync::AvaBridgeCommon::StormSyncClientAddressKey, StormSyncClientAddress)
174   Вызывает PlaybackServer->SetUserData(UE::StormSync::AvaBridgeCommon::StormSyncDiscoveryAddressKey, DiscoveryManagerAddress)
176   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer StormSyncServerAddress: %ls", *StormSyncServerAddress)
177   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer StormSyncClientAddress: %ls", *StormSyncClientAddress)
178   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer DiscoveryManagerAddress: %ls", *DiscoveryManagerAddress)
```

<a id="sym-907123"></a>

## FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 182 · function

```
void FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient()
```

AST · строки 182–206

```
185 Если (!ValidateModulesAreAvailable())
187   Завершает вызов без значения
190 Если (IAvaMediaModule::Get().IsPlaybackClientStarted())
192   Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
194   Объявляет — const FString StormSyncServerAddress = IStormSyncTransportServerModule::Get().GetServerEndpointMessageAddressId();
195   Объявляет — const FString DiscoveryManagerAddress = IStormSyncTransportServerModule::Get().GetDiscoveryManagerMessageAddressId();
196   Объявляет — const FString StormSyncClientAddress = IStormSyncTransportClientModule::Get().GetClientEndpointMessageAddressId();
198   Вызывает PlaybackClient.SetUserData(UE::StormSync::AvaBridgeCommon::StormSyncServerAddressKey, StormSyncServerAddress)
199   Вызывает PlaybackClient.SetUserData(UE::StormSync::AvaBridgeCommon::StormSyncClientAddressKey, StormSyncClientAddress)
200   Вызывает PlaybackClient.SetUserData(UE::StormSync::AvaBridgeCommon::StormSyncDiscoveryAddressKey, DiscoveryManagerAddress)
202   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient StormSyncServerAddress: %ls", *StormSyncServerAddress)
203   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient StormSyncClientAddress: %ls", *StormSyncClientAddress)
204   Вызывает UE_LOGF(LogStormSyncAvaBridge, Display, "FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient DiscoveryManagerAddress: %ls", *DiscoveryManagerAddress)
```

<a id="sym-907124"></a>

## FStormSyncAvaBridgeModule::ValidateModulesAreAvailable

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.cpp, строка 208 · function

```
bool FStormSyncAvaBridgeModule::ValidateModulesAreAvailable()
```

AST · строки 208–229

```
210 Если (!IAvaMediaModule::IsModuleLoaded())
212   Вызывает UE_LOGF(LogStormSyncAvaBridge, Warning, "FStormSyncAvaBridgeModule::ValidateModulesAreAvailable - Failed to set user data cause Ava Media Module is not loaded")
213   Возвращает false
216 Если (!IStormSyncTransportServerModule::IsAvailable())
218   Вызывает UE_LOGF(LogStormSyncAvaBridge, Warning, "FStormSyncAvaBridgeModule::ValidateModulesAreAvailable - Failed to set user data cause Storm Sync Server Module is not loaded")
219   Возвращает false
222 Если (!IStormSyncTransportClientModule::IsAvailable())
224   Вызывает UE_LOGF(LogStormSyncAvaBridge, Warning, "FStormSyncAvaBridgeModule::ValidateModulesAreAvailable - Failed to set user data cause Storm Sync Server Client is not loaded")
225   Возвращает false
228 Возвращает true
```

<a id="sym-907125"></a>

## FStormSyncAvaBridgeModule::StartupModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 25 · prototype

```
void FStormSyncAvaBridgeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907114)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-907126"></a>

## FStormSyncAvaBridgeModule::ShutdownModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 26 · prototype

```
void FStormSyncAvaBridgeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907115)

<a id="sym-907127"></a>

## FStormSyncAvaBridgeModule::OnPostEngineInit

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 36 · prototype

```
void FStormSyncAvaBridgeModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0908.md#sym-907116)

Комментарий исходника

```
Updates playback user data when engine is fully loaded to setup storm sync message address ids
```

<a id="sym-907128"></a>

## FStormSyncAvaBridgeModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 39 · prototype

```
void FStormSyncAvaBridgeModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0908.md#sym-907117)

Комментарий исходника

```
Called from StartupModule and sets up console commands for the plugin via IConsoleManager
```

<a id="sym-907129"></a>

## FStormSyncAvaBridgeModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 42 · prototype

```
void FStormSyncAvaBridgeModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0908.md#sym-907118)

Комментарий исходника

```
Called from ShutdownModule and clears out previously registered console commands
```

<a id="sym-907130"></a>

## FStormSyncAvaBridgeModule::ExecuteGetUserData

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 45 · prototype

```
void FStormSyncAvaBridgeModule::ExecuteGetUserData(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0908.md#sym-907119)

Комментарий исходника

```
Console command handler to return associated user data in ava playback server
```

<a id="sym-907131"></a>

## FStormSyncAvaBridgeModule::OnStormSyncServerStarted

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 48 · prototype

```
void FStormSyncAvaBridgeModule::OnStormSyncServerStarted()
```

[Разбор связанной реализации](symbols-0908.md#sym-907120)

Комментарий исходника

```
Updates user data when storm sync server is started
```

<a id="sym-907132"></a>

## FStormSyncAvaBridgeModule::OnStormSyncServerStopped

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 51 · prototype

```
void FStormSyncAvaBridgeModule::OnStormSyncServerStopped()
```

[Разбор связанной реализации](symbols-0908.md#sym-907121)

Комментарий исходника

```
Updates user data when storm sync server is stopped
```

<a id="sym-907133"></a>

## FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 58 · prototype

```
void FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackServer()
```

[Разбор связанной реализации](symbols-0908.md#sym-907122)

Комментарий исходника

```
Actual helper to set the user data for a running playback server.

Sets up Storm Sync Server / Client and Discovery Manager address ids
```

<a id="sym-907134"></a>

## FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 65 · prototype

```
void FStormSyncAvaBridgeModule::RegisterUserDataForPlaybackClient()
```

[Разбор связанной реализации](symbols-0908.md#sym-907123)

Комментарий исходника

```
Actual helper to set the user data for a running playback client.

Sets up Storm Sync Server / Client and Discovery Manager address ids
```

<a id="sym-907135"></a>

## FStormSyncAvaBridgeModule::ValidateModulesAreAvailable

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridge.h, строка 68 · prototype

```
bool FStormSyncAvaBridgeModule::ValidateModulesAreAvailable()
```

[Разбор связанной реализации](symbols-0908.md#sym-907124)

Комментарий исходника

```
Helper ensuring all required modules are loaded available
```

<a id="sym-907136"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridgeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncAvaBridge,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-907137"></a>

## FStormSyncAvaBridgeUtils::GetServerNamesForChannel

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Private/StormSyncAvaBridgeUtils.cpp, строка 6 · function

```
TArray<FString> FStormSyncAvaBridgeUtils::GetServerNamesForChannel(const FString & InChannelName)
```

AST · строки 6–28

```
8 Объявляет — TArray<FString> ServerNames;
10 Если (UAvaBroadcast* Broadcast = UAvaBroadcast::GetBroadcast())
12   Объявляет — const FAvaBroadcastOutputChannel Channel = Broadcast->GetCurrentProfile().GetChannel(FName(*InChannelName));
13   Если (Channel.IsValidChannel())
15     Объявляет — TArray<UMediaOutput*> Outputs = Channel.GetMediaOutputs();
16     Перебор — for (const UMediaOutput* Output : Outputs)
18       Объявляет — FAvaBroadcastMediaOutputInfo OutputInfo = Channel.GetMediaOutputInfo(Output);
19       Если (OutputInfo.IsValid() && OutputInfo.IsRemote())
21         Вызывает ServerNames.Add(OutputInfo.ServerName)
27 Возвращает ServerNames
```

<a id="sym-907138"></a>

## FStormSyncAvaBridgeUtils::GetServerNamesForChannel

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/Public/StormSyncAvaBridgeUtils.h, строка 12 · prototype

```
TArray<FString> FStormSyncAvaBridgeUtils::GetServerNamesForChannel(const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0908.md#sym-907137)

Комментарий исходника

```
Returns the list of Ava Playback Server nmes for a given channel
```

<a id="sym-907139"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaBridgeEditor.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncAvaBridgeEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-907140"></a>

## FStormSyncAvaBridgeEditorModule::StartupModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaBridgeEditor.cpp, строка 10 · function

```
void FStormSyncAvaBridgeEditorModule::StartupModule()
```

AST · строки 10–13

```
12 Записывает в RundownExtender значение MakeShared<FStormSyncAvaRundownExtender>()
```

<a id="sym-907141"></a>

## FStormSyncAvaBridgeEditorModule::ShutdownModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaBridgeEditor.cpp, строка 15 · function

```
void FStormSyncAvaBridgeEditorModule::ShutdownModule()
```

Передаёт управление RundownExtender.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает RundownExtender.Reset()
```

<a id="sym-907142"></a>

## FStormSyncAvaBridgeEditorModule::StartupModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaBridgeEditor.h, строка 13 · prototype

```
void FStormSyncAvaBridgeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907140)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-907143"></a>

## FStormSyncAvaBridgeEditorModule::ShutdownModule

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaBridgeEditor.h, строка 14 · prototype

```
void FStormSyncAvaBridgeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907141)

<a id="sym-907144"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaBridgeEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncAvaBridgeEditor,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-907145"></a>

## FStormSyncAvaRundownExtender::FStormSyncAvaRundownExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 20 · function

```
FStormSyncAvaRundownExtender::FStormSyncAvaRundownExtender()
```

AST · строки 20–23

```
22 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStormSyncAvaRundownExtender::OnPostEngineInit)
```

<a id="sym-907146"></a>

## FStormSyncAvaRundownExtender::~FStormSyncAvaRundownExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 25 · function

```
FStormSyncAvaRundownExtender::~FStormSyncAvaRundownExtender()
```

AST · строки 25–34

```
27 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
29 Если (IAvaMediaEditorModule::IsLoaded())
31   Вызывает UnregisterExtension(IAvaMediaEditorModule::Get().GetRundownMenuExtensibilityManager(), MenuExtenderHandle)
32   Вызывает UnregisterExtension(IAvaMediaEditorModule::Get().GetRundownToolBarExtensibilityManager(), ToolbarExtenderHandle)
```

<a id="sym-907147"></a>

## FStormSyncAvaRundownExtender::OnPostEngineInit

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 36 · function

```
void FStormSyncAvaRundownExtender::OnPostEngineInit()
```

AST · строки 36–42

```
38 Если (IAvaMediaEditorModule::IsLoaded())
40   Вызывает RegisterMenuExtensions()
```

<a id="sym-907148"></a>

## FStormSyncAvaRundownExtender::RegisterMenuExtensions

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 44 · function

```
void FStormSyncAvaRundownExtender::RegisterMenuExtensions()
```

AST · строки 44–57

```
47 Записывает в MenuExtenderHandle значение RegisterExtension( IAvaMediaEditorModule::Get().GetRundownMenuExtensibilityManager(), FAssetEditorExtender::CreateSP(this, &FStormSyncAvaRundownExtender::AddMenuExtender) )
53 Записывает в ToolbarExtenderHandle значение RegisterExtension( IAvaMediaEditorModule::Get().GetRundownToolBarExtensibilityManager(), FAssetEditorExtender::CreateSP(this, &FStormSyncAvaRundownExtender::AddToolbarExtender) )
```

<a id="sym-907149"></a>

## FStormSyncAvaRundownExtender::RegisterExtension

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 59 · function

```
FDelegateHandle FStormSyncAvaRundownExtender::RegisterExtension(const TSharedPtr<FExtensibilityManager> InExtensibilityManager,const FAssetEditorExtender & InExtenderDelegate)
```

AST · строки 59–69

```
61 Если (!InExtensibilityManager.IsValid())
63   Объявляет — const FDelegateHandle DelegateHandle;
64   Возвращает DelegateHandle
67 Объявляет — const int32 ExtenderIndex = InExtensibilityManager->GetExtenderDelegates().Add(InExtenderDelegate);
68 Возвращает InExtensibilityManager->GetExtenderDelegates()[ExtenderIndex].GetHandle()
```

<a id="sym-907150"></a>

## FStormSyncAvaRundownExtender::UnregisterExtension

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 71 · function

```
void FStormSyncAvaRundownExtender::UnregisterExtension(const TSharedPtr<FExtensibilityManager> InExtensibilityManager,const FDelegateHandle & InHandleToRemove)
```

AST · строки 71–82

```
73 Если (!InExtensibilityManager.IsValid())
75   Завершает вызов без значения
78 Вызывает InExtensibilityManager->GetExtenderDelegates().RemoveAll([Handle = InHandleToRemove](const FAssetEditorExtender& Extender) { return Handle == Extender.GetHandle(); })
```

<a id="sym-907151"></a>

## FStormSyncAvaRundownExtender::UnregisterExtension::__anonec116fa20102

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 79 · function

```
FStormSyncAvaRundownExtender::UnregisterExtension::__anonec116fa20102(const FAssetEditorExtender& Extender)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [Handle = InHandleToRemove]
80 Возвращает Handle == Extender.GetHandle()
```

<a id="sym-907152"></a>

## FStormSyncAvaRundownExtender::AddMenuExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 84 · function

```
TSharedRef<FExtender> FStormSyncAvaRundownExtender::AddMenuExtender(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > ContextSensitiveObjects)
```

AST · строки 84–118

```
86 Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::AddMenuExtender - Adding in menu extensions")
88 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
90 Объявляет — const UAvaRundown* Rundown = ContextSensitiveObjects.IsValidIndex(0) ? Cast<UAvaRundown>(ContextSensitiveObjects[0]) : nullptr;
91 Если (!Rundown)
93   Возвращает Extender
96 Объявляет — const TSharedPtr<IToolkit> AssetEditor = FToolkitManager::Get().FindEditorForAsset(Rundown);
97 Если (!AssetEditor.IsValid())
99   Возвращает Extender
102 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = StaticCastSharedPtr<FAvaRundownEditor>(AssetEditor);
103 Если (!RundownEditor.IsValid())
105   Возвращает Extender
109 Вызывает Extender->AddMenuExtension( MenuExtensionHook, EExtensionHook::After, InCommandList, // Convert to weak ptr to prevent ownership to the rundown editor and potentially increasing its lifetime FMenuExtensionDelegate::CreateSP(this, &FStormSyncAvaRundownExtender::CreateTemplateContextMenu, Rundown, TWeakPtr<FAvaRundownEditor>(RundownEditor)) )
117 Возвращает Extender
```

<a id="sym-907153"></a>

## FStormSyncAvaRundownExtender::CreateTemplateContextMenu

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 120 · function

```
void FStormSyncAvaRundownExtender::CreateTemplateContextMenu(FMenuBuilder & MenuBuilder,const UAvaRundown * InRundown,TWeakPtr<FAvaRundownEditor> InRundownEditor)
```

AST · строки 120–248

```
122 Вызывает check(InRundown)
124 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = InRundownEditor.Pin();
125 Если (!RundownEditor.IsValid())
127   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Error, "FStormSyncAvaRundownExtender::CreateTemplateContextMenu - Invalid shared ptr from weak ptr delegate param")
128   Завершает вызов без значения
131 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("StormSyncEditor")))
133   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Error, "FStormSyncAvaRundownExtender::CreateTemplateContextMenu - StormSyncEditor module is not loaded. Is StormSync plugin enabled ?")
134   Завершает вызов без значения
137 Объявляет — FText DisabledTooltipReason;
138 Объявляет — bool bIsValidSelection = false;
139 Объявляет — TArray<FName> SelectedPackageNames;
140 Объявляет — FCanExecuteAction DefaultCanExecuteAction;
141 Вызывает GetContextMenuSelectionInfos(InRundown, InRundownEditor, bIsValidSelection, DisabledTooltipReason, SelectedPackageNames, DefaultCanExecuteAction)
144 Объявляет — const FStormSyncEditorModule& StormSyncEditor = FStormSyncEditorModule::Get();
146 Вызывает MenuBuilder.BeginSection("StormSyncOperations_Template", LOCTEXT("StormSyncOperationsHeader", "Synchronize Actions"))
150 Объявляет — const FText TooltipText = bIsValidSelection ? FText::Format(LOCTEXT("Initialize_Tooltip", "Sync asset over remote node.{0}"), DisabledTooltipReason) : FText::Format(LOCTEXT("Initialize_Tooltip_Invalid", "Please ensure the rundown page is using a valid Motion Design Asset.{0}"), DisabledTooltipReason);
154 Объявляет — const TArray<FAvaRundownPage> SelectedTemplatePages = GetSelectedPages(InRundown, InRundownEditor);
156 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Initialize_Label", "Initialize"), TooltipText, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), FUIAction( FExecuteAction::CreateSP(this, &FStormSyncAvaRundownExtender::HandleInitializeAction, InRundown, SelectedTemplatePages), DefaultCanExecuteAction ) )
167 Объявляет — constexpr bool bOpenSubMenuOnClick = false;
171 Объявляет — FText LabelText;
172 Объявляет — FText TooltipText;
174 Если (!bIsValidSelection)
176   Записывает в LabelText значение LOCTEXT("PushAssetsMenuEntryInvalid", "Cannot push. Page has no valid asset.")
177   Записывает в TooltipText значение LOCTEXT("PushAssetsMenuEntryTooltipInvalid", "Please ensure the rundown pages are using a valid Motion Design Asset.")
179 Иначе
181   Записывает в LabelText значение FText::Format( LOCTEXT("PushAssetsAssetName", "Push {0} selected asset{1} to"), FText::AsNumber(SelectedPackageNames.Num()), FText::FromString(SelectedPackageNames.Num() == 1 ? TEXT("") : TEXT("s")) )
187   Записывает в TooltipText значение FText::Format( LOCTEXT("PushAssetsMenuEntryTooltip", "Push {0} selected asset{1} (and inner dependencies) to specific remote.\n\nTransfer will only proceed if changes are detected.{2}"), FText::AsNumber(SelectedPackageNames.Num()), FText::FromString(SelectedPackageNames.Num() == 1 ? TEXT("") : TEXT("s")), DisabledTooltipReason )
195 Объявляет — constexpr bool bIsPushing = true;
196 Вызывает MenuBuilder.AddSubMenu( LabelText, TooltipText, FNewMenuDelegate::CreateRaw( &StormSyncEditor, &FStormSyncEditorModule::BuildPushAssetsMenuSection, SelectedPackageNames, bIsPushing ), FUIAction(FExecuteAction(), DefaultCanExecuteAction), NAME_None, EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll") )
215 Объявляет — FText LabelText;
216 Объявляет — FText TooltipText;
218 Если (!bIsValidSelection)
220   Записывает в LabelText значение LOCTEXT("CompareAssetsMenuEntryInvalid", "Cannot compare. Page has no valid asset.")
221   Записывает в TooltipText значение LOCTEXT("CompareAssetsMenuEntryTooltipInvalid", "Please ensure the rundown pages are using a valid Motion Design Asset.")
223 Иначе
225   Записывает в LabelText значение LOCTEXT("CompareAssetsMenuEntry", "Compare Asset(s) with")
226   Записывает в TooltipText значение FText::Format( LOCTEXT("CompareAssetsRemoteMenuEntry", "Compare asset(s) with a specific remote and see if files (and inner dependencies) are either missing or in mismatched state.{0}"), DisabledTooltipReason )
232 Вызывает MenuBuilder.AddSubMenu( LabelText, TooltipText, FNewMenuDelegate::CreateRaw( &StormSyncEditor, &FStormSyncEditorModule::BuildCompareWithMenuSection, SelectedPackageNames ), FUIAction(FExecuteAction(), DefaultCanExecuteAction), NAME_None, EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Visualizers") )
247 Вызывает MenuBuilder.EndSection()
```

<a id="sym-907154"></a>

## FStormSyncAvaRundownExtender::HandleInitializeAction

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 250 · function

```
void FStormSyncAvaRundownExtender::HandleInitializeAction(const UAvaRundown * InRundown,TArray<FAvaRundownPage> InSelectedTemplatePages)
```

AST · строки 250–314

```
254 Объявляет — TMap<FString, TArray<FName>> PackageNamesPerChannel;
256 Перебор — for (const FAvaRundownPage& SelectedPage : InSelectedTemplatePages)
258   Объявляет — const FString AssetName = SelectedPage.GetAssetPath(InRundown).GetLongPackageName();
259   Объявляет — TArray<FString> ChannelNames = GetChannelNamesForTemplatePage(InRundown, SelectedPage);
264   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "ChannelNames for asset \"%ls\" are: %ls", *AssetName, *FString::Join(ChannelNames, TEXT(", ")))
266   Объявляет — TArray<FString> RemoteServerNames;
267   Перебор — for (FString ChannelName : ChannelNames)
269     Объявляет — const TArray<FString> ServerNames = FStormSyncAvaBridgeUtils::GetServerNamesForChannel(ChannelName);
270     Если (ServerNames.IsEmpty())
272       Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Warning, "FStormSyncAvaRundownExtender::HandleInitializeActions - Unable to determine playback servers for channel \"%ls\"", *ChannelName)
273       Переходит к следующей итерации — continue;
276     Вызывает RemoteServerNames.Append(ServerNames)
279   Если (IAvaMediaModule::Get().IsPlaybackClientStarted())
281     Объявляет — const IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
282     Перебор — for (const FString& ServerName : RemoteServerNames)
285       Объявляет — FString ClientAddress = PlaybackClient.GetServerUserData(ServerName, UE::StormSync::AvaBridgeCommon::StormSyncClientAddressKey);
286       Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "ClientAddress on playback server %ls is %ls", *ServerName, *ClientAddress)
288       Если (ClientAddress.IsEmpty())
290         Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Warning, "Storm Sync Server Adress id for playback server %ls is empty", *ServerName)
291         Переходит к следующей итерации — continue;
294       Объявляет — TArray<FName>& PackageNames = PackageNamesPerChannel.FindOrAdd(ClientAddress);
295       Вызывает PackageNames.Add(FName(*AssetName))
300 Перебор — for (const TPair<FString, TArray<FName>>& NamesPerChannel : PackageNamesPerChannel)
302   Объявляет — FString AddressId = NamesPerChannel.Key;
303   Объявляет — TArray<FName> PackageNames = NamesPerChannel.Value;
305   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "Names per channel - Channel: %ls", *AddressId)
307   Перебор — for (const FName& PackageName : PackageNames)
309     Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "\t PackageName: %ls", *PackageName.ToString())
312   Вызывает PushPackagesToRemote(AddressId, PackageNames)
```

<a id="sym-907155"></a>

## FStormSyncAvaRundownExtender::AddToolbarExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 316 · function

```
TSharedRef<FExtender> FStormSyncAvaRundownExtender::AddToolbarExtender(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > ContextSensitiveObjects)
```

AST · строки 316–350

```
318 Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::AddToolbarExtender - Adding in toolbar extensions")
320 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
322 Объявляет — const UAvaRundown* Rundown = ContextSensitiveObjects.IsValidIndex(0) ? Cast<UAvaRundown>(ContextSensitiveObjects[0]) : nullptr;
323 Если (!Rundown)
325   Возвращает Extender
328 Объявляет — const TSharedPtr<IToolkit> AssetEditor = FToolkitManager::Get().FindEditorForAsset(Rundown);
329 Если (!AssetEditor.IsValid())
331   Возвращает Extender
334 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = StaticCastSharedPtr<FAvaRundownEditor>(AssetEditor);
335 Если (!RundownEditor.IsValid())
337   Возвращает Extender
340 Вызывает Extender->AddToolBarExtension( "Pages", EExtensionHook::After, InCommandList, FToolBarExtensionDelegate::CreateSP(this, &FStormSyncAvaRundownExtender::FillToolbar, TWeakPtr<FAvaRundownEditor>(RundownEditor)) )
347 Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::AddToolbarExtender - Rundown: %ls", *GetNameSafe(Rundown))
349 Возвращает Extender
```

<a id="sym-907156"></a>

## FStormSyncAvaRundownExtender::FillToolbar

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 352 · function

```
void FStormSyncAvaRundownExtender::FillToolbar(FToolBarBuilder & ToolbarBuilder,TWeakPtr<FAvaRundownEditor> InRundownEditor)
```

AST · строки 352–366

```
354 Вызывает ToolbarBuilder.BeginSection(TEXT("StormSync"))
356 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FStormSyncAvaRundownExtender::GenerateToolbarMenu, InRundownEditor), LOCTEXT("ToolbarLabel", "Synchronize Actions"), LOCTEXT("ToolbarToolTip", "Synchronize the rundown assets over the network"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile"), false )
365 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-907157"></a>

## FStormSyncAvaRundownExtender::GenerateToolbarMenu

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 368 · function

```
TSharedRef<SWidget> FStormSyncAvaRundownExtender::GenerateToolbarMenu(TWeakPtr<FAvaRundownEditor> InRundownEditor)
```

AST · строки 368–460

```
370 Объявляет — TArray<FName> PackageNames;
372 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = InRundownEditor.Pin();
374 Если (RundownEditor.IsValid() && RundownEditor->IsRundownValid())
376   Объявляет — const UAvaRundown* Rundown = RundownEditor->GetRundown();
379   Объявляет — const FAvaRundownPageCollection& PageCollection = Rundown->GetTemplatePages();
380   Перебор — for (const FAvaRundownPage& Page : PageCollection.Pages)
382     Если (FString PackageName = Page.GetAssetPath(Rundown).GetLongPackageName(); !PackageName.IsEmpty())
384       Вызывает PackageNames.AddUnique(FName(*PackageName))
389 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
391 Вызывает MenuBuilder.BeginSection(TEXT("StormSyncActions"))
393 Если (FModuleManager::Get().IsModuleLoaded(TEXT("StormSyncEditor")))
395   Объявляет — FStormSyncEditorModule& StormSyncEditor = FStormSyncEditorModule::Get();
397   Объявляет — const int32 PackagesCount = PackageNames.Num();
399   Объявляет — TArray<FString> AssetList;
400   Перебор — for (const FName PackageName : PackageNames)
402     Вызывает AssetList.Add(FString::Printf(TEXT("- %s"), *PackageName.ToString()))
405   Объявляет — FText LabelText = FText::Format(LOCTEXT("PushAssetsToolbarMenuEntry", "Push {0} asset(s) to"), FText::AsNumber(PackagesCount));
406   Объявляет — FText TooltipText = FText::Format(LOCTEXT( "PushAssetsToolbarMenuEntryTooltip", "Push {0} asset(s) (and inner dependencies) to specific remote.\n\nTransfer will only proceed if changes are detected.\n\n{1}" ), FText::AsNumber(PackagesCount), FText::FromString(FString::Join(AssetList, LINE_TERMINATOR)));
411   Объявляет — const bool bIsPushEnabled = !PackageNames.IsEmpty();
412   Если (!bIsPushEnabled)
414     Записывает в LabelText значение LOCTEXT("PushAssetsToolbarMenuEntryInvalid", "Cannot push. Rundown pages have no valid assets.")
415     Записывает в TooltipText значение LOCTEXT("PushAssetsToolbarMenuEntryTooltipInvalid", "Please ensure the rundown pages are using a valid Motion Design Asset")
418   Объявляет — constexpr bool bIsPushing = true;
419   Объявляет — constexpr bool bOpenSubMenuOnClick = false;
420   Вызывает MenuBuilder.AddSubMenu( LabelText, TooltipText, FNewMenuDelegate::CreateRaw( &StormSyncEditor, &FStormSyncEditorModule::BuildPushAssetsMenuSection, PackageNames, bIsPushing ), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([bIsPushEnabled]() { return bIsPushEnabled; }) ), NAME_None, EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll") )
439   Вызывает MenuBuilder.AddSubMenu( FText::Format(LOCTEXT("CompareAssetsToolbarMenuEntry", "Compare {0} asset(s) with"), FText::AsNumber(PackagesCount)), LOCTEXT("CompareAssetsToolbarMenuEntryTooltip", "Compare asset(s) with a specific remote and see if files (and inner dependencies) are either missing or in mismatched state."), FNewMenuDelegate::CreateRaw( &StormSyncEditor, &FStormSyncEditorModule::BuildCompareWithMenuSection, PackageNames ), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([bIsPushEnabled]() { return bIsPushEnabled; }) ), NAME_None, EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Visualizers") )
457 Вызывает MenuBuilder.EndSection()
459 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-907158"></a>

## FStormSyncAvaRundownExtender::GenerateToolbarMenu::__anonec116fa20202

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 431 · function

```
FStormSyncAvaRundownExtender::GenerateToolbarMenu::__anonec116fa20202()
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [bIsPushEnabled]
431 Возвращает bIsPushEnabled
```

<a id="sym-907159"></a>

## FStormSyncAvaRundownExtender::GenerateToolbarMenu::__anonec116fa20302

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 449 · function

```
FStormSyncAvaRundownExtender::GenerateToolbarMenu::__anonec116fa20302()
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [bIsPushEnabled]
449 Возвращает bIsPushEnabled
```

<a id="sym-907160"></a>

## FStormSyncAvaRundownExtender::PushPackagesToRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 462 · function

```
void FStormSyncAvaRundownExtender::PushPackagesToRemote(const FString & RemoteAddressId,const TArray<FName> & InPackageNames)
```

AST с фрагментами · строки 462–485

```
464 Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::PushPackagesToRemote - InSelectedPage: (InPackageNames: %d, RemoteAddressId: %ls)", InPackageNames.Num(), *RemoteAddressId)
466 Объявляет — FMessageAddress RemoteMessageAddress;
467 Если (!FMessageAddress::Parse(RemoteAddressId, RemoteMessageAddress))
469   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Error, "Unable to parse %ls into a Message Address", *RemoteAddressId)
470   Завершает вызов без значения
475 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
477 Объявляет — const FOnStormSyncPushComplete Delegate = FOnStormSyncPushComplete::CreateLambda([](const TSharedPtr<FStormSyncTransportPushResponse>& Response) { check(Response.IsValid()) UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::PushPackagesToRemote - Got a response: %ls", *Response->ToString()); UStormSyncNotificationSubsystem::Get().HandlePushResponse(Response); });
484 Вызывает IStormSyncTransportClientModule::Get().PushPackages(PackageDescriptor, InPackageNames, RemoteMessageAddress, Delegate)
```

<a id="sym-907161"></a>

## FStormSyncAvaRundownExtender::PushPackagesToRemote::__anonec116fa20402

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 478 · function

```
FStormSyncAvaRundownExtender::PushPackagesToRemote::__anonec116fa20402(const TSharedPtr<FStormSyncTransportPushResponse>& Response)
```

Лямбда AST с фрагментами · строки 478–482

```
477 Захват лямбды — []
479 Вызывает check(Response.IsValid())
480 Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::PushPackagesToRemote - Got a response: %ls", *Response->ToString())
481 Вызывает UStormSyncNotificationSubsystem::Get().HandlePushResponse(Response)
```

<a id="sym-907162"></a>

## FStormSyncAvaRundownExtender::GetSelectedPackagesNames

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 487 · function

```
TArray<FName> FStormSyncAvaRundownExtender::GetSelectedPackagesNames(const UAvaRundown * InRundown,const TWeakPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 487–500

```
489 Вызывает check(InRundown)
491 Объявляет — TArray<FName> Result;
493 Объявляет — const TArray<FAvaRundownPage> SelectedPages = GetSelectedPages(InRundown, InRundownEditor);
494 Вызывает Algo::Transform(SelectedPages, Result, [InRundown](const FAvaRundownPage& Page) { return Page.GetAssetPath(InRundown).GetLongPackageFName(); })
499 Возвращает Result
```

<a id="sym-907163"></a>

## FStormSyncAvaRundownExtender::GetSelectedPackagesNames::__anonec116fa20502

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 495 · function

```
FStormSyncAvaRundownExtender::GetSelectedPackagesNames::__anonec116fa20502(const FAvaRundownPage& Page)
```

Лямбда AST · строки 495–497

```
494 Захват лямбды — [InRundown]
496 Возвращает Page.GetAssetPath(InRundown).GetLongPackageFName()
```

<a id="sym-907164"></a>

## FStormSyncAvaRundownExtender::GetSelectedPages

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 502 · function

```
TArray<FAvaRundownPage> FStormSyncAvaRundownExtender::GetSelectedPages(const UAvaRundown * InRundown,const TWeakPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 502–534

```
504 Вызывает check(InRundown)
506 Объявляет — TArray<FAvaRundownPage> Result;
507 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = InRundownEditor.Pin();
508 Если (!RundownEditor.IsValid())
510   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Display, "FStormSyncAvaRundownExtender::GetSelectedPages - Invalid shared ptr from weak ptr delegate param")
511   Возвращает Result
514 Объявляет — const TConstArrayView<int32> SelectedPageIds = RundownEditor->GetSelectedPagesOnFocusedWidget();
515 Перебор — for (const int32 SelectedPageId : SelectedPageIds)
517   Объявляет — FAvaRundownPage Page = InRundown->GetPage(SelectedPageId);
518   Если (!Page.IsValidPage())
520     Переходит к следующей итерации — continue;
523   Объявляет — FSoftObjectPath SoftAssetPath = Page.GetAssetPath(InRundown);
524   Объявляет — FString LongPackageName = SoftAssetPath.GetLongPackageName();
525   Объявляет — FString AssetName = SoftAssetPath.GetAssetName();
527   Если (!LongPackageName.IsEmpty())
529     Вызывает Result.Add(Page)
533 Возвращает Result
```

<a id="sym-907165"></a>

## FStormSyncAvaRundownExtender::GetChannelNamesForTemplatePage

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 536 · function

```
TArray<FString> FStormSyncAvaRundownExtender::GetChannelNamesForTemplatePage(const UAvaRundown * InRundown,const FAvaRundownPage & InTemplatePage)
```

AST · строки 536–559

```
538 Вызывает check(InRundown)
540 Объявляет — TArray<FString> ChannelNames;
544 Объявляет — const FString PackageName = InTemplatePage.GetAssetPath(InRundown).GetLongPackageName();
547 Объявляет — TArray<FAvaRundownPage> Pages = InRundown->GetInstancedPages().Pages.FilterByPredicate([InRundown, PackageName](const FAvaRundownPage& Page) { return Page.GetAssetPath(InRundown).GetLongPackageName() == PackageName; });
553 Перебор — for (const FAvaRundownPage& Page : Pages)
555   Вызывает ChannelNames.AddUnique(Page.GetChannelName().ToString())
558 Возвращает ChannelNames
```

<a id="sym-907166"></a>

## FStormSyncAvaRundownExtender::GetChannelNamesForTemplatePage::__anonec116fa20602

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 548 · function

```
FStormSyncAvaRundownExtender::GetChannelNamesForTemplatePage::__anonec116fa20602(const FAvaRundownPage& Page)
```

Лямбда AST · строки 548–550

```
547 Захват лямбды — [InRundown, PackageName]
549 Возвращает Page.GetAssetPath(InRundown).GetLongPackageName() == PackageName
```

<a id="sym-907167"></a>

## FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 561 · function

```
bool FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos(const UAvaRundown * InRundown,const TWeakPtr<FAvaRundownEditor> & InRundownEditor,bool & bOutIsValidSelection,FText & OutDisabledReasonTooltip,TArray<FName> & OutSelectedPackageNames,FCanExecuteAction & OutCanExecuteAction)
```

AST · строки 561–587

```
563 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("StormSyncEditor")))
565   Вызывает UE_LOGF(LogStormSyncAvaBridgeEditor, Error, "FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos - StormSyncEditor module is not loaded. Is StormSync plugin enabled ?")
566   Возвращает false
569 Объявляет — const FStormSyncEditorModule& StormSyncEditor = FStormSyncEditorModule::Get();
571 Объявляет — TArray<FName> SelectedPackagesNames = GetSelectedPackagesNames(InRundown, InRundownEditor);
572 Объявляет — bool bIsValidSelection = !SelectedPackagesNames.IsEmpty();
575 Объявляет — FText DisabledTooltipReason;
576 Объявляет — const TArray<FAssetData> DirtyAssets = StormSyncEditor.GetDirtyAssets(SelectedPackagesNames, DisabledTooltipReason);
578 Объявляет — bool bContainsDirtyAssets = !DirtyAssets.IsEmpty();
579 Объявляет — FCanExecuteAction DefaultCanExecuteAction = FCanExecuteAction::CreateLambda([bIsValidSelection, bContainsDirtyAssets]() { return bIsValidSelection && !bContainsDirtyAssets; });
581 Записывает в bOutIsValidSelection значение bIsValidSelection
582 Записывает в OutDisabledReasonTooltip значение DisabledTooltipReason
583 Записывает в OutSelectedPackageNames значение MoveTemp(SelectedPackagesNames)
584 Записывает в OutCanExecuteAction значение MoveTemp(DefaultCanExecuteAction)
586 Возвращает true
```

<a id="sym-907168"></a>

## FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos::__anonec116fa20702

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.cpp, строка 579 · function

```
FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos::__anonec116fa20702()
```

Лямбда AST · строки 579–579

```
579 Захват лямбды — [bIsValidSelection, bContainsDirtyAssets]
579 Возвращает bIsValidSelection && !bContainsDirtyAssets
```

<a id="sym-907169"></a>

## FStormSyncAvaRundownExtender::FStormSyncAvaRundownExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 18 · prototype

```
FStormSyncAvaRundownExtender::FStormSyncAvaRundownExtender()
```

[Разбор связанной реализации](symbols-0908.md#sym-907145)

<a id="sym-907170"></a>

## FStormSyncAvaRundownExtender::~FStormSyncAvaRundownExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 19 · prototype

```
FStormSyncAvaRundownExtender::~FStormSyncAvaRundownExtender()
```

[Разбор связанной реализации](symbols-0908.md#sym-907146)

<a id="sym-907171"></a>

## FStormSyncAvaRundownExtender::OnPostEngineInit

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 35 · prototype

```
void FStormSyncAvaRundownExtender::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0908.md#sym-907147)

Комментарий исходника

```
Register Context menu / toolbar extensions when editor is fully loaded
```

<a id="sym-907172"></a>

## FStormSyncAvaRundownExtender::RegisterMenuExtensions

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 38 · prototype

```
void FStormSyncAvaRundownExtender::RegisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0908.md#sym-907148)

Комментарий исходника

```
Startup module handler for UI extensions
```

<a id="sym-907173"></a>

## FStormSyncAvaRundownExtender::RegisterExtension

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 41 · prototype

```
FDelegateHandle FStormSyncAvaRundownExtender::RegisterExtension(const TSharedPtr<FExtensibilityManager> InExtensibilityManager,const FAssetEditorExtender & InExtenderDelegate)
```

[Разбор связанной реализации](symbols-0908.md#sym-907149)

Комментарий исходника

```
Startup module handler to register an UI extensions from one of Motion Design exposed extensibility hooks
```

<a id="sym-907174"></a>

## FStormSyncAvaRundownExtender::UnregisterExtension

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 44 · prototype

```
void FStormSyncAvaRundownExtender::UnregisterExtension(const TSharedPtr<FExtensibilityManager> InExtensibilityManager,const FDelegateHandle & InHandleToRemove)
```

[Разбор связанной реализации](symbols-0908.md#sym-907150)

Комментарий исходника

```
Shutdown module handler to unregister any UI extensions added here
```

<a id="sym-907175"></a>

## FStormSyncAvaRundownExtender::AddMenuExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 47 · prototype

```
TSharedRef<FExtender> FStormSyncAvaRundownExtender::AddMenuExtender(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > ContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-0908.md#sym-907152)

Комментарий исходника

```
Gets the extender to use for rundown context sensitive menus
```

<a id="sym-907176"></a>

## FStormSyncAvaRundownExtender::CreateTemplateContextMenu

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 50 · prototype

```
void FStormSyncAvaRundownExtender::CreateTemplateContextMenu(FMenuBuilder & MenuBuilder,const UAvaRundown * InRundown,TWeakPtr<FAvaRundownEditor> InRundownEditor)
```

[Разбор связанной реализации](symbols-0908.md#sym-907153)

Комментарий исходника

```
UI Menu Extension handler for template panel
```

<a id="sym-907177"></a>

## FStormSyncAvaRundownExtender::HandleInitializeAction

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 53 · prototype

```
void FStormSyncAvaRundownExtender::HandleInitializeAction(const UAvaRundown * InRundown,TArray<FAvaRundownPage> InSelectedTemplatePages)
```

[Разбор связанной реализации](symbols-0908.md#sym-907154)

Комментарий исходника

```
Context menu handler for initialize action
```

<a id="sym-907178"></a>

## FStormSyncAvaRundownExtender::AddToolbarExtender

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 56 · prototype

```
TSharedRef<FExtender> FStormSyncAvaRundownExtender::AddToolbarExtender(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > ContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-0908.md#sym-907155)

Комментарий исходника

```
Gets the extender to use for rundown context sensitive menus
```

<a id="sym-907179"></a>

## FStormSyncAvaRundownExtender::FillToolbar

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 59 · prototype

```
void FStormSyncAvaRundownExtender::FillToolbar(FToolBarBuilder & ToolbarBuilder,TWeakPtr<FAvaRundownEditor> InRundownEditor)
```

[Разбор связанной реализации](symbols-0908.md#sym-907156)

Комментарий исходника

```
Construct toolbar widgets for rundown sync actions
```

<a id="sym-907180"></a>

## FStormSyncAvaRundownExtender::GenerateToolbarMenu

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 62 · prototype

```
TSharedRef<SWidget> FStormSyncAvaRundownExtender::GenerateToolbarMenu(TWeakPtr<FAvaRundownEditor> InRundownEditor)
```

[Разбор связанной реализации](symbols-0908.md#sym-907157)

Комментарий исходника

```
Creates widget for toolbar content
```

<a id="sym-907181"></a>

## FStormSyncAvaRundownExtender::PushPackagesToRemote

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 65 · prototype

```
void FStormSyncAvaRundownExtender::PushPackagesToRemote(const FString & RemoteAddressId,const TArray<FName> & InPackageNames)
```

[Разбор связанной реализации](symbols-0908.md#sym-907160)

Комментарий исходника

```
Storm sync push a list of package names to a remote address ID
```

<a id="sym-907182"></a>

## FStormSyncAvaRundownExtender::GetSelectedPackagesNames

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 68 · prototype

```
TArray<FName> FStormSyncAvaRundownExtender::GetSelectedPackagesNames(const UAvaRundown * InRundown,const TWeakPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0908.md#sym-907162)

Комментарий исходника

```
Gather a list of package names from currently selected pages in editor
```

<a id="sym-907183"></a>

## FStormSyncAvaRundownExtender::GetSelectedPages

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 75 · prototype

```
TArray<FAvaRundownPage> FStormSyncAvaRundownExtender::GetSelectedPages(const UAvaRundown * InRundown,const TWeakPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0908.md#sym-907164)

Комментарий исходника

```
Returns the list of currently selected pages in editor

It will only return selection if the page is referencing a valid Motion Design Asset (not "None" path)
```

<a id="sym-907184"></a>

## FStormSyncAvaRundownExtender::GetChannelNamesForTemplatePage

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 78 · prototype

```
TArray<FString> FStormSyncAvaRundownExtender::GetChannelNamesForTemplatePage(const UAvaRundown * InRundown,const FAvaRundownPage & InTemplatePage)
```

[Разбор связанной реализации](symbols-0908.md#sym-907165)

Комментарий исходника

```
Returns a unique list of channel names, gather from instanced pages, that are matching the passed in template page selection and selected asset name
```

<a id="sym-907185"></a>

## FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/Private/StormSyncAvaRundownExtender.h, строка 92 · prototype

```
bool FStormSyncAvaRundownExtender::GetContextMenuSelectionInfos(const UAvaRundown * InRundown,const TWeakPtr<FAvaRundownEditor> & InRundownEditor,bool & bOutIsValidSelection,FText & OutDisabledReasonTooltip,TArray<FName> & OutSelectedPackageNames,FCanExecuteAction & OutCanExecuteAction)
```

[Разбор связанной реализации](symbols-0908.md#sym-907167)

Комментарий исходника

```
Provides a way for context menu builders to gather information about current selection.

@param InRundown The rundown UObject we're working with
@param InRundownEditor The rundown asset editor we're working with
@param bOutIsValidSelection Output indicating whether selection is valid - eg. current selection returns a list of valid package names
@param OutDisabledReasonTooltip Output holding the tooltip to use in case the action is disabled - eg. in case the selection contains unsaved dirty assets
@param OutSelectedPackageNames Output list of package names of the selection, as returned by GetSelectedPackagesNames()
@param OutCanExecuteAction Output delegate to use as a default CanExecuteAction - eg. disabling the action if selection is invalid

@return false if StormSyncEditor module is not available, and we failed to determine selection state
```

<a id="sym-907186"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Private/SwitchboardCommonModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,SwitchboardCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-907187"></a>

## UE::SwitchboardListener::Autolaunch::OpenHkcuRunKey

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Private/SwitchboardListenerAutolaunch.cpp, строка 23 · function

```
HKEY UE::SwitchboardListener::Autolaunch::OpenHkcuRunKey(FLogCategoryBase & InLogCategory)
```

AST · строки 23–33

```
25 Объявляет — HKEY HkcuRunKey = nullptr;
26 Объявляет — const LSTATUS OpenResult = RegOpenKeyEx(HKEY_CURRENT_USER, *WindowsRunRegKeyPath, 0, KEY_ALL_ACCESS, &HkcuRunKey);
27 Если (OpenResult != ERROR_SUCCESS)
29   Вызывает UE_LOG_REF(InLogCategory, Log, TEXT("Error opening registry key %s (%08X)"), *WindowsRunRegKeyPath, OpenResult)
30   Возвращает nullptr
32 Возвращает HkcuRunKey
```

<a id="sym-907188"></a>

## UE::SwitchboardListener::Autolaunch::GetInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Private/SwitchboardListenerAutolaunch.cpp, строка 36 · function

```
FString UE::SwitchboardListener::Autolaunch::GetInvocation(FLogCategoryBase & InLogCategory)
```

AST с фрагментами · строки 36–85

```
38 Объявляет — HKEY HkcuRunKey = OpenHkcuRunKey(InLogCategory);
39 Если (!HkcuRunKey)
41   Возвращает FString()
44 Операция — ON_SCOPE_EXIT { RegCloseKey(HkcuRunKey); }
49 Объявляет — DWORD ValueType;
50 Объявляет — DWORD ValueSizeBytes = 0;
51 Объявляет — const LSTATUS SizeResult = RegQueryValueEx(HkcuRunKey, *ListenerAutolaunchRegValueName, nullptr, &ValueType, nullptr, &ValueSizeBytes);
52 Если (SizeResult == ERROR_FILE_NOT_FOUND)
54   Возвращает FString()
56 Иначе
56   Если (SizeResult != ERROR_SUCCESS)
58     Вызывает UE_LOG_REF(InLogCategory, Log, TEXT("Error reading registry value %s:\"%s\" (%08X)"), *WindowsRunRegKeyPath, *ListenerAutolaunchRegValueName, SizeResult)
59     Возвращает FString()
62 Объявляет — FString Value;
63 Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Value.GetCharArray();
64 Объявляет — const uint32 ValueLenChars = ValueSizeBytes / sizeof(TCHAR);
65 Вызывает CharArray.SetNumUninitialized(ValueLenChars)
67 Объявляет — const LSTATUS QueryResult = RegQueryValueEx(HkcuRunKey, *ListenerAutolaunchRegValueName, nullptr, &ValueType, reinterpret_cast<LPBYTE>(CharArray.GetData()), &ValueSizeBytes);
68 Если (QueryResult != ERROR_SUCCESS)
70   Вызывает UE_LOG_REF(InLogCategory, Log, TEXT("Error reading registry value %s:\"%s\" (%08X)"), *WindowsRunRegKeyPath, *ListenerAutolaunchRegValueName, QueryResult)
71   Возвращает FString()
73 Иначе
73   Если (ValueType != REG_SZ)
75     Вызывает UE_LOG_REF(InLogCategory, Log, TEXT("Registry value %s:\"%s\" has wrong type (%u)"), *WindowsRunRegKeyPath, *ListenerAutolaunchRegValueName, ValueType)
76     Возвращает FString()
79 Если (CharArray[CharArray.Num() - 1] != TEXT('\0'))
81   Вызывает CharArray.Add(TEXT('\0'))
84 Возвращает Value
```

<a id="sym-907189"></a>

## UE::SwitchboardListener::Autolaunch::GetInvocationExecutable

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Private/SwitchboardListenerAutolaunch.cpp, строка 88 · function

```
FString UE::SwitchboardListener::Autolaunch::GetInvocationExecutable(FLogCategoryBase & InLogCategory)
```

AST · строки 88–99

```
90 Объявляет — FString AutolaunchCommand = GetInvocation(InLogCategory);
91 Если (AutolaunchCommand.IsEmpty())
93   Возвращает FString()
96 Объявляет — TArray<FString> QuoteParts;
97 Вызывает AutolaunchCommand.ParseIntoArray(QuoteParts, TEXT("\""))
98 Возвращает QuoteParts[0]
```

<a id="sym-907190"></a>

## UE::SwitchboardListener::Autolaunch::SetInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Private/SwitchboardListenerAutolaunch.cpp, строка 102 · function

```
bool UE::SwitchboardListener::Autolaunch::SetInvocation(const FString & InNewInvocation,FLogCategoryBase & InLogCategory)
```

AST с фрагментами · строки 102–124

```
104 Объявляет — HKEY HkcuRunKey = OpenHkcuRunKey(InLogCategory);
105 Если (!HkcuRunKey)
107   Возвращает false
110 Операция — ON_SCOPE_EXIT { RegCloseKey(HkcuRunKey); }
115 Объявляет — const TArray<TCHAR, FString::AllocatorType>& CharArray = InNewInvocation.GetCharArray();
116 Объявляет — const LSTATUS SetResult = RegSetValueEx(HkcuRunKey, *ListenerAutolaunchRegValueName, 0, REG_SZ, reinterpret_cast<const BYTE*>(CharArray.GetData()), CharArray.Num() * sizeof(TCHAR));
117 Если (SetResult != ERROR_SUCCESS)
119   Вызывает UE_LOG_REF(InLogCategory, Error, TEXT("Error setting registry value %s:\"%s\" (%08X)"), *WindowsRunRegKeyPath, *ListenerAutolaunchRegValueName, SetResult)
120   Возвращает false
123 Возвращает true
```

<a id="sym-907191"></a>

## UE::SwitchboardListener::Autolaunch::RemoveInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Private/SwitchboardListenerAutolaunch.cpp, строка 127 · function

```
bool UE::SwitchboardListener::Autolaunch::RemoveInvocation(FLogCategoryBase & InLogCategory)
```

AST с фрагментами · строки 127–148

```
129 Объявляет — HKEY HkcuRunKey = OpenHkcuRunKey(InLogCategory);
130 Если (!HkcuRunKey)
132   Возвращает true
135 Операция — ON_SCOPE_EXIT { RegCloseKey(HkcuRunKey); }
140 Объявляет — const LSTATUS DeleteResult = RegDeleteValue(HkcuRunKey, *ListenerAutolaunchRegValueName);
141 Если (DeleteResult != ERROR_SUCCESS)
143   Вызывает UE_LOG_REF(InLogCategory, Error, TEXT("Error deleting registry value %s:\"%s\" (%08X)"), *WindowsRunRegKeyPath, *ListenerAutolaunchRegValueName, DeleteResult)
144   Возвращает false
147 Возвращает true
```

<a id="sym-907192"></a>

## UE::SwitchboardListener::Autolaunch::GetInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Public/SwitchboardListenerAutolaunch.h, строка 21 · prototype

```
FString UE::SwitchboardListener::Autolaunch::GetInvocation(FLogCategoryBase & InLogCategory)
```

[Разбор связанной реализации](symbols-0908.md#sym-907188)

<a id="sym-907193"></a>

## UE::SwitchboardListener::Autolaunch::GetInvocationExecutable

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Public/SwitchboardListenerAutolaunch.h, строка 22 · prototype

```
FString UE::SwitchboardListener::Autolaunch::GetInvocationExecutable(FLogCategoryBase & InLogCategory)
```

[Разбор связанной реализации](symbols-0908.md#sym-907189)

<a id="sym-907194"></a>

## UE::SwitchboardListener::Autolaunch::SetInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Public/SwitchboardListenerAutolaunch.h, строка 23 · prototype

```
bool UE::SwitchboardListener::Autolaunch::SetInvocation(const FString & InNewInvocation,FLogCategoryBase & InLogCategory)
```

[Разбор связанной реализации](symbols-0908.md#sym-907190)

<a id="sym-907195"></a>

## UE::SwitchboardListener::Autolaunch::RemoveInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/Public/SwitchboardListenerAutolaunch.h, строка 24 · prototype

```
bool UE::SwitchboardListener::Autolaunch::RemoveInvocation(FLogCategoryBase & InLogCategory)
```

[Разбор связанной реализации](symbols-0908.md#sym-907191)

<a id="sym-907196"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::MakeInstance

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterRootActorReferenceDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDisplayClusterRootActorReferenceDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FDisplayClusterRootActorReferenceDetailCustomization)
```

<a id="sym-907197"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::GetDisplayClusterRootActorReference

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.cpp, строка 26 · function

```
FDisplayClusterRootActorReference * FDisplayClusterRootActorReferenceDetailCustomization::GetDisplayClusterRootActorReference() const
```

AST · строки 26–38

```
29 Объявляет — TArray<void*> RawData;
30 Вызывает StructPropertyHandle->AccessRawData(RawData)
32 Если (RawData.Num() != 1)
34   Возвращает nullptr
37 Возвращает reinterpret_cast<FDisplayClusterRootActorReference*>(RawData[0])
```

<a id="sym-907198"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.cpp, строка 40 · function

```
void FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 40–117

```
43 Если (!FSwitchboardEditorModule::GetDisplayClusterRootActorClass())
45   Вызывает HeaderRow.Visibility(EVisibility::Collapsed)
46   Завершает вызов без значения
50 Записывает в StructPropertyHandle значение InPropertyHandle
53 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FDisplayClusterRootActorReference::StaticStruct())
56 Объявляет — TArray<void*> RawData;
57 Вызывает StructPropertyHandle->AccessRawData(RawData)
59 Вызывает check(RawData.Num() == 1)
60 Объявляет — FDisplayClusterRootActorReference* DCRAReference = reinterpret_cast<FDisplayClusterRootActorReference*>(RawData[0]);
64 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
66 Вызывает HeaderRow.NameContent() [ // Just the name StructPropertyHandle->CreatePropertyNameWidget(LOCTEXT("nDisplayActor", "nDisplay Actor")) ] .ValueContent() .MinDesiredWidth(300) [ // nDisplay actor picker SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .DisplayBrowse(false) .AllowedClass(FSwitchboardEditorModule::GetDisplayClusterRootActorClass()) .OnObjectChanged_Lambda([&](const FAssetData& AssetData) -> void { FDisplayClusterRootActorReference* DCRAReference = GetDisplayClusterRootActorReference(); if (!DCRAReference) { return; } if (AssetData.IsValid()) { DCRAReference->DCRA = Cast<AActor>(AssetData.GetAsset()); } else { DCRAReference->DCRA.Reset(); } }) .ObjectPath_Lambda([&]() -> FString { FDisplayClusterRootActorReference* DCRAReference = GetDisplayClusterRootActorReference(); if (DCRAReference && DCRAReference->DCRA.IsValid()) { FAssetData AssetData(DCRAReference->DCRA.Get(), true); return AssetData.GetObjectPathString(); } return TEXT(""); }) ] ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-907199"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader::__anon50985f970102

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.cpp, строка 86 · function

```
void FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader::__anon50985f970102(const FAssetData& AssetData)
```

Лямбда AST · строки 86–102

```
85 Захват лямбды — [&]
87 Объявляет — FDisplayClusterRootActorReference* DCRAReference = GetDisplayClusterRootActorReference();
89 Если (!DCRAReference)
91   Завершает вызов без значения
94 Если (AssetData.IsValid())
96   Записывает в DCRAReference->DCRA значение Cast<AActor>(AssetData.GetAsset())
98 Иначе
100   Вызывает DCRAReference->DCRA.Reset()
```

<a id="sym-907200"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader::__anon50985f970202

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.cpp, строка 104 · function

```
FString FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader::__anon50985f970202()
```

Лямбда AST · строки 104–114

```
103 Захват лямбды — [&]
105 Объявляет — FDisplayClusterRootActorReference* DCRAReference = GetDisplayClusterRootActorReference();
107 Если (DCRAReference && DCRAReference->DCRA.IsValid())
109   Объявляет — FAssetData AssetData(DCRAReference->DCRA.Get(), true);
110   Возвращает AssetData.GetObjectPathString()
113 Возвращает TEXT("")
```

<a id="sym-907201"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader::__anon50985f970302

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.cpp, строка 116 · function

```
FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader::__anon50985f970302
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [=]
116 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-907202"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::MakeInstance

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterRootActorReferenceDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0908.md#sym-907196)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-907203"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.h, строка 18 · prototype

```
void FDisplayClusterRootActorReferenceDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0908.md#sym-907198)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-907204"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::CustomizeChildren

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.h, строка 19 · function

```
void FDisplayClusterRootActorReferenceDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-907205"></a>

## FDisplayClusterRootActorReferenceDetailCustomization::GetDisplayClusterRootActorReference

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/DisplayClusterRootActorReferenceDetailCustomization.h, строка 24 · prototype

```
FDisplayClusterRootActorReference * FDisplayClusterRootActorReferenceDetailCustomization::GetDisplayClusterRootActorReference() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907197)

Комментарий исходника

```
Returns the DCRA reference in the cached property handle
```

<a id="sym-907206"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogSwitchboardPlugin)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-907207"></a>

## FSwitchboardEditorModule::GetSbScriptsPath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 39 · function

```
const FString & FSwitchboardEditorModule::GetSbScriptsPath()
```

Границы Ctags · строки 39–45

```
41 Объявляет — using namespace UE::Switchboard::Private;
42 Объявляет — static const FString SbScriptsPath = ConcatPaths(FPaths::EnginePluginsDir(), "VirtualProduction", "Switchboard", "Source", "Switchboard");
44 Возвращает SbScriptsPath
```

<a id="sym-907208"></a>

## FSwitchboardEditorModule::GetSbThirdPartyPath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 49 · function

```
const FString & FSwitchboardEditorModule::GetSbThirdPartyPath()
```

Границы Ctags · строки 49–55

```
51 Объявляет — using namespace UE::Switchboard::Private;
52 Объявляет — static const FString SbThirdPartyPath = ConcatPaths(FPaths::EngineDir(), "Extras", "ThirdPartyNotUE", "SwitchboardThirdParty");
54 Возвращает SbThirdPartyPath
```

<a id="sym-907209"></a>

## FSwitchboardEditorModule::GetSbExePath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 59 · function

```
const FString & FSwitchboardEditorModule::GetSbExePath()
```

Границы Ctags · строки 59–68

```
61 Ветка препроцессора — #if PLATFORM_WINDOWS
62   Объявляет — static const FString ExePath = GetSbScriptsPath() / TEXT("switchboard.bat");
63   Ветка препроцессора — #elif PLATFORM_LINUX
64     Объявляет — static const FString ExePath = GetSbScriptsPath() / TEXT("switchboard.sh");
67 Возвращает ExePath
```

<a id="sym-907210"></a>

## FSwitchboardEditorModule::GetDisplayClusterRootActorClass

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 71 · function

```
UClass * FSwitchboardEditorModule::GetDisplayClusterRootActorClass()
```

AST · строки 71–85

```
76 Если (DisplayClusterRootActorClass.IsValid())
78   Возвращает DisplayClusterRootActorClass.Get()
82 Записывает в DisplayClusterRootActorClass значение FindObject<UClass>(nullptr, TEXT("/Script/DisplayCluster.DisplayClusterRootActor"))
84 Возвращает DisplayClusterRootActorClass.Get()
```

<a id="sym-907211"></a>

## FSwitchboardEditorModule::StartupModule

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 88 · function

```
void FSwitchboardEditorModule::StartupModule()
```

AST · строки 88–131

```
90 Вызывает FSwitchboardMenuEntry::Register()
92 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
94   Объявляет — ISettingsSectionPtr EditorSettingsSection = SettingsModule->RegisterSettings("Editor", "Plugins", "Switchboard", LOCTEXT("EditorSettingsName", "Switchboard"), LOCTEXT("EditorSettingsDescription", "Configure the Switchboard launcher."), GetMutableDefault<USwitchboardEditorSettings>() );
100   Объявляет — ISettingsSectionPtr ProjectSettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "Switchboard", LOCTEXT("ProjectSettingsName", "Switchboard"), LOCTEXT("ProjectSettingsDescription", "Configure the Switchboard launcher."), GetMutableDefault<USwitchboardProjectSettings>() );
106   Вызывает EditorSettingsSection->OnModified().BindRaw(this, &FSwitchboardEditorModule::OnEditorSettingsModified)
109 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
111 Вызывает PropertyModule.RegisterCustomClassLayout( USwitchboardEditorSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FSwitchboardEditorSettingsCustomization::MakeInstance) )
116 Вызывает PropertyModule.RegisterCustomClassLayout( USwitchboardProjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FSwitchboardProjectSettingsCustomization::MakeInstance) )
121 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FDisplayClusterRootActorReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDisplayClusterRootActorReferenceDetailCustomization::MakeInstance) )
126 Записывает в DeferredStartDelegateHandle значение FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FSwitchboardEditorModule::OnEngineInitComplete)
128 Ветка препроцессора — #if SWITCHBOARD_LISTENER_AUTOLAUNCH
129   Записывает в bCachedAutolaunchEnabled значение GetListenerAutolaunchEnabled_Internal()
```

<a id="sym-907212"></a>

## FSwitchboardEditorModule::ShutdownModule

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 134 · function

```
void FSwitchboardEditorModule::ShutdownModule()
```

AST · строки 134–150

```
136 Если (!IsRunningCommandlet() && UObjectInitialized() && !IsEngineExitRequested())
138   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
139   Вызывает PropertyModule.UnregisterCustomClassLayout(USwitchboardEditorSettings::StaticClass()->GetFName())
140   Вызывает PropertyModule.UnregisterCustomClassLayout(USwitchboardProjectSettings::StaticClass()->GetFName())
142   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
144     Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Switchboard")
145     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Switchboard")
148   Вызывает FSwitchboardMenuEntry::Unregister()
```

<a id="sym-907213"></a>

## FSwitchboardEditorModule::LaunchSwitchboard

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 153 · function

```
bool FSwitchboardEditorModule::LaunchSwitchboard(const FString & Arguments)
```

AST · строки 153–161

```
155 Объявляет — const FString ScriptArgs = FString::Printf(TEXT("\"%s\" %s"), *GetDefault<USwitchboardEditorSettings>()->VirtualEnvironmentPath.Path, *Arguments );
160 Возвращает RunProcess(GetSbExePath(), ScriptArgs)
```

<a id="sym-907214"></a>

## FSwitchboardEditorModule::CompileSwitchboardListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 163 · function

```
bool FSwitchboardEditorModule::CompileSwitchboardListener() const
```

AST · строки 163–193

```
165 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
167 Если (!DesktopPlatform || !DesktopPlatform->IsUnrealBuildToolAvailable() || DesktopPlatform->IsUnrealBuildToolRunning())
169   Возвращает false
172 Объявляет — FFeedbackContext* FeedbackContext = GWarn;
173 Вызывает check(FeedbackContext)
175 Объявляет — FScopedSlowTask SlowTask(1.0f, LOCTEXT("BuildingSwitchboardListener", "Building SwitchboardListener..."), true /* bIsEnabled */, *FeedbackContext);
176 Вызывает SlowTask.MakeDialog(false /*bShowCancelButton*/, false /*bAllowInPie*/)
178 Объявляет — const FString Arguments = FString::Printf(TEXT("SwitchboardListener Development %s -Progress"), FPlatformMisc::GetUBTPlatform() );
182 Объявляет — int32 ExitCode;
184 Вызывает DesktopPlatform->RunUnrealBuildTool( LOCTEXT("BuildingSwitchboardListener", "Building SwitchboardListener..."), FPaths::RootDir(), Arguments, FeedbackContext, ExitCode )
192 Возвращает !ExitCode
```

<a id="sym-907215"></a>

## FSwitchboardEditorModule::LaunchListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 195 · function

```
bool FSwitchboardEditorModule::LaunchListener()
```

AST · строки 195–201

```
197 Объявляет — const FString ListenerPath = GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath();
198 Объявляет — const FString ListenerArgs = GetDefault<USwitchboardEditorSettings>()->ListenerCommandlineArguments;
200 Возвращает RunProcess(ListenerPath, ListenerArgs)
```

<a id="sym-907216"></a>

## FSwitchboardEditorModule::CreateNewConfig

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 203 · function

```
bool FSwitchboardEditorModule::CreateNewConfig(const FSwitchboardNewConfigUserOptions & NewConfigUserOptions)
```

AST · строки 203–277

```
205 Объявляет — FSwitchboardScriptArguments ScriptArgs;
207 Записывает в ScriptArgs.ConfigName значение NewConfigUserOptions.ConfigName
208 Записывает в ScriptArgs.EngineDir значение FPaths::ConvertRelativePathToFull(FPaths::EngineDir())
209 Записывает в ScriptArgs.ProjectPath значение FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath())
212 Если (const UWorld* World = GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr)
214   Объявляет — FString ClassName, PackageName, ObjectName, SubObjectName;
215   Вызывает FPackageName::SplitFullObjectPath(World->PersistentLevel.GetPathName(), ClassName, PackageName, ObjectName, SubObjectName, true)
216   Записывает в ScriptArgs.Map значение PackageName
220 Если (const AActor* DCRA = NewConfigUserOptions.DCRA.DCRA.Get())
222   Объявляет — FString ClassName, PackageName, ObjectName, SubObjectName;
224   Вызывает FPackageName::SplitFullObjectPath(DCRA->GetClass()->GetFullName(), ClassName, PackageName, ObjectName, SubObjectName, true)
226   Объявляет — const FString Extension = FPackageName::GetAssetPackageExtension();
227   Объявляет — const FString RelativeFilepath = FPackageName::LongPackageNameToFilename(PackageName, Extension);
228   Объявляет — const FString AbsoluteFilepath = FPaths::ConvertRelativePathToFull(RelativeFilepath);
230   Если (FPaths::FileExists(AbsoluteFilepath))
232     Записывает в ScriptArgs.DisplayClusterConfigPath значение AbsoluteFilepath
236 Записывает в ScriptArgs.bUseLocalhost значение NewConfigUserOptions.bUseLocalhost
237 Записывает в ScriptArgs.bAutoConnect значение NewConfigUserOptions.bAutoConnect
238 Записывает в ScriptArgs.NumEditorDevices значение NewConfigUserOptions.NumEditorDevices
242 Объявляет — FString ScriptArgsString;
244 Объявляет — const bool bSBArgsOk = FJsonObjectConverter::UStructToJsonObjectString(ScriptArgs, ScriptArgsString, 0, 0, 0, nullptr, false);
245 Вызывает check(bSBArgsOk)
248 Объявляет — const FString ScriptArgsFilepath = FPaths::CreateTempFilename( WCHAR_TO_TCHAR(std::filesystem::temp_directory_path().wstring().c_str()), TEXT("sb_script_args_"), TEXT(".json") );
254 Если (!FFileHelper::SaveStringToFile(ScriptArgsString, *ScriptArgsFilepath))
256   Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "Could not save temp script arguments file '%ls'", *ScriptArgsFilepath)
257   Возвращает false
260 Вызывает UE_LOGF(LogSwitchboardPlugin, Verbose, "Will launch Switchboard using script arguments: '%ls' which were saved in: '%ls'", *ScriptArgsString, *ScriptArgsFilepath )
265 Объявляет — const FString PluginContentDir = IPluginManager::Get().FindPlugin(TEXT("Switchboard"))->GetContentDir();
266 Объявляет — const FString ScriptPath = UE::Switchboard::Private::ConcatPaths(PluginContentDir, "Python", "sb_script_new_config.py");
271 Объявляет — const FString Arguments = FString::Printf(TEXT("--defaultenv --script \"%s\" --scriptargs \"%s\""), *ScriptPath, *ScriptArgsFilepath );
276 Возвращает LaunchSwitchboard(Arguments)
```

<a id="sym-907217"></a>

## FSwitchboardEditorModule::RunProcess

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 279 · function

```
bool FSwitchboardEditorModule::RunProcess(const FString & InExe,const FString & InArgs)
```

AST · строки 279–293

```
281 Объявляет — const bool bLaunchDetached = false;
282 Объявляет — const bool bLaunchHidden = false;
283 Объявляет — const bool bLaunchReallyHidden = false;
284 Объявляет — uint32* OutProcessId = nullptr;
285 Объявляет — const int32 PriorityModifier = 0;
286 Объявляет — const TCHAR* WorkingDirectory = nullptr;
287 Объявляет — void* PipeWriteChild = nullptr;
289 Вызывает UE_LOGF(LogSwitchboardPlugin, Display, "Launching: %ls %ls", *InExe, *InArgs)
291 Объявляет — const FProcHandle Handle = FPlatformProcess::CreateProc(*InExe, *InArgs, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessId, PriorityModifier, WorkingDirectory, PipeWriteChild);
292 Возвращает Handle.IsValid()
```

<a id="sym-907218"></a>

## FSwitchboardEditorModule::GetSwitchboardInstallState

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 296 · function

```
FSwitchboardEditorModule::ESwitchboardInstallState FSwitchboardEditorModule::GetSwitchboardInstallState()
```

AST · строки 296–324

```
298 Объявляет — TSharedFuture<FSwitchboardVerifyResult> Result = GetVerifyResult();
300 Если (!Result.IsReady())
302   Возвращает ESwitchboardInstallState::VerifyInProgress
305 Если (Result.Get().Summary != FSwitchboardVerifyResult::ESummary::Success)
307   Возвращает ESwitchboardInstallState::NeedInstallOrRepair
310 Ветка препроцессора — #if SWITCHBOARD_SHORTCUTS
311   Объявляет — const bool bListenerDesktopShortcutExists = DoesShortcutExist(EShortcutApp::Listener, EShortcutLocation::Desktop) == EShortcutCompare::AlreadyExists;
312   Объявляет — const bool bListenerProgramsShortcutExists = DoesShortcutExist(EShortcutApp::Listener, EShortcutLocation::Programs) == EShortcutCompare::AlreadyExists;
313   Объявляет — const bool bAppDesktopShortcutExists = DoesShortcutExist(EShortcutApp::Switchboard, EShortcutLocation::Desktop) == EShortcutCompare::AlreadyExists;
314   Объявляет — const bool bAppProgramsShortcutExists = DoesShortcutExist(EShortcutApp::Switchboard, EShortcutLocation::Programs) == EShortcutCompare::AlreadyExists;
316   Если (!bListenerDesktopShortcutExists || !bListenerProgramsShortcutExists || !bAppDesktopShortcutExists || !bAppProgramsShortcutExists)
319     Возвращает ESwitchboardInstallState::ShortcutsMissing
323 Возвращает ESwitchboardInstallState::Nominal
```

<a id="sym-907219"></a>

## FSwitchboardEditorModule::GetVerifyResult

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 327 · function

```
TSharedFuture<FSwitchboardVerifyResult> FSwitchboardEditorModule::GetVerifyResult(bool bForceRefresh)
```

AST · строки 327–373

```
329 Объявляет — const FString CurrentVenv = GetDefault<USwitchboardEditorSettings>()->VirtualEnvironmentPath.Path;
331 Если (bForceRefresh || !VerifyResult.IsValid() || VerifyPath != CurrentVenv)
333   Ветка препроцессора — #if SWITCHBOARD_SHORTCUTS
334     Вызывает CachedShortcutCompares.Empty()
337   Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "Issuing verify for venv: %ls", *CurrentVenv)
339   Объявляет — TFuture<FSwitchboardVerifyResult> Future = FSwitchboardVerifyResult::RunVerify(CurrentVenv);
340   Записывает в Future значение Future.Next([Venv = CurrentVenv](const FSwitchboardVerifyResult& Result) { UE_LOGF(LogSwitchboardPlugin, Log, "Verify complete for venv: %ls", *Venv); UE_LOGF(LogSwitchboardPlugin, Log, "Verify summary: %d", int(Result.Summary)); UE_LOGF(LogSwitchboardPlugin, Log, "Verify log: %ls", *Result.Log); // Disabled hiding for now; new dropdown menu items have been added which have no other UI, // and some user confusion has been reported. We need to revisit this UX. #if 0 // #if SWITCHBOARD_SHORTCUTS // On platforms where we support creating shortcuts, once shortcuts have been created, // we hide our toolbar button to yield space. // This task gets us from the future back onto the main thread prior to manipulating the UI. Async(EAsyncExecution::TaskGraphMainThread, []() { if (FSwitchboardEditorModule::Get().GetSwitchboardInstallState() == ESwitchboardInstallState::Nominal) { FSwitchboardMenuEntry::RemoveMenu(); } else { FSwitchboardMenuEntry::AddMenu(); } }); #endif return Result; })
368   Записывает в VerifyPath значение CurrentVenv
369   Записывает в VerifyResult значение Future.Share()
372 Возвращает VerifyResult
```

<a id="sym-907220"></a>

## FSwitchboardEditorModule::GetVerifyResult::__anon402ec50e0102

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 341 · function

```
FSwitchboardEditorModule::GetVerifyResult::__anon402ec50e0102(const FSwitchboardVerifyResult& Result)
```

Лямбда AST · строки 341–366

```
340 Захват лямбды — [Venv = CurrentVenv]
342 Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "Verify complete for venv: %ls", *Venv)
343 Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "Verify summary: %d", int(Result.Summary))
344 Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "Verify log: %ls", *Result.Log)
348 Ветка препроцессора — #if 0 // #if SWITCHBOARD_SHORTCUTS
353   Вызывает Async(EAsyncExecution::TaskGraphMainThread, []() { if (FSwitchboardEditorModule::Get().GetSwitchboardInstallState() == ESwitchboardInstallState::Nominal) { FSwitchboardMenuEntry::RemoveMenu(); } else { FSwitchboardMenuEntry::AddMenu(); } })
365 Возвращает Result
```

<a id="sym-907221"></a>

## FSwitchboardEditorModule::IsListenerAutolaunchEnabled

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 377 · function

```
bool FSwitchboardEditorModule::IsListenerAutolaunchEnabled(bool bForceRefreshCache)
```

AST · строки 377–385

```
379 Если (bForceRefreshCache)
381   Записывает в bCachedAutolaunchEnabled значение GetListenerAutolaunchEnabled_Internal()
384 Возвращает bCachedAutolaunchEnabled
```

<a id="sym-907222"></a>

## FSwitchboardEditorModule::GetListenerAutolaunchEnabled_Internal

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 388 · function

```
bool FSwitchboardEditorModule::GetListenerAutolaunchEnabled_Internal() const
```

AST · строки 388–393

```
390 Объявляет — const FString& ExistingCmd = UE::SwitchboardListener::Autolaunch::GetInvocation(LogSwitchboardPlugin).TrimEnd();
391 Объявляет — const FString& ConfigCmd = GetDefault<USwitchboardEditorSettings>()->GetListenerInvocation().TrimEnd();
392 Возвращает ExistingCmd == ConfigCmd
```

<a id="sym-907223"></a>

## FSwitchboardEditorModule::SetListenerAutolaunchEnabled

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 396 · function

```
bool FSwitchboardEditorModule::SetListenerAutolaunchEnabled(bool bEnabled)
```

AST · строки 396–412

```
398 Объявляет — bool bSucceeded = false;
400 Если (bEnabled)
402   Объявляет — const FString CommandLine = GetDefault<USwitchboardEditorSettings>()->GetListenerInvocation();
403   Записывает в bSucceeded значение UE::SwitchboardListener::Autolaunch::SetInvocation(CommandLine, LogSwitchboardPlugin)
405 Иначе
407   Записывает в bSucceeded значение UE::SwitchboardListener::Autolaunch::RemoveInvocation(LogSwitchboardPlugin)
410 Записывает в bCachedAutolaunchEnabled значение GetListenerAutolaunchEnabled_Internal()
411 Возвращает bSucceeded
```

<a id="sym-907224"></a>

## FSwitchboardEditorModule::DoesShortcutExist

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 417 · function

```
FSwitchboardEditorModule::EShortcutCompare FSwitchboardEditorModule::DoesShortcutExist(EShortcutApp App,EShortcutLocation Location,bool bForceRefreshCache)
```

AST · строки 417–439

```
423 Объявляет — using namespace UE::Switchboard::Private::Shorcuts;
425 Объявляет — const TPair<EShortcutApp, EShortcutLocation> CacheKey{ App, Location };
427 Если (!bForceRefreshCache)
429   Если (const EShortcutCompare* CachedResult = CachedShortcutCompares.Find(CacheKey))
431     Возвращает *CachedResult
435 Объявляет — const FShortcutParams ExpectedParams = BuildShortcutParams(App, Location);
436 Объявляет — const EShortcutCompare Result = CompareShortcut(ExpectedParams);
437 Записывает в CachedShortcutCompares.FindOrAdd(CacheKey) значение Result
438 Возвращает Result
```

<a id="sym-907225"></a>

## FSwitchboardEditorModule::CreateOrUpdateShortcut

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 442 · function

```
bool FSwitchboardEditorModule::CreateOrUpdateShortcut(EShortcutApp App,EShortcutLocation Location)
```

AST · строки 442–453

```
444 Объявляет — using namespace UE::Switchboard::Private::Shorcuts;
446 Объявляет — const FShortcutParams Params = BuildShortcutParams(App, Location);
447 Объявляет — const bool bResult = UE::Switchboard::Private::Shorcuts::CreateOrUpdateShortcut(Params);
449 Объявляет — const bool bForceUpdateCache = true;
450 Операция — (void)DoesShortcutExist(App, Location, bForceUpdateCache)
452 Возвращает bResult
```

<a id="sym-907226"></a>

## FSwitchboardEditorModule::OnEngineInitComplete

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 457 · function

```
void FSwitchboardEditorModule::OnEngineInitComplete()
```

AST · строки 457–466

```
459 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(DeferredStartDelegateHandle)
460 Вызывает DeferredStartDelegateHandle.Reset()
462 Вызывает RunDefaultOSCListener()
465 Вызывает GetVerifyResult(true)
```

<a id="sym-907227"></a>

## FSwitchboardEditorModule::OnEditorSettingsModified

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 469 · function

```
bool FSwitchboardEditorModule::OnEditorSettingsModified()
```

AST · строки 469–492

```
471 Ветка препроцессора — #if SWITCHBOARD_LISTENER_AUTOLAUNCH
474   Объявляет — const FString AutolaunchEntryExecutable = UE::SwitchboardListener::Autolaunch::GetInvocationExecutable(LogSwitchboardPlugin);
475   Если (!AutolaunchEntryExecutable.IsEmpty())
477     Объявляет — const FString ConfigExecutable = GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath();
478     Если (AutolaunchEntryExecutable == ConfigExecutable)
480       Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "Updating listener auto-launch entry")
481       Вызывает SetListenerAutolaunchEnabled(true)
483     Иначе
485       Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "NOT updating listener auto-launch; paths differ:\n\t%ls\n\t%ls", *AutolaunchEntryExecutable, *ConfigExecutable)
491 Возвращает true
```

<a id="sym-907228"></a>

## FSwitchboardEditorModule::RunDefaultOSCListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 495 · function

```
void FSwitchboardEditorModule::RunDefaultOSCListener()
```

AST · строки 495–507

```
497 Объявляет — USwitchboardProjectSettings* SwitchboardProjectSettings = USwitchboardProjectSettings::GetSwitchboardProjectSettings();
498 Объявляет — FSoftObjectPath SwitchboardOSCListener = SwitchboardProjectSettings->SwitchboardOSCListener;
499 Если (SwitchboardOSCListener.IsValid())
501   Объявляет — UObject* SwitchboardOSCListenerObject = SwitchboardOSCListener.TryLoad();
502   Если (SwitchboardOSCListenerObject && IsValidChecked(SwitchboardOSCListenerObject) && !SwitchboardOSCListenerObject->IsUnreachable() && GEditor)
504     Вызывает GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->TryRun(SwitchboardOSCListenerObject)
```

<a id="sym-907229"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.cpp, строка 510 · prototype

```
IMPLEMENT_MODULE(FSwitchboardEditorModule,SwitchboardEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-907230"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSwitchboardPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-907231"></a>

## UE::Switchboard::Private::ConcatPaths

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 24 · function

```
FString UE::Switchboard::Private::ConcatPaths(FString BaseDir,TPaths...InPaths)
```

AST · строки 24–27

```
26 Возвращает (FPaths::ConvertRelativePathToFull(BaseDir) / ... / InPaths)
```

<a id="sym-907232"></a>

## FSwitchboardEditorModule::GetSbScriptsPath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 34 · prototype

```
const FString & FSwitchboardEditorModule::GetSbScriptsPath()
```

[Разбор связанной реализации](symbols-0908.md#sym-907207)

<a id="sym-907233"></a>

## FSwitchboardEditorModule::GetSbThirdPartyPath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 35 · prototype

```
const FString & FSwitchboardEditorModule::GetSbThirdPartyPath()
```

[Разбор связанной реализации](symbols-0908.md#sym-907208)

<a id="sym-907234"></a>

## FSwitchboardEditorModule::GetSbExePath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 36 · prototype

```
const FString & FSwitchboardEditorModule::GetSbExePath()
```

[Разбор связанной реализации](symbols-0908.md#sym-907209)

<a id="sym-907235"></a>

## FSwitchboardEditorModule::Get

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 44 · function

```
FSwitchboardEditorModule & FSwitchboardEditorModule::Get()
```

Границы Ctags · строки 44–48

```
46 Объявляет — static const FName ModuleName = "SwitchboardEditor";
47 Возвращает FModuleManager::LoadModuleChecked<FSwitchboardEditorModule>(ModuleName)
```

<a id="sym-907236"></a>

## FSwitchboardEditorModule::StartupModule

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 51 · prototype

```
void FSwitchboardEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907211)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-907237"></a>

## FSwitchboardEditorModule::ShutdownModule

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 52 · prototype

```
void FSwitchboardEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907212)

<a id="sym-907238"></a>

## FSwitchboardEditorModule::LaunchSwitchboard

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 55 · prototype

```
bool FSwitchboardEditorModule::LaunchSwitchboard(const FString & Arguments=FString ())
```

[Разбор связанной реализации](symbols-0908.md#sym-907213)

<a id="sym-907239"></a>

## FSwitchboardEditorModule::LaunchListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 56 · prototype

```
bool FSwitchboardEditorModule::LaunchListener()
```

[Разбор связанной реализации](symbols-0908.md#sym-907215)

<a id="sym-907240"></a>

## FSwitchboardEditorModule::CreateNewConfig

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 65 · prototype

```
bool FSwitchboardEditorModule::CreateNewConfig(const FSwitchboardNewConfigUserOptions & NewConfigUserOptions)
```

[Разбор связанной реализации](symbols-0908.md#sym-907216)

Комментарий исходника

```
Launches Switchboard with a new config that matches the current scene

@param NewConfigUserOptions User options for New Config creation

@return Returns true if successful
```

<a id="sym-907241"></a>

## FSwitchboardEditorModule::CompileSwitchboardListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 72 · prototype

```
bool FSwitchboardEditorModule::CompileSwitchboardListener() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907214)

Комментарий исходника

```
Compiles SwitchboardListener (Development configuration)

@return Returns true if successful
```

<a id="sym-907242"></a>

## FSwitchboardEditorModule::GetSwitchboardInstallState

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 83 · prototype

```
ESwitchboardInstallState FSwitchboardEditorModule::GetSwitchboardInstallState()
```

[Разбор связанной реализации](symbols-0908.md#sym-907218)

<a id="sym-907243"></a>

## FSwitchboardEditorModule::GetVerifyResult

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 85 · prototype

```
TSharedFuture<FSwitchboardVerifyResult> FSwitchboardEditorModule::GetVerifyResult(bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0908.md#sym-907219)

<a id="sym-907244"></a>

## FSwitchboardEditorModule::IsListenerAutolaunchEnabled

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 92 · prototype

```
bool FSwitchboardEditorModule::IsListenerAutolaunchEnabled(bool bForceRefreshCache=false)
```

[Разбор связанной реализации](symbols-0908.md#sym-907221)

Комментарий исходника

```
Returns whether (this engine's) SwitchboardListener is configured to run automatically.
Defaults to returning a cached value to avoid hitting the registry.
```

<a id="sym-907245"></a>

## FSwitchboardEditorModule::SetListenerAutolaunchEnabled

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 95 · prototype

```
bool FSwitchboardEditorModule::SetListenerAutolaunchEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0908.md#sym-907223)

Комментарий исходника

```
Enables or disables auto-run of SwitchboardListener.
```

<a id="sym-907246"></a>

## FSwitchboardEditorModule::DoesShortcutExist

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 107 · prototype

```
EShortcutCompare FSwitchboardEditorModule::DoesShortcutExist(EShortcutApp App,EShortcutLocation Location,bool bForceRefreshCache=false)
```

[Разбор связанной реализации](symbols-0908.md#sym-907224)

Комментарий исходника

```
Returns whether shortcuts exist for (this engine's) Switchboard / Listener.
Defaults to returning a cached value to avoid hitting the filesystem.
```

<a id="sym-907247"></a>

## FSwitchboardEditorModule::CreateOrUpdateShortcut

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 110 · prototype

```
bool FSwitchboardEditorModule::CreateOrUpdateShortcut(EShortcutApp App,EShortcutLocation Location)
```

[Разбор связанной реализации](symbols-0908.md#sym-907225)

Комментарий исходника

```
Creates (or replaces) shortcuts for Switchboard / Listener.
```

<a id="sym-907248"></a>

## FSwitchboardEditorModule::GetDisplayClusterRootActorClass

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 114 · prototype

```
UClass * FSwitchboardEditorModule::GetDisplayClusterRootActorClass()
```

[Разбор связанной реализации](symbols-0908.md#sym-907210)

Комментарий исходника

```
Returns the DCRA class, nullptr if it doesn't exist (i.e. nDisplay plugin is not enabled)
```

<a id="sym-907249"></a>

## FSwitchboardEditorModule::OnEngineInitComplete

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 117 · prototype

```
void FSwitchboardEditorModule::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0908.md#sym-907226)

<a id="sym-907250"></a>

## FSwitchboardEditorModule::OnEditorSettingsModified

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 118 · prototype

```
bool FSwitchboardEditorModule::OnEditorSettingsModified()
```

[Разбор связанной реализации](symbols-0908.md#sym-907227)

<a id="sym-907251"></a>

## FSwitchboardEditorModule::RunDefaultOSCListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 120 · prototype

```
void FSwitchboardEditorModule::RunDefaultOSCListener()
```

[Разбор связанной реализации](symbols-0908.md#sym-907228)

<a id="sym-907252"></a>

## FSwitchboardEditorModule::RunProcess

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 122 · prototype

```
bool FSwitchboardEditorModule::RunProcess(const FString & InExe,const FString & InArgs)
```

[Разбор связанной реализации](symbols-0908.md#sym-907217)

<a id="sym-907253"></a>

## FSwitchboardEditorModule::GetListenerAutolaunchEnabled_Internal

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorModule.h, строка 132 · prototype

```
bool FSwitchboardEditorModule::GetListenerAutolaunchEnabled_Internal() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907222)

<a id="sym-907254"></a>

## USwitchboardEditorSettings::USwitchboardEditorSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorSettings.cpp, строка 9 · function

```
USwitchboardEditorSettings::USwitchboardEditorSettings()
```

AST · строки 9–15

```
11 Объявляет — using namespace UE::Switchboard::Private;
13 Записывает в VirtualEnvironmentPath.Path значение ConcatPaths(FPaths::EngineDir(), "Extras", "ThirdPartyNotUE", "SwitchboardThirdParty", "Python")
```

<a id="sym-907255"></a>

## USwitchboardEditorSettings::GetSwitchboardEditorSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorSettings.cpp, строка 18 · function

```
USwitchboardEditorSettings * USwitchboardEditorSettings::GetSwitchboardEditorSettings()
```

AST · строки 18–21

```
20 Возвращает GetMutableDefault<USwitchboardEditorSettings>()
```

<a id="sym-907256"></a>

## USwitchboardEditorSettings::GetListenerPlatformPath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorSettings.cpp, строка 24 · function

```
FString USwitchboardEditorSettings::GetListenerPlatformPath() const
```

AST · строки 24–30

```
26 Объявляет — FString Path = FPaths::ConvertRelativePathToFull( FPlatformProcess::GenerateApplicationPath(TEXT("SwitchboardListener"), EBuildConfiguration::Development));
28 Вызывает FPaths::MakePlatformFilename(Path)
29 Возвращает Path
```

<a id="sym-907257"></a>

## USwitchboardEditorSettings::GetListenerInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorSettings.cpp, строка 33 · function

```
FString USwitchboardEditorSettings::GetListenerInvocation() const
```

AST · строки 33–36

```
35 Возвращает FString::Printf(TEXT("\"%s\" %s"), *GetListenerPlatformPath(), *ListenerCommandlineArguments)
```

<a id="sym-907258"></a>

## FSwitchboardEditorStyle::FSwitchboardEditorStyle

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorStyle.cpp, строка 13 · function

```
FSwitchboardEditorStyle::FSwitchboardEditorStyle()
```

AST · строки 13–34

```
14 Инициализирует — : FSlateStyleSet("SwitchboardEditorStyle")
16 Объявляет — static const FVector2D Icon32x32(32.0f, 32.0f);
18 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("Switchboard"))->GetContentDir();
19 Вызывает SetContentRoot(ContentDir)
20 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
23 Вызывает Set("Switchboard.LaunchSwitchboard", new IMAGE_BRUSH("Icons/Switchboard_40x", FVector2D(40.0f, 40.0f)))
25 Вызывает Set("Settings.RowBorder.Warning", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.0f, FStyleColors::Warning, 1.0f))
26 Вызывает Set("Settings.RowBorder.Nominal", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.0f, FStyleColors::Success, 1.0f))
28 Вызывает Set("Wizard.Background", new FSlateColorBrush(FStyleColors::Panel))
30 Вызывает Set("Settings.Icons.Warning", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-triangle-large", Icon32x32, FStyleColors::Warning))
31 Вызывает Set("Settings.Icons.Nominal", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-triangle-large", Icon32x32, FStyleColors::Success))
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-907259"></a>

## FSwitchboardEditorStyle::~FSwitchboardEditorStyle

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorStyle.cpp, строка 36 · function

```
FSwitchboardEditorStyle::~FSwitchboardEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-907260"></a>

## FSwitchboardEditorStyle::Get

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorStyle.cpp, строка 41 · function

```
FSwitchboardEditorStyle & FSwitchboardEditorStyle::Get()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FSwitchboardEditorStyle Inst;
44 Возвращает Inst
```

<a id="sym-907261"></a>

## FSwitchboardEditorStyle::Get

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorStyle.h, строка 14 · prototype

```
FSwitchboardEditorStyle & FSwitchboardEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0908.md#sym-907260)

<a id="sym-907262"></a>

## FSwitchboardEditorStyle::FSwitchboardEditorStyle

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorStyle.h, строка 17 · prototype

```
FSwitchboardEditorStyle::FSwitchboardEditorStyle()
```

[Разбор связанной реализации](symbols-0908.md#sym-907258)

<a id="sym-907263"></a>

## FSwitchboardEditorStyle::~FSwitchboardEditorStyle

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardEditorStyle.h, строка 18 · prototype

```
FSwitchboardEditorStyle::~FSwitchboardEditorStyle()
```

[Разбор связанной реализации](symbols-0908.md#sym-907259)

<a id="sym-907264"></a>

## FSwitchboardUICommands::FSwitchboardUICommands

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 33 · function

```
FSwitchboardUICommands::FSwitchboardUICommands()
```

AST · строки 33–35

```
34 Инициализирует — : TCommands<FSwitchboardUICommands>("Switchboard", LOCTEXT("SwitchboardCommands", "Switchboard"), NAME_None, FSwitchboardEditorStyle::Get().GetStyleSetName())
35 Пустое тело функции.
```

<a id="sym-907265"></a>

## FSwitchboardUICommands::RegisterCommands

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 37 · function

```
void FSwitchboardUICommands::RegisterCommands()
```

AST · строки 37–42

```
39 Вызывает UI_COMMAND(LaunchSwitchboard, "Launch Switchboard", "Launch Switchboard", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(LaunchSwitchboardListener, "Launch Switchboard Listener", "Launch Switchboard Listener", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(CreateNewConfig, "Create Config", "Create Config", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-907266"></a>

## FSwitchboardMenuEntryImpl::FSwitchboardMenuEntryImpl

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 52 · function

```
FSwitchboardMenuEntryImpl::FSwitchboardMenuEntryImpl()
```

AST · строки 52–69

```
54 Вызывает FSwitchboardUICommands::Register()
56 Вызывает Actions->MapAction(FSwitchboardUICommands::Get().LaunchSwitchboard, FExecuteAction::CreateRaw(this, &FSwitchboardMenuEntryImpl::OnLaunchSwitchboard), FCanExecuteAction())
60 Вызывает Actions->MapAction(FSwitchboardUICommands::Get().LaunchSwitchboardListener, FExecuteAction::CreateRaw(this, &FSwitchboardMenuEntryImpl::OnLaunchSwitchboardListener), FCanExecuteAction())
64 Вызывает Actions->MapAction(FSwitchboardUICommands::Get().CreateNewConfig, FExecuteAction::CreateRaw(this, &FSwitchboardMenuEntryImpl::OnLaunchWithNewConfig), FCanExecuteAction())
68 Вызывает AddMenu()
```

<a id="sym-907267"></a>

## FSwitchboardMenuEntryImpl::AddMenu

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 71 · function

```
void FSwitchboardMenuEntryImpl::AddMenu()
```

AST · строки 71–103

```
73 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
74 Если (Menu->FindSection("Switchboard"))
76   Завершает вызов без значения
79 Объявляет — FToolMenuSection& Section = Menu->AddSection("Switchboard");
83 Объявляет — FToolMenuEntry SwitchboardButtonEntry = FToolMenuEntry::InitToolBarButton(FSwitchboardUICommands::Get().LaunchSwitchboard);
84 Вызывает SwitchboardButtonEntry.SetCommandList(Actions)
86 Вызывает Section.AddEntry(SwitchboardButtonEntry)
91 Объявляет — const FToolMenuEntry SwitchboardComboEntry = FToolMenuEntry::InitComboButton( "SwitchboardMenu", FUIAction(), FOnGetContent::CreateRaw(this, &FSwitchboardMenuEntryImpl::CreateMenuEntries), TAttribute<FText>::Create([this]() { return LOCTEXT("LaunchSwitchboard", "Switchboard"); }), LOCTEXT("SwitchboardTooltip", "Actions related to the SwitchboardListener"), FSlateIcon(), true //bInSimpleComboBox );
101 Вызывает Section.AddEntry(SwitchboardComboEntry)
```

<a id="sym-907268"></a>

## FSwitchboardMenuEntryImpl::AddMenu::__anon7fc046680102

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 95 · function

```
FSwitchboardMenuEntryImpl::AddMenu::__anon7fc046680102()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает LOCTEXT("LaunchSwitchboard", "Switchboard")
```

<a id="sym-907269"></a>

## FSwitchboardMenuEntryImpl::RemoveMenu

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 105 · function

```
void FSwitchboardMenuEntryImpl::RemoveMenu()
```

AST · строки 105–112

```
107 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
108 Если (Menu->FindSection("Switchboard"))
110   Вызывает Menu->RemoveSection("Switchboard")
```

<a id="sym-907270"></a>

## FSwitchboardMenuEntryImpl::~FSwitchboardMenuEntryImpl

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 114 · function

```
FSwitchboardMenuEntryImpl::~FSwitchboardMenuEntryImpl()
```

AST · строки 114–120

```
116 Если (!IsEngineExitRequested() && UObjectInitialized())
118   Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "Switchboard")
```

<a id="sym-907271"></a>

## FSwitchboardMenuEntryImpl::CreateMenuEntries

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 122 · function

```
TSharedRef<SWidget> FSwitchboardMenuEntryImpl::CreateMenuEntries()
```

AST · строки 122–160

```
124 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
125 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Actions);
127 Вызывает MenuBuilder.BeginSection("Switchboard", LOCTEXT("SwitchboardListener", "Listener"))
129 Вызывает MenuBuilder.AddMenuEntry(FSwitchboardUICommands::Get().LaunchSwitchboardListener)
131 Ветка препроцессора — #if SWITCHBOARD_LISTENER_AUTOLAUNCH
132   Вызывает MenuBuilder.AddMenuSeparator()
134   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ListenerAutolaunchLabel", "Launch Switchboard Listener on Login"), LOCTEXT("ListenerAutolaunchTooltip", "Controls whether SwitchboardListener runs automatically when you log into Windows."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSwitchboardMenuEntryImpl::ToggleAutolaunch), FCanExecuteAction(), FGetActionCheckState::CreateLambda([&]() { return FSwitchboardEditorModule::Get().IsListenerAutolaunchEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
151 Вызывает MenuBuilder.EndSection()
153 Вызывает MenuBuilder.BeginSection("Switchboard", LOCTEXT("SwitchboardConfig", "Config"))
155 Вызывает MenuBuilder.AddMenuEntry(FSwitchboardUICommands::Get().CreateNewConfig)
157 Вызывает MenuBuilder.EndSection()
159 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-907272"></a>

## FSwitchboardMenuEntryImpl::CreateMenuEntries::__anon7fc046680202

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 142 · function

```
FSwitchboardMenuEntryImpl::CreateMenuEntries::__anon7fc046680202()
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&]
143 Возвращает FSwitchboardEditorModule::Get().IsListenerAutolaunchEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-907273"></a>

## FSwitchboardMenuEntryImpl::OnLaunchSwitchboardListener

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 162 · function

```
void FSwitchboardMenuEntryImpl::OnLaunchSwitchboardListener()
```

AST · строки 162–205

```
164 Объявляет — const FString ListenerPath = GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath();
166 Если (!FPaths::FileExists(ListenerPath))
170   Объявляет — const FText Msg = LOCTEXT("CouldNotFindSwitchboardListenerCompileAskIfCompile", "Could not find SwitchboardListener. Would you like to compile it? ");
172   Если (EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, Msg))
175     Если (!FSwitchboardEditorModule::Get().CompileSwitchboardListener())
177       Объявляет — const FText ErrorMsg = LOCTEXT("FailedToCompileSwitchboardListenerCompileIDE", "Failed to compile SwitchboardListener. Please compile with UGS or your IDE");
178       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
179       Завершает вызов без значения
182   Иначе
185     Завершает вызов без значения
189 Если (!FPaths::FileExists(ListenerPath))
191   Объявляет — const FText ErrorMsg = LOCTEXT("CouldNotFindSwitchboardListenerCompileMakeSureCompiled", "Could not find SwitchboardListener! Make sure it was compiled.");
192   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
193   Завершает вызов без значения
196 Если (FSwitchboardEditorModule::Get().LaunchListener())
198   Вызывает UE_LOGF(LogSwitchboardPlugin, Display, "Successfully started SwitchboardListener")
200 Иначе
202   Объявляет — const FText ErrorMsg = LOCTEXT("UnableToStartTheListener", "Unable to start the listener! Make sure it was compiled. Check the log for details.");
203   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
```

<a id="sym-907274"></a>

## FSwitchboardMenuEntryImpl::ToggleAutolaunch

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 208 · function

```
void FSwitchboardMenuEntryImpl::ToggleAutolaunch()
```

AST · строки 208–225

```
210 Если (FSwitchboardEditorModule::Get().IsListenerAutolaunchEnabled())
212   Вызывает FSwitchboardEditorModule::Get().SetListenerAutolaunchEnabled(false)
214 Иначе
216   Если (!FPaths::FileExists(GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath()))
218     Объявляет — const FText ErrorMsg = LOCTEXT("CouldNotFindSwitchboardListenerCompileMakeSureHasBeenCompiled", "Could not find SwitchboardListener! Make sure it has been compiled.");
219     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
220     Завершает вызов без значения
223   Вызывает FSwitchboardEditorModule::Get().SetListenerAutolaunchEnabled(true)
```

<a id="sym-907275"></a>

## FSwitchboardMenuEntryImpl::OnLaunchSwitchboard

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 228 · function

```
void FSwitchboardMenuEntryImpl::OnLaunchSwitchboard()
```

AST · строки 228–246

```
230 Объявляет — const FSwitchboardVerifyResult& VerifyResult = FSwitchboardEditorModule::Get().GetVerifyResult().Get();
231 Если (VerifyResult.Summary != FSwitchboardVerifyResult::ESummary::Success)
233   Вызывает SSwitchboardSetupWizard::OpenWindow()
234   Завершает вызов без значения
237 Если (FSwitchboardEditorModule::Get().LaunchSwitchboard())
239   Вызывает UE_LOGF(LogSwitchboardPlugin, Display, "Successfully started Switchboard")
241 Иначе
243   Объявляет — const FText ErrorMsg = LOCTEXT("UnableToStartSwitchboardCheckLog", "Unable to start Switchboard! Check the log for details.");
244   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
```

<a id="sym-907276"></a>

## FSwitchboardMenuEntryImpl::OnLaunchWithNewConfig

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 248 · function

```
void FSwitchboardMenuEntryImpl::OnLaunchWithNewConfig()
```

AST · строки 248–306

```
250 Объявляет — const FSwitchboardVerifyResult& VerifyResult = FSwitchboardEditorModule::Get().GetVerifyResult().Get();
251 Если (VerifyResult.Summary != FSwitchboardVerifyResult::ESummary::Success)
253   Вызывает SSwitchboardSetupWizard::OpenWindow()
254   Завершает вызов без значения
257 Объявляет — TSharedPtr<TStructOnScope<FSwitchboardNewConfigUserOptions>> NewConfigUserOptions = MakeShared<TStructOnScope<FSwitchboardNewConfigUserOptions>>();
260 Вызывает NewConfigUserOptions->InitializeAs<FSwitchboardNewConfigUserOptions>()
263 Если (UClass* DisplayClusterRootActorClass = FSwitchboardEditorModule::GetDisplayClusterRootActorClass())
265   Объявляет — const UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
267   Объявляет — TArray<AActor*> DCRAs;
268   Вызывает UGameplayStatics::GetAllActorsOfClass(World, DisplayClusterRootActorClass, DCRAs)
270   Если (DCRAs.Num())
273     Записывает в NewConfigUserOptions->Get()->DCRA.DCRA значение DCRAs[0]
277 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
279 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
280 Объявляет — FDetailsViewArgs DetailArgs;
282 Записывает в DetailArgs.bAllowSearch значение false
283 Записывает в DetailArgs.bShowScrollBar значение true
285 Объявляет — TSharedPtr<IStructureDetailsView> NewConfigUsernOptionsDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, NewConfigUserOptions);
288 Объявляет — TSharedRef<SCustomDialog> OptionsWindow = SNew(SCustomDialog) .Title(LOCTEXT("SwitchboardNewConfigOptions", "Switchboard New Config Options")) .ToolTipText(LOCTEXT("CreateNewConfigTooltip", "This will open Switchboard and create a new config from the parameters below and the current map.")) .Content() [ NewConfigUsernOptionsDetailsView->GetWidget().ToSharedRef() ] .Buttons ({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok"), FSimpleDelegate::CreateLambda([NewConfigUserOptions]() -> void { check(NewConfigUserOptions.IsValid()); FSwitchboardEditorModule::Get().CreateNewConfig(*NewConfigUserOptions->Get()); })), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")), });
305 Вызывает OptionsWindow->Show()
```

<a id="sym-907277"></a>

## FSwitchboardMenuEntryImpl::OnLaunchWithNewConfig::__anon7fc046680302

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 298 · function

```
void FSwitchboardMenuEntryImpl::OnLaunchWithNewConfig::__anon7fc046680302()
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [NewConfigUserOptions]
299 Вызывает check(NewConfigUserOptions.IsValid())
300 Вызывает FSwitchboardEditorModule::Get().CreateNewConfig(*NewConfigUserOptions->Get())
```

<a id="sym-907278"></a>

## FSwitchboardMenuEntry::Register

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 316 · function

```
void FSwitchboardMenuEntry::Register()
```

AST · строки 316–322

```
318 Если (!IsRunningCommandlet())
320   Записывает в FSwitchboardMenuEntryImpl::Implementation значение MakeUnique<FSwitchboardMenuEntryImpl>()
```

<a id="sym-907279"></a>

## FSwitchboardMenuEntry::AddMenu

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 324 · function

```
void FSwitchboardMenuEntry::AddMenu()
```

AST · строки 324–330

```
326 Если (FSwitchboardMenuEntryImpl::Implementation)
328   Вызывает FSwitchboardMenuEntryImpl::Implementation->AddMenu()
```

<a id="sym-907280"></a>

## FSwitchboardMenuEntry::RemoveMenu

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 332 · function

```
void FSwitchboardMenuEntry::RemoveMenu()
```

AST · строки 332–338

```
334 Если (FSwitchboardMenuEntryImpl::Implementation)
336   Вызывает FSwitchboardMenuEntryImpl::Implementation->RemoveMenu()
```

<a id="sym-907281"></a>

## FSwitchboardMenuEntry::Unregister

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.cpp, строка 340 · function

```
void FSwitchboardMenuEntry::Unregister()
```

Передаёт управление FSwitchboardMenuEntryImpl::Implementation.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает FSwitchboardMenuEntryImpl::Implementation.Reset()
```

<a id="sym-907282"></a>

## FSwitchboardMenuEntry::Register

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.h, строка 11 · prototype

```
void FSwitchboardMenuEntry::Register()
```

[Разбор связанной реализации](symbols-0908.md#sym-907278)

<a id="sym-907283"></a>

## FSwitchboardMenuEntry::AddMenu

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.h, строка 12 · prototype

```
void FSwitchboardMenuEntry::AddMenu()
```

[Разбор связанной реализации](symbols-0908.md#sym-907279)

<a id="sym-907284"></a>

## FSwitchboardMenuEntry::RemoveMenu

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.h, строка 13 · prototype

```
void FSwitchboardMenuEntry::RemoveMenu()
```

[Разбор связанной реализации](symbols-0908.md#sym-907280)

<a id="sym-907285"></a>

## FSwitchboardMenuEntry::Unregister

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardMenuEntry.h, строка 14 · prototype

```
void FSwitchboardMenuEntry::Unregister()
```

[Разбор связанной реализации](symbols-0908.md#sym-907281)

<a id="sym-907286"></a>

## USwitchboardProjectSettings::USwitchboardProjectSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardProjectSettings.cpp, строка 6 · function

```
USwitchboardProjectSettings::USwitchboardProjectSettings()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-907287"></a>

## USwitchboardProjectSettings::GetSwitchboardProjectSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardProjectSettings.cpp, строка 11 · function

```
USwitchboardProjectSettings * USwitchboardProjectSettings::GetSwitchboardProjectSettings()
```

AST · строки 11–14

```
13 Возвращает GetMutableDefault<USwitchboardProjectSettings>()
```

<a id="sym-907288"></a>

## FSwitchboardUtilScript::RunInstall

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 10 · function

```
TSharedRef<FSwitchboardUtilScript> FSwitchboardUtilScript::RunInstall(FStringView VenvPath)
```

AST · строки 10–23

```
12 Объявляет — using namespace UE::Switchboard::Private;
14 Объявляет — const FString SbSetupPath = ConcatPaths(FSwitchboardEditorModule::Get().GetSbScriptsPath(), "sb_setup.py");
16 Объявляет — const FString Args = FString::Printf(TEXT("\"%s\" install --venv-dir=\"%.*s\""), *SbSetupPath, VenvPath.Len(), VenvPath.GetData());
20 Объявляет — TSharedRef<FSwitchboardUtilScript> Setup = MakeShared<FSwitchboardUtilScript>();
21 Вызывает ensure(Setup->Run(Args))
22 Возвращает Setup
```

<a id="sym-907289"></a>

## FSwitchboardUtilScript::FSwitchboardUtilScript

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 26 · function

```
FSwitchboardUtilScript::FSwitchboardUtilScript()
```

AST с фрагментами · строки 26–39

```
28 Объявляет — using namespace UE::Switchboard::Private;
30 Записывает в PythonExe значение ConcatPaths( FPaths::EngineDir(), "Binaries", "ThirdParty", "Python3", FPlatformProcess::GetBinariesSubdirectory(), #if PLATFORM_WINDOWS "pythonw.exe" #else "bin", "python3" #endif )
```

<a id="sym-907290"></a>

## FSwitchboardUtilScript::FSwitchboardUtilScript

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 42 · function

```
FSwitchboardUtilScript::FSwitchboardUtilScript(FStringView PythonVenvDir)
```

AST с фрагментами · строки 42–54

```
44 Объявляет — using namespace UE::Switchboard::Private;
46 Записывает в PythonExe значение ConcatPaths( FString(PythonVenvDir), #if PLATFORM_WINDOWS "Scripts", "pythonw.exe" #else "bin", "python3" #endif )
```

<a id="sym-907291"></a>

## FSwitchboardUtilScript::~FSwitchboardUtilScript

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 57 · function

```
FSwitchboardUtilScript::~FSwitchboardUtilScript()
```

AST · строки 57–65

```
59 Вызывает FPlatformProcess::ClosePipe(StdoutParentReadPipe, StdoutChildWritePipe)
61 Если (ProcHandle.IsValid())
63   Вызывает FPlatformProcess::TerminateProc(ProcHandle)
```

<a id="sym-907292"></a>

## FSwitchboardUtilScript::Run

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 68 · function

```
bool FSwitchboardUtilScript::Run(const FString & Args)
```

AST · строки 68–91

```
70 Если (ProcHandle.IsValid())
73   Возвращает ensure(false)
76 Если (!FPaths::FileExists(PythonExe))
78   Возвращает false
81 Объявляет — const bool bLaunchDetached = false;
82 Объявляет — const bool bLaunchHidden = true;
83 Объявляет — const bool bLaunchReallyHidden = true;
84 Объявляет — uint32 OutProcessId = 0;
85 Объявляет — const int32 PriorityModifier = 0;
86 Объявляет — const TCHAR* WorkingDirectory = nullptr;
87 Вызывает FPlatformProcess::CreatePipe(StdoutParentReadPipe, StdoutChildWritePipe)
89 Записывает в ProcHandle значение FPlatformProcess::CreateProc(*PythonExe, *Args, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &OutProcessId, PriorityModifier, WorkingDirectory, StdoutChildWritePipe)
90 Возвращает ProcHandle.IsValid()
```

<a id="sym-907293"></a>

## FSwitchboardUtilScript::PollStdoutAndReturnCode

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 94 · function

```
TOptional<int32> FSwitchboardUtilScript::PollStdoutAndReturnCode()
```

AST · строки 94–126

```
96 Если (ReturnCode.IsSet())
99   Возвращает ReturnCode
102 Если (!ProcHandle.IsValid())
104   Возвращает TOptional<int32>()
107 Объявляет — TArray<uint8> Output;
108 Если (FPlatformProcess::ReadPipeToArray(StdoutParentReadPipe, Output))
110   Вызывает StdoutBuf.Append(Output)
113 Объявляет — int32 OutReturnCode;
114 Если (FPlatformProcess::GetProcReturnCode(ProcHandle, &OutReturnCode))
116   Вызывает ReturnCode.Emplace(OutReturnCode)
119   Если (FPlatformProcess::ReadPipeToArray(StdoutParentReadPipe, Output))
121     Вызывает StdoutBuf.Append(Output)
125 Возвращает ReturnCode
```

<a id="sym-907294"></a>

## FSwitchboardVerifyResult::RunVerify

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 130 · function

```
TFuture<FSwitchboardVerifyResult> FSwitchboardVerifyResult::RunVerify(FStringView VenvPath)
```

AST · строки 130–197

```
132 Объявляет — using namespace UE::Switchboard::Private;
134 Возвращает Async(EAsyncExecution::Thread, [ VenvPath = FString(VenvPath), StartTimeSeconds = FPlatformTime::Seconds() ]() -> FSwitchboardVerifyResult { FSwitchboardVerifyResult Result; FSwitchboardUtilScript Verify(VenvPath); if (!FPaths::FileExists(Verify.PythonExe)) { UE_LOGF(LogSwitchboardPlugin, Log, "RunVerify: Python interpreter not found: %ls", *Verify.PythonExe); Result.Summary = FSwitchboardVerifyResult::ESummary::InterpreterMissing; return Result; } const FString SbSetupPath = ConcatPaths(FSwitchboardEditorModule::Get().GetSbScriptsPath(), "sb_setup.py"); const FString Args = FString::Printf(TEXT("\"%s\" verify --output-json"), *SbSetupPath); if (!Verify.Run(Args)) { UE_LOGF(LogSwitchboardPlugin, Log, "RunVerify: Failed to launch: \"%ls\" %ls", *Verify.PythonExe, *Args); Result.Summary = FSwitchboardVerifyResult::ESummary::LaunchFailed; return Result; } TOptional<int32> ReturnCode; while (!ReturnCode.IsSet()) { ReturnCode = Verify.PollStdoutAndReturnCode(); if (!ReturnCode.IsSet()) { const double VerifyTimeoutSeconds = 10.0f; const double TimeElapsed = FPlatformTime::Seconds() - StartTimeSeconds; if (TimeElapsed < VerifyTimeoutSeconds) { FPlatformProcess::Sleep(0.1f); } else { UE_LOGF(LogSwitchboardPlugin, Warning, "RunVerify: Exceeded timeout"); FPlatformProcess::TerminateProc(Verify.ProcHandle); Result.Summary = FSwitchboardVerifyResult::ESummary::Timeout; return Result; } } } FUTF8ToTCHAR Stdout(reinterpret_cast<const ANSICHAR*>(Verify.StdoutBuf.GetData()), Verify.StdoutBuf.Num()); FStringView StdoutSV(Stdout.Get(), Stdout.Length()); if (ReturnCode != 0) { UE_LOGF(LogSwitchboardPlugin, Warning, "RunVerify: Returned non-zero exit status %d", ReturnCode.GetValue()); Result.Summary = FSwitchboardVerifyResult::ESummary::UnexpectedExitStatus; Result.Log = StdoutSV; return Result; } Result.SetFromJson(StdoutSV); return Result; })
```

<a id="sym-907295"></a>

## FSwitchboardVerifyResult::RunVerify::__anon78ad2c170102

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 139 · function

```
FSwitchboardVerifyResult FSwitchboardVerifyResult::RunVerify::__anon78ad2c170102()
```

Лямбда AST · строки 139–196

```
135 Захват лямбды — [ VenvPath = FString(VenvPath), StartTimeSeconds = FPlatformTime::Seconds() ]
140 Объявляет — FSwitchboardVerifyResult Result;
142 Объявляет — FSwitchboardUtilScript Verify(VenvPath);
144 Если (!FPaths::FileExists(Verify.PythonExe))
146   Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "RunVerify: Python interpreter not found: %ls", *Verify.PythonExe)
147   Записывает в Result.Summary значение FSwitchboardVerifyResult::ESummary::InterpreterMissing
148   Возвращает Result
151 Объявляет — const FString SbSetupPath = ConcatPaths(FSwitchboardEditorModule::Get().GetSbScriptsPath(), "sb_setup.py");
152 Объявляет — const FString Args = FString::Printf(TEXT("\"%s\" verify --output-json"), *SbSetupPath);
153 Если (!Verify.Run(Args))
155   Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "RunVerify: Failed to launch: \"%ls\" %ls", *Verify.PythonExe, *Args)
157   Записывает в Result.Summary значение FSwitchboardVerifyResult::ESummary::LaunchFailed
158   Возвращает Result
161 Объявляет — TOptional<int32> ReturnCode;
162 Цикл с условием — while (!ReturnCode.IsSet())
164   Записывает в ReturnCode значение Verify.PollStdoutAndReturnCode()
165   Если (!ReturnCode.IsSet())
167     Объявляет — const double VerifyTimeoutSeconds = 10.0f;
168     Объявляет — const double TimeElapsed = FPlatformTime::Seconds() - StartTimeSeconds;
169     Если (TimeElapsed < VerifyTimeoutSeconds)
171       Вызывает FPlatformProcess::Sleep(0.1f)
173     Иначе
175       Вызывает UE_LOGF(LogSwitchboardPlugin, Warning, "RunVerify: Exceeded timeout")
176       Вызывает FPlatformProcess::TerminateProc(Verify.ProcHandle)
177       Записывает в Result.Summary значение FSwitchboardVerifyResult::ESummary::Timeout
178       Возвращает Result
183 Объявляет — FUTF8ToTCHAR Stdout(reinterpret_cast<const ANSICHAR*>(Verify.StdoutBuf.GetData()), Verify.StdoutBuf.Num());
184 Объявляет — FStringView StdoutSV(Stdout.Get(), Stdout.Length());
186 Если (ReturnCode != 0)
188   Вызывает UE_LOGF(LogSwitchboardPlugin, Warning, "RunVerify: Returned non-zero exit status %d", ReturnCode.GetValue())
189   Записывает в Result.Summary значение FSwitchboardVerifyResult::ESummary::UnexpectedExitStatus
190   Записывает в Result.Log значение StdoutSV
191   Возвращает Result
194 Вызывает Result.SetFromJson(StdoutSV)
195 Возвращает Result
```

<a id="sym-907296"></a>

## FSwitchboardVerifyResult::SetFromJson

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.cpp, строка 200 · function

```
void FSwitchboardVerifyResult::SetFromJson(FStringView JsonSV)
```

AST · строки 200–226

```
202 Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FString(JsonSV));
203 Объявляет — TSharedPtr< FJsonObject > JsonObject;
204 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
206   Вызывает UE_LOGF(LogSwitchboardPlugin, Warning, "FSwitchboardVerifyResult::SetFromJson: Couldn't deserialize")
207   Записывает в this->Summary значение ESummary::InvalidOutput
208   Завершает вызов без значения
211 Если (!JsonObject->TryGetStringField(TEXT("log"), this->Log))
213   Вызывает UE_LOGF(LogSwitchboardPlugin, Error, "FSwitchboardVerifyResult: 'log' field missing")
214   Вызывает this->Log.Empty()
217 Объявляет — bool bSuccess = false;
218 Если (!JsonObject->TryGetBoolField(TEXT("success"), bSuccess))
220   Вызывает UE_LOGF(LogSwitchboardPlugin, Error, "FSwitchboardVerifyResult: 'success' field missing")
221   Записывает в this->Summary значение ESummary::InvalidOutput
222   Завершает вызов без значения
225 Записывает в this->Summary значение bSuccess ? ESummary::Success : ESummary::SelfTestFailed
```

<a id="sym-907297"></a>

## FSwitchboardUtilScript::RunInstall

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 12 · prototype

```
TSharedRef<FSwitchboardUtilScript> FSwitchboardUtilScript::RunInstall(FStringView VenvPath)
```

[Разбор связанной реализации](symbols-0908.md#sym-907288)

<a id="sym-907298"></a>

## FSwitchboardUtilScript::FSwitchboardUtilScript

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 15 · prototype

```
FSwitchboardUtilScript::FSwitchboardUtilScript()
```

[Разбор связанной реализации](symbols-0908.md#sym-907289)

Комментарий исходника

```
Default constructor uses the engine python interpreter rather than a venv.
```

<a id="sym-907299"></a>

## FSwitchboardUtilScript::FSwitchboardUtilScript

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 16 · prototype

```
FSwitchboardUtilScript::FSwitchboardUtilScript(FStringView PythonVenvDir)
```

[Разбор связанной реализации](symbols-0908.md#sym-907290)

<a id="sym-907300"></a>

## FSwitchboardUtilScript::~FSwitchboardUtilScript

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 18 · prototype

```
FSwitchboardUtilScript::~FSwitchboardUtilScript()
```

[Разбор связанной реализации](symbols-0908.md#sym-907291)

<a id="sym-907301"></a>

## FSwitchboardUtilScript::Run

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 20 · prototype

```
bool FSwitchboardUtilScript::Run(const FString & Args)
```

[Разбор связанной реализации](symbols-0908.md#sym-907292)

<a id="sym-907302"></a>

## FSwitchboardUtilScript::PollStdoutAndReturnCode

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 22 · prototype

```
TOptional<int32> FSwitchboardUtilScript::PollStdoutAndReturnCode()
```

[Разбор связанной реализации](symbols-0908.md#sym-907293)

<a id="sym-907303"></a>

## FSwitchboardVerifyResult::RunVerify

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 36 · prototype

```
TFuture<FSwitchboardVerifyResult> FSwitchboardVerifyResult::RunVerify(FStringView VenvPath)
```

[Разбор связанной реализации](symbols-0908.md#sym-907294)

<a id="sym-907304"></a>

## FSwitchboardVerifyResult::SetFromJson

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardScriptInterop.h, строка 50 · prototype

```
void FSwitchboardVerifyResult::SetFromJson(FStringView JsonSV)
```

[Разбор связанной реализации](symbols-0908.md#sym-907296)

<a id="sym-907305"></a>

## FSwitchboardEditorSettingsCustomization::MakeInstance

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FSwitchboardEditorSettingsCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FSwitchboardEditorSettingsCustomization>()
```

<a id="sym-907306"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowHintText

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 31 · function

```
FText FSwitchboardEditorSettingsCustomization::GetHealthRowHintText() const
```

AST · строки 31–42

```
33 Выбор ветви — switch (FSwitchboardEditorModule::Get().GetSwitchboardInstallState())
35   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::Nominal
36   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::ShortcutsMissing
37     Возвращает LOCTEXT("ReinstallEnvHint", "Switchboard requires additional library/framework dependencies to launch, which are installed. If you encounter issues launching Switchboard, it may help to reinstall them.")
38   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::NeedInstallOrRepair
39   Ветка default
40     Возвращает LOCTEXT("InstallEnvHint", "Switchboard requires additional library/framework dependencies to launch, please install them.")
```

<a id="sym-907307"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowButtonText

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 45 · function

```
FText FSwitchboardEditorSettingsCustomization::GetHealthRowButtonText() const
```

AST · строки 45–56

```
47 Выбор ветви — switch (FSwitchboardEditorModule::Get().GetSwitchboardInstallState())
49   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::Nominal
50   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::ShortcutsMissing
51     Возвращает LOCTEXT("ReinstallEnvButton", "Reinstall Dependencies")
52   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::NeedInstallOrRepair
53   Ветка default
54     Возвращает LOCTEXT("InstallEnvButton", "Install Dependencies")
```

<a id="sym-907308"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowBorderBrush

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 59 · function

```
const FSlateBrush * FSwitchboardEditorSettingsCustomization::GetHealthRowBorderBrush() const
```

AST · строки 59–70

```
61 Выбор ветви — switch (FSwitchboardEditorModule::Get().GetSwitchboardInstallState())
63   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::Nominal
64   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::ShortcutsMissing
65     Возвращает FSwitchboardEditorStyle::Get().GetBrush("Settings.RowBorder.Nominal")
66   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::NeedInstallOrRepair
67   Ветка default
68     Возвращает FSwitchboardEditorStyle::Get().GetBrush("Settings.RowBorder.Warning")
```

<a id="sym-907309"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowIconBrush

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 73 · function

```
const FSlateBrush * FSwitchboardEditorSettingsCustomization::GetHealthRowIconBrush() const
```

AST · строки 73–84

```
75 Выбор ветви — switch (FSwitchboardEditorModule::Get().GetSwitchboardInstallState())
77   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::Nominal
78   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::ShortcutsMissing
79     Возвращает FSwitchboardEditorStyle::Get().GetBrush("Settings.Icons.Nominal")
80   Ветка FSwitchboardEditorModule::ESwitchboardInstallState::NeedInstallOrRepair
81   Ветка default
82     Возвращает FSwitchboardEditorStyle::Get().GetBrush("Settings.Icons.Warning")
```

<a id="sym-907310"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 87 · function

```
void FSwitchboardEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 87–236

```
90 Объявляет — const bool bForceRefresh = true;
91 Вызывает FSwitchboardEditorModule::Get().GetVerifyResult(bForceRefresh)
93 Объявляет — IDetailCategoryBuilder& SwitchboardCategory = DetailLayout.EditCategory("Switchboard");
95 Объявляет — FText HealthFilterString = FText::GetEmpty();
96 Объявляет — TSharedPtr<IPropertyHandle> VenvProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USwitchboardEditorSettings, VirtualEnvironmentPath));
97 Если (VenvProperty)
100   Записывает в HealthFilterString значение VenvProperty->GetPropertyDisplayName()
104 Операция — SwitchboardCategory.AddCustomRow(HealthFilterString, false) .WholeRowWidget [ SNew(SBorder) .BorderImage(TAttribute<const FSlateBrush*>::CreateSP(this, &FSwitchboardEditorSettingsCustomization::GetHealthRowBorderBrush)) .Padding(FMargin(8.0f, 16.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .Image(TAttribute<const FSlateBrush*>::CreateSP(this, &FSwitchboardEditorSettingsCustomization::GetHealthRowIconBrush)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(16.0f, 0.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(TAttribute<FText>::CreateSP(this, &FSwitchboardEditorSettingsCustomization::GetHealthRowHintText)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(TAttribute<FText>::CreateSP(this, &FSwitchboardEditorSettingsCustomization::GetHealthRowButtonText)) .OnClicked_Lambda([this]() { SSwitchboardSetupWizard::OpenWindow(SSwitchboardSetupWizard::EWizardPage::Intro); return FReply::Handled(); }) ] ] ]
144 Объявляет — FDetailWidgetRow& ShortcutsRow = SwitchboardCategory.AddCustomRow(HealthFilterString, false);
146 Вызывает ShortcutsRow.VisibilityAttr.Bind(TAttribute<EVisibility>::FGetter::CreateLambda([]() -> EVisibility { if (FSwitchboardEditorModule::Get().GetSwitchboardInstallState() == FSwitchboardEditorModule::ESwitchboardInstallState::ShortcutsMissing) { return EVisibility::Visible; } else { return EVisibility::Collapsed; } } ))
160 Операция — ShortcutsRow.WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FSwitchboardEditorStyle::Get().GetBrush("Settings.RowBorder.Warning")) .Padding(FMargin(8.0f, 16.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .Image(FSwitchboardEditorStyle::Get().GetBrush("Settings.Icons.Warning")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(16.0f, 0.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("AddShortcutsHint", "Add shortcuts to launch Switchboard from the Desktop and Start Menu.")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("AddShortcutsButton", "Add Shortcuts")) .OnClicked_Lambda([this]() { SSwitchboardSetupWizard::OpenWindow(SSwitchboardSetupWizard::EWizardPage::Shortcuts); return FReply::Handled(); }) ] ] ] ]
203 Ветка препроцессора — #if SWITCHBOARD_LISTENER_AUTOLAUNCH
206   Объявляет — const FText& ListenerAutolaunchLabel = LOCTEXT("ListenerAutolaunchLabel", "Launch Switchboard Listener on Login");
207   Объявляет — IDetailCategoryBuilder& ListenerCategory = DetailLayout.EditCategory("Switchboard Listener");
208   Объявляет — FDetailWidgetRow& AutolaunchRow = ListenerCategory.AddCustomRow(ListenerAutolaunchLabel);
209   Операция — AutolaunchRow.NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ListenerAutolaunchLabel) ]
216   Операция — AutolaunchRow.ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([]() { return FSwitchboardEditorModule::Get().IsListenerAutolaunchEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState NewAutolaunchState) { const bool bShouldAutolaunch = NewAutolaunchState == ECheckBoxState::Checked; if (bShouldAutolaunch && !FPaths::FileExists(GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath())) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ListenerMissing", "Unable to locate SwitchboardListener. Make sure it has been compiled.")); return; } FSwitchboardEditorModule::Get().SetListenerAutolaunchEnabled(bShouldAutolaunch); }) ]
```

<a id="sym-907311"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0102

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 135 · function

```
FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0102()
```

Лямбда AST · строки 135–138

```
135 Захват лямбды — [this]
136 Вызывает SSwitchboardSetupWizard::OpenWindow(SSwitchboardSetupWizard::EWizardPage::Intro)
137 Возвращает FReply::Handled()
```

<a id="sym-907312"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0202

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 147 · function

```
EVisibility FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0202()
```

Лямбда AST · строки 147–157

```
146 Захват лямбды — []
148 Если (FSwitchboardEditorModule::Get().GetSwitchboardInstallState() == FSwitchboardEditorModule::ESwitchboardInstallState::ShortcutsMissing)
151   Возвращает EVisibility::Visible
153 Иначе
155   Возвращает EVisibility::Collapsed
```

<a id="sym-907313"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0302

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 194 · function

```
FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0302()
```

Лямбда AST · строки 194–197

```
194 Захват лямбды — [this]
195 Вызывает SSwitchboardSetupWizard::OpenWindow(SSwitchboardSetupWizard::EWizardPage::Shortcuts)
196 Возвращает FReply::Handled()
```

<a id="sym-907314"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0402

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 220 · function

```
FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0402()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Возвращает FSwitchboardEditorModule::Get().IsListenerAutolaunchEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-907315"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0502

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 224 · function

```
FSwitchboardEditorSettingsCustomization::CustomizeDetails::__anon7be9c46b0502(ECheckBoxState NewAutolaunchState)
```

Лямбда AST · строки 224–233

```
223 Захват лямбды — []
225 Объявляет — const bool bShouldAutolaunch = NewAutolaunchState == ECheckBoxState::Checked;
226 Если (bShouldAutolaunch && !FPaths::FileExists(GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath()))
228   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ListenerMissing", "Unable to locate SwitchboardListener. Make sure it has been compiled."))
229   Завершает вызов без значения
232 Вызывает FSwitchboardEditorModule::Get().SetListenerAutolaunchEnabled(bShouldAutolaunch)
```

<a id="sym-907316"></a>

## FSwitchboardProjectSettingsCustomization::MakeInstance

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 239 · function

```
TSharedRef<IDetailCustomization> FSwitchboardProjectSettingsCustomization::MakeInstance()
```

AST · строки 239–242

```
241 Возвращает MakeShared<FSwitchboardProjectSettingsCustomization>()
```

<a id="sym-907317"></a>

## FSwitchboardProjectSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 245 · function

```
void FSwitchboardProjectSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 245–288

```
247 Объявляет — const FText& HintLabel = LOCTEXT("JumpToEditorPrefsHint", "Configure Switchboard to launch on your computer via Editor Preferences.");
249 Объявляет — IDetailCategoryBuilder& EditorPrefsLinkCategory = DetailLayout.EditCategory("Configure Switchboard", LOCTEXT("JumpToEditorPrefsCategory", "Configure Switchboard"), ECategoryPriority::Uncommon);
250 Операция — EditorPrefsLinkCategory.AddCustomRow(HintLabel, false) .WholeRowWidget [ SNew(SBorder) .BorderImage(FSwitchboardEditorStyle::Get().GetBrush("Settings.RowBorder.Warning")) .Padding(FMargin(8.0f, 16.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.WarningWithColor.Large")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(16.0f, 0.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(HintLabel) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("JumpToEditorPrefsButtonText", "Take Me There")) .OnClicked_Lambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "Switchboard"); return FReply::Handled(); }) ] ] ]
```

<a id="sym-907318"></a>

## FSwitchboardProjectSettingsCustomization::CustomizeDetails::__anon7be9c46b0602

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.cpp, строка 281 · function

```
FSwitchboardProjectSettingsCustomization::CustomizeDetails::__anon7be9c46b0602()
```

Лямбда AST · строки 281–284

```
281 Захват лямбды — []
282 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "Switchboard")
283 Возвращает FReply::Handled()
```

<a id="sym-907319"></a>

## FSwitchboardEditorSettingsCustomization::MakeInstance

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FSwitchboardEditorSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0908.md#sym-907305)

<a id="sym-907320"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowHintText

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 17 · prototype

```
FText FSwitchboardEditorSettingsCustomization::GetHealthRowHintText() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907306)

<a id="sym-907321"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowButtonText

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 18 · prototype

```
FText FSwitchboardEditorSettingsCustomization::GetHealthRowButtonText() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907307)

<a id="sym-907322"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowBorderBrush

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 19 · prototype

```
const FSlateBrush * FSwitchboardEditorSettingsCustomization::GetHealthRowBorderBrush() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907308)

<a id="sym-907323"></a>

## FSwitchboardEditorSettingsCustomization::GetHealthRowIconBrush

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 20 · prototype

```
const FSlateBrush * FSwitchboardEditorSettingsCustomization::GetHealthRowIconBrush() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907309)

<a id="sym-907324"></a>

## FSwitchboardEditorSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 23 · prototype

```
void FSwitchboardEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0908.md#sym-907310)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-907325"></a>

## FSwitchboardProjectSettingsCustomization::MakeInstance

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 30 · prototype

```
TSharedRef<IDetailCustomization> FSwitchboardProjectSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0908.md#sym-907316)

<a id="sym-907326"></a>

## FSwitchboardProjectSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSettingsCustomization.h, строка 33 · prototype

```
void FSwitchboardProjectSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0908.md#sym-907317)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-907327"></a>

## SSwitchboardSetupWizard::OpenWindow

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 27 · function

```
void SSwitchboardSetupWizard::OpenWindow(EWizardPage StartPage)
```

AST · строки 27–38

```
29 Объявляет — TSharedRef<SWindow> ModalWindow = SNew(SWindow) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(700, 350));
34 Объявляет — const TSharedRef<SSwitchboardSetupWizard> Wizard = SNew(SSwitchboardSetupWizard, ModalWindow, StartPage);
35 Вызывает ModalWindow->SetContent(Wizard)
37 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
```

<a id="sym-907328"></a>

## SSwitchboardSetupWizard::Construct

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 41 · function

```
void SSwitchboardSetupWizard::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InWindow,EWizardPage InStartPage)
```

AST · строки 41–91

```
43 Записывает в StartPage значение InStartPage
45 Записывает в ModalWindow значение InWindow
46 Вызывает ModalWindow->SetRequestDestroyWindowOverride(FRequestDestroyWindowOverride::CreateSP(SharedThis(this), &SSwitchboardSetupWizard::Handle_RequestDestroyWindow))
48 Записывает в PageSwitcher значение SNew(SWidgetSwitcher)
50 Операция — PageSwitcher->AddSlot(static_cast<int32>(EWizardPage::Intro)) [ Construct_Page_Intro() ]
55 Операция — PageSwitcher->AddSlot(static_cast<int32>(EWizardPage::InstallProgress)) [ Construct_Page_InstallProgress() ]
60 Операция — PageSwitcher->AddSlot(static_cast<int32>(EWizardPage::Shortcuts)) [ Construct_Page_Shortcuts() ]
65 Операция — PageSwitcher->AddSlot(static_cast<int32>(EWizardPage::Autolaunch)) [ Construct_Page_Autolaunch() ]
70 Операция — PageSwitcher->AddSlot(static_cast<int32>(EWizardPage::Complete)) [ Construct_Page_Complete() ]
75 Вызывает SwitchToPage(StartPage)
77 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FSwitchboardEditorStyle::Get().GetBrush("Wizard.Background")) ] + SOverlay::Slot() .Padding(16.0f) [ PageSwitcher.ToSharedRef() ] ]
```

<a id="sym-907329"></a>

## SSwitchboardSetupWizard::Construct_Page_Intro

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 94 · function

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Intro()
```

AST · строки 94–155

```
96 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Wizard_Intro_TextBlock", "Switchboard requires the following library/framework dependencies to launch:\n\n\t\u25CF  aioquic\n\n\t\u25CF  PySide6\n\n\t\u25CF  python-osc\n\n\t\u25CF  requests\n\n\t\u25CF  six\n\n\t\u25CF  cwRsync\n\n\nUnreal Engine will install the dependencies into the following directory:\n")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(FText::FromString(USwitchboardEditorSettings::GetSwitchboardEditorSettings()->VirtualEnvironmentPath.Path)) .OnTextCommitted_Lambda([](const FText& NewText, ETextCommit::Type CommitType) { USwitchboardEditorSettings::GetSwitchboardEditorSettings()->VirtualEnvironmentPath.Path = NewText.ToString(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("Wizard_Intro_InstallButton", "Install")) .OnClicked(this, &SSwitchboardSetupWizard::Handle_Intro_InstallClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Wizard_Intro_CancelButton", "Cancel")) .OnClicked_Lambda([this]() { ModalWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ]
```

<a id="sym-907330"></a>

## SSwitchboardSetupWizard::Construct_Page_Intro::__anonf23e57a30102

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 111 · function

```
SSwitchboardSetupWizard::Construct_Page_Intro::__anonf23e57a30102(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Записывает в USwitchboardEditorSettings::GetSwitchboardEditorSettings()->VirtualEnvironmentPath.Path значение NewText.ToString()
```

<a id="sym-907331"></a>

## SSwitchboardSetupWizard::Construct_Page_Intro::__anonf23e57a30202

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 149 · function

```
SSwitchboardSetupWizard::Construct_Page_Intro::__anonf23e57a30202()
```

Лямбда AST · строки 149–152

```
149 Захват лямбды — [this]
150 Вызывает ModalWindow->RequestDestroyWindow()
151 Возвращает FReply::Handled()
```

<a id="sym-907332"></a>

## SSwitchboardSetupWizard::Construct_Page_InstallProgress

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 158 · function

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_InstallProgress()
```

AST · строки 158–214

```
160 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { switch (GetProgress()) { case EInstallProgress::Running: return LOCTEXT("Wizard_Progress_InstallRunning", "Installation in progress..."); case EInstallProgress::Succeeded: return LOCTEXT("Wizard_Progress_InstallSucceeded", "Installation completed successfully!"); case EInstallProgress::Failed: return LOCTEXT("Wizard_Progress_InstallFailed", "Encountered an error during installation. Please refer to the log below for details."); case EInstallProgress::Idle: default: return FText::GetEmpty(); } }) ] + SVerticalBox::Slot() .Padding(0.0f, 16.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(InstallOutputTextBox, SMultiLineEditableTextBox) .IsReadOnly(true) .Font(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Log.Normal").Font) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text_Lambda([this]() { return GetProgress() != EInstallProgress::Failed ? LOCTEXT("Wizard_Progress_ContinueButton", "Continue") : LOCTEXT("Wizard_Progress_ExitButton", "Exit"); }) .IsEnabled_Lambda([this]() { return GetProgress() != EInstallProgress::Running; }) .OnClicked(this, &SSwitchboardSetupWizard::Handle_InstallProgress_ContinueClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Wizard_Progress_CancelButton", "Cancel")) .OnClicked_Lambda([this]() { // Handle_RequestDestroyWindow will prompt the user to confirm if interrupting installer ModalWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ]
```

<a id="sym-907333"></a>

## SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30302

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 167 · function

```
SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30302()
```

Лямбда AST · строки 167–177

```
167 Захват лямбды — [this]
168 Выбор ветви — switch (GetProgress())
170   Ветка EInstallProgress::Running
170     Возвращает LOCTEXT("Wizard_Progress_InstallRunning", "Installation in progress...")
171   Ветка EInstallProgress::Succeeded
171     Возвращает LOCTEXT("Wizard_Progress_InstallSucceeded", "Installation completed successfully!")
172   Ветка EInstallProgress::Failed
172     Возвращает LOCTEXT("Wizard_Progress_InstallFailed", "Encountered an error during installation. Please refer to the log below for details.")
173   Ветка EInstallProgress::Idle
174   Ветка default
175     Возвращает FText::GetEmpty()
```

<a id="sym-907334"></a>

## SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30402

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 197 · function

```
SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30402()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [this]
197 Возвращает GetProgress() != EInstallProgress::Failed ? LOCTEXT("Wizard_Progress_ContinueButton", "Continue") : LOCTEXT("Wizard_Progress_ExitButton", "Exit")
```

<a id="sym-907335"></a>

## SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30502

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 198 · function

```
SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30502()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Возвращает GetProgress() != EInstallProgress::Running
```

<a id="sym-907336"></a>

## SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30602

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 207 · function

```
SSwitchboardSetupWizard::Construct_Page_InstallProgress::__anonf23e57a30602()
```

Лямбда AST · строки 207–211

```
207 Захват лямбды — [this]
209 Вызывает ModalWindow->RequestDestroyWindow()
210 Возвращает FReply::Handled()
```

<a id="sym-907337"></a>

## SSwitchboardSetupWizard::Construct_Page_Shortcuts

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 217 · function

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Shortcuts()
```

AST с фрагментами · строки 217–344

```
219 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Wizard_Shortcuts_TextBlock", "Create shortcuts for Switchboard and Switchboard Listener:")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(24.0f, 0.0f, 12.0f, 0.0f) [ SAssignNew(DesktopShortcutCheckbox, SCheckBox) #if SWITCHBOARD_SHORTCUTS .IsChecked(ECheckBoxState::Checked) #else .IsEnabled(false) #endif ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) #if SWITCHBOARD_SHORTCUTS .Text(LOCTEXT("Wizard_Shortcuts_DesktopCheckboxLabel", "On the Desktop")) #else .IsEnabled(false) .Text(LOCTEXT("Wizard_Shortcuts_DesktopCheckboxLabel_Unsupported", "On the Desktop\n(Not supported on this platform)")) #endif ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(24.0f, 0.0f, 12.0f, 0.0f) [ SAssignNew(ProgramsShortcutCheckbox, SCheckBox) #if SWITCHBOARD_SHORTCUTS .IsChecked(ECheckBoxState::Checked) #else .Visibility(EVisibility::Collapsed) #endif ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Wizard_Shortcuts_StartMenuCheckboxLabel", "In the Start Menu")) #if !SWITCHBOARD_SHORTCUTS .Visibility(EVisibility::Collapsed) #endif ] ] + SVerticalBox::Slot() .FillHeight(3.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("Wizard_Shortcuts_CreateButton", "Create")) .OnClicked_Lambda([this]() { #if SWITCHBOARD_SHORTCUTS if (DesktopShortcutCheckbox->IsChecked()) { FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Switchboard, FSwitchboardEditorModule::EShortcutLocation::Desktop); FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Listener, FSwitchboardEditorModule::EShortcutLocation::Desktop); } if (ProgramsShortcutCheckbox->IsChecked()) { FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Switchboard, FSwitchboardEditorModule::EShortcutLocation::Programs); FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Listener, FSwitchboardEditorModule::EShortcutLocation::Programs); } #endif // If the user just wanted to create shortcuts, we end here. if (StartPage == EWizardPage::Shortcuts) { ModalWindow->RequestDestroyWindow(); return FReply::Handled(); } SwitchToPage(EWizardPage::Autolaunch); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Wizard_Shortcuts_SkipButton", "Skip")) .OnClicked_Lambda([this]() { // If the user just wanted to create shortcuts, we end here. if (StartPage == EWizardPage::Shortcuts) { ModalWindow->RequestDestroyWindow(); return FReply::Handled(); } SwitchToPage(EWizardPage::Autolaunch); return FReply::Handled(); }) ] ]
```

<a id="sym-907338"></a>

## SSwitchboardSetupWizard::Construct_Page_Shortcuts::__anonf23e57a30702

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 299 · function

```
SSwitchboardSetupWizard::Construct_Page_Shortcuts::__anonf23e57a30702()
```

Лямбда AST · строки 299–323

```
299 Захват лямбды — [this]
300 Ветка препроцессора — #if SWITCHBOARD_SHORTCUTS
301   Если (DesktopShortcutCheckbox->IsChecked())
303     Вызывает FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Switchboard, FSwitchboardEditorModule::EShortcutLocation::Desktop)
304     Вызывает FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Listener, FSwitchboardEditorModule::EShortcutLocation::Desktop)
307   Если (ProgramsShortcutCheckbox->IsChecked())
309     Вызывает FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Switchboard, FSwitchboardEditorModule::EShortcutLocation::Programs)
310     Вызывает FSwitchboardEditorModule::Get().CreateOrUpdateShortcut(FSwitchboardEditorModule::EShortcutApp::Listener, FSwitchboardEditorModule::EShortcutLocation::Programs)
315 Если (StartPage == EWizardPage::Shortcuts)
317   Вызывает ModalWindow->RequestDestroyWindow()
318   Возвращает FReply::Handled()
321 Вызывает SwitchToPage(EWizardPage::Autolaunch)
322 Возвращает FReply::Handled()
```

<a id="sym-907339"></a>

## SSwitchboardSetupWizard::Construct_Page_Shortcuts::__anonf23e57a30802

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 331 · function

```
SSwitchboardSetupWizard::Construct_Page_Shortcuts::__anonf23e57a30802()
```

Лямбда AST · строки 331–341

```
331 Захват лямбды — [this]
333 Если (StartPage == EWizardPage::Shortcuts)
335   Вызывает ModalWindow->RequestDestroyWindow()
336   Возвращает FReply::Handled()
339 Вызывает SwitchToPage(EWizardPage::Autolaunch)
340 Возвращает FReply::Handled()
```

<a id="sym-907340"></a>

## SSwitchboardSetupWizard::Construct_Page_Autolaunch

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 347 · function

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Autolaunch()
```

AST с фрагментами · строки 347–423

```
349 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Wizard_Autolaunch_TextBlock", "Would you like to automatically launch Switchboard Listener on login?")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(24.0f, 0.0f, 12.0f, 0.0f) [ SAssignNew(AutolaunchCheckbox, SCheckBox) #if SWITCHBOARD_LISTENER_AUTOLAUNCH .IsChecked(FSwitchboardEditorModule::Get().IsListenerAutolaunchEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) #else .IsEnabled(false) #endif ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) #if SWITCHBOARD_LISTENER_AUTOLAUNCH .Text(LOCTEXT("Wizard_Autolaunch_CheckboxLabel", "Launch Switchboard Listener on Login")) #else .IsEnabled(false) .Text(LOCTEXT("Wizard_Autolaunch_CheckboxLabel_Unsupported", "Launch Switchboard Listener on Login\n(Not supported on this platform)")) #endif ] ] + SVerticalBox::Slot() .FillHeight(3.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("Wizard_Autolaunch_ContinueButton", "Continue")) .OnClicked_Lambda([this]() { #if SWITCHBOARD_LISTENER_AUTOLAUNCH FSwitchboardEditorModule::Get().SetListenerAutolaunchEnabled(AutolaunchCheckbox->IsChecked()); #endif SwitchToPage(EWizardPage::Complete); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Wizard_Autolaunch_SkipButton", "Skip")) .OnClicked_Lambda([this]() { SwitchToPage(EWizardPage::Complete); return FReply::Handled(); }) ] ]
```

<a id="sym-907341"></a>

## SSwitchboardSetupWizard::Construct_Page_Autolaunch::__anonf23e57a30902

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 403 · function

```
SSwitchboardSetupWizard::Construct_Page_Autolaunch::__anonf23e57a30902()
```

Лямбда AST · строки 403–409

```
403 Захват лямбды — [this]
404 Ветка препроцессора — #if SWITCHBOARD_LISTENER_AUTOLAUNCH
405   Вызывает FSwitchboardEditorModule::Get().SetListenerAutolaunchEnabled(AutolaunchCheckbox->IsChecked())
407 Вызывает SwitchToPage(EWizardPage::Complete)
408 Возвращает FReply::Handled()
```

<a id="sym-907342"></a>

## SSwitchboardSetupWizard::Construct_Page_Autolaunch::__anonf23e57a30a02

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 417 · function

```
SSwitchboardSetupWizard::Construct_Page_Autolaunch::__anonf23e57a30a02()
```

Лямбда AST · строки 417–420

```
417 Захват лямбды — [this]
418 Вызывает SwitchToPage(EWizardPage::Complete)
419 Возвращает FReply::Handled()
```

<a id="sym-907343"></a>

## SSwitchboardSetupWizard::Construct_Page_Complete

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 426 · function

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Complete()
```

AST · строки 426–468

```
428 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Wizard_Complete_TextBlock", "Installation complete - Switchboard is now ready to launch!")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("Wizard_Complete_LaunchButton", "Launch Switchboard")) .OnClicked_Lambda([this]() { FSwitchboardEditorModule::Get().LaunchSwitchboard(); ModalWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Wizard_Complete_CloseButton", "Close")) .OnClicked_Lambda([this]() { ModalWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ]
```

<a id="sym-907344"></a>

## SSwitchboardSetupWizard::Construct_Page_Complete::__anonf23e57a30b02

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 450 · function

```
SSwitchboardSetupWizard::Construct_Page_Complete::__anonf23e57a30b02()
```

Лямбда AST · строки 450–454

```
450 Захват лямбды — [this]
451 Вызывает FSwitchboardEditorModule::Get().LaunchSwitchboard()
452 Вызывает ModalWindow->RequestDestroyWindow()
453 Возвращает FReply::Handled()
```

<a id="sym-907345"></a>

## SSwitchboardSetupWizard::Construct_Page_Complete::__anonf23e57a30c02

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 462 · function

```
SSwitchboardSetupWizard::Construct_Page_Complete::__anonf23e57a30c02()
```

Лямбда AST · строки 462–465

```
462 Захват лямбды — [this]
463 Вызывает ModalWindow->RequestDestroyWindow()
464 Возвращает FReply::Handled()
```

<a id="sym-907346"></a>

## SSwitchboardSetupWizard::Tick

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 471 · function

```
void SSwitchboardSetupWizard::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 471–487

```
473 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
475 Если (RunningInstall)
477   Вызывает RunningInstall->PollStdoutAndReturnCode()
479   Объявляет — const int32 StdoutBufLen = RunningInstall->StdoutBuf.Num();
480   Если (StdoutBufLen != LastStdoutNumBytes)
482     Записывает в LastStdoutNumBytes значение StdoutBufLen
483     Объявляет — FUTF8ToTCHAR Stdout(reinterpret_cast<const ANSICHAR*>(RunningInstall->StdoutBuf.GetData()), StdoutBufLen);
484     Вызывает InstallOutputTextBox->SetText(FText::FromStringView(FStringView(Stdout.Get(), Stdout.Length())))
```

<a id="sym-907347"></a>

## SSwitchboardSetupWizard::SwitchToPage

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 490 · function

```
void SSwitchboardSetupWizard::SwitchToPage(EWizardPage NewPage)
```

AST · строки 490–494

```
492 Вызывает PageSwitcher->SetActiveWidgetIndex(static_cast<int32>(NewPage))
493 Вызывает ModalWindow->SetTitle(GetTitleForPage(NewPage))
```

<a id="sym-907348"></a>

## SSwitchboardSetupWizard::GetTitleForPage

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 497 · function

```
FText SSwitchboardSetupWizard::GetTitleForPage(EWizardPage Page)
```

AST · строки 497–510

```
499 Выбор ветви — switch (Page)
501   Ветка EWizardPage::Intro
501     Возвращает LOCTEXT("Wizard_Intro_WindowTitle", "Install Switchboard Dependencies")
502   Ветка EWizardPage::InstallProgress
502     Возвращает LOCTEXT("Wizard_InstallProgress_WindowTitle", "Install Switchboard Dependencies")
503   Ветка EWizardPage::Shortcuts
503     Возвращает LOCTEXT("Wizard_Shortcuts_WindowTitle", "Add Switchboard Shortcuts")
504   Ветка EWizardPage::Autolaunch
504     Возвращает LOCTEXT("Wizard_Autolaunch_WindowTitle", "Add Switchboard Shortcuts")
505   Ветка EWizardPage::Complete
505     Возвращает LOCTEXT("Wizard_Complete_WindowTitle", "Switchboard Installation Complete")
506   Ветка default
507     Вызывает ensure(false)
508     Возвращает FText::GetEmpty()
```

<a id="sym-907349"></a>

## SSwitchboardSetupWizard::GetProgress

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 513 · function

```
SSwitchboardSetupWizard::EInstallProgress SSwitchboardSetupWizard::GetProgress() const
```

AST · строки 513–531

```
515 Если (!RunningInstall)
517   Возвращает EInstallProgress::Idle
519 Иначе
519   Если (!RunningInstall->ReturnCode.IsSet())
521     Возвращает EInstallProgress::Running
523   Иначе
523     Если (RunningInstall->ReturnCode == 0)
525       Возвращает EInstallProgress::Succeeded
527     Иначе
529       Возвращает EInstallProgress::Failed
```

<a id="sym-907350"></a>

## SSwitchboardSetupWizard::ConfirmAndInterruptInstall

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 534 · function

```
bool SSwitchboardSetupWizard::ConfirmAndInterruptInstall()
```

AST · строки 534–552

```
536 Объявляет — TSharedRef<SMessageDialog> ConfirmDialog = SNew(SMessageDialog) .Title(FText(LOCTEXT("Wizard_ConfirmInterruptInstall_WindowTitle", "Cancel Switchboard Installation?"))) .Message(LOCTEXT("Wizard_ConfirmInterruptInstall_TextBlock", "Are you sure you want to cancel installation?\n\nSwitchboard requires these additional library/framework dependencies to launch.")) .Buttons({ SCustomDialog::FButton(LOCTEXT("Wizard_ConfirmInterruptInstall_CancelInstallButton", "Cancel Installation")), SCustomDialog::FButton(LOCTEXT("Wizard_ConfirmInterruptInstall_ContinueInstallButton", "Continue Installation")), });
544 Объявляет — const int32 ResultButtonIdx = ConfirmDialog->ShowModal();
545 Если (ResultButtonIdx == 0 && GetProgress() == EInstallProgress::Running)
547   Вызывает FPlatformProcess::TerminateProc(RunningInstall->ProcHandle, true)
548   Возвращает true
551 Возвращает false
```

<a id="sym-907351"></a>

## SSwitchboardSetupWizard::Handle_RequestDestroyWindow

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 555 · function

```
void SSwitchboardSetupWizard::Handle_RequestDestroyWindow(const TSharedRef<SWindow> & InWindow)
```

AST · строки 555–570

```
557 Если (GetProgress() == EInstallProgress::Running)
559   Если (!ConfirmAndInterruptInstall())
561     Завершает вызов без значения
566 Объявляет — const bool bVerifyForceRefresh = true;
567 Вызывает FSwitchboardEditorModule::Get().GetVerifyResult(bVerifyForceRefresh)
569 Вызывает FSlateApplicationBase::Get().RequestDestroyWindow(InWindow)
```

<a id="sym-907352"></a>

## SSwitchboardSetupWizard::Handle_Intro_InstallClicked

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 573 · function

```
FReply SSwitchboardSetupWizard::Handle_Intro_InstallClicked()
```

AST · строки 573–583

```
575 Вызывает check(!RunningInstall.IsValid())
577 Объявляет — const FString VenvPath = USwitchboardEditorSettings::GetSwitchboardEditorSettings()->VirtualEnvironmentPath.Path;
578 Записывает в RunningInstall значение FSwitchboardUtilScript::RunInstall(VenvPath)
580 Вызывает SwitchToPage(EWizardPage::InstallProgress)
582 Возвращает FReply::Handled()
```

<a id="sym-907353"></a>

## SSwitchboardSetupWizard::Handle_InstallProgress_ContinueClicked

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.cpp, строка 586 · function

```
FReply SSwitchboardSetupWizard::Handle_InstallProgress_ContinueClicked()
```

AST · строки 586–598

```
588 Если (GetProgress() == EInstallProgress::Succeeded)
590   Вызывает SwitchToPage(EWizardPage::Shortcuts)
592 Иначе
592   Если (GetProgress() == EInstallProgress::Failed)
594     Вызывает ModalWindow->RequestDestroyWindow()
597 Возвращает FReply::Handled()
```

<a id="sym-907354"></a>

## SSwitchboardSetupWizard::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 18 · function

```
SSwitchboardSetupWizard::SLATE_BEGIN_ARGS(SSwitchboardSetupWizard)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-907355"></a>

## SSwitchboardSetupWizard::OpenWindow

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 39 · prototype

```
void SSwitchboardSetupWizard::OpenWindow(EWizardPage StartPage=EWizardPage::Intro)
```

[Разбор связанной реализации](symbols-0908.md#sym-907327)

<a id="sym-907356"></a>

## SSwitchboardSetupWizard::Construct

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 41 · prototype

```
void SSwitchboardSetupWizard::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InWindow,EWizardPage InStartPage=EWizardPage::Intro)
```

[Разбор связанной реализации](symbols-0908.md#sym-907328)

<a id="sym-907357"></a>

## SSwitchboardSetupWizard::Construct_Page_Intro

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 44 · prototype

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Intro()
```

[Разбор связанной реализации](symbols-0908.md#sym-907329)

<a id="sym-907358"></a>

## SSwitchboardSetupWizard::Construct_Page_InstallProgress

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 45 · prototype

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_InstallProgress()
```

[Разбор связанной реализации](symbols-0908.md#sym-907332)

<a id="sym-907359"></a>

## SSwitchboardSetupWizard::Construct_Page_Shortcuts

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 46 · prototype

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Shortcuts()
```

[Разбор связанной реализации](symbols-0908.md#sym-907337)

<a id="sym-907360"></a>

## SSwitchboardSetupWizard::Construct_Page_Autolaunch

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 47 · prototype

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Autolaunch()
```

[Разбор связанной реализации](symbols-0908.md#sym-907340)

<a id="sym-907361"></a>

## SSwitchboardSetupWizard::Construct_Page_Complete

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 48 · prototype

```
TSharedRef<SWidget> SSwitchboardSetupWizard::Construct_Page_Complete()
```

[Разбор связанной реализации](symbols-0908.md#sym-907343)

<a id="sym-907362"></a>

## SSwitchboardSetupWizard::Tick

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 50 · prototype

```
void SSwitchboardSetupWizard::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0908.md#sym-907346)

<a id="sym-907363"></a>

## SSwitchboardSetupWizard::SwitchToPage

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 52 · prototype

```
void SSwitchboardSetupWizard::SwitchToPage(EWizardPage NewPage)
```

[Разбор связанной реализации](symbols-0908.md#sym-907347)

<a id="sym-907364"></a>

## SSwitchboardSetupWizard::GetTitleForPage

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 53 · prototype

```
FText SSwitchboardSetupWizard::GetTitleForPage(EWizardPage Page)
```

[Разбор связанной реализации](symbols-0908.md#sym-907348)

<a id="sym-907365"></a>

## SSwitchboardSetupWizard::GetProgress

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 54 · prototype

```
EInstallProgress SSwitchboardSetupWizard::GetProgress() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907349)

<a id="sym-907366"></a>

## SSwitchboardSetupWizard::ConfirmAndInterruptInstall

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 56 · prototype

```
bool SSwitchboardSetupWizard::ConfirmAndInterruptInstall()
```

[Разбор связанной реализации](symbols-0908.md#sym-907350)

<a id="sym-907367"></a>

## SSwitchboardSetupWizard::Handle_RequestDestroyWindow

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 58 · prototype

```
void SSwitchboardSetupWizard::Handle_RequestDestroyWindow(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0908.md#sym-907351)

<a id="sym-907368"></a>

## SSwitchboardSetupWizard::Handle_Intro_InstallClicked

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 60 · prototype

```
FReply SSwitchboardSetupWizard::Handle_Intro_InstallClicked()
```

[Разбор связанной реализации](symbols-0908.md#sym-907352)

<a id="sym-907369"></a>

## SSwitchboardSetupWizard::Handle_InstallProgress_ContinueClicked

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardSetupWizard.h, строка 61 · prototype

```
FReply SSwitchboardSetupWizard::Handle_InstallProgress_ContinueClicked()
```

[Разбор связанной реализации](symbols-0908.md#sym-907353)

<a id="sym-907370"></a>

## UE::Switchboard::Private::Shorcuts::BuildShortcutParams

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.cpp, строка 20 · function

```
FShortcutParams UE::Switchboard::Private::Shorcuts::BuildShortcutParams(EShortcutApp App,EShortcutLocation Location)
```

AST · строки 20–61

```
22 Объявляет — const TCHAR* BaseName = nullptr;
23 Выбор ветви — switch (App)
25   Ветка EShortcutApp::Switchboard
25     Записывает в BaseName значение TEXT("Switchboard")
25     Выходит из ближайшего цикла или switch — break;
26   Ветка EShortcutApp::Listener
26     Записывает в BaseName значение TEXT("Switchboard Listener")
26     Выходит из ближайшего цикла или switch — break;
27   Ветка default
28     Вызывает checkNoEntry()
29     Возвращает FShortcutParams()
32 Объявляет — FShortcutParams Params;
33 Записывает в Params.Location значение Location
34 Записывает в Params.BaseName значение FString::Printf(TEXT("%s (%d.%d)"), BaseName, FEngineVersion::Current().GetMajor(), FEngineVersion::Current().GetMinor())
37 Выбор ветви — switch (App)
39   Ветка EShortcutApp::Switchboard
41     Объявляет — FString SbPath = FSwitchboardEditorModule::GetSbExePath();
42     Объявляет — FString VenvPath = GetDefault<USwitchboardEditorSettings>()->VirtualEnvironmentPath.Path;
43     Вызывает FPaths::MakePlatformFilename(SbPath)
44     Вызывает FPaths::MakePlatformFilename(VenvPath)
45     Записывает в Params.Target значение SbPath
46     Записывает в Params.Args значение FString::Printf(TEXT("\"%s\""), *VenvPath)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EShortcutApp::Listener
51     Записывает в Params.Target значение GetDefault<USwitchboardEditorSettings>()->GetListenerPlatformPath()
52     Записывает в Params.Args значение GetDefault<USwitchboardEditorSettings>()->ListenerCommandlineArguments
53     Выходит из ближайшего цикла или switch — break;
55   Ветка default
56     Вызывает checkNoEntry()
57     Возвращает FShortcutParams()
60 Возвращает Params
```

<a id="sym-907371"></a>

## UE::Switchboard::Private::Shorcuts::CreateOrUpdateShortcut

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.cpp, строка 63 · function

```
bool UE::Switchboard::Private::Shorcuts::CreateOrUpdateShortcut(const FShortcutParams & Params)
```

AST с фрагментами · строки 63–108

```
65 Если (!FWindowsPlatformMisc::CoInitialize())
67   Возвращает false
70 Операция — ON_SCOPE_EXIT { FWindowsPlatformMisc::CoUninitialize(); }
72 Объявляет — IShellLink* ShellLink = nullptr;
73 Объявляет — HRESULT Hres = CoCreateInstance(CLSID_ShellLink, nullptr, CLSCTX_INPROC_SERVER, IID_IShellLink, reinterpret_cast<void**>(&ShellLink));
74 Если (FAILED(Hres) || !ShellLink)
76   Возвращает false
79 Операция — ON_SCOPE_EXIT { SAFE_RELEASE(ShellLink); }
81 Объявляет — IPersistFile* PersistFile = nullptr;
82 Записывает в Hres значение ShellLink->QueryInterface(&PersistFile)
83 Если (FAILED(Hres) || !PersistFile)
85   Возвращает false
88 Операция — ON_SCOPE_EXIT { SAFE_RELEASE(PersistFile); }
90 Объявляет — const FString SaveDir = GetShortcutLocationDir(Params.Location);
91 Если (SaveDir.IsEmpty())
93   Возвращает false
96 Объявляет — const FString SavePath = FString::Printf(TEXT("%s\\%s.lnk"), *SaveDir, *Params.BaseName);
98 Вызывает ensure(SUCCEEDED(ShellLink->SetPath(*Params.Target)))
99 Вызывает ensure(SUCCEEDED(ShellLink->SetArguments(*Params.Args)))
100 Вызывает ensure(SUCCEEDED(ShellLink->SetDescription(*Params.Description)))
101 Вызывает ensure(SUCCEEDED(ShellLink->SetIconLocation(*Params.IconPath, 0)))
102 Если (!ensure(SUCCEEDED(PersistFile->Save(*SavePath, true))))
104   Возвращает false
107 Возвращает true
```

<a id="sym-907372"></a>

## UE::Switchboard::Private::Shorcuts::ReadShortcutParams

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.cpp, строка 111 · function

```
bool UE::Switchboard::Private::Shorcuts::ReadShortcutParams(FShortcutParams & InOutParams)
```

AST с фрагментами · строки 111–198

```
113 Если (!FWindowsPlatformMisc::CoInitialize())
115   Возвращает false
118 Операция — ON_SCOPE_EXIT { FWindowsPlatformMisc::CoUninitialize(); }
120 Объявляет — IShellLink* ShellLink = nullptr;
121 Объявляет — HRESULT Hres = CoCreateInstance(CLSID_ShellLink, nullptr, CLSCTX_INPROC_SERVER, IID_IShellLink, reinterpret_cast<void**>(&ShellLink));
122 Если (FAILED(Hres) || !ShellLink)
124   Возвращает false
127 Операция — ON_SCOPE_EXIT { SAFE_RELEASE(ShellLink); }
129 Объявляет — IPersistFile* PersistFile = nullptr;
130 Записывает в Hres значение ShellLink->QueryInterface(&PersistFile)
131 Если (FAILED(Hres) || !PersistFile)
133   Возвращает false
136 Операция — ON_SCOPE_EXIT { SAFE_RELEASE(PersistFile); }
138 Объявляет — const FString LoadDir = GetShortcutLocationDir(InOutParams.Location);
139 Если (LoadDir.IsEmpty())
141   Возвращает false
144 Объявляет — const FString LoadPath = FString::Printf(TEXT("%s\\%s.lnk"), *LoadDir, *InOutParams.BaseName);
146 Если (!SUCCEEDED(PersistFile->Load(*LoadPath, STGM_READ)))
148   Возвращает false
151 Если (!SUCCEEDED(ShellLink->Resolve(nullptr, SLR_NO_UI | SLR_NOSEARCH)))
153   Возвращает false
156 Объявляет — const int32 OutBufLen = 2048;
157 Объявляет — TArray<TCHAR> OutBuf;
158 Вызывает OutBuf.SetNumUninitialized(OutBufLen)
160 Если (ensure(SUCCEEDED(ShellLink->GetPath(OutBuf.GetData(), OutBufLen, nullptr, 0))))
162   Записывает в InOutParams.Target значение OutBuf.GetData()
164 Иначе
166   Вызывает InOutParams.Target.Empty()
169 Если (ensure(SUCCEEDED(ShellLink->GetArguments(OutBuf.GetData(), OutBufLen))))
171   Записывает в InOutParams.Args значение OutBuf.GetData()
173 Иначе
175   Вызывает InOutParams.Args.Empty()
178 Если (ensure(SUCCEEDED(ShellLink->GetDescription(OutBuf.GetData(), OutBufLen))))
180   Записывает в InOutParams.Description значение OutBuf.GetData()
182 Иначе
184   Вызывает InOutParams.Description.Empty()
187 Объявляет — int32 OutIconIndex = 0;
188 Если (ensure(SUCCEEDED(ShellLink->GetIconLocation(OutBuf.GetData(), OutBufLen, &OutIconIndex))))
190   Записывает в InOutParams.IconPath значение OutBuf.GetData()
192 Иначе
194   Вызывает InOutParams.IconPath.Empty()
197 Возвращает true
```

<a id="sym-907373"></a>

## UE::Switchboard::Private::Shorcuts::CompareShortcut

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.cpp, строка 201 · function

```
EShortcutCompare UE::Switchboard::Private::Shorcuts::CompareShortcut(const FShortcutParams & InParams)
```

AST · строки 201–220

```
203 Объявляет — FShortcutParams ExistingParams = InParams;
204 Если (!ReadShortcutParams(ExistingParams))
206   Возвращает EShortcutCompare::Missing
209 Объявляет — const bool bTargetDiffers = ExistingParams.Target != InParams.Target;
210 Объявляет — const bool bArgsDiffer = ExistingParams.Args != InParams.Args;
211 Объявляет — const bool bDescDiffers = ExistingParams.Description != InParams.Description;
212 Объявляет — const bool bIconDiffers = ExistingParams.IconPath != InParams.IconPath;
214 Если (bTargetDiffers || bArgsDiffer || bDescDiffers || bIconDiffers)
216   Возвращает EShortcutCompare::Different
219 Возвращает EShortcutCompare::AlreadyExists
```

<a id="sym-907374"></a>

## UE::Switchboard::Private::Shorcuts::GetShortcutLocationDir

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.cpp, строка 223 · function

```
FString UE::Switchboard::Private::Shorcuts::GetShortcutLocationDir(EShortcutLocation Location)
```

AST с фрагментами · строки 223–243

```
225 Объявляет — const KNOWNFOLDERID* KnownFolder = nullptr;
226 Выбор ветви — switch (Location)
228   Ветка EShortcutLocation::Desktop
228     Записывает в KnownFolder значение &FOLDERID_Desktop
228     Выходит из ближайшего цикла или switch — break;
229   Ветка EShortcutLocation::Programs
229     Записывает в KnownFolder значение &FOLDERID_Programs
229     Выходит из ближайшего цикла или switch — break;
230   Ветка default
230     Возвращает FString()
233 Объявляет — TCHAR* OutKnownFolderPath = nullptr;
234 Операция — ON_SCOPE_EXIT{ CoTaskMemFree(OutKnownFolderPath); }
235 Объявляет — const HRESULT Hres = SHGetKnownFolderPath(*KnownFolder, 0, nullptr, &OutKnownFolderPath);
236 Если (FAILED(Hres))
238   Вызывает UE_LOGF(LogSwitchboardPlugin, Log, "SHGetKnownFolderPath failed with HRESULT %08X", Hres)
239   Возвращает FString()
242 Возвращает FString(OutKnownFolderPath)
```

<a id="sym-907375"></a>

## UE::Switchboard::Private::Shorcuts::BuildShortcutParams

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.h, строка 41 · prototype

```
FShortcutParams UE::Switchboard::Private::Shorcuts::BuildShortcutParams(EShortcutApp App,EShortcutLocation Location)
```

[Разбор связанной реализации](symbols-0908.md#sym-907370)

<a id="sym-907376"></a>

## UE::Switchboard::Private::Shorcuts::GetShortcutLocationDir

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.h, строка 42 · prototype

```
FString UE::Switchboard::Private::Shorcuts::GetShortcutLocationDir(EShortcutLocation Location)
```

[Разбор связанной реализации](symbols-0908.md#sym-907374)

<a id="sym-907377"></a>

## UE::Switchboard::Private::Shorcuts::CreateOrUpdateShortcut

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.h, строка 44 · prototype

```
bool UE::Switchboard::Private::Shorcuts::CreateOrUpdateShortcut(const FShortcutParams & Params)
```

[Разбор связанной реализации](symbols-0908.md#sym-907371)

<a id="sym-907378"></a>

## UE::Switchboard::Private::Shorcuts::ReadShortcutParams

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.h, строка 45 · prototype

```
bool UE::Switchboard::Private::Shorcuts::ReadShortcutParams(FShortcutParams & InOutParams)
```

[Разбор связанной реализации](symbols-0908.md#sym-907372)

<a id="sym-907379"></a>

## UE::Switchboard::Private::Shorcuts::CompareShortcut

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Private/SwitchboardShortcuts.h, строка 46 · prototype

```
EShortcutCompare UE::Switchboard::Private::Shorcuts::CompareShortcut(const FShortcutParams & Params)
```

[Разбор связанной реализации](symbols-0908.md#sym-907373)

<a id="sym-907380"></a>

## USwitchboardEditorSettings::USwitchboardEditorSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Public/SwitchboardEditorSettings.h, строка 19 · prototype

```
USwitchboardEditorSettings::USwitchboardEditorSettings()
```

[Разбор связанной реализации](symbols-0908.md#sym-907254)

<a id="sym-907381"></a>

## USwitchboardEditorSettings::GetSwitchboardEditorSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Public/SwitchboardEditorSettings.h, строка 32 · prototype

```
USwitchboardEditorSettings * USwitchboardEditorSettings::GetSwitchboardEditorSettings()
```

[Разбор связанной реализации](symbols-0908.md#sym-907255)

Комментарий исходника

```
Get Editor Settings object for Switchboard
```

<a id="sym-907382"></a>

## USwitchboardEditorSettings::GetListenerPlatformPath

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Public/SwitchboardEditorSettings.h, строка 35 · prototype

```
FString USwitchboardEditorSettings::GetListenerPlatformPath() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907256)

<a id="sym-907383"></a>

## USwitchboardEditorSettings::GetListenerInvocation

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Public/SwitchboardEditorSettings.h, строка 36 · prototype

```
FString USwitchboardEditorSettings::GetListenerInvocation() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907257)

<a id="sym-907384"></a>

## USwitchboardProjectSettings::USwitchboardProjectSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Public/SwitchboardProjectSettings.h, строка 19 · prototype

```
USwitchboardProjectSettings::USwitchboardProjectSettings()
```

[Разбор связанной реализации](symbols-0908.md#sym-907286)

<a id="sym-907385"></a>

## USwitchboardProjectSettings::GetSwitchboardProjectSettings

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/Public/SwitchboardProjectSettings.h, строка 30 · prototype

```
USwitchboardProjectSettings * USwitchboardProjectSettings::GetSwitchboardProjectSettings()
```

[Разбор связанной реализации](symbols-0908.md#sym-907287)

Комментарий исходника

```
Get Project Settings object for Switchboard
```

<a id="sym-907386"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FCacheTrackRecorderModule,CacheTrackRecorder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-907387"></a>

## FCacheTrackRecorderModule::FCacheTrackRecorderModule

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.cpp, строка 22 · function

```
FCacheTrackRecorderModule::FCacheTrackRecorderModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-907388"></a>

## FCacheTrackRecorderModule::StartupModule

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.cpp, строка 26 · function

```
void FCacheTrackRecorderModule::StartupModule()
```

AST · строки 26–34

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Если (GEditor)
31     Вызывает GEditor->OnEditorClose().AddRaw(this, &FCacheTrackRecorderModule::OnEditorClose)
```

<a id="sym-907389"></a>

## FCacheTrackRecorderModule::OnEditorClose

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.cpp, строка 36 · function

```
void FCacheTrackRecorderModule::OnEditorClose()
```

AST · строки 36–42

```
38 Если (UCacheTrackRecorder* ActiveRecorder = UCacheTrackRecorder::GetActiveRecorder())
40   Вызывает ActiveRecorder->Stop()
```

<a id="sym-907390"></a>

## FCacheTrackRecorderModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.cpp, строка 44 · function

```
void FCacheTrackRecorderModule::ShutdownModule()
```

AST · строки 44–54

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Если (GEditor)
49     Вызывает GEditor->OnEditorClose().RemoveAll(this)
52   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-907391"></a>

## FCacheTrackRecorderModule::FCacheTrackRecorderModule

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.h, строка 15 · prototype

```
FCacheTrackRecorderModule::FCacheTrackRecorderModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907387)

<a id="sym-907392"></a>

## FCacheTrackRecorderModule::StartupModule

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.h, строка 18 · prototype

```
void FCacheTrackRecorderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907388)

<a id="sym-907393"></a>

## FCacheTrackRecorderModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.h, строка 19 · prototype

```
void FCacheTrackRecorderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907390)

<a id="sym-907394"></a>

## FCacheTrackRecorderModule::OnEditorClose

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/CacheTrackRecorderModule.h, строка 21 · prototype

```
void FCacheTrackRecorderModule::OnEditorClose()
```

[Разбор связанной реализации](symbols-0908.md#sym-907389)

<a id="sym-907395"></a>

## FCacheRecorderUserParameters::FCacheRecorderUserParameters

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 52 · function

```
FCacheRecorderUserParameters::FCacheRecorderUserParameters()
```

AST · строки 52–58

```
53 Инициализирует — : bMaximizeViewport(false) , EngineTimeDilation(1.f) , bResetPlayhead(true) , bStopAtPlaybackEnd(true)
57 Пустое тело функции.
```

<a id="sym-907396"></a>

## FCacheRecorderProjectParameters::FCacheRecorderProjectParameters

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 60 · function

```
FCacheRecorderProjectParameters::FCacheRecorderProjectParameters()
```

AST · строки 60–65

```
61 Инициализирует — : RecordingClockSource(EUpdateClockSource::RelativeTimecode) , bStartAtCurrentTimecode(false) , bRecordTimecode(false) , bShowNotifications(true)
65 Пустое тело функции.
```

<a id="sym-907397"></a>

## SCacheTrackRecorderNotification::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 70 · function

```
SCacheTrackRecorderNotification::SLATE_BEGIN_ARGS(SCacheTrackRecorderNotification)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-907398"></a>

## SCacheTrackRecorderNotification::SLATE_END_ARGS

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 71 · function

```
SCacheTrackRecorderNotification::SLATE_END_ARGS()
```

Выполняет присваивание WeakOwningNotification из InOwningNotification. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 71–76

```
75 Записывает в WeakOwningNotification значение InOwningNotification
```

<a id="sym-907399"></a>

## SCacheTrackRecorderNotification::Construct

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 78 · function

```
void SCacheTrackRecorderNotification::Construct(const FArguments &,UCacheTrackRecorder * InCacheTrackRecorder)
```

AST · строки 78–141

```
80 Записывает в WeakRecorder значение InCacheTrackRecorder
81 Записывает в CacheTrackRecorderState значение InCacheTrackRecorder->GetState()
83 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(15.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0,0,0,5.0f)) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontBold"))) .Text(LOCTEXT("RecordingTitleFormat", "Recording sequencer cache")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(15.f,0,0,0)) [ SAssignNew(Throbber, SThrobber) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0,0,0,5.0f)) .HAlign(HAlign_Right) [ SAssignNew(TextBlock, STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .Text(GetDetailText()) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f,0,0,0)) .VAlign(VAlign_Center) [ SAssignNew(Button, SButton) .Text(LOCTEXT("StopButton", "Stop")) .OnClicked(this, &SCacheTrackRecorderNotification::ButtonClicked) ] ] ] ]
```

<a id="sym-907400"></a>

## SCacheTrackRecorderNotification::Tick

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 145 · function

```
void SCacheTrackRecorderNotification::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 145–194

```
147 Объявляет — bool bCloseNotification = false;
148 Объявляет — bool bCloseImmediately = false;
149 Если (WeakRecorder.IsStale())
152   Записывает в bCloseImmediately значение true
154 Иначе
154   Если (UCacheTrackRecorder* Recorder = WeakRecorder.Get())
156     Объявляет — ECacheTrackRecorderState NewCacheTrackRecorderState = Recorder->GetState();
158     Если (NewCacheTrackRecorderState == ECacheTrackRecorderState::Starting || NewCacheTrackRecorderState == ECacheTrackRecorderState::Started)
161       Вызывает TextBlock->SetText(GetDetailText())
164     Если (NewCacheTrackRecorderState != CacheTrackRecorderState)
166       Вызывает TextBlock->SetText(GetDetailText())
168       Если (NewCacheTrackRecorderState == ECacheTrackRecorderState::Stopped || NewCacheTrackRecorderState == ECacheTrackRecorderState::Cancelled)
170         Вызывает Throbber->SetVisibility(EVisibility::Collapsed)
171         Вызывает Button->SetVisibility(EVisibility::Collapsed)
173         Записывает в bCloseNotification значение true
177     Записывает в CacheTrackRecorderState значение NewCacheTrackRecorderState
180 Объявляет — TSharedPtr<SNotificationItem> Owner = WeakOwningNotification.Pin();
181 Если ((bCloseNotification || bCloseImmediately) && Owner.IsValid())
183   Если (bCloseImmediately)
185     Вызывает Owner->SetFadeOutDuration(0.f)
186     Вызывает Owner->SetExpireDuration(0.f)
189   Вызывает Owner->ExpireAndFadeout()
192   Записывает в Owner значение nullptr
```

<a id="sym-907401"></a>

## SCacheTrackRecorderNotification::GetDetailText

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 196 · function

```
FText SCacheTrackRecorderNotification::GetDetailText() const
```

AST · строки 196–221

```
198 Если (UCacheTrackRecorder* Recorder = WeakRecorder.Get())
200   Если (Recorder->GetState() == ECacheTrackRecorderState::Starting)
202     Возвращает LOCTEXT("CountdownText", "Starting to record...")
204   Если (Recorder->GetState() == ECacheTrackRecorderState::Stopped)
206     Возвращает LOCTEXT("CompleteText", "Recording Complete")
208   Если (Recorder->GetState() == ECacheTrackRecorderState::Cancelled)
210     Возвращает LOCTEXT("CancelledText", "Recording Cancelled")
213   Объявляет — static const FNumberFormattingOptions SecondFormattingOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
216   Объявляет — FQualifiedFrameTime RecordTime = Recorder->GetRecordTime();
217   Возвращает FText::Format(LOCTEXT("RecordingTimecodeText", "Recording... {0}s"), FText::AsNumber(RecordTime.AsSeconds(), &SecondFormattingOptions))
220 Возвращает LOCTEXT("RecordingText", "Recording...")
```

<a id="sym-907402"></a>

## SCacheTrackRecorderNotification::AsWidget

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 223 · function

```
TSharedRef<SWidget> SCacheTrackRecorderNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает AsShared()
```

<a id="sym-907403"></a>

## SCacheTrackRecorderNotification::OnSetCompletionState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 229 · function

```
void SCacheTrackRecorderNotification::OnSetCompletionState(SNotificationItem::ECompletionState InState)
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-907404"></a>

## SCacheTrackRecorderNotification::ButtonClicked

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 233 · function

```
FReply SCacheTrackRecorderNotification::ButtonClicked()
```

AST · строки 233–240

```
235 Если (UCacheTrackRecorder* Recorder = WeakRecorder.Get())
237   Вызывает Recorder->Stop()
239 Возвращает FReply::Handled()
```

<a id="sym-907405"></a>

## FTickableCacheTrackRecorder::GetStatId

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 257 · function

```
TStatId FTickableCacheTrackRecorder::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTickableCacheTrackRecorder, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTickableCacheTrackRecorder, STATGROUP_Tickables)
```

<a id="sym-907406"></a>

## FTickableCacheTrackRecorder::GetTickableTickType

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 263 · function

```
ETickableTickType FTickableCacheTrackRecorder::GetTickableTickType() const
```

AST · строки 263–263

```
263 Возвращает ETickableTickType::Always
```

<a id="sym-907407"></a>

## FTickableCacheTrackRecorder::IsTickableInEditor

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 265 · function

```
bool FTickableCacheTrackRecorder::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–268

```
267 Возвращает true
```

<a id="sym-907408"></a>

## FTickableCacheTrackRecorder::GetTickableGameObjectWorld

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 270 · function

```
UWorld * FTickableCacheTrackRecorder::GetTickableGameObjectWorld() const
```

AST · строки 270–274

```
272 Объявляет — UCacheTrackRecorder* Recorder = WeakRecorder.Get();
273 Возвращает Recorder ? Recorder->GetWorld() : nullptr
```

<a id="sym-907409"></a>

## FTickableCacheTrackRecorder::Tick

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 276 · function

```
void FTickableCacheTrackRecorder::Tick(float DeltaTime)
```

AST · строки 276–282

```
278 Если (UCacheTrackRecorder* Recorder = WeakRecorder.Get())
280   Вызывает Recorder->Tick(DeltaTime)
```

<a id="sym-907410"></a>

## GetCurrentRecorder

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 288 · function

```
TStrongObjectPtr<UCacheTrackRecorder> & GetCurrentRecorder()
```

Границы Ctags · строки 288–292

```
290 Объявляет — static TStrongObjectPtr<UCacheTrackRecorder> CurrentRecorder;
291 Возвращает CurrentRecorder
```

<a id="sym-907411"></a>

## UCacheTrackRecorder::GetActiveRecorder

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 295 · function

```
UCacheTrackRecorder * UCacheTrackRecorder::GetActiveRecorder()
```

AST · строки 295–298

```
297 Возвращает GetCurrentRecorder().Get()
```

<a id="sym-907412"></a>

## UCacheTrackRecorder::RecordCacheTrack

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 300 · function

```
void UCacheTrackRecorder::RecordCacheTrack(IMovieSceneCachedTrack * Track,TSharedPtr<ISequencer> Sequencer,FCacheRecorderParameters Parameters)
```

AST · строки 300–308

```
302 Если (Track)
304   Объявляет — TArray<IMovieSceneCachedTrack*> CacheTracks;
305   Вызывает CacheTracks.Add(Track)
306   Вызывает RecordCacheTracks(CacheTracks, Sequencer, Parameters)
```

<a id="sym-907413"></a>

## UCacheTrackRecorder::RecordCacheTracks

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 310 · function

```
void UCacheTrackRecorder::RecordCacheTracks(const TArray<IMovieSceneCachedTrack * > & CacheTracks,TSharedPtr<ISequencer> Sequencer,FCacheRecorderParameters Parameters)
```

AST · строки 310–344

```
312 Объявляет — ULevelSequence* RootSequence = Sequencer ? Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence()) : nullptr;
313 Объявляет — ULevelSequence* FocusedSequence = Sequencer ? Cast<ULevelSequence>(Sequencer->GetFocusedMovieSceneSequence()) : nullptr;
314 Если (RootSequence && FocusedSequence && CacheTracks.Num() > 0)
316   Записывает в Parameters.StartFrame значение FocusedSequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue()
317   Записывает в Parameters.Project.bStartAtCurrentTimecode значение false
321   Если (!Parameters.User.bResetPlayhead)
323     Записывает в Parameters.StartFrame значение Sequencer->GetLocalTime().Time.FrameNumber
326   Объявляет — UCacheTrackRecorder* NewRecorder = NewObject<UCacheTrackRecorder>(GetTransientPackage(), NAME_None, RF_Transient);
327   Объявляет — UTakeMetaData* TakeMetaData = FocusedSequence->FindOrAddMetaData<UTakeMetaData>();
328   Если (TakeMetaData->GetSlate().IsEmpty())
330     Вызывает TakeMetaData->SetSlate(FocusedSequence->GetName())
333   Объявляет — FText ErrorText = LOCTEXT("UnknownError", "An unknown error occurred when trying to start recording");
334   Если (!NewRecorder->Initialize(RootSequence, CacheTracks, TakeMetaData->GetSlate(), Parameters, &ErrorText))
336     Если (ensure(!ErrorText.IsEmpty()))
338       Объявляет — FNotificationInfo Info(ErrorText);
339       Записывает в Info.ExpireDuration значение 5.0f
340       Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-907414"></a>

## UCacheTrackRecorder::RecordSelectedTracks

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 346 · function

```
void UCacheTrackRecorder::RecordSelectedTracks(TSharedPtr<ISequencer> Sequencer,FCacheRecorderParameters Parameters)
```

AST · строки 346–365

```
348 Объявляет — TArray<UMovieSceneTrack*> SelectedTracks;
349 Вызывает Sequencer->GetSelectedTracks(SelectedTracks)
352 Объявляет — TArray<IMovieSceneCachedTrack*> CacheTracks;
353 Перебор — for (UMovieSceneTrack* SelectedTrack : SelectedTracks)
355   Если (IMovieSceneCachedTrack* CacheTrack = Cast<IMovieSceneCachedTrack>(SelectedTrack))
357     Если (CacheTrack->IsCacheRecordingAllowed())
359       Вызывает CacheTracks.Add(CacheTrack)
364 Вызывает RecordCacheTracks(CacheTracks, Sequencer, Parameters)
```

<a id="sym-907415"></a>

## UCacheTrackRecorder::SetActiveRecorder

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 367 · function

```
bool UCacheTrackRecorder::SetActiveRecorder(UCacheTrackRecorder * NewActiveRecorder)
```

AST · строки 367–377

```
369 Если (GetCurrentRecorder().IsValid())
371   Возвращает false
374 Вызывает GetCurrentRecorder().Reset(NewActiveRecorder)
375 Записывает в TickableCacheTrackRecorder.WeakRecorder значение GetCurrentRecorder().Get()
376 Возвращает true
```

<a id="sym-907416"></a>

## UCacheTrackRecorder::Initialize

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 381 · function

```
bool UCacheTrackRecorder::Initialize(ULevelSequence * RootLevelSequence,const TArray<IMovieSceneCachedTrack * > & InCacheTracks,const FString & Slate,const FCacheRecorderParameters & InParameters,FText * OutError)
```

AST · строки 381–485

```
383 Объявляет — FGCObjectScopeGuard GCGuard(this);
385 Если (GetActiveRecorder())
387   Если (OutError)
389     Записывает в *OutError значение LOCTEXT("RecordingInProgressError", "A recording is currently in progress.")
391   Возвращает false
394 Если (Slate.IsEmpty())
396   Если (OutError)
398     Записывает в *OutError значение LOCTEXT("NoSlateSpecifiedError", "No slate specified.")
400   Возвращает false
403 Если (InCacheTracks.Num() == 0)
405   Записывает в *OutError значение LOCTEXT("RecordingModeError", "No valid tracks selected for cache recording.")
406   Возвращает false
408 Вызывает CacheTracks.Empty()
409 Перебор — for (IMovieSceneCachedTrack* Track : InCacheTracks)
411   Записывает в CacheTracks.AddDefaulted_GetRef().Track значение Track
414 Объявляет — FCacheRecorderParameters FinalParameters = InParameters;
415 Записывает в WeakSequencer значение TakesUtils::OpenSequencer(RootLevelSequence, OutError)
416 Если (!WeakSequencer.IsValid())
418   Возвращает false
422 Записывает в SequenceAsset значение Cast<ULevelSequence>(WeakSequencer.Pin()->GetFocusedMovieSceneSequence())
423 Вызывает SequenceAsset->MarkPackageDirty()
429 Вызывает AddToRoot()
431 Записывает в Parameters значение FinalParameters
432 Записывает в State значение ECacheTrackRecorderState::Starting
435 Вызывает InitializeFromParameters()
438 Вызывает DiscoverSourceWorld()
441 Если (ShouldShowNotifications())
443   Объявляет — TSharedRef<SCacheTrackRecorderNotification> Content = SNew(SCacheTrackRecorderNotification, this);
445   Объявляет — FNotificationInfo Info(Content);
446   Записывает в Info.bFireAndForget значение false
447   Записывает в Info.ExpireDuration значение 5.f
449   Объявляет — TSharedPtr<SNotificationItem> PendingNotification = FSlateNotificationManager::Get().AddNotification(Info);
450   Вызывает Content->SetOwner(PendingNotification)
453 Вызывает ensure(SetActiveRecorder(this))
455 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
456 Если (Sequencer.IsValid())
459   Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
460   Записывает в CachedViewRange значение MovieScene->GetEditorData().GetViewRange()
461   Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(Parameters.StartFrame, MovieScene->GetPlaybackRange().GetUpperBoundValue()))
464   Объявляет — FAnimatedRange Range = Sequencer->GetViewRange();
465   Объявляет — FTimecode CurrentTime = FApp::GetTimecode();
466   Объявляет — FFrameRate FrameRate = MovieScene->GetDisplayRate();
467   Объявляет — FFrameNumber ViewRangeStart = CurrentTime.ToFrameNumber(FrameRate);
468   Объявляет — double ViewRangeStartSeconds = Parameters.Project.bStartAtCurrentTimecode ? FrameRate.AsSeconds(ViewRangeStart) : MovieScene->GetPlaybackRange().GetLowerBoundValue() / MovieScene->GetTickResolution();
469   Объявляет — TRange<double> NewRange(ViewRangeStartSeconds - 0.5f, ViewRangeStartSeconds + (Range.GetUpperBoundValue() - Range.GetLowerBoundValue()) + 0.5f);
470   Вызывает Sequencer->SetViewRange(NewRange, EViewRangeInterpolation::Immediate)
471   Вызывает Sequencer->SetClampRange(TRange(Sequencer->GetViewRange()))
472   Если (Sequencer->GetPlaybackSpeed() <= 0)
474     Вызывает Sequencer->SetPlaybackSpeed(1)
476   Объявляет — ESequencerLoopMode LoopMode = Sequencer->GetSequencerSettings()->GetLoopMode();
477   Если (LoopMode != SLM_NoLoop)
479     Вызывает Sequencer->GetSequencerSettings()->SetLoopMode(SLM_NoLoop)
480     Вызывает OnStopCleanup.Add([LoopMode, this] { WeakSequencer.Pin()->GetSequencerSettings()->SetLoopMode(LoopMode); })
484 Возвращает true
```

<a id="sym-907417"></a>

## UCacheTrackRecorder::Initialize::__anon02d664a70102

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 480 · function

```
UCacheTrackRecorder::Initialize::__anon02d664a70102
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [LoopMode, this]
480 Вызывает WeakSequencer.Pin()->GetSequencerSettings()->SetLoopMode(LoopMode)
```

<a id="sym-907418"></a>

## UCacheTrackRecorder::DiscoverSourceWorld

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 487 · function

```
void UCacheTrackRecorder::DiscoverSourceWorld()
```

AST · строки 487–502

```
489 Записывает в WeakWorld значение TakesUtils::DiscoverSourceWorld()
491 Объявляет — bool bPlayInGame = WeakWorld->WorldType == EWorldType::PIE || WeakWorld->WorldType == EWorldType::Game;
493 Если ( bPlayInGame )
495   Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UCacheTrackRecorder::HandlePIE)
498 Если ( !bPlayInGame )
500   Вызывает FEditorDelegates::BeginPIE.AddUObject(this, &UCacheTrackRecorder::HandlePIE)
```

<a id="sym-907419"></a>

## UCacheTrackRecorder::InitializeFromParameters

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 504 · function

```
void UCacheTrackRecorder::InitializeFromParameters()
```

AST · строки 504–544

```
507 Записывает в StopRecordingFrame значение Parameters.User.bStopAtPlaybackEnd ? SequenceAsset->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue() : TOptional<FFrameNumber>()
510 Если (Parameters.User.bMaximizeViewport)
512   Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstActiveViewport();
515   Если (ActiveLevelViewport.IsValid() && !ActiveLevelViewport->IsImmersive())
517     Вызывает ActiveLevelViewport->MakeImmersive(true/*bWantImmersive*/, false/*bAllowAnimation*/)
520     Объявляет — auto RestoreImmersiveMode = [WeakViewport = TWeakPtr<IAssetViewport>(ActiveLevelViewport)] { if (TSharedPtr<IAssetViewport> CleaupViewport = WeakViewport.Pin()) { CleaupViewport->MakeImmersive(false/*bWantImmersive*/, false/*bAllowAnimation*/); } };
527     Вызывает OnStopCleanup.Add(RestoreImmersiveMode)
531 Объявляет — int32 MinScalability = -1;
532 Перебор — for (FCachedTrackSource& CacheTrack : CacheTracks)
534   Записывает в MinScalability значение FMath::Max(MinScalability, CacheTrack.Track->GetMinimumEngineScalabilitySetting())
536 Если (MinScalability >= 0)
538   Объявляет — Scalability::FQualityLevels CurrentQualityLevels = Scalability::GetQualityLevels();
539   Объявляет — Scalability::FQualityLevels NewQualityLevels = CurrentQualityLevels;
540   Вызывает NewQualityLevels.SetFromSingleQualityLevel(MinScalability)
541   Вызывает SetQualityLevels(NewQualityLevels, true)
542   Вызывает OnStopCleanup.Add([CurrentQualityLevels] { SetQualityLevels(CurrentQualityLevels, true); })
```

<a id="sym-907420"></a>

## UCacheTrackRecorder::InitializeFromParameters::__anon02d664a70202

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 521 · function

```
UCacheTrackRecorder::InitializeFromParameters::__anon02d664a70202
```

Лямбда AST · строки 521–526

```
520 Захват лямбды — [WeakViewport = TWeakPtr<IAssetViewport>(ActiveLevelViewport)]
522 Если (TSharedPtr<IAssetViewport> CleaupViewport = WeakViewport.Pin())
524   Вызывает CleaupViewport->MakeImmersive(false/*bWantImmersive*/, false/*bAllowAnimation*/)
```

<a id="sym-907421"></a>

## UCacheTrackRecorder::InitializeFromParameters::__anon02d664a70302

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 542 · function

```
UCacheTrackRecorder::InitializeFromParameters::__anon02d664a70302
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — [CurrentQualityLevels]
542 Вызывает SetQualityLevels(CurrentQualityLevels, true)
```

<a id="sym-907422"></a>

## UCacheTrackRecorder::ShouldShowNotifications

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 546 · function

```
bool UCacheTrackRecorder::ShouldShowNotifications()
```

AST · строки 546–555

```
549 Объявляет — static const bool bCmdLineCacheTrackRecorderIsHeadless = FParse::Param(FCommandLine::Get(), TEXT("CacheTrackRecorderISHEADLESS"));
551 Возвращает Parameters.Project.bShowNotifications && !bCmdLineCacheTrackRecorderIsHeadless && !FApp::IsUnattended() && !GIsRunningUnattendedScript
```

<a id="sym-907423"></a>

## UCacheTrackRecorder::BackupEditorTickState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 557 · function

```
void UCacheTrackRecorder::BackupEditorTickState()
```

AST · строки 557–562

```
559 Записывает в SavedState.bBackedUp значение true
560 Записывает в SavedState.bUseFixedTimeStep значение FApp::UseFixedTimeStep()
561 Записывает в SavedState.FixedDeltaTime значение FApp::GetFixedDeltaTime()
```

<a id="sym-907424"></a>

## UCacheTrackRecorder::ModifyEditorTickState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 564 · function

```
void UCacheTrackRecorder::ModifyEditorTickState()
```

AST · строки 564–582

```
566 Вызывает ensure(SavedState.bBackedUp == false)
567 Если (SequenceAsset)
569   Если (UMovieScene* MovieScene = SequenceAsset->GetMovieScene())
571     Вызывает BackupEditorTickState()
573     Объявляет — FFrameRate FrameRate = MovieScene->GetDisplayRate();
574     Объявляет — double TickDelta = FrameRate.IsValid() ? FrameRate.AsInterval() : (1 / 30.0);
578     Вызывает FApp::SetUseFixedTimeStep(true)
579     Вызывает FApp::SetFixedDeltaTime(TickDelta)
```

<a id="sym-907425"></a>

## UCacheTrackRecorder::RestoreEditorTickState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 584 · function

```
void UCacheTrackRecorder::RestoreEditorTickState()
```

AST · строки 584–592

```
586 Если (SavedState.bBackedUp)
588   Записывает в SavedState.bBackedUp значение false
589   Вызывает FApp::SetUseFixedTimeStep(SavedState.bUseFixedTimeStep)
590   Вызывает FApp::SetFixedDeltaTime(SavedState.FixedDeltaTime)
```

<a id="sym-907426"></a>

## UCacheTrackRecorder::GetWorld

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 594 · function

```
UWorld * UCacheTrackRecorder::GetWorld() const
```

Возвращает результат WeakWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает WeakWorld.Get()
```

<a id="sym-907427"></a>

## UCacheTrackRecorder::Tick

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 599 · function

```
void UCacheTrackRecorder::Tick(float DeltaTime)
```

AST · строки 599–623

```
601 Если (State == ECacheTrackRecorderState::Starting)
603   Записывает в NumberOfTicksAfterPre значение 0
604   Вызывает PreRecord()
606 Иначе
606   Если (State == ECacheTrackRecorderState::PreRecord)
608     Если (++NumberOfTicksAfterPre == 2)
610       Записывает в State значение ECacheTrackRecorderState::TickingAfterPre
613   Иначе
613     Если (State == ECacheTrackRecorderState::TickingAfterPre)
615       Записывает в NumberOfTicksAfterPre значение 0
616       Вызывает Start()
617       Вызывает InternalTick(DeltaTime)
619     Иначе
619       Если (State == ECacheTrackRecorderState::Started)
621         Вызывает InternalTick(DeltaTime)
```

<a id="sym-907428"></a>

## UCacheTrackRecorder::GetRecordTime

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 625 · function

```
FQualifiedFrameTime UCacheTrackRecorder::GetRecordTime() const
```

AST · строки 625–633

```
627 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
628 Если (Sequencer.IsValid())
630   Возвращает Sequencer->GetLocalTime()
632 Возвращает TakesUtils::GetRecordTime(Sequencer, SequenceAsset, TimecodeAtStart, Parameters.Project.bStartAtCurrentTimecode)
```

<a id="sym-907429"></a>

## UCacheTrackRecorder::InternalTick

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 635 · function

```
void UCacheTrackRecorder::InternalTick(float DeltaTime)
```

AST · строки 635–675

```
637 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer FlushOnTick(true);
639 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
640 Объявляет — FQualifiedFrameTime RecordTime = GetRecordTime();
642 Записывает в CurrentFrameTime значение RecordTime.Time
643 Объявляет — bool ShouldContinue = false;
644 Перебор — for (FCachedTrackSource& CacheSource : CacheTracks)
646   Если (CacheSource.Recorder && CacheSource.Recorder->ShouldContinueRecording(RecordTime) && DeltaTime > 0.0f)
648     Записывает в ShouldContinue значение true
649     Вызывает CacheSource.Recorder->RecordSample(RecordTime)
652 Если (ShouldContinue == false && DeltaTime > 0.0f)
654   Записывает в StopRecordingFrame значение CurrentFrameTime.FrameNumber
657 Если (Sequencer.IsValid())
659   Объявляет — FAnimatedRange Range = Sequencer->GetViewRange();
660   Если (UMovieScene* MovieScene = SequenceAsset->GetMovieScene())
662     Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
663     Объявляет — double CurrentTimeSeconds = FrameRate.AsSeconds(CurrentFrameTime) + 0.5f;
664     Записывает в CurrentTimeSeconds значение CurrentTimeSeconds > Range.GetUpperBoundValue() ? CurrentTimeSeconds : Range.GetUpperBoundValue()
665     Объявляет — TRange<double> NewRange(Range.GetLowerBoundValue(), CurrentTimeSeconds);
666     Вызывает Sequencer->SetViewRange(NewRange, EViewRangeInterpolation::Immediate)
667     Вызывает Sequencer->SetClampRange(TRange(Sequencer->GetViewRange()))
671 Если ((StopRecordingFrame.IsSet() && CurrentFrameTime.FrameNumber >= StopRecordingFrame.GetValue()) || Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped)
673   Вызывает Stop()
```

<a id="sym-907430"></a>

## UCacheTrackRecorder::PreRecord

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 677 · function

```
void UCacheTrackRecorder::PreRecord()
```

AST · строки 677–801

```
679 Записывает в State значение ECacheTrackRecorderState::PreRecord
681 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
682 Перебор — for (FCachedTrackSource& CacheSource : CacheTracks)
684   Объявляет — static const FName MovieSceneSectionRecorderFactoryName("MovieSceneTrackRecorderFactory");
685   Объявляет — TArray<IMovieSceneTrackRecorderFactory*> ModularFactories = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneTrackRecorderFactory>(MovieSceneSectionRecorderFactoryName);
686   Перебор — for (IMovieSceneTrackRecorderFactory* Factory : ModularFactories)
688     Если (UMovieSceneTrackRecorder* TrackRecorder = Factory->CreateTrackRecorderForCacheTrack(CacheSource.Track, SequenceAsset, Sequencer))
690       Записывает в CacheSource.Recorder значение TrackRecorder
691       Выходит из ближайшего цикла или switch — break;
697 Если (Sequencer.IsValid())
699   Вызывает Sequencer->RefreshTree()
703 Объявляет — UWorld* RecordingWorld = GetWorld();
704 Вызывает check(RecordingWorld)
705 Если (AWorldSettings* WorldSettings = RecordingWorld->GetWorldSettings())
707   Объявляет — const float ExistingCinematicTimeDilation = WorldSettings->CinematicTimeDilation;
708   Объявляет — const bool bInvalidTimeDilation = Parameters.User.EngineTimeDilation == 0.f;
710   Если (bInvalidTimeDilation)
712     Вызывает UE_LOGF(LogTakesCore, Warning, "Time dilation cannot be 0. Ignoring time dilation for this recording.")
715   Если (Parameters.User.EngineTimeDilation != ExistingCinematicTimeDilation && !bInvalidTimeDilation)
717     Записывает в WorldSettings->CinematicTimeDilation значение Parameters.User.EngineTimeDilation
720     Объявляет — auto RestoreTimeDilation = [ExistingCinematicTimeDilation, WeakWorldSettings = MakeWeakObjectPtr(WorldSettings)] { if (AWorldSettings* CleaupWorldSettings = WeakWorldSettings.Get()) { CleaupWorldSettings->CinematicTimeDilation = ExistingCinematicTimeDilation; } };
727     Вызывает OnStopCleanup.Add(RestoreTimeDilation)
732 Записывает в GIsSlowTask значение true
733 Вызывает OnStopCleanup.Add([]() { GIsSlowTask = false; })
736 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
737 Вызывает OnStopCleanup.Add([]() { FSlateThrottleManager::Get().DisableThrottle(false); })
739 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
740 Если (EditorPerformanceSettings && EditorPerformanceSettings->bThrottleCPUWhenNotForeground)
742   Записывает в EditorPerformanceSettings->bThrottleCPUWhenNotForeground значение false
743   Вызывает EditorPerformanceSettings->PostEditChange()
744   Вызывает OnStopCleanup.Add([]() { UEditorPerformanceSettings* PerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); PerformanceSettings->bThrottleCPUWhenNotForeground = true; PerformanceSettings->PostEditChange(); })
753 Если (Parameters.Project.bCacheTrackRecorderControlsClockTime)
755   Вызывает ModifyEditorTickState()
757   Объявляет — auto RestoreEditorTick = [this]() { RestoreEditorTickState(); };
761   Вызывает OnStopCleanup.Add(RestoreEditorTick)
764 Если (UMovieScene* MovieScene = SequenceAsset->GetMovieScene())
766   Записывает в CachedPlaybackRange значение MovieScene->GetPlaybackRange()
767   Записывает в CachedClockSource значение MovieScene->GetClockSource()
768   Вызывает MovieScene->SetClockSource(Parameters.Project.bCacheTrackRecorderControlsClockTime ? EUpdateClockSource::Tick : Parameters.Project.RecordingClockSource)
769   Если (Sequencer.IsValid())
771     Вызывает Sequencer->ResetTimeController()
774   Объявляет — FFrameRate FrameRate = MovieScene->GetDisplayRate();
775   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
776   Объявляет — FFrameNumber PlaybackStartFrame = Parameters.Project.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(FApp::GetTimecode().ToFrameNumber(FrameRate)), FrameRate, TickResolution).FloorToFrame() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
779   Объявляет — FFrameNumber DeltaFrame = PlaybackStartFrame - MovieScene->GetPlaybackRange().GetLowerBoundValue();
780   Если (DeltaFrame != 0)
782     Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
784       Вызывает Section->MoveSection(DeltaFrame)
788   Если (StopRecordingFrame.IsSet())
790     Записывает в StopRecordingFrame значение StopRecordingFrame.GetValue() + DeltaFrame
794   Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(PlaybackStartFrame, TNumericLimits<int32>::Max() - 1), false)
795   Если (Sequencer.IsValid())
797     Вызывает Sequencer->SetLocalTimeDirectly(PlaybackStartFrame)
798     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Paused)
```

<a id="sym-907431"></a>

## UCacheTrackRecorder::PreRecord::__anon02d664a70402

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 721 · function

```
UCacheTrackRecorder::PreRecord::__anon02d664a70402
```

Лямбда AST · строки 721–726

```
720 Захват лямбды — [ExistingCinematicTimeDilation, WeakWorldSettings = MakeWeakObjectPtr(WorldSettings)]
722 Если (AWorldSettings* CleaupWorldSettings = WeakWorldSettings.Get())
724   Записывает в CleaupWorldSettings->CinematicTimeDilation значение ExistingCinematicTimeDilation
```

<a id="sym-907432"></a>

## UCacheTrackRecorder::PreRecord::__anon02d664a70502

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 733 · function

```
UCacheTrackRecorder::PreRecord::__anon02d664a70502()
```

Лямбда AST · строки 733–733

```
733 Захват лямбды — []
733 Записывает в GIsSlowTask значение false
```

<a id="sym-907433"></a>

## UCacheTrackRecorder::PreRecord::__anon02d664a70602

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 737 · function

```
UCacheTrackRecorder::PreRecord::__anon02d664a70602()
```

Лямбда AST · строки 737–737

```
737 Захват лямбды — []
737 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-907434"></a>

## UCacheTrackRecorder::PreRecord::__anon02d664a70702

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 745 · function

```
UCacheTrackRecorder::PreRecord::__anon02d664a70702()
```

Лямбда AST · строки 745–749

```
744 Захват лямбды — []
746 Объявляет — UEditorPerformanceSettings* PerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
747 Записывает в PerformanceSettings->bThrottleCPUWhenNotForeground значение true
748 Вызывает PerformanceSettings->PostEditChange()
```

<a id="sym-907435"></a>

## UCacheTrackRecorder::PreRecord::__anon02d664a70802

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 758 · function

```
UCacheTrackRecorder::PreRecord::__anon02d664a70802()
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [this]
759 Вызывает RestoreEditorTickState()
```

<a id="sym-907436"></a>

## UCacheTrackRecorder::Start

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 803 · function

```
void UCacheTrackRecorder::Start()
```

AST · строки 803–853

```
805 Объявляет — FTimecode Timecode = FApp::GetTimecode();
807 Записывает в State значение ECacheTrackRecorderState::Started
809 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
811 Записывает в CurrentFrameTime значение FFrameTime(0)
812 Записывает в TimecodeAtStart значение Timecode
815 Если (Sequencer.IsValid())
817   Вызывает Sequencer->PreAnimatedState.DiscardEntityTokens()
820 Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
822 Объявляет — FQualifiedFrameTime RecordTime = GetRecordTime();
823 Объявляет — FFrameNumber RecordStartFrame = RecordTime.Time.FloorToFrame();
824 Объявляет — FFrameRate TargetLevelSequenceTickResolution = SequenceAsset->MovieScene->GetTickResolution();
825 Объявляет — FFrameRate TargetLevelSequenceDisplayRate = SequenceAsset->MovieScene->GetDisplayRate();
826 Объявляет — FTimecode CurrentTimecode = FTimecode::FromFrameNumber(FFrameRate::TransformTime(RecordTime.Time, TargetLevelSequenceTickResolution, TargetLevelSequenceDisplayRate).FloorToFrame(), TargetLevelSequenceDisplayRate);
827 Перебор — for (FCachedTrackSource& CacheSource : CacheTracks)
829   Если (CacheSource.Recorder)
831     Вызывает CacheSource.Recorder->SetSectionStartTimecode(CurrentTimecode, RecordTime.Time.FloorToFrame())
833     Если (UMovieSceneTrack* SceneTrack = Cast<UMovieSceneTrack>(CacheSource.Track))
835       Перебор — for (UMovieSceneSection* SubSection : SceneTrack->GetAllSections())
837         Записывает в SubSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode)
841         Вызывает SubSection->ExpandToFrame(RecordStartFrame + FFrameNumber(1))
842         Вызывает SubSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(RecordStartFrame))
848 Если (!ShouldShowNotifications())
851   Вызывает UE_LOGF(LogTakesCore, Log, "Started recording")
```

<a id="sym-907437"></a>

## UCacheTrackRecorder::Stop

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 855 · function

```
void UCacheTrackRecorder::Stop()
```

AST · строки 855–859

```
857 Объявляет — constexpr bool bCancelled = false;
858 Вызывает StopInternal(bCancelled)
```

<a id="sym-907438"></a>

## UCacheTrackRecorder::Cancel

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 861 · function

```
void UCacheTrackRecorder::Cancel()
```

AST · строки 861–865

```
863 Объявляет — constexpr bool bCancelled = true;
864 Вызывает StopInternal(bCancelled)
```

<a id="sym-907439"></a>

## UCacheTrackRecorder::StopInternal

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 867 · function

```
void UCacheTrackRecorder::StopInternal(const bool bCancelled)
```

AST · строки 867–1005

```
869 Объявляет — static bool bStoppedRecording = false;
871 Если (bStoppedRecording)
873   Завершает вызов без значения
876 Объявляет — double StartTime = FPlatformTime::Seconds();
878 Объявляет — TGuardValue<bool> ReentrantGuard(bStoppedRecording, true);
880 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
881 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
883 Объявляет — const bool bDidEverStartRecording = State == ECacheTrackRecorderState::Started;
884 Объявляет — const bool bRecordingFinished = !bCancelled && bDidEverStartRecording;
885 Записывает в State значение bRecordingFinished ? ECacheTrackRecorderState::Stopped : ECacheTrackRecorderState::Cancelled
887 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
888 Если (Sequencer.IsValid())
890   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
893 Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
894 Если (MovieScene)
896   Вызывает MovieScene->SetClockSource(CachedClockSource)
898   Если (Sequencer.IsValid())
900     Вызывает Sequencer->ResetTimeController()
904 Если (bDidEverStartRecording)
906   Если (!ShouldShowNotifications())
909     Если (bRecordingFinished)
911       Вызывает UE_LOGF(LogTakesCore, Log, "Stopped recording")
913     Иначе
915       Вызывает UE_LOGF(LogTakesCore, Log, "Recording cancelled")
919   Если (MovieScene)
921     Объявляет — TRange<FFrameNumber> Range = MovieScene->GetPlaybackRange();
924     Объявляет — FFrameNumber PlaybackEndFrame = CurrentFrameTime.FrameNumber;
926     Если (StopRecordingFrame.IsSet())
928       Записывает в PlaybackEndFrame значение StopRecordingFrame.GetValue()
931     Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(Range.GetLowerBoundValue(), PlaybackEndFrame))
933     Если (Sequencer)
935       Вызывает Sequencer->ResetTimeController()
940   Перебор — for (FCachedTrackSource& CacheSource : CacheTracks)
942     Если (CacheSource.Recorder)
944       Вызывает CacheSource.Recorder->StopRecording()
949   Перебор — for (FCachedTrackSource& CacheSource : CacheTracks)
951     Если (CacheSource.Recorder)
953       Вызывает CacheSource.Recorder->FinalizeTrack()
958   Если (MovieScene)
960     Вызывает MovieScene->SetPlaybackRange(CachedPlaybackRange)
961     Вызывает Sequencer->SetViewRange(CachedViewRange, EViewRangeInterpolation::Immediate)
964   Если (bRecordingFinished)
966     Объявляет — UTakeMetaData* AssetMetaData = SequenceAsset->FindMetaData<UTakeMetaData>();
968     Если (GEditor && GEditor->GetEditorWorldContext().World() && ensure(AssetMetaData))
970       Вызывает AssetMetaData->SetLevelOrigin(GEditor->GetEditorWorldContext().World()->PersistentLevel)
974     Если (Sequencer)
976       Вызывает Sequencer->RefreshTree()
982 Перебор — for (const TFunction<void()>& Cleanup : OnStopCleanup)
984   Вызывает Cleanup()
986 Вызывает OnStopCleanup.Reset()
989 Если (GetCurrentRecorder().Get() == this)
991   Вызывает GetCurrentRecorder().Reset()
992   Записывает в TickableCacheTrackRecorder.WeakRecorder значение nullptr
995 Если (SequenceAsset)
997   Объявляет — UPackage* const Package = SequenceAsset->GetOutermost();
998   Объявляет — FString const PackageName = Package->GetName();
1000   Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
1001   Вызывает UE_LOGF(LogTakesCore, Log, "Finished processing %ls in %0.2f seconds", *PackageName, ElapsedTime)
1004 Вызывает RemoveFromRoot()
```

<a id="sym-907440"></a>

## UCacheTrackRecorder::HandlePIE

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Private/Recorder/CacheTrackRecorder.cpp, строка 1007 · function

```
void UCacheTrackRecorder::HandlePIE(bool bIsSimulating)
```

AST · строки 1007–1028

```
1009 Объявляет — ULevelSequence* FinishedAsset = SequenceAsset;
1011 Если (ShouldShowNotifications())
1013   Объявляет — TSharedRef<SCacheTrackRecorderNotification> Content = SNew(SCacheTrackRecorderNotification, this);
1015   Объявляет — FNotificationInfo Info(Content);
1016   Записывает в Info.ExpireDuration значение 5.f
1018   Объявляет — TSharedPtr<SNotificationItem> PendingNotification = FSlateNotificationManager::Get().AddNotification(Info);
1019   Вызывает PendingNotification->SetCompletionState(SNotificationItem::CS_Success)
1022 Вызывает Stop()
1024 Если (FinishedAsset)
1026   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(FinishedAsset)
```

<a id="sym-907441"></a>

## FCacheRecorderUserParameters::FCacheRecorderUserParameters

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 20 · prototype

```
UE_API FCacheRecorderUserParameters::FCacheRecorderUserParameters()
```

[Разбор связанной реализации](symbols-0908.md#sym-907395)

<a id="sym-907442"></a>

## FCacheRecorderProjectParameters::FCacheRecorderProjectParameters

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 44 · prototype

```
UE_API FCacheRecorderProjectParameters::FCacheRecorderProjectParameters()
```

[Разбор связанной реализации](symbols-0908.md#sym-907396)

<a id="sym-907443"></a>

## FCachedTrackSource::GENERATED_USTRUCT_BODY

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 114 · prototype

```
FCachedTrackSource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-907444"></a>

## UCacheTrackRecorder::GetActiveRecorder

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 132 · prototype

```
UE_API UCacheTrackRecorder * UCacheTrackRecorder::GetActiveRecorder()
```

[Разбор связанной реализации](symbols-0908.md#sym-907411)

Комментарий исходника

```
Retrieve the currently active take recorder instance
```

<a id="sym-907445"></a>

## UCacheTrackRecorder::RecordCacheTrack

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 137 · prototype

```
UE_API void UCacheTrackRecorder::RecordCacheTrack(IMovieSceneCachedTrack * Track,TSharedPtr<ISequencer> Sequencer,FCacheRecorderParameters Parameters=FCacheRecorderParameters ())
```

[Разбор связанной реализации](symbols-0908.md#sym-907412)

Комментарий исходника

```
Utility method to record a single cache track
```

<a id="sym-907446"></a>

## UCacheTrackRecorder::RecordCacheTracks

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 142 · prototype

```
UE_API void UCacheTrackRecorder::RecordCacheTracks(const TArray<IMovieSceneCachedTrack * > & CacheTracks,TSharedPtr<ISequencer> Sequencer,FCacheRecorderParameters Parameters=FCacheRecorderParameters ())
```

[Разбор связанной реализации](symbols-0908.md#sym-907413)

Комментарий исходника

```
Utility method to record several cache tracks at once
```

<a id="sym-907447"></a>

## UCacheTrackRecorder::RecordSelectedTracks

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 147 · prototype

```
UE_API void UCacheTrackRecorder::RecordSelectedTracks(TSharedPtr<ISequencer> Sequencer,FCacheRecorderParameters Parameters=FCacheRecorderParameters ())
```

[Разбор связанной реализации](symbols-0908.md#sym-907414)

Комментарий исходника

```
Utility method to record all the cache tracks selected in sequencer
```

<a id="sym-907448"></a>

## UCacheTrackRecorder::GetSequence

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 153 · function

```
ULevelSequence * UCacheTrackRecorder::GetSequence() const
```

AST · строки 153–156

```
155 Возвращает SequenceAsset
```

<a id="sym-907449"></a>

## UCacheTrackRecorder::GetState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 162 · function

```
ECacheTrackRecorderState UCacheTrackRecorder::GetState() const
```

AST · строки 162–165

```
164 Возвращает State
```

<a id="sym-907450"></a>

## UCacheTrackRecorder::Initialize

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 171 · prototype

```
UE_API bool UCacheTrackRecorder::Initialize(ULevelSequence * RootLevelSequence,const TArray<IMovieSceneCachedTrack * > & CacheTracks,const FString & Slate,const FCacheRecorderParameters & InParameters,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0908.md#sym-907416)

Комментарий исходника

```
Initialize a new recording with the specified parameters. Fails if another recording is currently in progress.
```

<a id="sym-907451"></a>

## UCacheTrackRecorder::Stop

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 176 · prototype

```
UE_API void UCacheTrackRecorder::Stop()
```

[Разбор связанной реализации](symbols-0908.md#sym-907437)

Комментарий исходника

```
Called to stop the recording
```

<a id="sym-907452"></a>

## UCacheTrackRecorder::Cancel

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 181 · prototype

```
UE_API void UCacheTrackRecorder::Cancel()
```

[Разбор связанной реализации](symbols-0908.md#sym-907438)

Комментарий исходника

```
Called to cancel the recording
```

<a id="sym-907453"></a>

## UCacheTrackRecorder::GetRecordTime

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 184 · prototype

```
UE_API FQualifiedFrameTime UCacheTrackRecorder::GetRecordTime() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907428)

Комментарий исходника

```
The time at which to record. Taken from the Sequencer global time, otherwise based on timecode
```

<a id="sym-907454"></a>

## UCacheTrackRecorder::PreRecord

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 191 · prototype

```
UE_API void UCacheTrackRecorder::PreRecord()
```

[Разбор связанной реализации](symbols-0908.md#sym-907430)

Комментарий исходника

```
Called after the countdown to PreRecord
```

<a id="sym-907455"></a>

## UCacheTrackRecorder::Start

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 196 · prototype

```
UE_API void UCacheTrackRecorder::Start()
```

[Разбор связанной реализации](symbols-0908.md#sym-907436)

Комментарий исходника

```
Called after PreRecord To Start
```

<a id="sym-907456"></a>

## UCacheTrackRecorder::StopInternal

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 201 · prototype

```
UE_API void UCacheTrackRecorder::StopInternal(const bool bCancelled)
```

[Разбор связанной реализации](symbols-0908.md#sym-907439)

Комментарий исходника

```
Stop or cancel
```

<a id="sym-907457"></a>

## UCacheTrackRecorder::Tick

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 206 · prototype

```
UE_API void UCacheTrackRecorder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0908.md#sym-907427)

Комментарий исходника

```
Ticked by a tickable game object to performe any necessary time-sliced logic
```

<a id="sym-907458"></a>

## UCacheTrackRecorder::HandlePIE

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 211 · prototype

```
UE_API void UCacheTrackRecorder::HandlePIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0908.md#sym-907440)

Комментарий исходника

```
Called if we're currently recording a PIE world that has been shut down or if we start PIE in a non-PIE world. Bound in Initialize, and unbound in Stop.
```

<a id="sym-907459"></a>

## UCacheTrackRecorder::DiscoverSourceWorld

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 216 · prototype

```
UE_API void UCacheTrackRecorder::DiscoverSourceWorld()
```

[Разбор связанной реализации](symbols-0908.md#sym-907418)

Комментарий исходника

```
Discovers the source world to record from, and initializes it for recording
```

<a id="sym-907460"></a>

## UCacheTrackRecorder::InitializeFromParameters

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 221 · prototype

```
UE_API void UCacheTrackRecorder::InitializeFromParameters()
```

[Разбор связанной реализации](symbols-0908.md#sym-907419)

Комментарий исходника

```
Called to perform any initialization based on the user-provided parameters
```

<a id="sym-907461"></a>

## UCacheTrackRecorder::ShouldShowNotifications

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 227 · prototype

```
UE_API bool UCacheTrackRecorder::ShouldShowNotifications()
```

[Разбор связанной реализации](symbols-0908.md#sym-907422)

Комментарий исходника

```
Returns true if notification widgets should be shown when recording.
It takes into account CacheTrackRecorder project settings, the command line, and global unattended settings.
```

<a id="sym-907462"></a>

## UCacheTrackRecorder::BackupEditorTickState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 230 · prototype

```
UE_API void UCacheTrackRecorder::BackupEditorTickState()
```

[Разбор связанной реализации](symbols-0908.md#sym-907423)

Комментарий исходника

```
Called before setting the editor into a fixed time step mode
```

<a id="sym-907463"></a>

## UCacheTrackRecorder::ModifyEditorTickState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 233 · prototype

```
UE_API void UCacheTrackRecorder::ModifyEditorTickState()
```

[Разбор связанной реализации](symbols-0908.md#sym-907424)

Комментарий исходника

```
Sets the editor up to tick in a fixed time step
```

<a id="sym-907464"></a>

## UCacheTrackRecorder::RestoreEditorTickState

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 236 · prototype

```
UE_API void UCacheTrackRecorder::RestoreEditorTickState()
```

[Разбор связанной реализации](symbols-0908.md#sym-907425)

Комментарий исходника

```
Restores the editor tick state if necessary
```

<a id="sym-907465"></a>

## UCacheTrackRecorder::InternalTick

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 239 · prototype

```
UE_API void UCacheTrackRecorder::InternalTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0908.md#sym-907429)

Комментарий исходника

```
Called by Tick and Start to make sure we record at start
```

<a id="sym-907466"></a>

## UCacheTrackRecorder::GetWorld

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 241 · prototype

```
UE_API UWorld * UCacheTrackRecorder::GetWorld() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907426)

<a id="sym-907467"></a>

## UCacheTrackRecorder::SetActiveRecorder

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/Public/Recorder/CacheTrackRecorder.h, строка 286 · prototype

```
UE_API bool UCacheTrackRecorder::SetActiveRecorder(UCacheTrackRecorder * NewActiveRecorder)
```

[Разбор связанной реализации](symbols-0908.md#sym-907415)

Комментарий исходника

```
Set the currently active take recorder instance
```

<a id="sym-907468"></a>

## UFrameHitchSceneDecoration::Evaluate

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/Hitching/FrameHitchSceneDecoration.cpp, строка 7 · function

```
TOptional<UE::TakeMovieScene::FFrameHitchData> UFrameHitchSceneDecoration::Evaluate(const FFrameTime & InFrameTime) const
```

AST · строки 7–12

```
9 Объявляет — const TOptional<FTimecode> Target = TargetTimecode.Evaluate(InFrameTime);
10 Объявляет — const TOptional<FTimecode> Actual = ActualTimecode.Evaluate(InFrameTime);
11 Возвращает Target && Actual ? UE::TakeMovieScene::FFrameHitchData{ *Target, *Actual } : TOptional<UE::TakeMovieScene::FFrameHitchData>()
```

<a id="sym-907469"></a>

## FTakeMovieSceneHitchTimecodeCurves::Set

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/Hitching/TimecodeHitchChannels.cpp, строка 7 · function

```
void FTakeMovieSceneHitchTimecodeCurves::Set(TArray<FFrameNumber> Times,TArray<int32> Hours,TArray<int32> Minutes,TArray<int32> Seconds,TArray<int32> Frames)
```

AST · строки 7–19

```
11 Объявляет — const int32 Num = Times.Num();
12 Если (ensure(Hours.Num() == Num && Minutes.Num() == Num && Seconds.Num() == Num && Frames.Num() == Num))
14   Вызывает HoursCurve.Set(Times, MoveTemp(Hours))
15   Вызывает MinutesCurve.Set(Times, MoveTemp(Minutes))
16   Вызывает SecondsCurve.Set(Times, MoveTemp(Seconds))
17   Вызывает FramesCurve.Set(MoveTemp(Times), MoveTemp(Frames))
```

<a id="sym-907470"></a>

## FTakeMovieSceneHitchTimecodeCurves::Evaluate

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/Hitching/TimecodeHitchChannels.cpp, строка 21 · function

```
TOptional<FTimecode> FTakeMovieSceneHitchTimecodeCurves::Evaluate(const FFrameTime & InFrameTime) const
```

AST · строки 21–37

```
23 Объявляет — int32 Hours = 0;
24 Объявляет — int32 Minutes = 0;
25 Объявляет — int32 Seconds = 0;
26 Объявляет — int32 Frames = 0;
28 Если (!HoursCurve.Evaluate(InFrameTime, Hours) || !MinutesCurve.Evaluate(InFrameTime, Minutes) || !SecondsCurve.Evaluate(InFrameTime, Seconds) || !FramesCurve.Evaluate(InFrameTime, Frames))
33   Возвращает {}
36 Возвращает FTimecode(Hours, Minutes, Seconds, Frames, false, false)
```

<a id="sym-907471"></a>

## FTakeMovieSceneHitchTimecodeCurves::GetFrameTimes

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/Hitching/TimecodeHitchChannels.cpp, строка 39 · function

```
TConstArrayView<FFrameNumber> FTakeMovieSceneHitchTimecodeCurves::GetFrameTimes() const
```

Возвращает результат HoursCurve.GetTimes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает HoursCurve.GetTimes()
```

<a id="sym-907472"></a>

## FTakeSectionEditorData::FTakeSectionEditorData

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSection.cpp, строка 16 · function

```
FTakeSectionEditorData::FTakeSectionEditorData()
```

AST · строки 16–38

```
18 Записывает в MetaData[0].SortOrder значение 0
19 Записывает в MetaData[0].bCanCollapseToTrack значение false
21 Записывает в MetaData[1].SortOrder значение 1
22 Записывает в MetaData[1].bCanCollapseToTrack значение false
24 Записывает в MetaData[2].SortOrder значение 2
25 Записывает в MetaData[2].bCanCollapseToTrack значение false
27 Записывает в MetaData[3].SortOrder значение 3
28 Записывает в MetaData[3].bCanCollapseToTrack значение false
30 Записывает в MetaData[4].SortOrder значение 4
31 Записывает в MetaData[4].bCanCollapseToTrack значение false
33 Записывает в MetaData[5].SortOrder значение 5
34 Записывает в MetaData[5].bCanCollapseToTrack значение false
36 Записывает в MetaData[6].SortOrder значение 6
37 Записывает в MetaData[6].bCanCollapseToTrack значение false
```

<a id="sym-907473"></a>

## UMovieSceneTakeSection::UMovieSceneTakeSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSection.cpp, строка 48 · function

```
UMovieSceneTakeSection::UMovieSceneTakeSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–54

```
49 Инициализирует — : Super( ObjectInitializer )
51 Записывает в bSupportsInfiniteRange значение true
53 Вызывает ReconstructChannelProxy()
```

<a id="sym-907474"></a>

## UMovieSceneTakeSection::Serialize

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSection.cpp, строка 58 · function

```
void UMovieSceneTakeSection::Serialize(FArchive & Ar)
```

AST · строки 58–66

```
60 Вызывает Super::Serialize(Ar)
62 Если (Ar.IsLoading())
64   Вызывает ReconstructChannelProxy()
```

<a id="sym-907475"></a>

## UMovieSceneTakeSection::PostEditImport

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSection.cpp, строка 70 · function

```
void UMovieSceneTakeSection::PostEditImport()
```

AST · строки 70–75

```
72 Вызывает Super::PostEditImport()
74 Вызывает ReconstructChannelProxy()
```

<a id="sym-907476"></a>

## UMovieSceneTakeSection::Evaluate

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSection.cpp, строка 77 · function

```
TOptional<UMovieSceneTakeSection::FSectionData> UMovieSceneTakeSection::Evaluate(FFrameTime InTime) const
```

AST · строки 77–104

```
79 Объявляет — int32 Hours = 0;
80 Объявляет — int32 Minutes = 0;
81 Объявляет — int32 Seconds = 0;
82 Объявляет — int32 Frames = 0;
83 Объявляет — float Subframe = 0;
83 Операция — ;
85 Объявляет — FSectionData SectionData;
87 Если (!HoursCurve.Evaluate(InTime, Hours) || !MinutesCurve.Evaluate(InTime, Minutes) || !SecondsCurve.Evaluate(InTime, Seconds) || !FramesCurve.Evaluate(InTime, Frames) || !SubFramesCurve.Evaluate(InTime, Subframe) || !RateCurve.Evaluate(InTime, SectionData.Rate))
94   Возвращает {}
97 Объявляет — const FString* SlateString = Slate.Evaluate(InTime);
98 Объявляет — bool bIsDropFrame = FTimecode::IsDropFormatTimecodeSupported(SectionData.Rate) && FTimecode::UseDropFormatTimecodeByDefaultWhenSupported();
100 Записывает в SectionData.Timecode значение FTimecode(Hours, Minutes, Seconds, Frames, Subframe, bIsDropFrame)
101 Записывает в SectionData.Slate значение SlateString ? *SlateString : TEXT("")
103 Возвращает SectionData
```

<a id="sym-907477"></a>

## UMovieSceneTakeSection::ReconstructChannelProxy

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSection.cpp, строка 106 · function

```
void UMovieSceneTakeSection::ReconstructChannelProxy()
```

AST с фрагментами · строки 106–153

```
108 Вызывает LLM_SCOPE_BYNAME(TEXT("Takes/MovieSceneTakeSection"))
110 Объявляет — FMovieSceneChannelProxyData Channels;
112 Ветка препроцессора — #if WITH_EDITOR
114   Объявляет — static FTakeSectionEditorData EditorData;
116   Объявляет — FString HoursName = GetDefault<UMovieSceneTakeSettings>()->HoursName;
117   Объявляет — FString MinutesName = GetDefault<UMovieSceneTakeSettings>()->MinutesName;
118   Объявляет — FString SecondsName = GetDefault<UMovieSceneTakeSettings>()->SecondsName;
119   Объявляет — FString FramesName = GetDefault<UMovieSceneTakeSettings>()->FramesName;
120   Объявляет — FString SubFramesName = GetDefault<UMovieSceneTakeSettings>()->SubFramesName;
121   Объявляет — FString RateName = GetDefault<UMovieSceneTakeSettings>()->RateName;
122   Объявляет — FString SlateName = GetDefault<UMovieSceneTakeSettings>()->SlateName;
124   Вызывает EditorData.MetaData[0].SetIdentifiers(FName(*HoursName), FText::FromString(HoursName))
125   Вызывает EditorData.MetaData[1].SetIdentifiers(FName(*MinutesName), FText::FromString(MinutesName))
126   Вызывает EditorData.MetaData[2].SetIdentifiers(FName(*SecondsName), FText::FromString(SecondsName))
127   Вызывает EditorData.MetaData[3].SetIdentifiers(FName(*FramesName), FText::FromString(FramesName))
128   Вызывает EditorData.MetaData[4].SetIdentifiers(FName(*SubFramesName), FText::FromString(SubFramesName))
129   Вызывает EditorData.MetaData[5].SetIdentifiers(FName(*RateName), FText::FromString(RateName))
130   Вызывает EditorData.MetaData[6].SetIdentifiers(FName(*SlateName), FText::FromString(SlateName))
132   Вызывает Channels.Add(HoursCurve, EditorData.MetaData[0], EditorData.ExternalValues[0])
133   Вызывает Channels.Add(MinutesCurve, EditorData.MetaData[1], EditorData.ExternalValues[1])
134   Вызывает Channels.Add(SecondsCurve, EditorData.MetaData[2], EditorData.ExternalValues[2])
135   Вызывает Channels.Add(FramesCurve, EditorData.MetaData[3], EditorData.ExternalValues[3])
136   Вызывает Channels.Add(SubFramesCurve, EditorData.MetaData[4], EditorData.ExternalFloatValues[0])
137   Вызывает Channels.Add(RateCurve, EditorData.MetaData[5], EditorData.ExternalFloatValues[1])
138   Вызывает Channels.Add(Slate, EditorData.MetaData[6], EditorData.ExternalStringValues[0])
140   Ветка препроцессора — #else
142     Вызывает Channels.Add(HoursCurve)
143     Вызывает Channels.Add(MinutesCurve)
144     Вызывает Channels.Add(SecondsCurve)
145     Вызывает Channels.Add(FramesCurve)
146     Вызывает Channels.Add(SubFramesCurve)
147     Вызывает Channels.Add(RateCurve)
148     Вызывает Channels.Add(Slate)
152 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-907478"></a>

## UMovieSceneTakeSettings::UMovieSceneTakeSettings

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSettings.cpp, строка 9 · function

```
UMovieSceneTakeSettings::UMovieSceneTakeSettings()
```

AST · строки 9–18

```
10 Инициализирует — : HoursName(TEXT("TCHour")) , MinutesName(TEXT("TCMinute")) , SecondsName(TEXT("TCSecond")) , FramesName(TEXT("TCFrame")) , SubFramesName(TEXT("TCSubframe")) , RateName(TEXT("TCRate")) , SlateName(TEXT("TCSlate"))
17 Пустое тело функции.
```

<a id="sym-907479"></a>

## UMovieSceneTakeSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeSettings.cpp, строка 21 · function

```
void UMovieSceneTakeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–29

```
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
24 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
27   Вызывает SaveConfig()
```

<a id="sym-907480"></a>

## UMovieSceneTakeTrack::UMovieSceneTakeTrack

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 11 · function

```
UMovieSceneTakeTrack::UMovieSceneTakeTrack(const FObjectInitializer & Init)
```

AST · строки 11–17

```
12 Инициализирует — : Super(Init)
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в TrackTint значение FColor(62, 72, 82, 150)
```

<a id="sym-907481"></a>

## UMovieSceneTakeTrack::AddSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 19 · function

```
void UMovieSceneTakeTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Sections.Add(&Section)
```

<a id="sym-907482"></a>

## UMovieSceneTakeTrack::SupportsType

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 24 · function

```
bool UMovieSceneTakeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 24–27

```
26 Возвращает SectionClass == UMovieSceneTakeSection::StaticClass()
```

<a id="sym-907483"></a>

## UMovieSceneTakeTrack::CreateNewSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 29 · function

```
UMovieSceneSection * UMovieSceneTakeTrack::CreateNewSection()
```

AST · строки 29–32

```
31 Возвращает NewObject<UMovieSceneTakeSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-907484"></a>

## UMovieSceneTakeTrack::GetAllSections

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 34 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneTakeTrack::GetAllSections() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Sections
```

<a id="sym-907485"></a>

## UMovieSceneTakeTrack::HasSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 39 · function

```
bool UMovieSceneTakeTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Sections.Contains(&Section)
```

<a id="sym-907486"></a>

## UMovieSceneTakeTrack::IsEmpty

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 44 · function

```
bool UMovieSceneTakeTrack::IsEmpty() const
```

AST · строки 44–47

```
46 Возвращает (Sections.Num() == 0)
```

<a id="sym-907487"></a>

## UMovieSceneTakeTrack::RemoveAllAnimationData

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 49 · function

```
void UMovieSceneTakeTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Sections.Empty()
```

<a id="sym-907488"></a>

## UMovieSceneTakeTrack::RemoveSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 54 · function

```
void UMovieSceneTakeTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Sections.Remove(&Section)
```

<a id="sym-907489"></a>

## UMovieSceneTakeTrack::RemoveSectionAt

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 59 · function

```
void UMovieSceneTakeTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-907490"></a>

## UMovieSceneTakeTrack::GetDefaultDisplayName

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/MovieSceneTakeTrack.cpp, строка 66 · function

```
FText UMovieSceneTakeTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Take". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LOCTEXT("TrackName", "Take")
```

<a id="sym-907491"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/TakeMovieSceneModule.cpp, строка 5 · function

```
IMPLEMENT_MODULE(FTakeMovieSceneModule,TakeMovieScene)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-907492"></a>

## FTakeMovieSceneModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Private/TakeMovieSceneModule.cpp, строка 11 · function

```
void FTakeMovieSceneModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-907493"></a>

## UFrameHitchSceneDecoration::Evaluate

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/Hitching/FrameHitchSceneDecoration.h, строка 41 · prototype

```
TOptional<UE::TakeMovieScene::FFrameHitchData> UFrameHitchSceneDecoration::Evaluate(const FFrameTime & InFrameTime) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907468)

Комментарий исходника

```
Evaluates the curve data at the specified time.
```

<a id="sym-907494"></a>

## FTakeMovieSceneHitchTimecodeCurves::Set

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/Hitching/TimecodeHitchChannels.h, строка 29 · prototype

```
void FTakeMovieSceneHitchTimecodeCurves::Set(TArray<FFrameNumber> Times,TArray<int32> Hours,TArray<int32> Minutes,TArray<int32> Seconds,TArray<int32> Frames)
```

[Разбор связанной реализации](symbols-0908.md#sym-907469)

Комментарий исходника

```
Sets the curve content from the given arrays - which must be equal size.
```

<a id="sym-907495"></a>

## FTakeMovieSceneHitchTimecodeCurves::Evaluate

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/Hitching/TimecodeHitchChannels.h, строка 32 · prototype

```
TOptional<FTimecode> FTakeMovieSceneHitchTimecodeCurves::Evaluate(const FFrameTime & InFrameTime) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907470)

Комментарий исходника

```
@return The timecode at the frame time.
```

<a id="sym-907496"></a>

## FTakeMovieSceneHitchTimecodeCurves::GetFrameTimes

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/Hitching/TimecodeHitchChannels.h, строка 35 · prototype

```
TConstArrayView<FFrameNumber> FTakeMovieSceneHitchTimecodeCurves::GetFrameTimes() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907471)

Комментарий исходника

```
@return Gets all the frame times at which we recorded.
```

<a id="sym-907497"></a>

## UMovieSceneTakeSection::PostEditImport

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeSection.h, строка 26 · prototype

```
void UMovieSceneTakeSection::PostEditImport()
```

[Разбор связанной реализации](symbols-0908.md#sym-907475)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-907498"></a>

## UMovieSceneTakeSection::Serialize

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeSection.h, строка 32 · prototype

```
void UMovieSceneTakeSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0908.md#sym-907474)

Комментарий исходника

```
Overloaded serializer to ensure that the channel proxy is updated correctly on load and duplicate
```

<a id="sym-907499"></a>

## UMovieSceneTakeSection::ReconstructChannelProxy

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeSection.h, строка 37 · prototype

```
void UMovieSceneTakeSection::ReconstructChannelProxy()
```

[Разбор связанной реализации](symbols-0908.md#sym-907477)

<a id="sym-907500"></a>

## UMovieSceneTakeSection::Evaluate

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeSection.h, строка 49 · prototype

```
TOptional<FSectionData> UMovieSceneTakeSection::Evaluate(FFrameTime InTime) const
```

Комментарий исходника

```
Evaluate the curve data at the specified time and form a timecode / rate and slate values. If any curves failed to evaluate then the optional will be unset.
```

<a id="sym-907501"></a>

## UMovieSceneTakeSettings::UMovieSceneTakeSettings

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeSettings.h, строка 17 · prototype

```
UMovieSceneTakeSettings::UMovieSceneTakeSettings()
```

[Разбор связанной реализации](symbols-0908.md#sym-907478)

<a id="sym-907502"></a>

## UMovieSceneTakeSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeSettings.h, строка 20 · prototype

```
void UMovieSceneTakeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0908.md#sym-907479)

<a id="sym-907503"></a>

## UMovieSceneTakeTrack::UMovieSceneTakeTrack

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 20 · prototype

```
UMovieSceneTakeTrack::UMovieSceneTakeTrack(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0908.md#sym-907480)

<a id="sym-907504"></a>

## UMovieSceneTakeTrack::AddSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 23 · prototype

```
void UMovieSceneTakeTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0908.md#sym-907481)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-907505"></a>

## UMovieSceneTakeTrack::SupportsType

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 24 · prototype

```
bool UMovieSceneTakeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907482)

<a id="sym-907506"></a>

## UMovieSceneTakeTrack::CreateNewSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 25 · prototype

```
UMovieSceneSection * UMovieSceneTakeTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0908.md#sym-907483)

<a id="sym-907507"></a>

## UMovieSceneTakeTrack::GetAllSections

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 26 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneTakeTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907484)

<a id="sym-907508"></a>

## UMovieSceneTakeTrack::HasSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 27 · prototype

```
bool UMovieSceneTakeTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907485)

<a id="sym-907509"></a>

## UMovieSceneTakeTrack::IsEmpty

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 28 · prototype

```
bool UMovieSceneTakeTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907486)

<a id="sym-907510"></a>

## UMovieSceneTakeTrack::RemoveAllAnimationData

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 29 · prototype

```
void UMovieSceneTakeTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0908.md#sym-907487)

<a id="sym-907511"></a>

## UMovieSceneTakeTrack::RemoveSection

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 30 · prototype

```
void UMovieSceneTakeTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0908.md#sym-907488)

<a id="sym-907512"></a>

## UMovieSceneTakeTrack::RemoveSectionAt

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 31 · prototype

```
void UMovieSceneTakeTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0908.md#sym-907489)

<a id="sym-907513"></a>

## UMovieSceneTakeTrack::GetDefaultDisplayName

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 34 · prototype

```
FText UMovieSceneTakeTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907490)

<a id="sym-907514"></a>

## UMovieSceneTakeTrack::CanRename

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/MovieSceneTakeTrack.h, строка 35 · function

```
bool UMovieSceneTakeTrack::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-907515"></a>

## FTakeMovieSceneModule::FTakeMovieSceneModule

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/TakeMovieSceneModule.h, строка 15 · function

```
FTakeMovieSceneModule::FTakeMovieSceneModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-907516"></a>

## FTakeMovieSceneModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/TakeMovieSceneModule.h, строка 17 · prototype

```
void FTakeMovieSceneModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-907517"></a>

## FTakeMovieSceneModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/TakeMovieSceneModule.h, строка 18 · prototype

```
void FTakeMovieSceneModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907492)

<a id="sym-907518"></a>

## FTakeMovieSceneModule::Get

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/TakeMovieSceneModule.h, строка 26 · function

```
FTakeMovieSceneModule & FTakeMovieSceneModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FTakeMovieSceneModule >("TakeMovieScene")
```

<a id="sym-907519"></a>

## FTakeMovieSceneModule::IsAvailable

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/Public/TakeMovieSceneModule.h, строка 36 · function

```
bool FTakeMovieSceneModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "TakeMovieScene" )
```

<a id="sym-907520"></a>

## UE::TakeRecorder::TGuardCVar::__anon69efe4de0102

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Misc/GuardCVar.h, строка 19 · function

```
UE::TakeRecorder::TGuardCVar::__anon69efe4de0102
```

Лямбда AST · строки 19–30

```
18 Захват лямбды — [this, &NewValue]
20 Если (ensure(ConsoleVariable))
22   Объявляет — TCVarType OldValue;
23   Вызывает ConsoleVariable->GetValue(OldValue)
24   Если (OldValue != NewValue)
26     Возвращает TOptional<TCVarType>(OldValue)
29 Возвращает TOptional<TCVarType>()
```

<a id="sym-907521"></a>

## UE::TakeRecorder::TGuardCVar::TGuardCVar

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Misc/GuardCVar.h, строка 16 · function

```
UE::TakeRecorder::TGuardCVar::TGuardCVar(const TCHAR * Name,const TCVarType & NewValue)
```

AST · строки 16–36

```
17 Инициализирует — : ConsoleVariable(IConsoleManager::Get().FindConsoleVariable(Name)) , ValueToRestore([this, &NewValue] { if (ensure(ConsoleVariable)) { TCVarType OldValue; ConsoleVariable->GetValue(OldValue); if (OldValue != NewValue) { return TOptional<TCVarType>(OldValue); } } return TOptional<TCVarType>(); }())
32 Если (ConsoleVariable && ValueToRestore)
34   Вызывает ConsoleVariable->Set(NewValue)
```

<a id="sym-907522"></a>

## UE::TakeRecorder::TGuardCVar::~TGuardCVar

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Misc/GuardCVar.h, строка 38 · function

```
UE::TakeRecorder::TGuardCVar::~TGuardCVar()
```

AST · строки 38–44

```
40 Если (ConsoleVariable && ValueToRestore)
42   Вызывает ConsoleVariable->Set(*ValueToRestore)
```

<a id="sym-907523"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 75 · prototype

```
DEFINE_LOG_CATEGORY(ManifestSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-907524"></a>

## STakeRecorderNotification::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 80 · function

```
STakeRecorderNotification::SLATE_BEGIN_ARGS(STakeRecorderNotification)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-907525"></a>

## STakeRecorderNotification::SLATE_END_ARGS

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 81 · function

```
STakeRecorderNotification::SLATE_END_ARGS()
```

Выполняет присваивание WeakOwningNotification из InOwningNotification. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 81–86

```
85 Записывает в WeakOwningNotification значение InOwningNotification
```

<a id="sym-907526"></a>

## STakeRecorderNotification::Construct

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 88 · function

```
void STakeRecorderNotification::Construct(const FArguments & InArgs,UTakeRecorder * InTakeRecorder,ULevelSequence * InFinishedAsset=nullptr)
```

AST с фрагментами · строки 88–169

```
90 Записывает в WeakRecorder значение InTakeRecorder
91 Записывает в WeakFinishedAsset значение InFinishedAsset
92 Записывает в TakeRecorderState значение InTakeRecorder->GetState()
94 Ветка препроцессора — #if WITH_EDITOR
95   Объявляет — UTakeMetaData* TakeMetaData = InTakeRecorder->GetSequence()->FindMetaData<UTakeMetaData>();
96   Вызывает check(TakeMetaData)
99 Операция — ChildSlot [ SNew(SBox) #if WITH_EDITOR .Padding(FMargin(15.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0,0,0,5.0f)) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontBold"))) .Text(FText::Format(LOCTEXT("RecordingTitleFormat", "Take {0} of slate {1}"), FText::AsNumber(TakeMetaData->GetTakeNumber()), FText::FromString(TakeMetaData->GetSlate()))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(15.f,0,0,0)) [ SAssignNew(Throbber, SThrobber) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0,0,0,5.0f)) .HAlign(HAlign_Right) [ SAssignNew(TextBlock, STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .Text(GetDetailText()) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(Hyperlink, SHyperlink) .Text(LOCTEXT("BrowseToAsset", "Browse To...")) .OnNavigate(this, &STakeRecorderNotification::BrowseToAssetFolder) .Visibility(this, &STakeRecorderNotification::CanBrowseToAssetFolder) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f,0,0,0)) .VAlign(VAlign_Center) [ SAssignNew(Button, SButton) .Text(LOCTEXT("StopButton", "Stop")) .OnClicked(this, &STakeRecorderNotification::ButtonClicked) ] ] ] #endif // WITH_EDITOR ]
```

<a id="sym-907527"></a>

## STakeRecorderNotification::Tick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 173 · function

```
void STakeRecorderNotification::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 173–231

```
175 Объявляет — bool bCloseNotification = false;
176 Объявляет — bool bCloseImmediately = false;
177 Если (WeakFinishedAsset.IsValid())
179   Вызывает TextBlock->SetText(GetDetailText())
181   Вызывает Throbber->SetVisibility(EVisibility::Collapsed)
182   Вызывает Button->SetVisibility(EVisibility::Collapsed)
184   Завершает вызов без значения
186 Иначе
186   Если (WeakRecorder.IsStale())
189     Записывает в bCloseImmediately значение true
191   Иначе
191     Если (UTakeRecorder* Recorder = WeakRecorder.Get())
193       Объявляет — ETakeRecorderState NewTakeRecorderState = Recorder->GetState();
195       Если (NewTakeRecorderState == ETakeRecorderState::CountingDown || NewTakeRecorderState == ETakeRecorderState::Started)
198         Вызывает TextBlock->SetText(GetDetailText())
201       Если (NewTakeRecorderState != TakeRecorderState)
203         Вызывает TextBlock->SetText(GetDetailText())
205         Если (NewTakeRecorderState == ETakeRecorderState::Stopped || NewTakeRecorderState == ETakeRecorderState::Cancelled)
207           Вызывает Throbber->SetVisibility(EVisibility::Collapsed)
208           Вызывает Button->SetVisibility(EVisibility::Collapsed)
210           Записывает в bCloseNotification значение true
214       Записывает в TakeRecorderState значение NewTakeRecorderState
217 Объявляет — TSharedPtr<SNotificationItem> Owner = WeakOwningNotification.Pin();
218 Если ((bCloseNotification || bCloseImmediately) && Owner.IsValid())
220   Если (bCloseImmediately)
222     Вызывает Owner->SetFadeOutDuration(0.f)
223     Вызывает Owner->SetExpireDuration(0.f)
226   Вызывает Owner->ExpireAndFadeout()
229   Записывает в Owner значение nullptr
```

<a id="sym-907528"></a>

## STakeRecorderNotification::GetDetailText

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 233 · function

```
FText STakeRecorderNotification::GetDetailText() const
```

AST · строки 233–276

```
235 Если (WeakFinishedAsset.IsValid())
237   Возвращает LOCTEXT("CompleteText", "Recording Complete")
240 Объявляет — UTakeRecorder* Recorder = WeakRecorder.Get();
241 Если (Recorder)
243   Если (Recorder->GetState() == ETakeRecorderState::CountingDown)
245     Возвращает FText::Format(LOCTEXT("CountdownText", "Recording in {0}s..."), FText::AsNumber(FMath::CeilToInt(Recorder->GetCountdownSeconds())))
247   Иначе
247     Если (Recorder->GetState() == ETakeRecorderState::Stopped)
249       Возвращает LOCTEXT("CompleteText", "Recording Complete")
251     Иначе
251       Если (Recorder->GetState() == ETakeRecorderState::Cancelled)
253         Возвращает LOCTEXT("CancelledText", "Recording Cancelled")
256   Объявляет — ULevelSequence* LevelSequence = Recorder->GetSequence();
258   Ветка препроцессора — #if WITH_EDITOR
259     Объявляет — UTakeMetaData* TakeMetaData = LevelSequence ? LevelSequence->FindMetaData<UTakeMetaData>() : nullptr;
261     Если (TakeMetaData)
263       Объявляет — FFrameRate FrameRate = TakeMetaData->GetFrameRate();
264       Объявляет — FTimespan RecordingDuration = FDateTime::UtcNow() - TakeMetaData->GetTimestamp();
266       Объявляет — FFrameNumber TotalFrames = FFrameNumber(static_cast<int32>(FrameRate.AsDecimal() * RecordingDuration.GetTotalSeconds()));
268       Объявляет — FTimecode Timecode = FTimecode::FromFrameNumber(TotalFrames, FrameRate);
270       Возвращает FText::Format(LOCTEXT("RecordingTimecodeText", "Recording...{0}"), FText::FromString(Timecode.ToString()))
275 Возвращает LOCTEXT("RecordingText", "Recording...")
```

<a id="sym-907529"></a>

## STakeRecorderNotification::AsWidget

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 278 · function

```
TSharedRef<SWidget> STakeRecorderNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает AsShared()
```

<a id="sym-907530"></a>

## STakeRecorderNotification::OnSetCompletionState

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 284 · function

```
void STakeRecorderNotification::OnSetCompletionState(SNotificationItem::ECompletionState InState)
```

AST · строки 284–286

```
285 Пустое тело функции.
```

<a id="sym-907531"></a>

## STakeRecorderNotification::ButtonClicked

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 290 · function

```
FReply STakeRecorderNotification::ButtonClicked()
```

AST · строки 290–298

```
292 Объявляет — UTakeRecorder* Recorder = WeakRecorder.Get();
293 Если (Recorder)
295   Вызывает Recorder->Stop()
297 Возвращает FReply::Handled()
```

<a id="sym-907532"></a>

## STakeRecorderNotification::BrowseToAssetFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 300 · function

```
void STakeRecorderNotification::BrowseToAssetFolder() const
```

AST · строки 300–317

```
302 Объявляет — ULevelSequence* Asset = WeakFinishedAsset.Get();
304 Если (!Asset)
306   Объявляет — UTakeRecorder* Recorder = WeakRecorder.Get();
307   Записывает в Asset значение Recorder ? Recorder->GetSequence() : nullptr
310 Ветка препроцессора — #if WITH_EDITOR
311   Если (Asset)
313     Объявляет — TArray<FAssetData> Assets{ Asset };
314     Вызывает GEditor->SyncBrowserToObjects(Assets)
```

<a id="sym-907533"></a>

## STakeRecorderNotification::CanBrowseToAssetFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 319 · function

```
EVisibility STakeRecorderNotification::CanBrowseToAssetFolder() const
```

AST · строки 319–330

```
321 Если (WeakRecorder.IsValid())
323   Если (WeakRecorder.Get()->GetState() == ETakeRecorderState::Cancelled)
325     Возвращает EVisibility::Hidden
329 Возвращает EVisibility::Visible
```

<a id="sym-907534"></a>

## FTickableTakeRecorder::GetStatId

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 351 · function

```
TStatId FTickableTakeRecorder::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTickableTakeRecorder, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTickableTakeRecorder, STATGROUP_Tickables)
```

<a id="sym-907535"></a>

## FTickableTakeRecorder::GetTickableTickType

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 357 · function

```
ETickableTickType FTickableTakeRecorder::GetTickableTickType() const
```

AST · строки 357–357

```
357 Возвращает ETickableTickType::Always
```

<a id="sym-907536"></a>

## FTickableTakeRecorder::IsTickableInEditor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 359 · function

```
bool FTickableTakeRecorder::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 359–362

```
361 Возвращает true
```

<a id="sym-907537"></a>

## FTickableTakeRecorder::GetTickableGameObjectWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 364 · function

```
UWorld * FTickableTakeRecorder::GetTickableGameObjectWorld() const
```

AST · строки 364–368

```
366 Объявляет — UTakeRecorder* Recorder = WeakRecorder.Get();
367 Возвращает Recorder ? Recorder->GetWorld() : nullptr
```

<a id="sym-907538"></a>

## FTickableTakeRecorder::Tick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 370 · function

```
void FTickableTakeRecorder::Tick(float DeltaTime)
```

AST · строки 370–376

```
372 Если (UTakeRecorder* Recorder = WeakRecorder.Get())
374   Вызывает Recorder->Tick(DeltaTime)
```

<a id="sym-907539"></a>

## GetCurrentRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 382 · function

```
TStrongObjectPtr<UTakeRecorder> & GetCurrentRecorder()
```

Границы Ctags · строки 382–386

```
384 Объявляет — static TStrongObjectPtr<UTakeRecorder> CurrentRecorder;
385 Возвращает CurrentRecorder
```

<a id="sym-907540"></a>

## FTakeRecorderParameterOverride::RegisterHandler

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 389 · function

```
void FTakeRecorderParameterOverride::RegisterHandler(FName OverrideName,FTakeRecorderParameterDelegate Delegate)
```

AST · строки 389–392

```
391 Вызывает Delegates.FindOrAdd(MoveTemp(OverrideName), MoveTemp(Delegate))
```

<a id="sym-907541"></a>

## FTakeRecorderParameterOverride::UnregisterHandler

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 394 · function

```
void FTakeRecorderParameterOverride::UnregisterHandler(FName OverrideName)
```

AST · строки 394–397

```
396 Вызывает Delegates.Remove(MoveTemp(OverrideName))
```

<a id="sym-907542"></a>

## UTakeRecorder::GetActiveRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 400 · function

```
UTakeRecorder * UTakeRecorder::GetActiveRecorder()
```

AST · строки 400–403

```
402 Возвращает GetCurrentRecorder().Get()
```

<a id="sym-907543"></a>

## UTakeRecorder::OnRecordingInitialized

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 405 · function

```
FOnTakeRecordingInitialized & UTakeRecorder::OnRecordingInitialized()
```

Границы Ctags · строки 405–408

```
407 Возвращает OnRecordingInitializedEvent
```

<a id="sym-907544"></a>

## UTakeRecorder::TakeInitializeParameterOverride

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 410 · function

```
FTakeRecorderParameterOverride & UTakeRecorder::TakeInitializeParameterOverride()
```

Границы Ctags · строки 410–414

```
412 Объявляет — static FTakeRecorderParameterOverride Overrides;
413 Возвращает Overrides
```

<a id="sym-907545"></a>

## UTakeRecorder::SetCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 416 · function

```
void UTakeRecorder::SetCountdown(float InSeconds)
```

Выполняет присваивание CountdownSeconds из InSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–419

```
418 Записывает в CountdownSeconds значение InSeconds
```

<a id="sym-907546"></a>

## UTakeRecorder::SetActiveRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 421 · function

```
bool UTakeRecorder::SetActiveRecorder(UTakeRecorder * NewActiveRecorder)
```

AST · строки 421–432

```
423 Если (GetCurrentRecorder().IsValid())
425   Возвращает false
428 Вызывает GetCurrentRecorder().Reset(NewActiveRecorder)
429 Записывает в TickableTakeRecorder.WeakRecorder значение GetCurrentRecorder().Get()
430 Вызывает OnRecordingInitializedEvent.Broadcast(NewActiveRecorder)
431 Возвращает true
```

<a id="sym-907547"></a>

## UTakeRecorder::UTakeRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 436 · function

```
UTakeRecorder::UTakeRecorder(const FObjectInitializer & ObjInit)
```

AST · строки 436–442

```
437 Инициализирует — : Super(ObjInit)
439 Записывает в CountdownSeconds значение 0.f
440 Записывает в SequenceAsset значение nullptr
441 Записывает в OverlayWidget значение nullptr
```

<a id="sym-907548"></a>

## UTakeRecorder::SetDisableSaveTick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 444 · function

```
void UTakeRecorder::SetDisableSaveTick(bool InValue)
```

Выполняет присваивание Parameters.bDisableRecordingAndSave из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–447

```
446 Записывает в Parameters.bDisableRecordingAndSave значение InValue
```

<a id="sym-907549"></a>

## TakeInitHelper::AccumulateParamsOverride

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 451 · function

```
FTakeRecorderParameters TakeInitHelper::AccumulateParamsOverride(const FTakeRecorderParameters & InParam)
```

AST · строки 451–459

```
453 Объявляет — TMap<FName, FTakeRecorderParameterDelegate>& TheDelegates = UTakeRecorder::TakeInitializeParameterOverride().Delegates;
454 Объявляет — auto Op = [](FTakeRecorderParameters InParameters, const TPair<FName,FTakeRecorderParameterDelegate>& Pair) { return Pair.Value.Execute(MoveTemp(InParameters)); };
458 Возвращает Algo::Accumulate(TheDelegates, InParam, MoveTemp(Op))
```

<a id="sym-907550"></a>

## TakeInitHelper::AccumulateParamsOverride::__anon4249539f0102

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 455 · function

```
TakeInitHelper::AccumulateParamsOverride::__anon4249539f0102(FTakeRecorderParameters InParameters, const TPair<FName,FTakeRecorderParameterDelegate>& Pair)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — []
456 Возвращает Pair.Value.Execute(MoveTemp(InParameters))
```

<a id="sym-907551"></a>

## UTakeRecorder::Initialize

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 462 · function

```
bool UTakeRecorder::Initialize(ULevelSequence * LevelSequenceBase,UTakeRecorderSources * Sources,UTakeMetaData * MetaData,const FTakeRecorderParameters & InParameters,FText * OutError)
```

AST · строки 462–618

```
464 Вызывает SCOPED_TAKERECORDER_TRACE(UTakeRecorder_Initialize)
465 Объявляет — FGCObjectScopeGuard GCGuard(this);
467 Если (GetActiveRecorder())
469   Если (OutError)
471     Записывает в *OutError значение LOCTEXT("RecordingInProgressError", "A recording is currently in progress.")
473   Возвращает false
476 Если (MetaData == nullptr)
478   Если (OutError)
480     Записывает в *OutError значение LOCTEXT("NoMetaDataError", "No Meta Data specified.")
482   Возвращает false
485 Если (MetaData->GetSlate().IsEmpty())
487   Если (OutError)
489     Записывает в *OutError значение LOCTEXT("NoSlateSpecifiedError", "No slate specified.")
491   Возвращает false
494 Вызывает UTakeMetaData::SetMostRecentMetaData(MetaData)
496 Вызывает OnRecordingPreInitializeEvent.Broadcast(this)
498 Вызывает UTakeRecorderBlueprintLibrary::OnTakeRecorderPreInitialize()
499 Если (UTakeRecorderSubsystem* TakeRecorderSubsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>())
503   Вызывает TakeRecorderSubsystem->GetOnRecordingPreInitializedEvent().Broadcast(this)
504   Вызывает TakeRecorderSubsystem->TakeRecorderPreInitialize.Broadcast()
507 Объявляет — FTakeRecorderParameters FinalParameters = TakeInitHelper::AccumulateParamsOverride(InParameters);
508 Если (FinalParameters.TakeRecorderMode == ETakeRecorderMode::RecordNewSequence)
510   Если (!CreateDestinationAsset(*FinalParameters.Project.GetTakeAssetPath(), LevelSequenceBase, Sources, MetaData, OutError, FinalParameters.bOpenSequencer))
512     Возвращает false
515 Иначе
517   Если (!SetupDestinationAsset(FinalParameters, LevelSequenceBase, Sources, MetaData, OutError, FinalParameters.bOpenSequencer))
519     Возвращает false
527 Вызывает AddToRoot()
529 Записывает в Parameters значение FinalParameters
530 Записывает в State значение ETakeRecorderState::CountingDown
533 Если (Parameters.TakeRecorderMode == ETakeRecorderMode::RecordIntoSequence)
535   Записывает в Parameters.Project.bStartAtCurrentTimecode значение false
536   Ветка препроцессора — #if WITH_EDITOR
537     Записывает в Parameters.User.bStopAtPlaybackEnd значение true
539   Записывает в Parameters.User.bAutoLock значение false
542 Если (Parameters.Project.RecordingClockSource == EUpdateClockSource::Timecode)
544   Записывает в Parameters.Project.bStartAtCurrentTimecode значение true
545   Вызывает UE_LOGF(LogTakesCore, Warning, "Overriding Start at Current Timecode to True since the clock source is synced to Timecode.")
549 Вызывает InitializeFromParameters()
552 Вызывает DiscoverSourceWorld()
556 Если (ShouldShowNotifications())
558   Объявляет — TSharedRef<STakeRecorderNotification> Content = SNew(STakeRecorderNotification, this);
560   Объявляет — FNotificationInfo Info(Content);
561   Записывает в Info.bFireAndForget значение false
562   Записывает в Info.ExpireDuration значение 5.f
564   Объявляет — TSharedPtr<SNotificationItem> PendingNotification = FSlateNotificationManager::Get().AddNotification(Info);
565   Вызывает Content->SetOwner(PendingNotification)
568 Вызывает ensure(SetActiveRecorder(this))
574 Вызывает GConfig->DisableFileOperations()
575 Вызывает OnStopCleanup.Add([] { GConfig->EnableFileOperations(); GConfig->Flush(false); })
580 Ветка препроцессора — #if WITH_EDITOR
581   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
582   Если (Sequencer.IsValid())
585     Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
586     Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(Parameters.StartFrame, MovieScene->GetPlaybackRange().GetUpperBoundValue()))
589     Вызывает Sequencer->SetLocalTime(MovieScene->GetPlaybackRange().GetLowerBoundValue())
591     Если (Parameters.TakeRecorderMode == ETakeRecorderMode::RecordNewSequence)
593       Объявляет — USequencerSettings* SequencerSettings = USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("TakeRecorderSequenceEditor"));
595       Записывает в CachedAllowEditsMode значение SequencerSettings->GetAllowEditsMode()
596       Записывает в CachedAutoChangeMode значение SequencerSettings->GetAutoChangeMode()
599       Вызывает SequencerSettings->SetAllowEditsMode(EAllowEditsMode::AllEdits)
600       Вызывает SequencerSettings->SetAutoChangeMode(EAutoChangeMode::None)
602       Вызывает Sequencer->SetSequencerSettings(SequencerSettings)
606     Объявляет — FAnimatedRange Range = Sequencer->GetViewRange();
607     Объявляет — FTimecode CurrentTime = FApp::GetTimecode();
608     Объявляет — FFrameRate FrameRate = MovieScene->GetDisplayRate();
609     Объявляет — FFrameNumber ViewRangeStart = CurrentTime.ToFrameNumber(FrameRate);
610     Объявляет — double ViewRangeStartSeconds = Parameters.Project.bStartAtCurrentTimecode ? FrameRate.AsSeconds(ViewRangeStart) : MovieScene->GetPlaybackRange().GetLowerBoundValue() / MovieScene->GetTickResolution();
611     Объявляет — FAnimatedRange NewRange(ViewRangeStartSeconds - 0.5f, ViewRangeStartSeconds + (Range.GetUpperBoundValue() - Range.GetLowerBoundValue()) + 0.5f);
612     Вызывает Sequencer->SetViewRange(NewRange, EViewRangeInterpolation::Immediate)
613     Вызывает Sequencer->SetClampRange(Sequencer->GetViewRange())
617 Возвращает true
```

<a id="sym-907552"></a>

## UTakeRecorder::Initialize::__anon4249539f0202

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 575 · function

```
UTakeRecorder::Initialize::__anon4249539f0202
```

Лямбда AST · строки 575–578

```
575 Захват лямбды — []
576 Вызывает GConfig->EnableFileOperations()
577 Вызывает GConfig->Flush(false)
```

<a id="sym-907553"></a>

## UTakeRecorder::DiscoverSourceWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 620 · function

```
void UTakeRecorder::DiscoverSourceWorld()
```

AST · строки 620–654

```
622 Записывает в WeakWorld значение TakesUtils::DiscoverSourceWorld()
624 Объявляет — bool bPlayInGame = WeakWorld->WorldType == EWorldType::PIE || WeakWorld->WorldType == EWorldType::Game;
626 Если ( bPlayInGame )
631   Если (CountdownSeconds > 0)
633     Объявляет — UClass* Class = StaticLoadClass(UTakeRecorderOverlayWidget::StaticClass(), nullptr, TEXT("/Takes/UMG/DefaultRecordingOverlay.DefaultRecordingOverlay_C"));
634     Если (Class)
636       Записывает в OverlayWidget значение CreateWidget<UTakeRecorderOverlayWidget>(WeakWorld.Get(), Class)
637       Вызывает OverlayWidget->SetFlags(RF_Transient)
638       Вызывает OverlayWidget->SetRecorder(this)
639       Вызывает OverlayWidget->AddToViewport()
642   Ветка препроцессора — #if WITH_EDITOR
643     Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UTakeRecorder::HandlePIE)
647 Ветка препроцессора — #if WITH_EDITOR
649   Если ( !bPlayInGame )
651     Вызывает FEditorDelegates::BeginPIE.AddUObject(this, &UTakeRecorder::HandlePIE)
```

<a id="sym-907554"></a>

## UTakeRecorder::CreateDestinationAsset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 656 · function

```
bool UTakeRecorder::CreateDestinationAsset(const TCHAR * AssetPathFormat,ULevelSequence * LevelSequenceBase,UTakeRecorderSources * Sources,UTakeMetaData * MetaData,FText * OutError,bool bOpenSequencer)
```

AST · строки 656–713

```
658 Вызывает check(LevelSequenceBase && Sources && MetaData)
660 Объявляет — FString PackageName;
662 Если (!MetaData->TryGenerateRootAssetPath(AssetPathFormat, PackageName))
664   Возвращает false
668 Если (!TakesUtils::CreateNewAssetPackage<ULevelSequence>(PackageName, SequenceAsset, OutError, LevelSequenceBase))
670   Возвращает false
673 Ветка препроцессора — #if WITH_EDITOR
675   Вызывает SequenceAsset->CopyMetaData(Sources)
678 Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
680 Ветка препроцессора — #if WITH_EDITOR
681   Объявляет — UTakeMetaData* AssetMetaData = SequenceAsset->CopyMetaData(MetaData);
682   Ветка препроцессора — #else // WITH_EDITOR
683     Объявляет — UTakeMetaData* AssetMetaData = DuplicateObject(MetaData, SequenceAsset);
687 Вызывает AssetMetaData->Unlock()
688 Вызывает AssetMetaData->ClearFlags(RF_Transient)
690 Объявляет — FDateTime UtcNow = FDateTime::UtcNow();
691 Вызывает AssetMetaData->SetTimestamp(UtcNow)
694 Если (AssetMetaData->GetDuration() > 0)
696   Объявляет — TRange<FFrameNumber> PlaybackRange = TRange<FFrameNumber>::Inclusive(0, ConvertFrameTime(AssetMetaData->GetDuration(), AssetMetaData->GetFrameRate(), MovieScene->GetTickResolution()).CeilToFrame());
697   Вызывает MovieScene->SetPlaybackRange(PlaybackRange)
699 Вызывает MovieScene->SetDisplayRate(AssetMetaData->GetFrameRate())
701 Вызывает SequenceAsset->MarkPackageDirty()
702 Вызывает FAssetRegistryModule::AssetCreated(SequenceAsset)
704 Объявляет — bool bSuccess = true;
705 Ветка препроцессора — #if WITH_EDITOR
706   Если (bOpenSequencer && GIsEditor)
708     Записывает в WeakSequencer значение TakesUtils::OpenSequencer(SequenceAsset, OutError)
709     Записывает в bSuccess значение WeakSequencer.IsValid()
712 Возвращает bSuccess
```

<a id="sym-907555"></a>

## UTakeRecorder::SetupDestinationAsset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 715 · function

```
bool UTakeRecorder::SetupDestinationAsset(const FTakeRecorderParameters & InParameters,ULevelSequence * LevelSequenceBase,UTakeRecorderSources * Sources,UTakeMetaData * MetaData,FText * OutError,bool bOpenSequencer)
```

AST · строки 715–769

```
717 Вызывает check(LevelSequenceBase && Sources && MetaData)
719 Записывает в SequenceAsset значение LevelSequenceBase
721 Ветка препроцессора — #if WITH_EDITOR
722   Если (bOpenSequencer)
724     Записывает в WeakSequencer значение TakesUtils::OpenSequencer(LevelSequenceBase, OutError)
725     Если (!WeakSequencer.IsValid())
727       Возвращает false
732   Если (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin())
734     Записывает в SequenceAsset значение Cast<ULevelSequence>(PinnedSequencer->GetFocusedMovieSceneSequence())
738 Вызывает check(SequenceAsset)
740 Ветка препроцессора — #if WITH_EDITOR
742   Вызывает SequenceAsset->CopyMetaData(Sources)
745 Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
747 Ветка препроцессора — #if WITH_EDITOR
748   Объявляет — UTakeMetaData* AssetMetaData = SequenceAsset->CopyMetaData(MetaData);
749   Ветка препроцессора — #else // WITH_EDITOR
750     Объявляет — UTakeMetaData* AssetMetaData = DuplicateObject(MetaData, SequenceAsset);
754 Вызывает AssetMetaData->Unlock()
755 Вызывает AssetMetaData->ClearFlags(RF_Transient)
757 Объявляет — FDateTime UtcNow = FDateTime::UtcNow();
758 Вызывает AssetMetaData->SetTimestamp(UtcNow)
761 Если (InParameters.TakeRecorderMode == ETakeRecorderMode::RecordIntoSequence)
763   Вызывает AssetMetaData->SetFrameRate(MovieScene->GetDisplayRate())
766 Вызывает SequenceAsset->MarkPackageDirty()
768 Возвращает true
```

<a id="sym-907556"></a>

## UTakeRecorder::InitializeFromParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 771 · function

```
void UTakeRecorder::InitializeFromParameters()
```

AST · строки 771–802

```
774 Записывает в CountdownSeconds значение Parameters.User.CountdownSeconds
777 Записывает в StopRecordingFrame значение Parameters.User.bStopAtPlaybackEnd ? SequenceAsset->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue() : TOptional<FFrameNumber>()
779 Ветка препроцессора — #if WITH_EDITOR
781   Если (Parameters.User.bMaximizeViewport)
783     Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstActiveViewport();
786     Если (ActiveLevelViewport.IsValid() && !ActiveLevelViewport->IsImmersive())
788       Вызывает ActiveLevelViewport->MakeImmersive(true/*bWantImmersive*/, false/*bAllowAnimation*/)
791       Объявляет — auto RestoreImmersiveMode = [WeakViewport = TWeakPtr<IAssetViewport>(ActiveLevelViewport)] { if (TSharedPtr<IAssetViewport> CleaupViewport = WeakViewport.Pin()) { CleaupViewport->MakeImmersive(false/*bWantImmersive*/, false/*bAllowAnimation*/); } };
798       Вызывает OnStopCleanup.Add(RestoreImmersiveMode)
```

<a id="sym-907557"></a>

## UTakeRecorder::InitializeFromParameters::__anon4249539f0302

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 792 · function

```
UTakeRecorder::InitializeFromParameters::__anon4249539f0302
```

Лямбда AST · строки 792–797

```
791 Захват лямбды — [WeakViewport = TWeakPtr<IAssetViewport>(ActiveLevelViewport)]
793 Если (TSharedPtr<IAssetViewport> CleaupViewport = WeakViewport.Pin())
795   Вызывает CleaupViewport->MakeImmersive(false/*bWantImmersive*/, false/*bAllowAnimation*/)
```

<a id="sym-907558"></a>

## UTakeRecorder::ShouldShowNotifications

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 804 · function

```
bool UTakeRecorder::ShouldShowNotifications()
```

AST · строки 804–817

```
806 Ветка препроцессора — #if WITH_EDITOR
808   Объявляет — static const bool bCmdLineTakeRecorderIsHeadless = FParse::Param(FCommandLine::Get(), TEXT("TAKERECORDERISHEADLESS"));
810   Возвращает Parameters.Project.bShowNotifications && !bCmdLineTakeRecorderIsHeadless && !FApp::IsUnattended() && !GIsRunningUnattendedScript
814   Ветка препроцессора — #else // WITH_EDITOR
815     Возвращает false
```

<a id="sym-907559"></a>

## UTakeRecorder::GetWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 819 · function

```
UWorld * UTakeRecorder::GetWorld() const
```

Возвращает результат WeakWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает WeakWorld.Get()
```

<a id="sym-907560"></a>

## UTakeRecorder::Tick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 824 · function

```
void UTakeRecorder::Tick(float DeltaTime)
```

AST · строки 824–860

```
827 Если (!GetWorld())
829   Вызывает Cancel()
830   Завершает вызов без значения
833 Если (State == ETakeRecorderState::CountingDown)
835   Записывает в NumberOfTicksAfterPre значение 0
836   Записывает в CountdownSeconds значение FMath::Max(0.f, CountdownSeconds - DeltaTime)
837   Если (CountdownSeconds > 0.f)
839     Завершает вызов без значения
841   Вызывает PreRecord()
843 Иначе
843   Если (State == ETakeRecorderState::PreRecord)
845     Если (++NumberOfTicksAfterPre == 2)
847       Записывает в State значение ETakeRecorderState::TickingAfterPre
850   Иначе
850     Если (State == ETakeRecorderState::TickingAfterPre)
852       Записывает в NumberOfTicksAfterPre значение 0
853       Вызывает Start()
854       Вызывает InternalTick(0.0f)
856     Иначе
856       Если (State == ETakeRecorderState::Started)
858         Вызывает InternalTick(DeltaTime)
```

<a id="sym-907561"></a>

## UTakeRecorder::GetRecordTime

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 862 · function

```
FQualifiedFrameTime UTakeRecorder::GetRecordTime() const
```

AST с фрагментами · строки 862–887

```
864 Объявляет — float TimeDilation = 1.f;
866 Ветка препроцессора — #if WITH_EDITOR
867   Если (!WeakSequencer.IsValid())
867     Операция — 
870 Объявляет — const UWorld* RecordingWorld = GetWorld();
871 Вызывает check(RecordingWorld)
872 Если (const AWorldSettings* WorldSettings = RecordingWorld->GetWorldSettings())
876   Записывает в TimeDilation значение WorldSettings->CinematicTimeDilation
880 Ветка препроцессора — #if WITH_EDITOR
881   Возвращает TakesUtils::GetRecordTime(WeakSequencer.Pin(), SequenceAsset, TimecodeAtStart, Parameters.Project.bStartAtCurrentTimecode, TimeDilation)
883   Ветка препроцессора — #else // WITH_EDITOR
884     Возвращает TakesUtils::GetRecordTime(SequenceAsset, TimecodeAtStart, Parameters.Project.bStartAtCurrentTimecode, TimeDilation)
```

<a id="sym-907562"></a>

## UE::TakeRecorder::operator <

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 891 · function

```
bool UE::TakeRecorder::operator <(const FTimecode & InLeft,const FTimecode & InRight)
```

AST · строки 891–900

```
893 Возвращает InLeft.Hours < InRight.Hours || (InLeft.Hours <= InRight.Hours && InLeft.Minutes < InRight.Minutes) || (InLeft.Hours <= InRight.Hours && InLeft.Minutes <= InRight.Minutes && InLeft.Seconds < InRight.Seconds) || (InLeft.Hours <= InRight.Hours && InLeft.Minutes <= InRight.Minutes && InLeft.Seconds <= InRight.Seconds && InLeft.Frames < InRight.Frames) || (InLeft.Hours <= InRight.Hours && InLeft.Minutes <= InRight.Minutes && InLeft.Seconds <= InRight.Seconds && InLeft.Frames <= InRight.Frames && InLeft.Subframe < InRight.Subframe)
```

<a id="sym-907563"></a>

## UE::TakeRecorder::ShowRolloverNotification

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 902 · function

```
void UE::TakeRecorder::ShowRolloverNotification()
```

AST · строки 902–913

```
904 Если (FSlateApplication::IsInitialized())
906   Объявляет — FNotificationInfo Info(LOCTEXT("RolloverMessage.Title", "Timecode rolled over."));
907   Записывает в Info.SubText значение LOCTEXT("RolloverMessage.Subtext", "Recording was stopped because timecode rolled over.")
908   Записывает в Info.bFireAndForget значение true
909   Записывает в Info.ExpireDuration значение 4.f
911   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-907564"></a>

## UTakeRecorder::InternalTick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 916 · function

```
void UTakeRecorder::InternalTick(float DeltaTime)
```

AST · строки 916–971

```
918 Вызывает SCOPED_TAKERECORDER_TRACE(UTakeRecorder_InternalTick)
919 Объявляет — using namespace UE::MovieScene;
921 Объявляет — using namespace UE::TakeRecorder;
924 Если (Parameters.User.bStopOnRollover && FApp::GetTimecode() < TimecodeAtStart)
926   Вызывает ShowRolloverNotification()
927   Вызывает Stop()
928   Завершает вызов без значения
931 Объявляет — FScopedSignedObjectModifyDefer FlushOnTick(true);
934 Объявляет — FQualifiedFrameTime RecordTime = GetRecordTime();
936 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(SequenceAsset);
938 Если (!Parameters.bDisableRecordingAndSave)
940   Записывает в CurrentFrameTime значение Sources->TickRecording(SequenceAsset, RecordTime, DeltaTime)
942 Иначе
944   Записывает в CurrentFrameTime значение Sources->AdvanceTime(RecordTime, DeltaTime)
947 Ветка препроцессора — #if WITH_EDITOR
948   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
949   Если (Sequencer.IsValid())
951     Объявляет — FAnimatedRange Range = Sequencer->GetViewRange();
952     Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
953     Если (MovieScene)
955       Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
956       Объявляет — double CurrentTimeSeconds = FrameRate.AsSeconds(CurrentFrameTime) + 0.5f;
957       Записывает в CurrentTimeSeconds значение CurrentTimeSeconds > Range.GetUpperBoundValue() ? CurrentTimeSeconds : Range.GetUpperBoundValue()
958       Объявляет — TRange<double> NewRange(Range.GetLowerBoundValue(), CurrentTimeSeconds);
959       Вызывает Sequencer->SetViewRange(NewRange, EViewRangeInterpolation::Immediate)
960       Вызывает Sequencer->SetClampRange(Sequencer->GetViewRange())
965 Вызывает OnTickRecordingEvent.Broadcast(this, RecordTime)
967 Если (StopRecordingFrame.IsSet() && CurrentFrameTime.FrameNumber >= StopRecordingFrame.GetValue())
969   Вызывает Stop()
```

<a id="sym-907565"></a>

## UTakeRecorder::PreRecord

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 973 · function

```
void UTakeRecorder::PreRecord()
```

AST · строки 973–1107

```
975 Вызывает SCOPED_TAKERECORDER_TRACE(UTakeRecorder_PreRecord)
977 Записывает в State значение ETakeRecorderState::PreRecord
979 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindSources(SequenceAsset);
980 Вызывает check(Sources)
982 Ветка препроцессора — #if WITH_EDITOR
983   Объявляет — UTakeMetaData* AssetMetaData = SequenceAsset->FindMetaData<UTakeMetaData>();
984   Ветка препроцессора — #else // WITH_EDITOR
986     Объявляет — UTakeMetaData* AssetMetaData = NewObject<UTakeMetaData>();
990 Записывает в MovieSceneSerializationNamespace::bAutoSerialize значение Parameters.User.bAutoSerialize
991 Если (Parameters.User.bAutoSerialize)
993   Объявляет — FString AssetName;
994   Если (AssetMetaData->TryGenerateRootAssetPath(Parameters.Project.GetTakeAssetPath(), AssetName))
996     Объявляет — FString AssetPath = FPaths::ProjectSavedDir() + AssetName;
997     Вызывает FPaths::RemoveDuplicateSlashes(AssetPath)
998     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
999     Если (!PlatformFile.DirectoryExists(*AssetPath))
1001       Вызывает PlatformFile.CreateDirectoryTree(*AssetPath)
1004     Вызывает ManifestSerializer.SetLocalCaptureDir(AssetPath)
1005     Объявляет — FName SerializedType("Sequence");
1006     Объявляет — FString Name = SequenceAsset->GetName();
1007     Объявляет — FManifestFileHeader Header(Name, SerializedType, FGuid());
1008     Объявляет — FText Error;
1009     Объявляет — FString FileName = FString::Printf(TEXT("%s_%s"), *(SerializedType.ToString()), *(Name));
1011     Если (!ManifestSerializer.OpenForWrite(FileName, Header, Error))
1013       Вызывает UE_LOGF(ManifestSerialization, Warning, "Error Opening Sequence Sequencer File: Subject '%ls' Error '%ls'", *(Name), *(Error.ToString()))
1018 Объявляет — FTakeRecorderSourcesSettings TakeRecorderSourcesSettings;
1019 Записывает в TakeRecorderSourcesSettings.bStartAtCurrentTimecode значение Parameters.Project.bStartAtCurrentTimecode
1020 Записывает в TakeRecorderSourcesSettings.bRecordSourcesIntoSubSequences значение Parameters.Project.bRecordSourcesIntoSubSequences
1021 Записывает в TakeRecorderSourcesSettings.bRecordToPossessable значение Parameters.Project.bRecordToPossessable
1023 Ветка препроцессора — #if WITH_EDITOR
1024   Записывает в TakeRecorderSourcesSettings.bSaveRecordedAssets значение (!Parameters.bDisableRecordingAndSave && Parameters.User.bSaveRecordedAssets) || GEditor == nullptr
1025   Ветка препроцессора — #else // WITH_EDITOR
1026     Записывает в TakeRecorderSourcesSettings.bSaveRecordedAssets значение (!Parameters.bDisableRecordingAndSave && Parameters.User.bSaveRecordedAssets)
1029 Записывает в TakeRecorderSourcesSettings.bRemoveRedundantTracks значение Parameters.User.bRemoveRedundantTracks
1030 Записывает в TakeRecorderSourcesSettings.bAutoLock значение Parameters.User.bAutoLock
1031 Записывает в TakeRecorderSourcesSettings.SubSequenceDirectory значение Parameters.Project.SubSequenceDirectory
1033 Ветка препроцессора — #if WITH_EDITOR
1034   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1035   Если (Sequencer)
1037     Записывает в TakeRecorderSourcesSettings.TransformOrigin значение MovieSceneToolHelpers::GetTransformOriginForFocusedSequence(Sequencer)
1041 Вызывает Sources->SetSettings(TakeRecorderSourcesSettings)
1043 Если (!Parameters.bDisableRecordingAndSave)
1045   Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
1046   Объявляет — FQualifiedFrameTime SequencerTime;
1047   Если (MovieScene)
1049     Объявляет — FTimecode Timecode = FApp::GetTimecode();
1050     Объявляет — FFrameRate FrameRate = MovieScene->GetDisplayRate();
1051     Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
1052     Объявляет — FFrameNumber PlaybackStartFrame = Parameters.Project.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(Timecode.ToFrameNumber(FrameRate)), FrameRate, TickResolution).FloorToFrame() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
1053     Записывает в SequencerTime значение FQualifiedFrameTime(PlaybackStartFrame, TickResolution)
1056   Вызывает Sources->PreRecording(SequenceAsset, SequencerTime, Parameters.User.bAutoSerialize ? &ManifestSerializer : nullptr)
1058 Иначе
1060   Вызывает Sources->SetCachedAssets(SequenceAsset, Parameters.User.bAutoSerialize ? &ManifestSerializer : nullptr)
1063 Ветка препроцессора — #if WITH_EDITOR
1065   Если (Sequencer.IsValid())
1072     Вызывает Sequencer->RecreateCurveEditor()
1074     Вызывает Sequencer->RefreshTree()
1079 Объявляет — UWorld* RecordingWorld = GetWorld();
1080 Вызывает check(RecordingWorld)
1081 Если (AWorldSettings* WorldSettings = RecordingWorld->GetWorldSettings())
1083   Объявляет — const float ExistingCinematicTimeDilation = WorldSettings->CinematicTimeDilation;
1085   Объявляет — const bool bInvalidTimeDilation = Parameters.User.EngineTimeDilation == 0.f;
1087   Если (bInvalidTimeDilation)
1089     Вызывает UE_LOGF(LogTakesCore, Warning, "Time dilation cannot be 0. Ignoring time dilation for this recording.")
1092   Если (Parameters.User.EngineTimeDilation != ExistingCinematicTimeDilation && !bInvalidTimeDilation)
1094     Записывает в WorldSettings->CinematicTimeDilation значение Parameters.User.EngineTimeDilation
1097     Объявляет — auto RestoreTimeDilation = [ExistingCinematicTimeDilation, WeakWorldSettings = MakeWeakObjectPtr(WorldSettings)] { if (AWorldSettings* CleaupWorldSettings = WeakWorldSettings.Get()) { CleaupWorldSettings->CinematicTimeDilation = ExistingCinematicTimeDilation; } };
1104     Вызывает OnStopCleanup.Add(RestoreTimeDilation)
```

<a id="sym-907566"></a>

## UTakeRecorder::PreRecord::__anon4249539f0402

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1098 · function

```
UTakeRecorder::PreRecord::__anon4249539f0402
```

Лямбда AST · строки 1098–1103

```
1097 Захват лямбды — [ExistingCinematicTimeDilation, WeakWorldSettings = MakeWeakObjectPtr(WorldSettings)]
1099 Если (AWorldSettings* CleaupWorldSettings = WeakWorldSettings.Get())
1101   Записывает в CleaupWorldSettings->CinematicTimeDilation значение ExistingCinematicTimeDilation
```

<a id="sym-907567"></a>

## UTakeRecorder::Start

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1109 · function

```
void UTakeRecorder::Start()
```

AST · строки 1109–1220

```
1111 Вызывает SCOPED_TAKERECORDER_TRACE(UTakeRecorder_Start)
1112 Объявляет — using namespace UE::MovieScene;
1114 Объявляет — FTimecode Timecode = FApp::GetTimecode();
1116 Записывает в State значение ETakeRecorderState::Started
1119 Записывает в CurrentFrameTime значение FFrameTime(0)
1120 Записывает в TimecodeAtStart значение Timecode
1122 Ветка препроцессора — #if WITH_EDITOR
1123   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1125   Если (Sequencer.IsValid())
1127     Вызывает Sequencer->PreAnimatedState.DiscardEntityTokens()
1131 Объявляет — UMovieScene* MovieScene = SequenceAsset->GetMovieScene();
1132 Если (MovieScene)
1134   Записывает в CachedPlaybackRange значение MovieScene->GetPlaybackRange()
1135   Записывает в CachedClockSource значение MovieScene->GetClockSource()
1136   Вызывает MovieScene->SetClockSource(Parameters.Project.RecordingClockSource)
1138   Ветка препроцессора — #if WITH_EDITOR
1139     Если (Sequencer.IsValid())
1141       Вызывает Sequencer->ResetTimeController()
1145   Объявляет — FFrameRate FrameRate = MovieScene->GetDisplayRate();
1146   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
1147   Объявляет — FFrameNumber PlaybackStartFrame = Parameters.Project.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(Timecode.ToFrameNumber(FrameRate)), FrameRate, TickResolution).FloorToFrame() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
1150   Объявляет — FFrameNumber DeltaFrame = PlaybackStartFrame - MovieScene->GetPlaybackRange().GetLowerBoundValue();
1151   Если (DeltaFrame != 0)
1153     Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
1155       Вызывает Section->MoveSection(DeltaFrame)
1159   Вызывает OnFrameModifiedEvent.Broadcast(this, PlaybackStartFrame)
1161   Если (StopRecordingFrame.IsSet())
1163     Записывает в StopRecordingFrame значение StopRecordingFrame.GetValue() + DeltaFrame
1167   Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(PlaybackStartFrame, TNumericLimits<int32>::Max() - 1), false)
1169   Ветка препроцессора — #if WITH_EDITOR
1170     Если (Sequencer.IsValid())
1172       Вызывает Sequencer->SetGlobalTime(PlaybackStartFrame)
1173       Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
1178 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindSources(SequenceAsset);
1179 Вызывает check(Sources)
1181 Ветка препроцессора — #if WITH_EDITOR
1182   Объявляет — UTakeMetaData* AssetMetaData = SequenceAsset->FindMetaData<UTakeMetaData>();
1183   Ветка препроцессора — #else // WITH_EDITOR
1184     Объявляет — UTakeMetaData* AssetMetaData = NewObject<UTakeMetaData>();
1187 Объявляет — FDateTime UtcNow = FDateTime::UtcNow();
1188 Вызывает AssetMetaData->SetTimestamp(UtcNow)
1189 Вызывает AssetMetaData->SetTimecodeIn(Timecode)
1191 Если (!Parameters.bDisableRecordingAndSave)
1193   Вызывает SCOPED_TAKERECORDER_TRACE(UTakeRecorder_StartRecordingSources)
1195   Объявляет — FQualifiedFrameTime RecordTime = GetRecordTime();
1197   Вызывает Sources->StartRecording(SequenceAsset, RecordTime, Parameters.User.bAutoSerialize ? &ManifestSerializer : nullptr)
1200   Вызывает Sources->TickRecording(SequenceAsset, RecordTime, 0.1f)
1201   Вызывает OnTickRecordingEvent.Broadcast(this, RecordTime)
1204 Если (!ShouldShowNotifications())
1207   Вызывает UE_LOGF(LogTakesCore, Log, "Started recording")
1210 Вызывает OnRecordingStartedEvent.Broadcast(this)
1212 Вызывает UTakeRecorderBlueprintLibrary::OnTakeRecorderStarted()
1214 Ветка препроцессора — #if WITH_EDITOR
1215   Если (Sequencer.IsValid())
1217     Записывает в CompileSuppression значение MakeUnique<FScopedVolatilityManagerSuppression>(Sequencer->GetSharedPlaybackState().ToSharedPtr())
```

<a id="sym-907568"></a>

## UTakeRecorder::Stop

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1222 · function

```
void UTakeRecorder::Stop()
```

AST · строки 1222–1226

```
1224 Объявляет — const bool bCancelled = false;
1225 Вызывает StopInternal(bCancelled)
```

<a id="sym-907569"></a>

## UTakeRecorder::Cancel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1228 · function

```
void UTakeRecorder::Cancel()
```

AST · строки 1228–1232

```
1230 Объявляет — const bool bCancelled = true;
1231 Вызывает StopInternal(bCancelled)
```

<a id="sym-907570"></a>

## UTakeRecorder::StopInternal

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1234 · function

```
void UTakeRecorder::StopInternal(const bool bCancelled)
```

AST с фрагментами · строки 1234–1504

```
1236 Вызывает SCOPED_TAKERECORDER_TRACE(UTakeRecorder_StopInternal)
1237 Объявляет — static bool bStoppedRecording = false;
1239 Если (bStoppedRecording)
1241   Завершает вызов без значения
1244 Объявляет — double StartTime = FPlatformTime::Seconds();
1246 Объявляет — TGuardValue<bool> ReentrantGuard(bStoppedRecording, true);
1248 Ветка препроцессора — #if WITH_EDITOR
1249   Если (Parameters.TakeRecorderMode == ETakeRecorderMode::RecordNewSequence)
1251     Объявляет — USequencerSettings* SequencerSettings = USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("TakeRecorderSequenceEditor"));
1253     Вызывает SequencerSettings->SetAllowEditsMode(CachedAllowEditsMode)
1254     Вызывает SequencerSettings->SetAutoChangeMode(CachedAutoChangeMode)
1258 Вызывает ManifestSerializer.Close()
1260 Ветка препроцессора — #if WITH_EDITOR
1261   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
1262   Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
1265 Объявляет — const bool bDidEverStartRecording = State == ETakeRecorderState::Started;
1266 Объявляет — const bool bRecordingFinished = !bCancelled && bDidEverStartRecording;
1267 Записывает в State значение bRecordingFinished ? ETakeRecorderState::Stopped : ETakeRecorderState::Cancelled
1269 Ветка препроцессора — #if WITH_EDITOR
1270   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1271   Если (Sequencer.IsValid())
1273     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
1277 Объявляет — UMovieScene* MovieScene = SequenceAsset ? SequenceAsset->GetMovieScene() : nullptr;
1278 Если (MovieScene)
1280   Вызывает MovieScene->SetClockSource(CachedClockSource)
1282   Ветка препроцессора — #if WITH_EDITOR
1283     Если (Sequencer.IsValid())
1285       Вызывает Sequencer->ResetTimeController()
1290 Вызывает CompileSuppression.Reset()
1292 Если (bDidEverStartRecording)
1294   Если (!ShouldShowNotifications())
1297     Если (bRecordingFinished)
1299       Вызывает UE_LOGF(LogTakesCore, Log, "Stopped recording")
1301     Иначе
1303       Вызывает UE_LOGF(LogTakesCore, Log, "Recording cancelled")
1307   Вызывает OnRecordingStoppedEvent.Broadcast(this)
1309   Вызывает UTakeRecorderBlueprintLibrary::OnTakeRecorderStopped()
1311   Если (MovieScene)
1313     Объявляет — TRange<FFrameNumber> Range = MovieScene->GetPlaybackRange();
1316     Объявляет — FFrameNumber PlaybackEndFrame = CurrentFrameTime.FrameNumber;
1318     Если (StopRecordingFrame.IsSet())
1320       Записывает в PlaybackEndFrame значение StopRecordingFrame.GetValue()
1323     Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(Range.GetLowerBoundValue(), PlaybackEndFrame))
1325     Ветка препроцессора — #if WITH_EDITOR
1326       Если (Sequencer)
1328         Вызывает Sequencer->ResetTimeController()
1333   Если (!Parameters.bDisableRecordingAndSave)
1335     Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindSources(SequenceAsset);
1336     Вызывает check(Sources)
1337     Вызывает Sources->StopRecording(SequenceAsset, bCancelled)
1341   Если (Parameters.TakeRecorderMode == ETakeRecorderMode::RecordIntoSequence)
1343     Если (MovieScene)
1345       Вызывает MovieScene->SetPlaybackRange(CachedPlaybackRange)
1348   Иначе
1350     Вызывает TakesUtils::ResetViewAndWorkRange(MovieScene)
1353   Если (bRecordingFinished)
1355     Ветка препроцессора — #if WITH_EDITOR
1357       Если (Parameters.User.bAutoLock)
1359         Вызывает SequenceAsset->GetMovieScene()->SetReadOnly(true)
1363       Объявляет — UMovieSceneShotMetaData* MovieSceneMetaData = SequenceAsset->FindOrAddMetaData<UMovieSceneShotMetaData>();
1364       Вызывает MovieSceneMetaData->SetIsRecorded(true)
1367     Ветка препроцессора — #if WITH_EDITOR
1368       Объявляет — UTakeMetaData* AssetMetaData = SequenceAsset->FindMetaData<UTakeMetaData>();
1369       Ветка препроцессора — #else // WITH_EDITOR
1370         Объявляет — UTakeMetaData* AssetMetaData = NewObject<UTakeMetaData>();
1372     Вызывает check(AssetMetaData)
1374     Если (MovieScene)
1376       Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
1377       Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
1378       Объявляет — FTimecode Timecode = FTimecode::FromFrameNumber(FFrameRate::TransformTime(CurrentFrameTime, TickResolution, DisplayRate).FloorToFrame(), DisplayRate);
1380       Вызывает AssetMetaData->SetTimecodeOut(Timecode)
1383     Ветка препроцессора — #if WITH_EDITOR
1384       Если (GEditor && GEditor->GetEditorWorldContext().World())
1386         Вызывает AssetMetaData->SetLevelOrigin(GEditor->GetEditorWorldContext().World()->PersistentLevel)
1390     Если (Parameters.User.bAutoLock)
1393       Вызывает AssetMetaData->Lock()
1396     Если (Parameters.User.bSaveRecordedAssets)
1398       Ветка препроцессора — #if WITH_EDITOR
1399         Если (Sequencer)
1402           Вызывает TakesUtils::CleanupExternalReferences(SequenceAsset)
1407           Объявляет — UE::TakeRecorder::TGuardCVar Guard(TEXT("Sequencer.EnableRelevantThumbnails"), true);
1409           Вызывает Sequencer->Save()
1411         Фрагмент с неоднозначным синтаксисом — else
1415       Вызывает TakesUtils::SaveAsset(SequenceAsset)
1419     Ветка препроцессора — #if WITH_EDITOR
1421       Если (Sequencer)
1423         Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
1430 Перебор — for (const TFunction<void()>& Cleanup : OnStopCleanup)
1432   Вызывает Cleanup()
1434 Вызывает OnStopCleanup.Reset()
1437 Если (GetCurrentRecorder().Get() == this)
1439   Вызывает UTakeMetaData::SetMostRecentMetaData(nullptr)
1441   Вызывает GetCurrentRecorder().Reset()
1442   Записывает в TickableTakeRecorder.WeakRecorder значение nullptr
1444   Если (bRecordingFinished)
1446     Вызывает OnRecordingFinishedEvent.Broadcast(this)
1447     Вызывает UTakeRecorderBlueprintLibrary::OnTakeRecorderFinished(SequenceAsset)
1449   Иначе
1451     Вызывает OnRecordingCancelledEvent.Broadcast(this)
1452     Вызывает UTakeRecorderBlueprintLibrary::OnTakeRecorderCancelled()
1456 Ветка препроцессора — #if WITH_EDITOR
1458   Вызывает Sequencer.Reset()
1463 Если (Parameters.TakeRecorderMode == ETakeRecorderMode::RecordNewSequence && !bRecordingFinished)
1465   Ветка препроцессора — #if WITH_EDITOR
1466     Если (GIsEditor)
1472       Вызывает FAssetRegistryModule::AssetDeleted(SequenceAsset)
1477   Объявляет — FName DeletedPackageName = MakeUniqueObjectName(nullptr, UPackage::StaticClass(), *(FString(TEXT("/Temp/") + SequenceAsset->GetName() + TEXT("_Cancelled"))));
1478   Вызывает SequenceAsset->GetOutermost()->Rename(*DeletedPackageName.ToString())
1480   Вызывает SequenceAsset->ClearFlags(RF_Standalone | RF_Public)
1481   Вызывает SequenceAsset->RemoveFromRoot()
1482   Вызывает SequenceAsset->MarkAsGarbage()
1483   Записывает в SequenceAsset значение nullptr
1486 Если (OverlayWidget)
1488   Вызывает OverlayWidget->RemoveFromParent()
1489   Вызывает OverlayWidget->RemoveFromRoot()
1490   Вызывает OverlayWidget->MarkAsGarbage()
1491   Записывает в OverlayWidget значение nullptr
1494 Если (SequenceAsset)
1496   Объявляет — UPackage* const Package = SequenceAsset->GetOutermost();
1497   Объявляет — FString const PackageName = Package->GetName();
1499   Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
1500   Вызывает UE_LOGF(LogTakesCore, Log, "Finished processing %ls in %0.2f seconds", *PackageName, ElapsedTime)
1503 Вызывает RemoveFromRoot()
```

<a id="sym-907571"></a>

## UTakeRecorder::OnRecordingPreInitialize

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1506 · function

```
FOnTakeRecordingPreInitialize & UTakeRecorder::OnRecordingPreInitialize()
```

Границы Ctags · строки 1506–1509

```
1508 Возвращает OnRecordingPreInitializeEvent
```

<a id="sym-907572"></a>

## UTakeRecorder::OnRecordingStarted

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1511 · function

```
FOnTakeRecordingStarted & UTakeRecorder::OnRecordingStarted()
```

Границы Ctags · строки 1511–1514

```
1513 Возвращает OnRecordingStartedEvent
```

<a id="sym-907573"></a>

## UTakeRecorder::OnRecordingStopped

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1516 · function

```
FOnTakeRecordingStopped & UTakeRecorder::OnRecordingStopped()
```

Границы Ctags · строки 1516–1519

```
1518 Возвращает OnRecordingStoppedEvent
```

<a id="sym-907574"></a>

## UTakeRecorder::OnRecordingFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1521 · function

```
FOnTakeRecordingFinished & UTakeRecorder::OnRecordingFinished()
```

Границы Ctags · строки 1521–1524

```
1523 Возвращает OnRecordingFinishedEvent
```

<a id="sym-907575"></a>

## UTakeRecorder::OnRecordingCancelled

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1526 · function

```
FOnTakeRecordingCancelled & UTakeRecorder::OnRecordingCancelled()
```

Границы Ctags · строки 1526–1529

```
1528 Возвращает OnRecordingCancelledEvent
```

<a id="sym-907576"></a>

## UTakeRecorder::OnStartPlayFrameModified

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1531 · function

```
FOnStartPlayFrameModified & UTakeRecorder::OnStartPlayFrameModified()
```

Границы Ctags · строки 1531–1534

```
1533 Возвращает OnFrameModifiedEvent
```

<a id="sym-907577"></a>

## UTakeRecorder::OnTickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1536 · function

```
FOnTickRecording & UTakeRecorder::OnTickRecording()
```

Границы Ctags · строки 1536–1539

```
1538 Возвращает OnTickRecordingEvent
```

<a id="sym-907578"></a>

## UTakeRecorder::HandlePIE

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorder.cpp, строка 1542 · function

```
void UTakeRecorder::HandlePIE(bool bIsSimulating)
```

AST · строки 1542–1563

```
1544 Объявляет — ULevelSequence* FinishedAsset = GetSequence();
1546 Если (ShouldShowNotifications())
1548   Объявляет — TSharedRef<STakeRecorderNotification> Content = SNew(STakeRecorderNotification, this, FinishedAsset);
1550   Объявляет — FNotificationInfo Info(Content);
1551   Записывает в Info.ExpireDuration значение 5.f
1553   Объявляет — TSharedPtr<SNotificationItem> PendingNotification = FSlateNotificationManager::Get().AddNotification(Info);
1554   Вызывает PendingNotification->SetCompletionState(SNotificationItem::CS_Success)
1557 Вызывает Stop()
1559 Если (FinishedAsset)
1561   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(FinishedAsset)
```

<a id="sym-907579"></a>

## UTakeRecorderBlueprintLibrary::IsTakeRecorderEnabled

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 31 · function

```
bool UTakeRecorderBlueprintLibrary::IsTakeRecorderEnabled()
```

AST · строки 31–38

```
33 Ветка препроцессора — #if WITH_EDITOR
34   Возвращает !IsRunningGame()
35   Ветка препроцессора — #else
36     Возвращает false
```

<a id="sym-907580"></a>

## UTakeRecorderBlueprintLibrary::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 40 · function

```
UTakeRecorder * UTakeRecorderBlueprintLibrary::StartRecording(ULevelSequence * LevelSequence,UTakeRecorderSources * Sources,UTakeMetaData * MetaData,const FTakeRecorderParameters & Parameters)
```

AST · строки 40–77

```
42 Если (IsRecording())
45   Возвращает nullptr
48 Если (LevelSequence == nullptr)
50   Вызывает FFrame::KismetExecutionMessage(TEXT("The LevelSequence is invalid."), ELogVerbosity::Error)
51   Возвращает nullptr
53 Если (Sources == nullptr)
55   Вызывает FFrame::KismetExecutionMessage(TEXT("The Sources is invalid."), ELogVerbosity::Error)
56   Возвращает nullptr
58 Если (MetaData == nullptr)
60   Вызывает FFrame::KismetExecutionMessage(TEXT("The MetaData is invalid."), ELogVerbosity::Error)
61   Возвращает nullptr
64 Объявляет — FText ErrorText = NSLOCTEXT("TakeRecorderBlueprintLibrary", "UnknownError", "An unknown error occurred when trying to start recording");
66 Объявляет — UTakeRecorder* NewRecorder = NewObject<UTakeRecorder>(GetTransientPackage(), NAME_None, RF_Transient);
67 Если (NewRecorder->Initialize(LevelSequence, Sources, MetaData, Parameters, &ErrorText))
69   Возвращает NewRecorder
71 Иначе
71   Если (ensure(!ErrorText.IsEmpty()))
73     Вызывает FFrame::KismetExecutionMessage(*ErrorText.ToString(), ELogVerbosity::Error)
76 Возвращает nullptr
```

<a id="sym-907581"></a>

## UTakeRecorderBlueprintLibrary::GetDefaultParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 79 · function

```
FTakeRecorderParameters UTakeRecorderBlueprintLibrary::GetDefaultParameters()
```

AST · строки 79–88

```
81 Объявляет — FTakeRecorderParameters DefaultParams;
83 Записывает в DefaultParams.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
84 Записывает в DefaultParams.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
85 Записывает в DefaultParams.HitchProtection значение GetDefault<UTakeRecorderProjectSettings>()->HitchProtectionSettings
87 Возвращает DefaultParams
```

<a id="sym-907582"></a>

## UTakeRecorderBlueprintLibrary::SetDefaultParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 90 · function

```
void UTakeRecorderBlueprintLibrary::SetDefaultParameters(const FTakeRecorderParameters & InDefaultParameters)
```

AST · строки 90–95

```
92 Записывает в GetMutableDefault<UTakeRecorderUserSettings>()->Settings значение InDefaultParameters.User
93 Записывает в GetMutableDefault<UTakeRecorderProjectSettings>()->Settings значение InDefaultParameters.Project
94 Записывает в GetMutableDefault<UTakeRecorderProjectSettings>()->HitchProtectionSettings значение InDefaultParameters.HitchProtection
```

<a id="sym-907583"></a>

## UTakeRecorderBlueprintLibrary::IsRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 97 · function

```
bool UTakeRecorderBlueprintLibrary::IsRecording()
```

AST · строки 97–100

```
99 Возвращает UTakeRecorder::GetActiveRecorder() != nullptr && UTakeRecorder::GetActiveRecorder()->GetState() == ETakeRecorderState::Started
```

<a id="sym-907584"></a>

## UTakeRecorderBlueprintLibrary::GetActiveRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 102 · function

```
UTakeRecorder * UTakeRecorderBlueprintLibrary::GetActiveRecorder()
```

Возвращает результат UTakeRecorder::GetActiveRecorder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает UTakeRecorder::GetActiveRecorder()
```

<a id="sym-907585"></a>

## UTakeRecorderBlueprintLibrary::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 107 · function

```
void UTakeRecorderBlueprintLibrary::StopRecording()
```

AST · строки 107–114

```
109 Объявляет — UTakeRecorder* Existing = UTakeRecorder::GetActiveRecorder();
110 Если (Existing)
112   Вызывает Existing->Stop()
```

<a id="sym-907586"></a>

## UTakeRecorderBlueprintLibrary::CancelRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 116 · function

```
void UTakeRecorderBlueprintLibrary::CancelRecording()
```

AST · строки 116–123

```
118 Объявляет — UTakeRecorder* Existing = UTakeRecorder::GetActiveRecorder();
119 Если (Existing)
121   Вызывает Existing->Cancel()
```

<a id="sym-907587"></a>

## UTakeRecorderBlueprintLibrary::OpenTakeRecorderPanel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 125 · function

```
UTakeRecorderPanel * UTakeRecorderBlueprintLibrary::OpenTakeRecorderPanel()
```

AST с фрагментами · строки 125–146

```
127 Объявляет — UTakeRecorderPanel* Existing = GetTakeRecorderPanel();
128 Если (Existing)
130   Возвращает Existing
133 Ветка препроцессора — #if WITH_EDITOR
134   Если (!IsRunningGame())
136     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
137     Вызывает LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(ITakeRecorderModule::TakeRecorderTabName)
139   Фрагмент с неоднозначным синтаксисом — else
142 Вызывает FFrame::KismetExecutionMessage(TEXT("The Take Recorder Panel will not open because the game is running."), ELogVerbosity::Log)
145 Возвращает GetTakeRecorderPanel()
```

<a id="sym-907588"></a>

## UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 148 · function

```
UTakeRecorderPanel * UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel()
```

AST · строки 148–151

```
150 Возвращает TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel
```

<a id="sym-907589"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderPanelChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 153 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderPanelChanged(FOnTakeRecorderPanelChanged OnTakeRecorderPanelChanged)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderPanelChanged из OnTakeRecorderPanelChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderPanelChanged значение OnTakeRecorderPanelChanged
```

<a id="sym-907590"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderPreInitialize

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 158 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderPreInitialize(FOnTakeRecorderPreInitialize OnTakeRecorderPreInitialize)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderPreInitialize из OnTakeRecorderPreInitialize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderPreInitialize значение OnTakeRecorderPreInitialize
```

<a id="sym-907591"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderStarted

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 163 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderStarted(FOnTakeRecorderStarted OnTakeRecorderStarted)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderStarted из OnTakeRecorderStarted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderStarted значение OnTakeRecorderStarted
```

<a id="sym-907592"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderStopped

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 168 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderStopped(FOnTakeRecorderStopped OnTakeRecorderStopped)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderStopped из OnTakeRecorderStopped. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderStopped значение OnTakeRecorderStopped
```

<a id="sym-907593"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 173 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderFinished(FOnTakeRecorderFinished OnTakeRecorderFinished)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderFinished из OnTakeRecorderFinished. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderFinished значение OnTakeRecorderFinished
```

<a id="sym-907594"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderCancelled

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 178 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderCancelled(FOnTakeRecorderCancelled OnTakeRecorderCancelled)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderCancelled из OnTakeRecorderCancelled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderCancelled значение OnTakeRecorderCancelled
```

<a id="sym-907595"></a>

## UTakeRecorderBlueprintLibrary::SetOnTakeRecorderMarkedFrameAdded

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 183 · function

```
void UTakeRecorderBlueprintLibrary::SetOnTakeRecorderMarkedFrameAdded(FOnTakeRecorderMarkedFrameAdded OnTakeRecorderMarkedFrameAdded)
```

Выполняет присваивание TakeRecorderBlueprintLibrary::TakeRecorderMarkedFrameAdded из OnTakeRecorderMarkedFrameAdded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в TakeRecorderBlueprintLibrary::TakeRecorderMarkedFrameAdded значение OnTakeRecorderMarkedFrameAdded
```

<a id="sym-907596"></a>

## UTakeRecorderBlueprintLibrary::OnTakeRecorderPreInitialize

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 188 · function

```
void UTakeRecorderBlueprintLibrary::OnTakeRecorderPreInitialize()
```

Передаёт управление TakeRecorderBlueprintLibrary::TakeRecorderPreInitialize.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает TakeRecorderBlueprintLibrary::TakeRecorderPreInitialize.ExecuteIfBound()
```

<a id="sym-907597"></a>

## UTakeRecorderBlueprintLibrary::OnTakeRecorderStarted

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 193 · function

```
void UTakeRecorderBlueprintLibrary::OnTakeRecorderStarted()
```

Передаёт управление TakeRecorderBlueprintLibrary::TakeRecorderStarted.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает TakeRecorderBlueprintLibrary::TakeRecorderStarted.ExecuteIfBound()
```

<a id="sym-907598"></a>

## UTakeRecorderBlueprintLibrary::OnTakeRecorderStopped

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 198 · function

```
void UTakeRecorderBlueprintLibrary::OnTakeRecorderStopped()
```

Передаёт управление TakeRecorderBlueprintLibrary::TakeRecorderStopped.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает TakeRecorderBlueprintLibrary::TakeRecorderStopped.ExecuteIfBound()
```

<a id="sym-907599"></a>

## UTakeRecorderBlueprintLibrary::OnTakeRecorderFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 203 · function

```
void UTakeRecorderBlueprintLibrary::OnTakeRecorderFinished(ULevelSequence * InSequenceAsset)
```

Передаёт управление TakeRecorderBlueprintLibrary::TakeRecorderFinished.ExecuteIfBound с аргументами InSequenceAsset. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает TakeRecorderBlueprintLibrary::TakeRecorderFinished.ExecuteIfBound(InSequenceAsset)
```

<a id="sym-907600"></a>

## UTakeRecorderBlueprintLibrary::OnTakeRecorderCancelled

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 208 · function

```
void UTakeRecorderBlueprintLibrary::OnTakeRecorderCancelled()
```

Передаёт управление TakeRecorderBlueprintLibrary::TakeRecorderCancelled.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает TakeRecorderBlueprintLibrary::TakeRecorderCancelled.ExecuteIfBound()
```

<a id="sym-907601"></a>

## UTakeRecorderBlueprintLibrary::OnTakeRecorderMarkedFrameAdded

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 213 · function

```
void UTakeRecorderBlueprintLibrary::OnTakeRecorderMarkedFrameAdded(const FMovieSceneMarkedFrame & InMarkedFrame)
```

Передаёт управление TakeRecorderBlueprintLibrary::TakeRecorderMarkedFrameAdded.ExecuteIfBound с аргументами InMarkedFrame. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает TakeRecorderBlueprintLibrary::TakeRecorderMarkedFrameAdded.ExecuteIfBound(InMarkedFrame)
```

<a id="sym-907602"></a>

## UTakeRecorderBlueprintLibrary::SetTakeRecorderPanel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderBlueprintLibrary.cpp, строка 218 · function

```
void UTakeRecorderBlueprintLibrary::SetTakeRecorderPanel(UTakeRecorderPanel * InNewPanel)
```

AST · строки 218–239

```
220 Если (TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel != InNewPanel)
222   Если (TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel)
225     Вызывает TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel->ClosePanel()
227     Вызывает TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel->RemoveFromRoot()
228     Записывает в TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel значение nullptr
231   Если (InNewPanel && InNewPanel->IsPanelOpen())
233     Вызывает InNewPanel->AddToRoot()
234     Записывает в TakeRecorderBlueprintLibrary::CurrentTakeRecorderPanel значение InNewPanel
237   Вызывает TakeRecorderBlueprintLibrary::TakeRecorderPanelChanged.ExecuteIfBound()
```

<a id="sym-907603"></a>

## UTakeRecorderPanel::IsPanelOpen

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 8 · function

```
bool UTakeRecorderPanel::IsPanelOpen() const
```

AST · строки 8–11

```
10 Возвращает WeakTabContent.Pin().IsValid()
```

<a id="sym-907604"></a>

## UTakeRecorderPanel::InitializePanel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 13 · function

```
void UTakeRecorderPanel::InitializePanel(TWeakPtr<ITakeRecorderTabContent> InTabContent)
```

Выполняет присваивание WeakTabContent из InTabContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в WeakTabContent значение InTabContent
```

<a id="sym-907605"></a>

## UTakeRecorderPanel::ClosePanel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 18 · function

```
void UTakeRecorderPanel::ClosePanel()
```

Выполняет присваивание WeakTabContent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в WeakTabContent значение nullptr
```

<a id="sym-907606"></a>

## UTakeRecorderPanel::ValidateTabContent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 23 · function

```
bool UTakeRecorderPanel::ValidateTabContent() const
```

AST · строки 23–31

```
25 Если (!IsPanelOpen())
27   Вызывает FFrame::KismetExecutionMessage(TEXT("This take recorder panel is not open. Either re-call OpenTakeRecorderPanel or GetTakeRecorderPanel to get the current UI panel."), ELogVerbosity::Error)
28   Возвращает false
30 Возвращает true
```

<a id="sym-907607"></a>

## UTakeRecorderPanel::GetMode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 33 · function

```
ETakeRecorderPanelMode UTakeRecorderPanel::GetMode() const
```

AST · строки 33–42

```
35 Если (!ValidateTabContent())
37   Возвращает ETakeRecorderPanelMode::NewRecording
40 Объявляет — TOptional<ETakeRecorderPanelMode> Mode = WeakTabContent.Pin()->GetMode();
41 Возвращает Mode.IsSet() ? Mode.GetValue() : ETakeRecorderPanelMode::NewRecording
```

<a id="sym-907608"></a>

## UTakeRecorderPanel::SetupForRecording_TakePreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 44 · function

```
void UTakeRecorderPanel::SetupForRecording_TakePreset(UTakePreset * TakePresetAsset)
```

AST · строки 44–50

```
46 Если (ValidateTabContent())
48   Вызывает WeakTabContent.Pin()->SetupForRecording(TakePresetAsset)
```

<a id="sym-907609"></a>

## UTakeRecorderPanel::SetupForRecording_LevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 52 · function

```
void UTakeRecorderPanel::SetupForRecording_LevelSequence(ULevelSequence * LevelSequenceAsset)
```

AST · строки 52–58

```
54 Если (ValidateTabContent())
56   Вызывает WeakTabContent.Pin()->SetupForRecording(LevelSequenceAsset)
```

<a id="sym-907610"></a>

## UTakeRecorderPanel::SetupForRecordingInto_LevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 60 · function

```
void UTakeRecorderPanel::SetupForRecordingInto_LevelSequence(ULevelSequence * LevelSequenceAsset)
```

AST · строки 60–66

```
62 Если (ValidateTabContent())
64   Вызывает WeakTabContent.Pin()->SetupForRecordingInto(LevelSequenceAsset)
```

<a id="sym-907611"></a>

## UTakeRecorderPanel::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 68 · function

```
void UTakeRecorderPanel::SetupForEditing(UTakePreset * TakePreset)
```

AST · строки 68–74

```
70 Если (ValidateTabContent())
72   Вызывает WeakTabContent.Pin()->SetupForEditing(TakePreset)
```

<a id="sym-907612"></a>

## UTakeRecorderPanel::SetupForViewing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 76 · function

```
void UTakeRecorderPanel::SetupForViewing(ULevelSequence * LevelSequenceAsset)
```

AST · строки 76–82

```
78 Если (ValidateTabContent())
80   Вызывает WeakTabContent.Pin()->SetupForViewing(LevelSequenceAsset)
```

<a id="sym-907613"></a>

## UTakeRecorderPanel::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 84 · function

```
void UTakeRecorderPanel::ClearPendingTake()
```

AST · строки 84–90

```
86 Если (ValidateTabContent())
88   Вызывает WeakTabContent.Pin()->ClearPendingTake()
```

<a id="sym-907614"></a>

## UTakeRecorderPanel::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 92 · function

```
ULevelSequence * UTakeRecorderPanel::GetLevelSequence() const
```

AST · строки 92–101

```
94 Если (!ValidateTabContent())
96   Возвращает nullptr
99 Возвращает WeakTabContent.Pin()->GetLevelSequence()
```

<a id="sym-907615"></a>

## UTakeRecorderPanel::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 103 · function

```
ULevelSequence * UTakeRecorderPanel::GetLastRecordedLevelSequence() const
```

AST · строки 103–111

```
105 Если (!ValidateTabContent())
107   Возвращает nullptr
110 Возвращает WeakTabContent.Pin()->GetLastRecordedLevelSequence()
```

<a id="sym-907616"></a>

## UTakeRecorderPanel::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 113 · function

```
UTakeMetaData * UTakeRecorderPanel::GetTakeMetaData() const
```

AST · строки 113–121

```
115 Если (!ValidateTabContent())
117   Возвращает nullptr
120 Возвращает WeakTabContent.Pin()->GetTakeMetaData()
```

<a id="sym-907617"></a>

## UTakeRecorderPanel::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 123 · function

```
FFrameRate UTakeRecorderPanel::GetFrameRate() const
```

AST · строки 123–130

```
125 Если (!ValidateTabContent())
127   Возвращает FFrameRate()
129 Возвращает WeakTabContent.Pin()->GetFrameRate()
```

<a id="sym-907618"></a>

## UTakeRecorderPanel::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 132 · function

```
void UTakeRecorderPanel::SetFrameRate(FFrameRate InFrameRate)
```

AST · строки 132–138

```
134 Если (ValidateTabContent())
136   Вызывает WeakTabContent.Pin()->SetFrameRate(InFrameRate)
```

<a id="sym-907619"></a>

## UTakeRecorderPanel::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 140 · function

```
void UTakeRecorderPanel::SetFrameRateFromTimecode(bool bInFromTimecode)
```

AST · строки 140–146

```
142 Если (!ValidateTabContent())
144   Вызывает WeakTabContent.Pin()->SetFrameRateFromTimecode(bInFromTimecode)
```

<a id="sym-907620"></a>

## UTakeRecorderPanel::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 148 · function

```
UTakeRecorderSources * UTakeRecorderPanel::GetSources() const
```

AST · строки 148–156

```
150 Если (!ValidateTabContent())
152   Возвращает nullptr
155 Возвращает WeakTabContent.Pin()->GetSources()
```

<a id="sym-907621"></a>

## UTakeRecorderPanel::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 158 · function

```
void UTakeRecorderPanel::StartRecording() const
```

AST · строки 158–164

```
160 Если (ValidateTabContent())
162   Возвращает WeakTabContent.Pin()->StartRecording()
```

<a id="sym-907622"></a>

## UTakeRecorderPanel::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 166 · function

```
void UTakeRecorderPanel::StopRecording() const
```

AST · строки 166–172

```
168 Если (ValidateTabContent())
170   Возвращает WeakTabContent.Pin()->StopRecording()
```

<a id="sym-907623"></a>

## UTakeRecorderPanel::CanStartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderPanel.cpp, строка 174 · function

```
bool UTakeRecorderPanel::CanStartRecording(FText & OutErrorText) const
```

AST · строки 174–182

```
176 Если (ValidateTabContent())
178   Возвращает WeakTabContent.Pin()->CanStartRecording(OutErrorText)
181 Возвращает false
```

<a id="sym-907624"></a>

## FTakeRecorderUserParameters::FTakeRecorderUserParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 9 · function

```
FTakeRecorderUserParameters::FTakeRecorderUserParameters()
```

AST · строки 9–25

```
10 Инициализирует — : bMaximizeViewport(false) , CountdownSeconds(0.f) , EngineTimeDilation(1.f) , bResetPlayhead(true) , bStopAtPlaybackEnd(false) , bStopOnRollover(true) , bRemoveRedundantTracks(true) , ReduceKeysTolerance(KINDA_SMALL_NUMBER) , bSaveRecordedAssets(false) , bAutoLock(true) , bAutoSerialize(false)
21 Пустое тело функции.
```

<a id="sym-907625"></a>

## FTakeRecorderProjectParameters::FTakeRecorderProjectParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 27 · function

```
FTakeRecorderProjectParameters::FTakeRecorderProjectParameters()
```

AST · строки 27–38

```
28 Инициализирует — : SubSequenceDirectory(TEXT("{takeName}_Subscenes")) , RecordingClockSource(EUpdateClockSource::RelativeTimecode) , bStartAtCurrentTimecode(true) , bRecordTimecode(false) , bRecordSourcesIntoSubSequences(false) , bRecordToPossessable(false) , SpawnableOverwriteBehavior(ETakeRecorderSpawnableOverwriteBehavior::CreateNew) , AttachRecordBehaviour(ETakeRecorderAttachRecordBehaviour::Hierarchy) , bShowNotifications(true)
37 Пустое тело функции.
```

<a id="sym-907626"></a>

## FTakeRecorderProjectParameters::GetResolvedRootTakeSaveDir

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 40 · function

```
FString FTakeRecorderProjectParameters::GetResolvedRootTakeSaveDir() const
```

Возвращает результат UE::TakeRecorder::Private::ResolvePathToProject с аргументами RootTakeSaveDir.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UE::TakeRecorder::Private::ResolvePathToProject(RootTakeSaveDir.Path)
```

<a id="sym-907627"></a>

## FTakeRecorderProjectParameters::GetTakeAssetPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 45 · function

```
FString FTakeRecorderProjectParameters::GetTakeAssetPath() const
```

AST · строки 45–48

```
47 Возвращает UE::TakeRecorder::Private::ResolvePathToProject(RootTakeSaveDir.Path) / TakeSaveDir
```

<a id="sym-907628"></a>

## FTakeRecorderParameters::FTakeRecorderParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 50 · function

```
FTakeRecorderParameters::FTakeRecorderParameters()
```

AST · строки 50–52

```
51 Инициализирует — : TakeRecorderMode(ETakeRecorderMode::RecordNewSequence)
52 Пустое тело функции.
```

<a id="sym-907629"></a>

## FTakeRecorderSequenceParameters::IsValid

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 54 · function

```
bool FTakeRecorderSequenceParameters::IsValid() const
```

AST · строки 54–57

```
56 Возвращает *this != FTakeRecorderSequenceParameters()
```

<a id="sym-907630"></a>

## FTakeRecorderSequenceParameters::operator ==

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 59 · function

```
bool FTakeRecorderSequenceParameters::operator ==(const FTakeRecorderSequenceParameters & Other) const
```

AST · строки 59–65

```
61 Возвращает BasePreset == Other.BasePreset && BaseSequence == Other.BaseSequence && RecordIntoSequence == Other.RecordIntoSequence && SequenceToView == Other.SequenceToView
```

<a id="sym-907631"></a>

## FTakeRecorderSequenceParameters::operator !=

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderParameters.cpp, строка 67 · function

```
bool FTakeRecorderSequenceParameters::operator !=(const FTakeRecorderSequenceParameters & Other) const
```

AST · строки 67–70

```
69 Возвращает !(*this == Other)
```

<a id="sym-907632"></a>

## UTakeRecorderSubsystem::Initialize

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 16 · function

```
void UTakeRecorderSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 16–22

```
18 Вызывает Super::Initialize(Collection)
20 Записывает в Implementation значение NewObject<UTakeRecorderSubsystemImplementation>()
21 Вызывает CastChecked<UTakeRecorderSubsystemImplementation>(Implementation.GetObject())->InitializeImplementation(this)
```

<a id="sym-907633"></a>

## UTakeRecorderSubsystem::Deinitialize

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 24 · function

```
void UTakeRecorderSubsystem::Deinitialize()
```

AST · строки 24–32

```
26 Вызывает Super::Deinitialize()
28 Если (Implementation && Implementation.GetObject())
30   Вызывает CastChecked<UTakeRecorderSubsystemImplementation>(Implementation.GetObject())->DeinitializeImplementation()
```

<a id="sym-907634"></a>

## UTakeRecorderSubsystem::SetTargetSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 34 · function

```
void UTakeRecorderSubsystem::SetTargetSequence(const FTakeRecorderSequenceParameters & InData)
```

Передаёт управление Implementation->SetTargetSequence с аргументами InData. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Implementation->SetTargetSequence(InData)
```

<a id="sym-907635"></a>

## UTakeRecorderSubsystem::SetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 39 · function

```
void UTakeRecorderSubsystem::SetRecordIntoLevelSequence(ULevelSequence * LevelSequence)
```

Передаёт управление Implementation->SetRecordIntoLevelSequence с аргументами LevelSequence. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Implementation->SetRecordIntoLevelSequence(LevelSequence)
```

<a id="sym-907636"></a>

## UTakeRecorderSubsystem::CanReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 44 · function

```
bool UTakeRecorderSubsystem::CanReviewLastRecording() const
```

Возвращает результат Implementation->CanReviewLastRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Implementation->CanReviewLastRecording()
```

<a id="sym-907637"></a>

## UTakeRecorderSubsystem::ReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 49 · function

```
bool UTakeRecorderSubsystem::ReviewLastRecording()
```

Возвращает результат Implementation->ReviewLastRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Implementation->ReviewLastRecording()
```

<a id="sym-907638"></a>

## UTakeRecorderSubsystem::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 54 · function

```
bool UTakeRecorderSubsystem::StartRecording(bool bOpenSequencer,bool bShowErrorMessage)
```

Возвращает результат Implementation->StartRecording с аргументами bOpenSequencer, bShowErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Implementation->StartRecording(bOpenSequencer, bShowErrorMessage)
```

<a id="sym-907639"></a>

## UTakeRecorderSubsystem::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 59 · function

```
void UTakeRecorderSubsystem::StopRecording()
```

Передаёт управление Implementation->StopRecording без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Implementation->StopRecording()
```

<a id="sym-907640"></a>

## UTakeRecorderSubsystem::CancelRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 64 · function

```
void UTakeRecorderSubsystem::CancelRecording(bool bShowConfirmMessage)
```

Передаёт управление Implementation->CancelRecording с аргументами bShowConfirmMessage. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Implementation->CancelRecording(bShowConfirmMessage)
```

<a id="sym-907641"></a>

## UTakeRecorderSubsystem::ResetToPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 69 · function

```
void UTakeRecorderSubsystem::ResetToPendingTake()
```

Передаёт управление Implementation->ResetToPendingTake без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Implementation->ResetToPendingTake()
```

<a id="sym-907642"></a>

## UTakeRecorderSubsystem::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 74 · function

```
void UTakeRecorderSubsystem::ClearPendingTake()
```

Передаёт управление Implementation->ClearPendingTake без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Implementation->ClearPendingTake()
```

<a id="sym-907643"></a>

## UTakeRecorderSubsystem::GetPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 79 · function

```
UTakePreset * UTakeRecorderSubsystem::GetPendingTake() const
```

Возвращает результат Implementation->GetPendingTake без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Implementation->GetPendingTake()
```

<a id="sym-907644"></a>

## UTakeRecorderSubsystem::RevertChanges

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 84 · function

```
void UTakeRecorderSubsystem::RevertChanges()
```

Передаёт управление Implementation->RevertChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Implementation->RevertChanges()
```

<a id="sym-907645"></a>

## UTakeRecorderSubsystem::IsRecordingUsingExistingSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 89 · function

```
bool UTakeRecorderSubsystem::IsRecordingUsingExistingSequence() const
```

Возвращает результат Implementation->IsRecordingUsingExistingSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Implementation->IsRecordingUsingExistingSequence()
```

<a id="sym-907646"></a>

## UTakeRecorderSubsystem::AddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 94 · function

```
UTakeRecorderSource * UTakeRecorderSubsystem::AddSource(const TSubclassOf<UTakeRecorderSource> InSourceClass)
```

Возвращает результат Implementation->AddSource с аргументами InSourceClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Implementation->AddSource(InSourceClass)
```

<a id="sym-907647"></a>

## UTakeRecorderSubsystem::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 99 · function

```
void UTakeRecorderSubsystem::RemoveSource(UTakeRecorderSource * InSource)
```

Передаёт управление Implementation->RemoveSource с аргументами InSource. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Implementation->RemoveSource(InSource)
```

<a id="sym-907648"></a>

## UTakeRecorderSubsystem::ClearSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 104 · function

```
void UTakeRecorderSubsystem::ClearSources()
```

Передаёт управление Implementation->ClearSources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Implementation->ClearSources()
```

<a id="sym-907649"></a>

## UTakeRecorderSubsystem::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 109 · function

```
UTakeRecorderSources * UTakeRecorderSubsystem::GetSources() const
```

Возвращает результат Implementation->GetSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Implementation->GetSources()
```

<a id="sym-907650"></a>

## UTakeRecorderSubsystem::GetAllSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 114 · function

```
TArrayView<UTakeRecorderSource * const> UTakeRecorderSubsystem::GetAllSources() const
```

Возвращает результат Implementation->GetAllSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Implementation->GetAllSources()
```

<a id="sym-907651"></a>

## UTakeRecorderSubsystem::GetAllSourcesCopy

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 119 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderSubsystem::GetAllSourcesCopy() const
```

Возвращает результат Implementation->GetAllSourcesCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает Implementation->GetAllSourcesCopy()
```

<a id="sym-907652"></a>

## UTakeRecorderSubsystem::GetSourceByClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 124 · function

```
UTakeRecorderSource * UTakeRecorderSubsystem::GetSourceByClass(const TSubclassOf<UTakeRecorderSource> InSourceClass) const
```

Возвращает результат Implementation->GetSourceByClass с аргументами InSourceClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Implementation->GetSourceByClass(InSourceClass)
```

<a id="sym-907653"></a>

## UTakeRecorderSubsystem::AddSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 129 · function

```
void UTakeRecorderSubsystem::AddSourceForActor(AActor * InActor,bool bReduceKeys,bool bShowProgress)
```

Передаёт управление Implementation->AddSourceForActor с аргументами InActor, bReduceKeys, bShowProgress. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Implementation->AddSourceForActor(InActor, bReduceKeys, bShowProgress)
```

<a id="sym-907654"></a>

## UTakeRecorderSubsystem::RemoveActorFromSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 134 · function

```
void UTakeRecorderSubsystem::RemoveActorFromSources(AActor * InActor)
```

Передаёт управление Implementation->RemoveActorFromSources с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Implementation->RemoveActorFromSources(InActor)
```

<a id="sym-907655"></a>

## UTakeRecorderSubsystem::GetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 139 · function

```
AActor * UTakeRecorderSubsystem::GetSourceActor(UTakeRecorderSource * InSource) const
```

Возвращает результат Implementation->GetSourceActor с аргументами InSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Implementation->GetSourceActor(InSource)
```

<a id="sym-907656"></a>

## UTakeRecorderSubsystem::GetState

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 144 · function

```
ETakeRecorderState UTakeRecorderSubsystem::GetState() const
```

Возвращает результат Implementation->GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Implementation->GetState()
```

<a id="sym-907657"></a>

## UTakeRecorderSubsystem::SetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 149 · function

```
void UTakeRecorderSubsystem::SetTakeNumber(int32 InNewTakeNumber,bool bEmitChanged)
```

Передаёт управление Implementation->SetTakeNumber с аргументами InNewTakeNumber, bEmitChanged. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Implementation->SetTakeNumber(InNewTakeNumber, bEmitChanged)
```

<a id="sym-907658"></a>

## UTakeRecorderSubsystem::GetNextTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 154 · function

```
int32 UTakeRecorderSubsystem::GetNextTakeNumber(const FString & InSlate) const
```

Возвращает результат Implementation->GetNextTakeNumber с аргументами InSlate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Implementation->GetNextTakeNumber(InSlate)
```

<a id="sym-907659"></a>

## UTakeRecorderSubsystem::GetNumberOfTakes

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 159 · function

```
void UTakeRecorderSubsystem::GetNumberOfTakes(const FString & InSlate,int32 & OutMaxTake,int32 & OutNumTakes) const
```

Передаёт управление Implementation->GetNumberOfTakes с аргументами InSlate, OutMaxTake, OutNumTakes. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Implementation->GetNumberOfTakes(InSlate, OutMaxTake, OutNumTakes)
```

<a id="sym-907660"></a>

## UTakeRecorderSubsystem::IncrementTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 164 · function

```
void UTakeRecorderSubsystem::IncrementTakeNumber()
```

Передаёт управление Implementation->IncrementTakeNumber без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Implementation->IncrementTakeNumber()
```

<a id="sym-907661"></a>

## UTakeRecorderSubsystem::GetSlates

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 169 · function

```
TArray<FAssetData> UTakeRecorderSubsystem::GetSlates(FName InPackagePath) const
```

Возвращает результат Implementation->GetSlates с аргументами InPackagePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Implementation->GetSlates(InPackagePath)
```

<a id="sym-907662"></a>

## UTakeRecorderSubsystem::SetSlateName

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 174 · function

```
void UTakeRecorderSubsystem::SetSlateName(const FString & InSlateName,bool bEmitChanged)
```

Передаёт управление Implementation->SetSlateName с аргументами InSlateName, bEmitChanged. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Implementation->SetSlateName(InSlateName, bEmitChanged)
```

<a id="sym-907663"></a>

## UTakeRecorderSubsystem::MarkFrame

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 179 · function

```
bool UTakeRecorderSubsystem::MarkFrame()
```

Возвращает результат Implementation->MarkFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает Implementation->MarkFrame()
```

<a id="sym-907664"></a>

## UTakeRecorderSubsystem::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 184 · function

```
FFrameRate UTakeRecorderSubsystem::GetFrameRate() const
```

Возвращает результат Implementation->GetFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Implementation->GetFrameRate()
```

<a id="sym-907665"></a>

## UTakeRecorderSubsystem::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 189 · function

```
void UTakeRecorderSubsystem::SetFrameRate(FFrameRate InFrameRate)
```

Передаёт управление Implementation->SetFrameRate с аргументами InFrameRate. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Implementation->SetFrameRate(InFrameRate)
```

<a id="sym-907666"></a>

## UTakeRecorderSubsystem::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 194 · function

```
void UTakeRecorderSubsystem::SetFrameRateFromTimecode()
```

Передаёт управление Implementation->SetFrameRateFromTimecode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает Implementation->SetFrameRateFromTimecode()
```

<a id="sym-907667"></a>

## UTakeRecorderSubsystem::ImportPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 199 · function

```
void UTakeRecorderSubsystem::ImportPreset(const FAssetData & InPreset)
```

Передаёт управление Implementation->ImportPreset с аргументами InPreset. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает Implementation->ImportPreset(InPreset)
```

<a id="sym-907668"></a>

## UTakeRecorderSubsystem::IsReviewing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 204 · function

```
bool UTakeRecorderSubsystem::IsReviewing() const
```

Возвращает результат Implementation->IsReviewing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Implementation->IsReviewing()
```

<a id="sym-907669"></a>

## UTakeRecorderSubsystem::IsRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 209 · function

```
bool UTakeRecorderSubsystem::IsRecording() const
```

Возвращает результат Implementation->IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Implementation->IsRecording()
```

<a id="sym-907670"></a>

## UTakeRecorderSubsystem::TryGetSequenceCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 214 · function

```
bool UTakeRecorderSubsystem::TryGetSequenceCountdown(float & OutValue) const
```

Возвращает результат Implementation->TryGetSequenceCountdown с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает Implementation->TryGetSequenceCountdown(OutValue)
```

<a id="sym-907671"></a>

## UTakeRecorderSubsystem::SetSequenceCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 219 · function

```
void UTakeRecorderSubsystem::SetSequenceCountdown(float InSeconds)
```

Передаёт управление Implementation->SetSequenceCountdown с аргументами InSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает Implementation->SetSequenceCountdown(InSeconds)
```

<a id="sym-907672"></a>

## UTakeRecorderSubsystem::GetSourceRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 224 · function

```
TArray<UObject * > UTakeRecorderSubsystem::GetSourceRecordSettings(UTakeRecorderSource * InSource) const
```

Возвращает результат Implementation->GetSourceRecordSettings с аргументами InSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Implementation->GetSourceRecordSettings(InSource)
```

<a id="sym-907673"></a>

## UTakeRecorderSubsystem::GetGlobalRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 229 · function

```
FTakeRecorderParameters UTakeRecorderSubsystem::GetGlobalRecordSettings() const
```

Возвращает результат Implementation->GetGlobalRecordSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает Implementation->GetGlobalRecordSettings()
```

<a id="sym-907674"></a>

## UTakeRecorderSubsystem::SetGlobalRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 234 · function

```
void UTakeRecorderSubsystem::SetGlobalRecordSettings(const FTakeRecorderParameters & InParameters)
```

Передаёт управление Implementation->SetGlobalRecordSettings с аргументами InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает Implementation->SetGlobalRecordSettings(InParameters)
```

<a id="sym-907675"></a>

## UTakeRecorderSubsystem::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 239 · function

```
UTakeMetaData * UTakeRecorderSubsystem::GetTakeMetaData() const
```

Возвращает результат Implementation->GetTakeMetaData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает Implementation->GetTakeMetaData()
```

<a id="sym-907676"></a>

## UTakeRecorderSubsystem::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 244 · function

```
ULevelSequence * UTakeRecorderSubsystem::GetLevelSequence() const
```

Возвращает результат Implementation->GetLevelSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает Implementation->GetLevelSequence()
```

<a id="sym-907677"></a>

## UTakeRecorderSubsystem::GetSuppliedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 249 · function

```
ULevelSequence * UTakeRecorderSubsystem::GetSuppliedLevelSequence() const
```

Возвращает результат Implementation->GetSuppliedLevelSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает Implementation->GetSuppliedLevelSequence()
```

<a id="sym-907678"></a>

## UTakeRecorderSubsystem::GetRecordingLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 254 · function

```
ULevelSequence * UTakeRecorderSubsystem::GetRecordingLevelSequence() const
```

Возвращает результат Implementation->GetRecordingLevelSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает Implementation->GetRecordingLevelSequence()
```

<a id="sym-907679"></a>

## UTakeRecorderSubsystem::GetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 259 · function

```
ULevelSequence * UTakeRecorderSubsystem::GetRecordIntoLevelSequence() const
```

Возвращает результат Implementation->GetRecordIntoLevelSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает Implementation->GetRecordIntoLevelSequence()
```

<a id="sym-907680"></a>

## UTakeRecorderSubsystem::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 264 · function

```
ULevelSequence * UTakeRecorderSubsystem::GetLastRecordedLevelSequence() const
```

Возвращает результат Implementation->GetLastRecordedLevelSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает Implementation->GetLastRecordedLevelSequence()
```

<a id="sym-907681"></a>

## UTakeRecorderSubsystem::GetTransientPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 269 · function

```
UTakePreset * UTakeRecorderSubsystem::GetTransientPreset() const
```

Возвращает результат Implementation->GetTransientPreset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает Implementation->GetTransientPreset()
```

<a id="sym-907682"></a>

## UTakeRecorderSubsystem::GetTakeRecorderMode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 274 · function

```
ETakeRecorderMode UTakeRecorderSubsystem::GetTakeRecorderMode() const
```

Возвращает результат Implementation->GetTakeRecorderMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает Implementation->GetTakeRecorderMode()
```

<a id="sym-907683"></a>

## UTakeRecorderSubsystem::GetNamingTokensData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 279 · function

```
UTakeRecorderNamingTokensData * UTakeRecorderSubsystem::GetNamingTokensData() const
```

Возвращает результат Implementation->GetNamingTokensData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает Implementation->GetNamingTokensData()
```

<a id="sym-907684"></a>

## UTakeRecorderSubsystem::HasPendingChanges

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 284 · function

```
bool UTakeRecorderSubsystem::HasPendingChanges() const
```

Возвращает результат Implementation->HasPendingChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает Implementation->HasPendingChanges()
```

<a id="sym-907685"></a>

## UTakeRecorderSubsystem::GetPresetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 289 · function

```
UClass * UTakeRecorderSubsystem::GetPresetTargetRecordClass() const
```

Возвращает результат Implementation->GetPresetTargetRecordClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает Implementation->GetPresetTargetRecordClass()
```

<a id="sym-907686"></a>

## UTakeRecorderSubsystem::SetPresetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 294 · function

```
void UTakeRecorderSubsystem::SetPresetTargetRecordClass(const TSubclassOf<ULevelSequence> InClass)
```

Передаёт управление Implementation->SetPresetTargetRecordClass с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает Implementation->SetPresetTargetRecordClass(InClass)
```

<a id="sym-907687"></a>

## UTakeRecorderSubsystem::GetAdditionalSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 299 · function

```
UObject * UTakeRecorderSubsystem::GetAdditionalSettings(TSubclassOf<UObject> SettingsType)
```

AST · строки 299–313

```
301 Если (SettingsType)
303   Объявляет — const TArray<TWeakObjectPtr<UObject>> AdditionalSettingsObjects = GetMutableDefault<UTakeRecorderProjectSettings>()->AdditionalSettings;
304   Перебор — for (const TWeakObjectPtr<UObject>& AdditionalSettingsObject : AdditionalSettingsObjects)
306     Если (AdditionalSettingsObject.IsValid() && AdditionalSettingsObject->GetClass() == SettingsType)
308       Возвращает AdditionalSettingsObject.Get()
312 Возвращает nullptr
```

<a id="sym-907688"></a>

## UTakeRecorderSubsystem::GetOnRecordingPreInitializedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 315 · function

```
FOnTakeRecordingInitialized & UTakeRecorderSubsystem::GetOnRecordingPreInitializedEvent()
```

Границы Ctags · строки 315–318

```
317 Возвращает OnRecordingPreInitializeEvent
```

<a id="sym-907689"></a>

## UTakeRecorderSubsystem::GetOnRecordingInitializedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 320 · function

```
FOnTakeRecordingInitialized & UTakeRecorderSubsystem::GetOnRecordingInitializedEvent()
```

Границы Ctags · строки 320–323

```
322 Возвращает ORecordingInitializedEvent
```

<a id="sym-907690"></a>

## UTakeRecorderSubsystem::GetOnRecordingStartedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 325 · function

```
FOnTakeRecordingStarted & UTakeRecorderSubsystem::GetOnRecordingStartedEvent()
```

Границы Ctags · строки 325–328

```
327 Возвращает OnRecordingStartedEvent
```

<a id="sym-907691"></a>

## UTakeRecorderSubsystem::GetOnRecordingStoppedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 330 · function

```
FOnTakeRecordingStopped & UTakeRecorderSubsystem::GetOnRecordingStoppedEvent()
```

Границы Ctags · строки 330–333

```
332 Возвращает OnRecordingStoppedEvent
```

<a id="sym-907692"></a>

## UTakeRecorderSubsystem::GetOnRecordingFinishedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 335 · function

```
FOnTakeRecordingFinished & UTakeRecorderSubsystem::GetOnRecordingFinishedEvent()
```

Границы Ctags · строки 335–338

```
337 Возвращает OnRecordingFinishedEvent
```

<a id="sym-907693"></a>

## UTakeRecorderSubsystem::GetOnRecordingCancelledEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 340 · function

```
FOnTakeRecordingCancelled & UTakeRecorderSubsystem::GetOnRecordingCancelledEvent()
```

Границы Ctags · строки 340–343

```
342 Возвращает OnRecordingCancelledEvent
```

<a id="sym-907694"></a>

## UTakeRecorderSubsystem::GetOnRecordingSourceAddedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 345 · function

```
UTakeRecorderSources::FOnSourceAdded & UTakeRecorderSubsystem::GetOnRecordingSourceAddedEvent()
```

Границы Ctags · строки 345–348

```
347 Возвращает OnRecordingSourceAddedEvent
```

<a id="sym-907695"></a>

## UTakeRecorderSubsystem::GetOnRecordingSourceRemovedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 350 · function

```
UTakeRecorderSources::FOnSourceRemoved & UTakeRecorderSubsystem::GetOnRecordingSourceRemovedEvent()
```

Границы Ctags · строки 350–353

```
352 Возвращает OnRecordingSourceRemovedEvent
```

<a id="sym-907696"></a>

## UTakeRecorderSubsystem::GetOnRecordingSourceModifiedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 355 · function

```
UTakeRecorderSources::FOnSourceModified & UTakeRecorderSubsystem::GetOnRecordingSourceModifiedEvent()
```

Границы Ctags · строки 355–358

```
357 Возвращает OnRecordingSourceModifiedEvent
```

<a id="sym-907697"></a>

## UTakeRecorderSubsystem::GetOnPendingTakeClearedEvent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystem.cpp, строка 360 · function

```
FOnPendingTakeCleared & UTakeRecorderSubsystem::GetOnPendingTakeClearedEvent()
```

Границы Ctags · строки 360–363

```
362 Возвращает OnPendingTakeClearedEvent
```

<a id="sym-907698"></a>

## UTakeRecorderSubsystemImplementation::GetTickableTickType

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 44 · function

```
ETickableTickType UTakeRecorderSubsystemImplementation::GetTickableTickType() const
```

AST · строки 44–48

```
47 Возвращает ETickableTickType::Never
```

<a id="sym-907699"></a>

## UTakeRecorderSubsystemImplementation::GetTickableGameObjectWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 50 · function

```
UWorld * UTakeRecorderSubsystemImplementation::GetTickableGameObjectWorld() const
```

Возвращает результат FTickableGameObject::GetTickableGameObjectWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FTickableGameObject::GetTickableGameObjectWorld()
```

<a id="sym-907700"></a>

## UTakeRecorderSubsystemImplementation::IsTickable

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 55 · function

```
bool UTakeRecorderSubsystemImplementation::IsTickable() const
```

AST · строки 55–58

```
57 Возвращает bHasTargetSequenceBeenSet
```

<a id="sym-907701"></a>

## UTakeRecorderSubsystemImplementation::IsTickableWhenPaused

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 60 · function

```
bool UTakeRecorderSubsystemImplementation::IsTickableWhenPaused() const
```

Возвращает результат FTickableGameObject::IsTickableWhenPaused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FTickableGameObject::IsTickableWhenPaused()
```

<a id="sym-907702"></a>

## UTakeRecorderSubsystemImplementation::IsTickableInEditor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 65 · function

```
bool UTakeRecorderSubsystemImplementation::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–68

```
67 Возвращает true
```

<a id="sym-907703"></a>

## UTakeRecorderSubsystemImplementation::Tick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 70 · function

```
void UTakeRecorderSubsystemImplementation::Tick(float DeltaTime)
```

Передаёт управление CacheMetaData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает CacheMetaData()
```

<a id="sym-907704"></a>

## UTakeRecorderSubsystemImplementation::GetStatId

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 75 · function

```
TStatId UTakeRecorderSubsystemImplementation::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UTakeRecorderSubsystemImplementation, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UTakeRecorderSubsystemImplementation, STATGROUP_Tickables)
```

<a id="sym-907705"></a>

## UTakeRecorderSubsystemImplementation::InitializeImplementation

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 80 · function

```
void UTakeRecorderSubsystemImplementation::InitializeImplementation(UTakeRecorderSubsystem * OwningSubsystem)
```

AST · строки 80–103

```
82 Вызывает check(OwningSubsystem)
83 Записывает в OwningSubsystemWeakPtr значение OwningSubsystem
85 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
86 Записывает в OnAssetRegistryFilesLoadedHandle значение AssetRegistryModule.Get().OnFilesLoaded().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnAssetRegistryFilesLoaded)
87 Записывает в OnRecordingInitializedHandle значение UTakeRecorder::OnRecordingInitialized().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnRecordingInitialized)
89 Вызывает UTakeRecorderSources::OnSourceAdded().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnSourceAdded)
90 Вызывает UTakeRecorderSources::OnSourceRemoved().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnSourceRemoved)
91 Вызывает UTakeRecorderSources::OnSourceModified().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnSourceModified)
93 Вызывает UTakeMetaData::OnTakeSlateChanged().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnTakeSlateChanged)
94 Вызывает UTakeMetaData::OnTakeNumberChanged().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnTakeNumberChanged)
96 Записывает в NamingTokensData значение NewObject<UTakeRecorderNamingTokensData>()
97 Вызывает NamingTokensData->SetFlags(RF_Transactional)
99 Вызывает BindToNamingTokenEvents()
102 Вызывает UTakePresetSettings::Get()->OnSettingsChanged().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnTakePresetSettingsChanged)
```

<a id="sym-907706"></a>

## UTakeRecorderSubsystemImplementation::DeinitializeImplementation

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 105 · function

```
void UTakeRecorderSubsystemImplementation::DeinitializeImplementation()
```

AST · строки 105–142

```
107 Вызывает UTakeRecorder::OnRecordingInitialized().Remove(OnRecordingInitializedHandle)
109 Вызывает UTakeRecorderSources::OnSourceAdded().RemoveAll(this)
110 Вызывает UTakeRecorderSources::OnSourceRemoved().RemoveAll(this)
111 Вызывает UTakeRecorderSources::OnSourceModified().RemoveAll(this)
113 Вызывает UTakeMetaData::OnTakeSlateChanged().RemoveAll(this)
114 Вызывает UTakeMetaData::OnTakeNumberChanged().RemoveAll(this)
116 Вызывает UTakePresetSettings::Get()->OnSettingsChanged().RemoveAll(this)
118 Ветка препроцессора — #if WITH_EDITOR
119   Вызывает FEditorDelegates::OnPreForceDeleteObjects.Remove(OnPreForceDeleteObjectsHandle)
120   Вызывает OnPreForceDeleteObjectsHandle.Reset()
123 Если (const FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
125   Если (IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet())
127     Вызывает AssetRegistry->OnFilesLoaded().Remove(OnAssetRegistryFilesLoadedHandle)
131 Если (ITakeRecorderModule::IsAvailable())
133   Вызывает ITakeRecorderModule::Get().GetLastLevelSequenceProvider().Unbind()
136 Вызывает UnbindNamingTokensEvents()
138 Записывает в bHasTargetSequenceBeenSet значение false
139 Вызывает SetTickableTickType(ETickableTickType::Never)
141 Вызывает OwningSubsystemWeakPtr.Reset()
```

<a id="sym-907707"></a>

## UTakeRecorderSubsystemImplementation::SetTargetSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 144 · function

```
void UTakeRecorderSubsystemImplementation::SetTargetSequence(const FTakeRecorderSequenceParameters & InData)
```

AST · строки 144–223

```
146 Записывает в TargetSequenceData значение InData
148 Объявляет — ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
149 Вызывает TakeRecorderModule.GetLastLevelSequenceProvider().Unbind()
150 Вызывает TakeRecorderModule.GetLastLevelSequenceProvider().BindUObject(this, &UTakeRecorderSubsystemImplementation::SetLastLevelSequence)
153 Если (const UTakeRecorder* ActiveRecorder = UTakeRecorder::GetActiveRecorder())
155   Записывает в RecordingLevelSequence значение ActiveRecorder->GetSequence()
157 Иначе
159   Записывает в RecordingLevelSequence значение nullptr
162 Записывает в TransientPreset значение AllocateTransientPreset()
164 Записывает в bRecordingUsingExistingSequence значение false
169 Если (InData.BasePreset)
171   Вызывает TransientPreset->CopyFrom(InData.BasePreset)
173 Иначе
173   Если (InData.BaseSequence)
175     Записывает в bRecordingUsingExistingSequence значение true
176     Вызывает TransientPreset->CopyFrom(InData.BaseSequence)
178     Объявляет — ULevelSequence* LevelSequence = TransientPreset->GetLevelSequence();
179     Вызывает ITakeRecorderSourcesManager::GetChecked().CopySources(InData.BaseSequence, LevelSequence)
181     Ветка препроцессора — #if WITH_EDITOR
182       Если (LevelSequence)
184         Вызывает LevelSequence->GetMovieScene()->SetReadOnly(false)
187       Если (UTakeMetaData* TakeMetaDataLevelSequence = LevelSequence ? LevelSequence->FindMetaData<UTakeMetaData>() : nullptr)
189         Вызывает TakeMetaDataLevelSequence->Unlock()
190         Вызывает TakeMetaDataLevelSequence->SetTimestamp(FDateTime(0))
194   Иначе
194     Если (InData.RecordIntoSequence)
196       Записывает в bRecordingUsingExistingSequence значение true
197       Вызывает SetRecordIntoLevelSequence(InData.RecordIntoSequence)
199     Иначе
199       Если (InData.SequenceToView)
201         Записывает в SuppliedLevelSequence значение InData.SequenceToView
202         Записывает в RecordIntoLevelSequence значение nullptr
205 Записывает в bAutoApplyTakeNumber значение true
207 Вызывает CacheMetaData()
209 Если (TakeMetaData && !TakeMetaData->IsLocked())
211   Объявляет — const int32 NextTakeNumber = GetNextTakeNumber(TakeMetaData->GetSlate());
212   Если (NextTakeNumber != TakeMetaData->GetTakeNumber())
214     Вызывает TakeMetaData->SetTakeNumber(NextTakeNumber)
219 Вызывает TransientPreset->GetOutermost()->SetDirtyFlag(false)
221 Записывает в bHasTargetSequenceBeenSet значение true
222 Вызывает SetTickableTickType(ETickableTickType::Conditional)
```

<a id="sym-907708"></a>

## UTakeRecorderSubsystemImplementation::SetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 225 · function

```
void UTakeRecorderSubsystemImplementation::SetRecordIntoLevelSequence(ULevelSequence * LevelSequence)
```

AST · строки 225–247

```
227 Записывает в SuppliedLevelSequence значение nullptr
228 Записывает в RecordIntoLevelSequence значение LevelSequence
230 Ветка препроцессора — #if WITH_EDITOR
231   Если (RecordIntoLevelSequence)
233     Вызывает RecordIntoLevelSequence->GetMovieScene()->SetReadOnly(false)
236   Если (UTakeMetaData* LocalTakeMetaData = RecordIntoLevelSequence ? RecordIntoLevelSequence->FindOrAddMetaData<UTakeMetaData>() : nullptr)
239     Вызывает LocalTakeMetaData->Unlock()
240     Вызывает LocalTakeMetaData->SetTimestamp(FDateTime(0))
241     Вызывает LocalTakeMetaData->SetSlate(LevelSequence->GetName())
242     Вызывает LocalTakeMetaData->SetTakeNumber(0)
243     Вызывает LocalTakeMetaData->SetFrameRate(LevelSequence->GetMovieScene()->GetDisplayRate())
244     Вызывает LocalTakeMetaData->SetFrameRateFromTimecode(false)
```

<a id="sym-907709"></a>

## UTakeRecorderSubsystemImplementation::CanReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 249 · function

```
bool UTakeRecorderSubsystemImplementation::CanReviewLastRecording() const
```

AST · строки 249–263

```
251 Если (GetSuppliedLevelSequence() != nullptr)
253   Возвращает false
255 Объявляет — ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
256 Объявляет — FCanReviewLastRecordedLevelSequence& CanReview = TakeRecorderModule.GetCanReviewLastRecordedLevelSequenceDelegate();
257 Если (CanReview.IsBound())
259   Возвращает CanReview.Execute()
262 Возвращает true
```

<a id="sym-907710"></a>

## UTakeRecorderSubsystemImplementation::ReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 265 · function

```
bool UTakeRecorderSubsystemImplementation::ReviewLastRecording()
```

AST · строки 265–274

```
267 Если (LastRecordedLevelSequence.IsValid())
269   Записывает в SuppliedLevelSequence значение LastRecordedLevelSequence.Get()
270   Возвращает true
273 Возвращает false
```

<a id="sym-907711"></a>

## UTakeRecorderSubsystemImplementation::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 276 · function

```
bool UTakeRecorderSubsystemImplementation::StartRecording(bool bOpenSequencer,bool bShowErrorMessage)
```

AST · строки 276–344

```
278 Объявляет — static bool bStartedRecording = false;
280 Если (bStartedRecording || IsReviewing() /** Shouldn't be starting a recording if we are reviewing. */)
282   Возвращает false
285 Если (!GIsEditor)
288   Записывает в bOpenSequencer значение false
291 Объявляет — TGuardValue<bool> ReentrantGuard(bStartedRecording, true);
293 Объявляет — ULevelSequence* LevelSequence = GetLevelSequence();
294 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindSources(LevelSequence);
296 Если (LevelSequence && Sources)
298   Объявляет — FTakeRecorderParameters Parameters;
299   Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
300   Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
301   Записывает в Parameters.TakeRecorderMode значение GetTakeRecorderMode()
302   Записывает в Parameters.StartFrame значение LevelSequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue()
303   Записывает в Parameters.bOpenSequencer значение bOpenSequencer
305   Объявляет — FText ErrorText = LOCTEXT("UnknownError", "An unknown error occurred when trying to start recording");
307   Ветка препроцессора — #if WITH_EDITOR
308     Если (GIsEditor)
310       Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LevelSequence, false);
311       Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
313       Если (LevelSequenceEditor && LevelSequenceEditor->GetSequencer())
317         Если (!Parameters.User.bResetPlayhead)
319           Записывает в Parameters.StartFrame значение LevelSequenceEditor->GetSequencer()->GetLocalTime().Time.FrameNumber
325   Объявляет — UTakeRecorder* NewRecorder = NewObject<UTakeRecorder>(GetTransientPackage(), NAME_None, RF_Transient);
327   Если (!NewRecorder->Initialize(LevelSequence, Sources, TakeMetaData, Parameters, &ErrorText))
329     Если (bShowErrorMessage && ensure(!ErrorText.IsEmpty()))
331       Объявляет — FNotificationInfo Info(ErrorText);
332       Записывает в Info.ExpireDuration значение 5.0f
333       Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
335     Возвращает false
338   Вызывает OnRecordingStarted(NewRecorder)
340   Возвращает true
343 Возвращает false
```

<a id="sym-907712"></a>

## UTakeRecorderSubsystemImplementation::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 346 · function

```
void UTakeRecorderSubsystemImplementation::StopRecording()
```

AST · строки 346–352

```
348 Если (UTakeRecorder* CurrentRecording = UTakeRecorder::GetActiveRecorder())
350   Вызывает CurrentRecording->Stop()
```

<a id="sym-907713"></a>

## UTakeRecorderSubsystemImplementation::CancelRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 354 · function

```
void UTakeRecorderSubsystemImplementation::CancelRecording(bool bShowConfirmMessage)
```

AST с фрагментами · строки 354–389

```
356 Если (UTakeRecorder* CurrentRecording = UTakeRecorder::GetActiveRecorder())
358   Объявляет — auto DoCancel = [](const TWeakObjectPtr<UTakeRecorder>& WeakRecording) { if (WeakRecording.IsValid()) { WeakRecording.Get()->Cancel(); } };
366   Ветка препроцессора — #if WITH_EDITOR
367     Если (bShowConfirmMessage)
369       Объявляет — const TSharedRef<SMessageDialog> ConfirmDialog = SNew(SMessageDialog) .Title(FText(LOCTEXT("ConfirmCancelRecordingTitle", "Cancel Recording?"))) .Message(LOCTEXT("ConfirmCancelRecording", "Are you sure you want to cancel the current recording?")) .Buttons({ SCustomDialog::FButton(LOCTEXT("Yes", "Yes"), FSimpleDelegate::CreateLambda([DoCancel, WeakRecording = TWeakObjectPtr<UTakeRecorder>(CurrentRecording)]() { DoCancel(WeakRecording); })), SCustomDialog::FButton(LOCTEXT("No", "No")) });
381       Вызывает ConfirmDialog->Show()
383     Фрагмент с неоднозначным синтаксисом — else
386   Вызывает DoCancel(TWeakObjectPtr<UTakeRecorder>(CurrentRecording))
```

<a id="sym-907714"></a>

## UTakeRecorderSubsystemImplementation::CancelRecording::__anon0974df740102

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 359 · function

```
UTakeRecorderSubsystemImplementation::CancelRecording::__anon0974df740102(const TWeakObjectPtr<UTakeRecorder>& WeakRecording)
```

Лямбда AST · строки 359–364

```
358 Захват лямбды — []
360 Если (WeakRecording.IsValid())
362   Вызывает WeakRecording.Get()->Cancel()
```

<a id="sym-907715"></a>

## UTakeRecorderSubsystemImplementation::CancelRecording::__anon0974df740202

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 374 · function

```
UTakeRecorderSubsystemImplementation::CancelRecording::__anon0974df740202()
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [DoCancel, WeakRecording = TWeakObjectPtr<UTakeRecorder>(CurrentRecording)]
375 Вызывает DoCancel(WeakRecording)
```

<a id="sym-907716"></a>

## UTakeRecorderSubsystemImplementation::ResetToPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 391 · function

```
void UTakeRecorderSubsystemImplementation::ResetToPendingTake()
```

AST · строки 391–405

```
393 Если (IsReviewing())
395   Записывает в LastRecordedLevelSequence значение SuppliedLevelSequence
401 Записывает в SuppliedLevelSequence значение nullptr
402 Записывает в RecordIntoLevelSequence значение nullptr
404 Записывает в TransientPreset значение AllocateTransientPreset()
```

<a id="sym-907717"></a>

## UTakeRecorderSubsystemImplementation::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 407 · function

```
void UTakeRecorderSubsystemImplementation::ClearPendingTake()
```

AST · строки 407–441

```
409 Записывает в bRecordingUsingExistingSequence значение false
411 Если (IsReviewing())
413   Записывает в LastRecordedLevelSequence значение SuppliedLevelSequence
416 Объявляет — UTakeRecorderSources* BaseSources = nullptr;
418 Если (const ULevelSequence* CurrentLevelSequence = GetLevelSequence())
420   Записывает в BaseSources значение ITakeRecorderSourcesManager::GetChecked().FindSources(CurrentLevelSequence)
423 Записывает в SuppliedLevelSequence значение nullptr
424 Записывает в RecordIntoLevelSequence значение nullptr
426 Ветка препроцессора — #if WITH_EDITOR
427   Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearPendingTake_Transaction", "Clear Pending Take"));
430 Вызывает TransientPreset->Modify()
431 Вызывает TransientPreset->CreateLevelSequence()
433 Объявляет — ULevelSequence* LevelSequence = TransientPreset->GetLevelSequence();
434 Если (LevelSequence && BaseSources)
436   Вызывает LevelSequence->CopyMetaData(BaseSources)
439 Вызывает WITH_OWNING_SUBSYSTEM(GetOnPendingTakeClearedEvent().Broadcast())
440 Вызывает WITH_OWNING_SUBSYSTEM(PendingTakeCleared.Broadcast())
```

<a id="sym-907718"></a>

## UTakeRecorderSubsystemImplementation::GetPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 443 · function

```
UTakePreset * UTakeRecorderSubsystemImplementation::GetPendingTake() const
```

AST · строки 443–447

```
445 Объявляет — const ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
446 Возвращает TakeRecorderModule.GetPendingTake()
```

<a id="sym-907719"></a>

## UTakeRecorderSubsystemImplementation::RevertChanges

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 449 · function

```
void UTakeRecorderSubsystemImplementation::RevertChanges()
```

AST · строки 449–460

```
451 Объявляет — UTakePreset* PresetOrigin = GetTakeMetaData()->GetPresetOrigin();
453 Ветка препроцессора — #if WITH_EDITOR
454   Объявляет — FScopedTransaction Transaction(LOCTEXT("RevertChanges_Transaction", "Revert Changes"));
457 Вызывает TransientPreset->Modify()
458 Вызывает TransientPreset->CopyFrom(PresetOrigin)
459 Вызывает TransientPreset->GetOutermost()->SetDirtyFlag(false)
```

<a id="sym-907720"></a>

## UTakeRecorderSubsystemImplementation::IsRecordingUsingExistingSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 462 · function

```
bool UTakeRecorderSubsystemImplementation::IsRecordingUsingExistingSequence() const
```

AST · строки 462–465

```
464 Возвращает GetTakeRecorderMode() == ETakeRecorderMode::RecordIntoSequence || bRecordingUsingExistingSequence
```

<a id="sym-907721"></a>

## UTakeRecorderSubsystemImplementation::AddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 467 · function

```
UTakeRecorderSource * UTakeRecorderSubsystemImplementation::AddSource(const TSubclassOf<UTakeRecorderSource> InSourceClass)
```

AST · строки 467–482

```
469 Объявляет — UTakeRecorderSources* Sources = GetSources();
471 Если (*InSourceClass && Sources)
473   Ветка препроцессора — #if WITH_EDITOR
474     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddNewSource_Transaction", "Add New {0} Source"), InSourceClass->GetDisplayNameText()));
476   Вызывает Sources->Modify()
478   Возвращает Sources->AddSource(InSourceClass)
481 Возвращает nullptr
```

<a id="sym-907722"></a>

## UTakeRecorderSubsystemImplementation::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 484 · function

```
void UTakeRecorderSubsystemImplementation::RemoveSource(UTakeRecorderSource * InSource)
```

AST · строки 484–495

```
486 Объявляет — UTakeRecorderSources* Sources = GetSources();
487 Если (Sources && InSource)
489   Ветка препроцессора — #if WITH_EDITOR
490     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveSource_Transaction", "Remove {0} Source"), InSource->GetDisplayText()));
492   Вызывает Sources->Modify()
493   Вызывает Sources->RemoveSource(InSource)
```

<a id="sym-907723"></a>

## UTakeRecorderSubsystemImplementation::ClearSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 497 · function

```
void UTakeRecorderSubsystemImplementation::ClearSources()
```

AST · строки 497–510

```
499 Если (UTakeRecorderSources* Sources = GetSources())
501   Ветка препроцессора — #if WITH_EDITOR
502     Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearSources_Transaction", "Clear Sources"));
504   Вызывает Sources->Modify()
505   Перебор — for (UTakeRecorderSource* Source : Sources->GetSourcesCopy())
507     Вызывает Sources->RemoveSource(Source)
```

<a id="sym-907724"></a>

## UTakeRecorderSubsystemImplementation::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 512 · function

```
UTakeRecorderSources * UTakeRecorderSubsystemImplementation::GetSources() const
```

AST · строки 512–516

```
514 Объявляет — ULevelSequence* LevelSequence = GetLevelSequence();
515 Возвращает ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(LevelSequence)
```

<a id="sym-907725"></a>

## UTakeRecorderSubsystemImplementation::GetAllSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 518 · function

```
TArrayView<UTakeRecorderSource * const> UTakeRecorderSubsystemImplementation::GetAllSources() const
```

AST · строки 518–526

```
520 Если (const UTakeRecorderSources* Sources = GetSources())
522   Возвращает Sources->GetSources()
525 Возвращает {}
```

<a id="sym-907726"></a>

## UTakeRecorderSubsystemImplementation::GetAllSourcesCopy

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 528 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderSubsystemImplementation::GetAllSourcesCopy() const
```

AST · строки 528–531

```
530 Возвращает TArray<UTakeRecorderSource*>(GetAllSources())
```

<a id="sym-907727"></a>

## UTakeRecorderSubsystemImplementation::GetSourceByClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 533 · function

```
UTakeRecorderSource * UTakeRecorderSubsystemImplementation::GetSourceByClass(const TSubclassOf<UTakeRecorderSource> InSourceClass) const
```

AST · строки 533–545

```
535 Объявляет — const TArrayView<UTakeRecorderSource* const> Sources = GetAllSources();
536 Перебор — for (UTakeRecorderSource* Source : Sources)
538   Если (Source->IsA(InSourceClass))
540     Возвращает Source
544 Возвращает nullptr
```

<a id="sym-907728"></a>

## UTakeRecorderSubsystemImplementation::AddSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 547 · function

```
void UTakeRecorderSubsystemImplementation::AddSourceForActor(AActor * InActor,bool bReduceKeys,bool bShowProgress)
```

AST · строки 547–554

```
549 Если (UTakeRecorderSources* Sources = GetSources())
551   Объявляет — ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
552   Вызывает TakeRecorderModule.GetSourcesExtensionData().OnAddActorSource.ExecuteIfBound(Sources, { InActor }, bReduceKeys, bShowProgress)
```

<a id="sym-907729"></a>

## UTakeRecorderSubsystemImplementation::RemoveActorFromSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 556 · function

```
void UTakeRecorderSubsystemImplementation::RemoveActorFromSources(AActor * InActor)
```

AST · строки 556–563

```
558 Если (UTakeRecorderSources* Sources = GetSources())
560   Объявляет — ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
561   Вызывает TakeRecorderModule.GetSourcesExtensionData().OnRemoveActorSource.ExecuteIfBound(Sources, { InActor })
```

<a id="sym-907730"></a>

## UTakeRecorderSubsystemImplementation::GetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 565 · function

```
AActor * UTakeRecorderSubsystemImplementation::GetSourceActor(UTakeRecorderSource * InSource) const
```

AST · строки 565–574

```
567 Объявляет — ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
568 Если (TakeRecorderModule.GetSourcesExtensionData().OnGetSourceActor.IsBound())
570   Возвращает TakeRecorderModule.GetSourcesExtensionData().OnGetSourceActor.Execute(InSource)
573 Возвращает nullptr
```

<a id="sym-907731"></a>

## UTakeRecorderSubsystemImplementation::GetState

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 576 · function

```
ETakeRecorderState UTakeRecorderSubsystemImplementation::GetState() const
```

AST · строки 576–584

```
578 Если (const UTakeRecorder* Recorder = UTakeRecorder::GetActiveRecorder())
580   Возвращает Recorder->GetState()
583 Возвращает ETakeRecorderState::PreInitialization
```

<a id="sym-907732"></a>

## UTakeRecorderSubsystemImplementation::SetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 586 · function

```
void UTakeRecorderSubsystemImplementation::SetTakeNumber(int32 InNewTakeNumber,bool bEmitChanged)
```

AST · строки 586–597

```
588 Если (TakeMetaData)
590   Ветка препроцессора — #if WITH_EDITOR
591     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetTake_Transaction", "Set Take Number"));
593   Вызывает TakeMetaData->Modify()
594   Вызывает TakeMetaData->SetTakeNumber(InNewTakeNumber, bEmitChanged)
595   Записывает в bAutoApplyTakeNumber значение false
```

<a id="sym-907733"></a>

## UTakeRecorderSubsystemImplementation::GetNextTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 599 · function

```
int32 UTakeRecorderSubsystemImplementation::GetNextTakeNumber(const FString & InSlate) const
```

Возвращает результат UTakesCoreBlueprintLibrary::ComputeNextTakeNumber с аргументами InSlate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает UTakesCoreBlueprintLibrary::ComputeNextTakeNumber(InSlate)
```

<a id="sym-907734"></a>

## UTakeRecorderSubsystemImplementation::GetNumberOfTakes

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 604 · function

```
void UTakeRecorderSubsystemImplementation::GetNumberOfTakes(const FString & InSlate,int32 & OutMaxTake,int32 & OutNumTakes) const
```

AST · строки 604–623

```
606 Объявляет — int32 MaxTake = 0;
608 Объявляет — TArray<FAssetData> Takes = UTakesCoreBlueprintLibrary::FindTakes(InSlate);
610 Перебор — for (const FAssetData& Asset : Takes)
612   Объявляет — FAssetDataTagMapSharedView::FFindTagResult TakeNumberTag = Asset.TagsAndValues.FindTag(UTakeMetaData::AssetRegistryTag_TakeNumber);
614   Объявляет — int32 ThisTakeNumber = 0;
615   Если (TakeNumberTag.IsSet() && LexTryParseString(ThisTakeNumber, *TakeNumberTag.GetValue()))
617     Записывает в MaxTake значение FMath::Max(MaxTake, ThisTakeNumber)
621 Записывает в OutMaxTake значение MaxTake
622 Записывает в OutNumTakes значение Takes.Num()
```

<a id="sym-907735"></a>

## UTakeRecorderSubsystemImplementation::IncrementTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 625 · function

```
void UTakeRecorderSubsystemImplementation::IncrementTakeNumber()
```

AST · строки 625–652

```
627 Если (TransientTakeMetaData)
630   Объявляет — int32 NextTakeNumber = GetNextTakeNumber(TransientTakeMetaData->GetSlate());
632   Если (TransientTakeMetaData->GetTakeNumber() != NextTakeNumber)
634     Вызывает TransientTakeMetaData->SetTakeNumber(NextTakeNumber)
640 Если (const ULevelSequence* LevelSequence = TransientPreset ? TransientPreset->GetLevelSequence() : nullptr)
642   Ветка препроцессора — #if WITH_EDITOR
643     Если (UTakeMetaData* MetaData = LevelSequence->FindMetaData<UTakeMetaData>())
645       Объявляет — const int32 NextTakeNumber = GetNextTakeNumber(MetaData->GetSlate());
646       Вызывает MetaData->SetTakeNumber(NextTakeNumber)
651 Записывает в bAutoApplyTakeNumber значение true
```

<a id="sym-907736"></a>

## UTakeRecorderSubsystemImplementation::GetSlates

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 654 · function

```
TArray<FAssetData> UTakeRecorderSubsystemImplementation::GetSlates(FName InPackagePath) const
```

AST · строки 654–672

```
656 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
658 Объявляет — FARFilter Filter;
659 Вызывает Filter.ClassPaths.Add(ULevelSequence::StaticClass()->GetClassPathName())
660 Записывает в Filter.bRecursiveClasses значение true
661 Вызывает Filter.TagsAndValues.Add(UTakeMetaData::AssetRegistryTag_Slate)
662 Если (!InPackagePath.IsNone())
664   Вызывает Filter.PackagePaths.Add(InPackagePath)
665   Записывает в Filter.bRecursivePaths значение true
668 Объявляет — TArray<FAssetData> AllAssets;
669 Вызывает AssetRegistry.GetAssets(Filter, AllAssets)
671 Возвращает AllAssets
```

<a id="sym-907737"></a>

## UTakeRecorderSubsystemImplementation::SetSlateName

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 674 · function

```
void UTakeRecorderSubsystemImplementation::SetSlateName(const FString & InSlateName,bool bEmitChanged)
```

AST · строки 674–692

```
676 Если (TakeMetaData && TakeMetaData->GetSlate() != InSlateName)
678   Ветка препроцессора — #if WITH_EDITOR
679     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetSlate_Transaction", "Set Take Slate"));
681   Вызывает TakeMetaData->Modify()
683   Вызывает TakeMetaData->SetSlate(InSlateName, bEmitChanged)
686   Объявляет — const int32 NextTakeNumber = GetNextTakeNumber(TakeMetaData->GetSlate());
687   Если (NextTakeNumber != TakeMetaData->GetTakeNumber())
689     Вызывает TakeMetaData->SetTakeNumber(NextTakeNumber, bEmitChanged)
```

<a id="sym-907738"></a>

## UTakeRecorderSubsystemImplementation::MarkFrame

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 694 · function

```
bool UTakeRecorderSubsystemImplementation::MarkFrame()
```

AST · строки 694–742

```
696 Если (UTakeRecorderBlueprintLibrary::IsRecording() && TakeMetaData)
698   Объявляет — const FFrameRate FrameRate = TakeMetaData->GetFrameRate();
700   Объявляет — const FTimespan RecordingDuration = FDateTime::UtcNow() - TakeMetaData->GetTimestamp();
702   Объявляет — const FFrameNumber ElapsedFrame = FFrameNumber(static_cast<int32>(FrameRate.AsDecimal() * RecordingDuration.GetTotalSeconds()));
704   Объявляет — const ULevelSequence* LevelSequence = GetLevelSequence();
705   Если (!LevelSequence)
707     Возвращает false
710   Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
711   Если (!MovieScene)
713     Возвращает false
716   Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
717   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
719   Объявляет — FMovieSceneMarkedFrame MarkedFrame;
721   Объявляет — const UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindSources(LevelSequence);
722   Если (Sources && Sources->GetSettings().bStartAtCurrentTimecode)
724     Записывает в MarkedFrame.FrameNumber значение FFrameRate::TransformTime(FFrameTime(FApp::GetTimecode().ToFrameNumber(DisplayRate)), DisplayRate, TickResolution).FloorToFrame()
726   Иначе
728     Записывает в MarkedFrame.FrameNumber значение ConvertFrameTime(ElapsedFrame, DisplayRate, TickResolution).CeilToFrame()
731   Объявляет — const int32 MarkedFrameIndex = MovieScene->AddMarkedFrame(MarkedFrame);
732   Вызывает UTakeRecorderBlueprintLibrary::OnTakeRecorderMarkedFrameAdded(MovieScene->GetMarkedFrames()[MarkedFrameIndex])
733   Если (OwningSubsystemWeakPtr.IsValid())
735     Вызывает OwningSubsystemWeakPtr->TakeRecorderMarkedFrameAdded.Broadcast(MovieScene->GetMarkedFrames()[MarkedFrameIndex])
738   Возвращает true
741 Возвращает false
```

<a id="sym-907739"></a>

## UTakeRecorderSubsystemImplementation::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 744 · function

```
FFrameRate UTakeRecorderSubsystemImplementation::GetFrameRate() const
```

AST · строки 744–752

```
746 Если (TakeMetaData)
748   Возвращает TakeMetaData->GetFrameRate()
751 Возвращает FFrameRate()
```

<a id="sym-907740"></a>

## UTakeRecorderSubsystemImplementation::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 754 · function

```
void UTakeRecorderSubsystemImplementation::SetFrameRate(FFrameRate InFrameRate)
```

Передаёт управление SetFrameRateImpl с аргументами InFrameRate, false. Сам вызов записан как отдельная инструкция.

AST · строки 754–757

```
756 Вызывает SetFrameRateImpl(InFrameRate, false)
```

<a id="sym-907741"></a>

## UTakeRecorderSubsystemImplementation::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 759 · function

```
void UTakeRecorderSubsystemImplementation::SetFrameRateFromTimecode()
```

AST · строки 759–762

```
761 Вызывает SetFrameRateImpl(FApp::GetTimecodeFrameRate(), true)
```

<a id="sym-907742"></a>

## UTakeRecorderSubsystemImplementation::ImportPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 764 · function

```
void UTakeRecorderSubsystemImplementation::ImportPreset(const FAssetData & InPreset)
```

AST · строки 764–779

```
766 Записывает в SuppliedLevelSequence значение nullptr
767 Записывает в RecordIntoLevelSequence значение nullptr
769 Объявляет — UTakePreset* Take = CastChecked<UTakePreset>(InPreset.GetAsset());
770 Ветка препроцессора — #if WITH_EDITOR
771   Объявляет — FScopedTransaction Transaction(LOCTEXT("ImportPreset_Transaction", "Import Take Preset"));
774 Вызывает TransientPreset->Modify()
775 Вызывает TransientPreset->CopyFrom(Take)
776 Вызывает TransientPreset->GetOutermost()->SetDirtyFlag(false)
778 Вызывает GetTakeMetaData()->SetPresetOrigin(Take)
```

<a id="sym-907743"></a>

## UTakeRecorderSubsystemImplementation::IsReviewing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 781 · function

```
bool UTakeRecorderSubsystemImplementation::IsReviewing() const
```

AST · строки 781–786

```
783 Возвращает !IsRecording() && SuppliedLevelSequence && (TakeMetaData && TakeMetaData->Recorded() && GetTakeRecorderMode() != ETakeRecorderMode::RecordIntoSequence)
```

<a id="sym-907744"></a>

## UTakeRecorderSubsystemImplementation::IsRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 788 · function

```
bool UTakeRecorderSubsystemImplementation::IsRecording() const
```

AST · строки 788–791

```
790 Возвращает UTakeRecorderBlueprintLibrary::GetActiveRecorder() ? true : false
```

<a id="sym-907745"></a>

## UTakeRecorderSubsystemImplementation::TryGetSequenceCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 793 · function

```
bool UTakeRecorderSubsystemImplementation::TryGetSequenceCountdown(float & OutValue) const
```

AST · строки 793–800

```
795 Объявляет — const UTakeRecorder* CurrentRecording = UTakeRecorder::GetActiveRecorder();
796 Объявляет — const bool bIsCountingDown = CurrentRecording && CurrentRecording->GetState() == ETakeRecorderState::CountingDown;
798 Записывает в OutValue значение bIsCountingDown ? CurrentRecording->GetCountdownSeconds() : 0.f
799 Возвращает bIsCountingDown
```

<a id="sym-907746"></a>

## UTakeRecorderSubsystemImplementation::SetSequenceCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 802 · function

```
void UTakeRecorderSubsystemImplementation::SetSequenceCountdown(float InSeconds)
```

AST · строки 802–808

```
804 Если (UTakeRecorder* CurrentRecording = UTakeRecorder::GetActiveRecorder())
806   Вызывает CurrentRecording->SetCountdown(InSeconds)
```

<a id="sym-907747"></a>

## UTakeRecorderSubsystemImplementation::GetSourceRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 810 · function

```
TArray<UObject * > UTakeRecorderSubsystemImplementation::GetSourceRecordSettings(UTakeRecorderSource * InSource) const
```

Возвращает результат InSource->GetAdditionalSettingsObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает InSource->GetAdditionalSettingsObjects()
```

<a id="sym-907748"></a>

## UTakeRecorderSubsystemImplementation::GetGlobalRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 815 · function

```
FTakeRecorderParameters UTakeRecorderSubsystemImplementation::GetGlobalRecordSettings() const
```

Возвращает результат UTakeRecorderBlueprintLibrary::GetDefaultParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает UTakeRecorderBlueprintLibrary::GetDefaultParameters()
```

<a id="sym-907749"></a>

## UTakeRecorderSubsystemImplementation::SetGlobalRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 820 · function

```
void UTakeRecorderSubsystemImplementation::SetGlobalRecordSettings(const FTakeRecorderParameters & InParameters)
```

Передаёт управление UTakeRecorderBlueprintLibrary::SetDefaultParameters с аргументами InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 820–823

```
822 Вызывает UTakeRecorderBlueprintLibrary::SetDefaultParameters(InParameters)
```

<a id="sym-907750"></a>

## UTakeRecorderSubsystemImplementation::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 825 · function

```
UTakeMetaData * UTakeRecorderSubsystemImplementation::GetTakeMetaData() const
```

AST · строки 825–828

```
827 Возвращает TakeMetaData
```

<a id="sym-907751"></a>

## UTakeRecorderSubsystemImplementation::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 830 · function

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetLevelSequence() const
```

AST · строки 830–849

```
832 Если (SuppliedLevelSequence)
834   Возвращает SuppliedLevelSequence
836 Иначе
836   Если (RecordIntoLevelSequence)
838     Возвращает RecordIntoLevelSequence
840   Иначе
840     Если (RecordingLevelSequence)
842       Возвращает RecordingLevelSequence
844     Иначе
844       Если (TransientPreset)
846         Возвращает TransientPreset->GetLevelSequence()
848 Возвращает nullptr
```

<a id="sym-907752"></a>

## UTakeRecorderSubsystemImplementation::GetSuppliedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 851 · function

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetSuppliedLevelSequence() const
```

AST · строки 851–854

```
853 Возвращает SuppliedLevelSequence
```

<a id="sym-907753"></a>

## UTakeRecorderSubsystemImplementation::GetRecordingLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 856 · function

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetRecordingLevelSequence() const
```

AST · строки 856–859

```
858 Возвращает RecordingLevelSequence
```

<a id="sym-907754"></a>

## UTakeRecorderSubsystemImplementation::GetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 861 · function

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetRecordIntoLevelSequence() const
```

AST · строки 861–864

```
863 Возвращает RecordIntoLevelSequence
```

<a id="sym-907755"></a>

## UTakeRecorderSubsystemImplementation::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 866 · function

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetLastRecordedLevelSequence() const
```

Возвращает результат LastRecordedLevelSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–869

```
868 Возвращает LastRecordedLevelSequence.Get()
```

<a id="sym-907756"></a>

## UTakeRecorderSubsystemImplementation::GetTransientPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 871 · function

```
UTakePreset * UTakeRecorderSubsystemImplementation::GetTransientPreset() const
```

AST · строки 871–874

```
873 Возвращает TransientPreset
```

<a id="sym-907757"></a>

## UTakeRecorderSubsystemImplementation::GetTakeRecorderMode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 876 · function

```
ETakeRecorderMode UTakeRecorderSubsystemImplementation::GetTakeRecorderMode() const
```

AST · строки 876–884

```
878 Если (RecordIntoLevelSequence != nullptr)
880   Возвращает ETakeRecorderMode::RecordIntoSequence
883 Возвращает ETakeRecorderMode::RecordNewSequence
```

<a id="sym-907758"></a>

## UTakeRecorderSubsystemImplementation::GetNamingTokensData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 886 · function

```
UTakeRecorderNamingTokensData * UTakeRecorderSubsystemImplementation::GetNamingTokensData() const
```

AST · строки 886–890

```
888 Вызывает check(NamingTokensData)
889 Возвращает NamingTokensData
```

<a id="sym-907759"></a>

## UTakeRecorderSubsystemImplementation::HasPendingChanges

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 892 · function

```
bool UTakeRecorderSubsystemImplementation::HasPendingChanges() const
```

AST · строки 892–901

```
894 Объявляет — const UMovieScene* MovieScene = GetLevelSequence() ? GetLevelSequence()->GetMovieScene() : nullptr;
895 Объявляет — const bool bHasUserMadeChanges = MovieScene && (!MovieScene->GetTracks().IsEmpty() || !MovieScene->GetBindings().IsEmpty() || MovieScene->GetPossessableCount() > 0 || MovieScene->GetSpawnableCount() > 0);
900 Возвращает bHasUserMadeChanges
```

<a id="sym-907760"></a>

## UTakeRecorderSubsystemImplementation::GetPresetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 903 · function

```
UClass * UTakeRecorderSubsystemImplementation::GetPresetTargetRecordClass() const
```

AST · строки 903–906

```
905 Возвращает UTakePresetSettings::Get()->GetTargetRecordClass()
```

<a id="sym-907761"></a>

## UTakeRecorderSubsystemImplementation::SetPresetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 908 · function

```
void UTakeRecorderSubsystemImplementation::SetPresetTargetRecordClass(const TSubclassOf<ULevelSequence> InClass)
```

AST · строки 908–911

```
910 Вызывает UTakePresetSettings::Get()->SetTargetRecordClass(InClass.Get())
```

<a id="sym-907762"></a>

## UTakeRecorderSubsystemImplementation::AllocateTransientPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 913 · function

```
UTakePreset * UTakeRecorderSubsystemImplementation::AllocateTransientPreset()
```

AST · строки 913–916

```
915 Возвращает UTakePreset::AllocateTransientPreset(GetDefault<UTakeRecorderUserSettings>()->LastOpenedPreset.Get())
```

<a id="sym-907763"></a>

## UTakeRecorderSubsystemImplementation::CacheMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 918 · function

```
void UTakeRecorderSubsystemImplementation::CacheMetaData()
```

AST · строки 918–978

```
920 Объявляет — UTakeMetaData* NewMetaDataThisTick = nullptr;
922 Если (const ULevelSequence* LevelSequence = GetLevelSequence())
924   Ветка препроцессора — #if WITH_EDITOR
925     Записывает в NewMetaDataThisTick значение LevelSequence->FindMetaData<UTakeMetaData>()
930 Если (!NewMetaDataThisTick)
933   Если (!TransientTakeMetaData)
935     Записывает в TransientTakeMetaData значение UTakeMetaData::CreateFromDefaults(GetTransientPackage(), NAME_None)
936     Вызывает TransientTakeMetaData->SetFlags(RF_Transactional | RF_Transient)
938     Вызывает UpdateTransientDefaultSlateName()
941     Объявляет — int32 NextTakeNumber = GetNextTakeNumber(TransientTakeMetaData->GetSlate());
942     Если (TransientTakeMetaData->GetTakeNumber() != NextTakeNumber)
944       Вызывает TransientTakeMetaData->SetTakeNumber(NextTakeNumber, false)
947     Вызывает UTakeMetaData::SetMostRecentMetaData(TransientTakeMetaData)
950   Записывает в NewMetaDataThisTick значение TransientTakeMetaData
953 Вызывает check(NewMetaDataThisTick)
954 Если (NewMetaDataThisTick != TakeMetaData)
956   Записывает в TakeMetaData значение NewMetaDataThisTick
958   Ветка препроцессора — #if WITH_EDITOR
959     Если (!OnPreForceDeleteObjectsHandle.IsValid())
963       Записывает в OnPreForceDeleteObjectsHandle значение FEditorDelegates::OnPreForceDeleteObjects.AddUObject(this, &UTakeRecorderSubsystemImplementation::OnPreForceDeleteObjects)
969 Если (const ULevelSequence* Sequence = GetLevelSequence())
971   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
973     Вызывает MovieScene->SetDisplayRate(TakeMetaData->GetFrameRate())
977 Вызывает check(TakeMetaData)
```

<a id="sym-907764"></a>

## UTakeRecorderSubsystemImplementation::UpdateTransientDefaultSlateName

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 980 · function

```
void UTakeRecorderSubsystemImplementation::UpdateTransientDefaultSlateName()
```

AST · строки 980–987

```
982 Объявляет — const FString DefaultSlate = GetDefault<UTakeRecorderProjectSettings>()->Settings.DefaultSlate;
983 Если (TransientTakeMetaData && TransientTakeMetaData->GetSlate() != DefaultSlate)
985   Вызывает TransientTakeMetaData->SetSlate(DefaultSlate, false)
```

<a id="sym-907765"></a>

## UTakeRecorderSubsystemImplementation::SetFrameRateImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 989 · function

```
void UTakeRecorderSubsystemImplementation::SetFrameRateImpl(const FFrameRate & InFrameRate,bool bFromTimecode)
```

AST · строки 989–1001

```
991 Если (TakeMetaData)
993   Вызывает TakeMetaData->SetFrameRateFromTimecode(bFromTimecode)
994   Вызывает TakeMetaData->SetFrameRate(InFrameRate)
996 Объявляет — const ULevelSequence* Sequence = GetLevelSequence();
997 Если (UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr)
999   Вызывает MovieScene->SetDisplayRate(InFrameRate)
```

<a id="sym-907766"></a>

## UTakeRecorderSubsystemImplementation::OnAssetRegistryFilesLoaded

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1003 · function

```
void UTakeRecorderSubsystemImplementation::OnAssetRegistryFilesLoaded()
```

AST · строки 1003–1010

```
1005 Если (bAutoApplyTakeNumber && TransientTakeMetaData)
1007   Объявляет — const int32 NextTakeNumber = GetNextTakeNumber(TransientTakeMetaData->GetSlate());
1008   Вызывает TransientTakeMetaData->SetTakeNumber(NextTakeNumber)
```

<a id="sym-907767"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingInitialized

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1012 · function

```
void UTakeRecorderSubsystemImplementation::OnRecordingInitialized(UTakeRecorder * Recorder)
```

AST · строки 1012–1030

```
1014 Если (!bHasTargetSequenceBeenSet)
1017   Вызывает SetTargetSequence()
1021 Записывает в RecordingLevelSequence значение Recorder->GetSequence()
1023 Вызывает CacheMetaData()
1024 Записывает в OnRecordingFinishedHandle значение Recorder->OnRecordingFinished().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnRecordingFinished)
1025 Записывает в OnRecordingStoppedHandle значение Recorder->OnRecordingStopped().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnRecordingStopped)
1026 Записывает в OnRecordingCancelledHandle значение Recorder->OnRecordingCancelled().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnRecordingCancelled)
1028 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingInitializedEvent().Broadcast(Recorder))
1029 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderInitialized.Broadcast())
```

<a id="sym-907768"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingStarted

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1033 · function

```
void UTakeRecorderSubsystemImplementation::OnRecordingStarted(UTakeRecorder * Recorder)
```

AST · строки 1033–1037

```
1035 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingStartedEvent().Broadcast(Recorder))
1036 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderStarted.Broadcast())
```

<a id="sym-907769"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingStopped

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1039 · function

```
void UTakeRecorderSubsystemImplementation::OnRecordingStopped(UTakeRecorder * Recorder)
```

AST · строки 1039–1045

```
1041 Вызывает Recorder->OnRecordingStopped().Remove(OnRecordingStoppedHandle)
1043 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingStoppedEvent().Broadcast(Recorder))
1044 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderStopped.Broadcast())
```

<a id="sym-907770"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1047 · function

```
void UTakeRecorderSubsystemImplementation::OnRecordingFinished(UTakeRecorder * Recorder)
```

AST · строки 1047–1071

```
1049 Записывает в LastRecordedLevelSequence значение RecordingLevelSequence
1050 Записывает в RecordingLevelSequence значение nullptr
1052 Вызывает IncrementTakeNumber()
1054 Если (TransientTakeMetaData)
1057   Объявляет — int32 NextTakeNumber = GetNextTakeNumber(TransientTakeMetaData->GetSlate());
1059   Если (TransientTakeMetaData->GetTakeNumber() != NextTakeNumber)
1061     Вызывает TransientTakeMetaData->SetTakeNumber(NextTakeNumber)
1064   Записывает в bAutoApplyTakeNumber значение true
1067 Вызывает Recorder->OnRecordingFinished().Remove(OnRecordingFinishedHandle)
1069 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingFinishedEvent().Broadcast(Recorder))
1070 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderFinished.Broadcast(LastRecordedLevelSequence.Get()))
```

<a id="sym-907771"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingCancelled

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1073 · function

```
void UTakeRecorderSubsystemImplementation::OnRecordingCancelled(UTakeRecorder * Recorder)
```

AST · строки 1073–1082

```
1075 Записывает в RecordingLevelSequence значение nullptr
1077 Вызывает Recorder->OnRecordingFinished().Remove(OnRecordingFinishedHandle)
1078 Вызывает Recorder->OnRecordingCancelled().Remove(OnRecordingCancelledHandle)
1080 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingCancelledEvent().Broadcast(Recorder))
1081 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderCancelled.Broadcast())
```

<a id="sym-907772"></a>

## UTakeRecorderSubsystemImplementation::OnTakeSlateChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1084 · function

```
void UTakeRecorderSubsystemImplementation::OnTakeSlateChanged(const FString & InSlate,UTakeMetaData * InTakeMetaData)
```

AST · строки 1084–1087

```
1086 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderSlateChanged.Broadcast(InSlate, InTakeMetaData))
```

<a id="sym-907773"></a>

## UTakeRecorderSubsystemImplementation::OnTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1089 · function

```
void UTakeRecorderSubsystemImplementation::OnTakeNumberChanged(int32 InTakeNumber,UTakeMetaData * InTakeMetaData)
```

AST · строки 1089–1092

```
1091 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderTakeNumberChanged.Broadcast(InTakeNumber, InTakeMetaData))
```

<a id="sym-907774"></a>

## UTakeRecorderSubsystemImplementation::SetLastLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1094 · function

```
void UTakeRecorderSubsystemImplementation::SetLastLevelSequence(ULevelSequence * InSequence)
```

Выполняет присваивание LastRecordedLevelSequence из InSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1094–1097

```
1096 Записывает в LastRecordedLevelSequence значение InSequence
```

<a id="sym-907775"></a>

## UTakeRecorderSubsystemImplementation::OnSourceAdded

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1099 · function

```
void UTakeRecorderSubsystemImplementation::OnSourceAdded(UTakeRecorderSource * Source)
```

AST · строки 1099–1103

```
1101 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingSourceAddedEvent().Broadcast(Source))
1102 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderSourceAdded.Broadcast(Source))
```

<a id="sym-907776"></a>

## UTakeRecorderSubsystemImplementation::OnSourceRemoved

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1105 · function

```
void UTakeRecorderSubsystemImplementation::OnSourceRemoved(UTakeRecorderSource * Source)
```

AST · строки 1105–1109

```
1107 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingSourceRemovedEvent().Broadcast(Source))
1108 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderSourceRemoved.Broadcast(Source))
```

<a id="sym-907777"></a>

## UTakeRecorderSubsystemImplementation::OnSourceModified

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1111 · function

```
void UTakeRecorderSubsystemImplementation::OnSourceModified(UTakeRecorderSource * Source)
```

AST · строки 1111–1115

```
1113 Вызывает WITH_OWNING_SUBSYSTEM(GetOnRecordingSourceModifiedEvent().Broadcast(Source))
1114 Вызывает WITH_OWNING_SUBSYSTEM(TakeRecorderSourceModified.Broadcast(Source))
```

<a id="sym-907778"></a>

## UTakeRecorderSubsystemImplementation::BindToNamingTokenEvents

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1117 · function

```
void UTakeRecorderSubsystemImplementation::BindToNamingTokenEvents()
```

AST · строки 1117–1131

```
1119 Ветка препроцессора — #if WITH_EDITOR
1120   Если (GEngine && !GetNamingTokensData()->TakeRecorderNamingTokens.IsValid())
1122     Записывает в GetNamingTokensData()->TakeRecorderNamingTokens значение GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->GetNamingTokens(ITakeRecorderNamingTokensModule::GetTakeRecorderNamespace())
1123     Если (ensure(GetNamingTokensData()->TakeRecorderNamingTokens.IsValid()))
1125       Объявляет — const TStrongObjectPtr<UNamingTokens> TakeRecorderNamingTokensPin = GetNamingTokensData()->TakeRecorderNamingTokens.Pin();
1126       Вызывает TakeRecorderNamingTokensPin->RegisterExternalTokens(GetNamingTokensData()->NamingTokensExternalGuid)
1127       Вызывает TakeRecorderNamingTokensPin->GetOnPreEvaluateEvent().AddUObject(this, &UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate)
```

<a id="sym-907779"></a>

## UTakeRecorderSubsystemImplementation::UnbindNamingTokensEvents

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1133 · function

```
void UTakeRecorderSubsystemImplementation::UnbindNamingTokensEvents()
```

AST · строки 1133–1142

```
1135 Ветка препроцессора — #if WITH_EDITOR
1136   Если (const TStrongObjectPtr<UNamingTokens> TakeRecorderNamingTokensPin = GetNamingTokensData()->TakeRecorderNamingTokens.Pin())
1138     Вызывает TakeRecorderNamingTokensPin->UnregisterExternalTokens(GetNamingTokensData()->NamingTokensExternalGuid)
1139     Вызывает TakeRecorderNamingTokensPin->GetOnPreEvaluateEvent().RemoveAll(this)
```

<a id="sym-907780"></a>

## UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1145 · function

```
void UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 1145–1164

```
1147 Если (GetNamingTokensData()->TakeRecorderNamingTokens.IsValid())
1149   Объявляет — TArray<FNamingTokenData>& ExternalTokens = GetNamingTokensData()->TakeRecorderNamingTokens->GetExternalTokensChecked(GetNamingTokensData()->NamingTokensExternalGuid);
1151   Вызывает ExternalTokens.Reset(GetNamingTokensData()->UserDefinedTokens.Num())
1152   Перебор — for (const TTuple<FNamingTokenData, FText>& UserToken : GetNamingTokensData()->UserDefinedTokens)
1154     Вызывает ExternalTokens.Add({ UserToken.Key.TokenKey, UserToken.Key.DisplayName, // @todo naming tokens - If we support TOptional<FText> that can be used instead of a lambda FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([Value = UserToken.Value]() { return Value; }) })
```

<a id="sym-907781"></a>

## UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate::__anon0974df740302

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1158 · function

```
UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate::__anon0974df740302()
```

Лямбда AST · строки 1158–1160

```
1158 Захват лямбды — [Value = UserToken.Value]
1159 Возвращает Value
```

<a id="sym-907782"></a>

## UTakeRecorderSubsystemImplementation::OnTakePresetSettingsChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1167 · function

```
void UTakeRecorderSubsystemImplementation::OnTakePresetSettingsChanged()
```

AST · строки 1167–1178

```
1172 Ветка препроцессора — #if WITH_EDITOR
1173   Если (!GIsTransacting)
1175     Вызывает ClearPendingTake()
```

<a id="sym-907783"></a>

## UTakeRecorderSubsystemImplementation::OnPreForceDeleteObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.cpp, строка 1180 · function

```
void UTakeRecorderSubsystemImplementation::OnPreForceDeleteObjects(const TArray<UObject * > & InObjects)
```

AST с фрагментами · строки 1180–1208

```
1185 Объявляет — const ULevelSequence* LevelSequence = GetLevelSequence();
1186 Если (!LevelSequence && LastRecordedLevelSequence.IsValid())
1188   Записывает в LevelSequence значение LastRecordedLevelSequence.Get()
1190 Если (LevelSequence && TakeMetaData && InObjects.Contains(LevelSequence) #if WITH_EDITOR && LevelSequence->FindMetaData<UTakeMetaData>() == TakeMetaData #endif // WITH_EDITOR )
1196   Если (IsRecording())
1199     Вызывает CancelRecording(false)
1201   Записывает в TakeMetaData значение nullptr
1203   Ветка препроцессора — #if WITH_EDITOR
1204     Вызывает FEditorDelegates::OnPreForceDeleteObjects.Remove(OnPreForceDeleteObjectsHandle)
1205     Вызывает OnPreForceDeleteObjectsHandle.Reset()
```

<a id="sym-907784"></a>

## UTakeRecorderSubsystemImplementation::GetTickableTickType

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 24 · prototype

```
ETickableTickType UTakeRecorderSubsystemImplementation::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907698)

Комментарий исходника

```
~Begin FTickableGameObject
```

<a id="sym-907785"></a>

## UTakeRecorderSubsystemImplementation::GetTickableGameObjectWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 25 · prototype

```
UWorld * UTakeRecorderSubsystemImplementation::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907699)

<a id="sym-907786"></a>

## UTakeRecorderSubsystemImplementation::IsTickable

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 26 · prototype

```
bool UTakeRecorderSubsystemImplementation::IsTickable() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907700)

<a id="sym-907787"></a>

## UTakeRecorderSubsystemImplementation::IsTickableWhenPaused

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 27 · prototype

```
bool UTakeRecorderSubsystemImplementation::IsTickableWhenPaused() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907701)

<a id="sym-907788"></a>

## UTakeRecorderSubsystemImplementation::IsTickableInEditor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 28 · prototype

```
bool UTakeRecorderSubsystemImplementation::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907702)

<a id="sym-907789"></a>

## UTakeRecorderSubsystemImplementation::Tick

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 29 · prototype

```
void UTakeRecorderSubsystemImplementation::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0908.md#sym-907703)

<a id="sym-907790"></a>

## UTakeRecorderSubsystemImplementation::GetStatId

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 30 · prototype

```
TStatId UTakeRecorderSubsystemImplementation::GetStatId() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907704)

<a id="sym-907791"></a>

## UTakeRecorderSubsystemImplementation::InitializeImplementation

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 34 · prototype

```
void UTakeRecorderSubsystemImplementation::InitializeImplementation(UTakeRecorderSubsystem * OwningSubsystem)
```

[Разбор связанной реализации](symbols-0908.md#sym-907705)

Комментарий исходника

```
Perform implementation specific initialization.
```

<a id="sym-907792"></a>

## UTakeRecorderSubsystemImplementation::DeinitializeImplementation

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 37 · prototype

```
void UTakeRecorderSubsystemImplementation::DeinitializeImplementation()
```

[Разбор связанной реализации](symbols-0908.md#sym-907706)

Комментарий исходника

```
Perform implementation specific shutdown.
```

<a id="sym-907793"></a>

## UTakeRecorderSubsystemImplementation::SetTargetSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 40 · prototype

```
void UTakeRecorderSubsystemImplementation::SetTargetSequence(const FTakeRecorderSequenceParameters & InData=FTakeRecorderSequenceParameters ())
```

[Разбор связанной реализации](symbols-0908.md#sym-907707)

Комментарий исходника

```
~Begin ITakeRecorderSubsystem interface
```

<a id="sym-907794"></a>

## UTakeRecorderSubsystemImplementation::SetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 41 · prototype

```
void UTakeRecorderSubsystemImplementation::SetRecordIntoLevelSequence(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0908.md#sym-907708)

<a id="sym-907795"></a>

## UTakeRecorderSubsystemImplementation::CanReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 42 · prototype

```
bool UTakeRecorderSubsystemImplementation::CanReviewLastRecording() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907709)

<a id="sym-907796"></a>

## UTakeRecorderSubsystemImplementation::ReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 43 · prototype

```
bool UTakeRecorderSubsystemImplementation::ReviewLastRecording()
```

[Разбор связанной реализации](symbols-0908.md#sym-907710)

<a id="sym-907797"></a>

## UTakeRecorderSubsystemImplementation::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 44 · prototype

```
bool UTakeRecorderSubsystemImplementation::StartRecording(bool bOpenSequencer=true,bool bShowErrorMessage=true)
```

[Разбор связанной реализации](symbols-0908.md#sym-907711)

<a id="sym-907798"></a>

## UTakeRecorderSubsystemImplementation::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 45 · prototype

```
void UTakeRecorderSubsystemImplementation::StopRecording()
```

[Разбор связанной реализации](symbols-0908.md#sym-907712)

<a id="sym-907799"></a>

## UTakeRecorderSubsystemImplementation::CancelRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 46 · prototype

```
void UTakeRecorderSubsystemImplementation::CancelRecording(bool bShowConfirmMessage=true)
```

[Разбор связанной реализации](symbols-0908.md#sym-907713)

<a id="sym-907800"></a>

## UTakeRecorderSubsystemImplementation::ResetToPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 47 · prototype

```
void UTakeRecorderSubsystemImplementation::ResetToPendingTake()
```

[Разбор связанной реализации](symbols-0908.md#sym-907716)

<a id="sym-907801"></a>

## UTakeRecorderSubsystemImplementation::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 48 · prototype

```
void UTakeRecorderSubsystemImplementation::ClearPendingTake()
```

[Разбор связанной реализации](symbols-0908.md#sym-907717)

<a id="sym-907802"></a>

## UTakeRecorderSubsystemImplementation::GetPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 49 · prototype

```
UTakePreset * UTakeRecorderSubsystemImplementation::GetPendingTake() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907718)

<a id="sym-907803"></a>

## UTakeRecorderSubsystemImplementation::RevertChanges

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 50 · prototype

```
void UTakeRecorderSubsystemImplementation::RevertChanges()
```

[Разбор связанной реализации](symbols-0908.md#sym-907719)

<a id="sym-907804"></a>

## UTakeRecorderSubsystemImplementation::IsRecordingUsingExistingSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 51 · prototype

```
bool UTakeRecorderSubsystemImplementation::IsRecordingUsingExistingSequence() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907720)

<a id="sym-907805"></a>

## UTakeRecorderSubsystemImplementation::AddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 52 · prototype

```
UTakeRecorderSource * UTakeRecorderSubsystemImplementation::AddSource(const TSubclassOf<UTakeRecorderSource> InSourceClass)
```

[Разбор связанной реализации](symbols-0908.md#sym-907721)

<a id="sym-907806"></a>

## UTakeRecorderSubsystemImplementation::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 53 · prototype

```
void UTakeRecorderSubsystemImplementation::RemoveSource(UTakeRecorderSource * InSource)
```

[Разбор связанной реализации](symbols-0908.md#sym-907722)

<a id="sym-907807"></a>

## UTakeRecorderSubsystemImplementation::ClearSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 54 · prototype

```
void UTakeRecorderSubsystemImplementation::ClearSources()
```

[Разбор связанной реализации](symbols-0908.md#sym-907723)

<a id="sym-907808"></a>

## UTakeRecorderSubsystemImplementation::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 55 · prototype

```
UTakeRecorderSources * UTakeRecorderSubsystemImplementation::GetSources() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907724)

<a id="sym-907809"></a>

## UTakeRecorderSubsystemImplementation::GetAllSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 56 · prototype

```
TArrayView<UTakeRecorderSource * const> UTakeRecorderSubsystemImplementation::GetAllSources() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907725)

<a id="sym-907810"></a>

## UTakeRecorderSubsystemImplementation::GetAllSourcesCopy

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 57 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderSubsystemImplementation::GetAllSourcesCopy() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907726)

<a id="sym-907811"></a>

## UTakeRecorderSubsystemImplementation::GetSourceByClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 58 · prototype

```
UTakeRecorderSource * UTakeRecorderSubsystemImplementation::GetSourceByClass(const TSubclassOf<UTakeRecorderSource> InSourceClass) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907727)

<a id="sym-907812"></a>

## UTakeRecorderSubsystemImplementation::AddSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 59 · prototype

```
void UTakeRecorderSubsystemImplementation::AddSourceForActor(AActor * InActor,bool bReduceKeys=true,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-0908.md#sym-907728)

<a id="sym-907813"></a>

## UTakeRecorderSubsystemImplementation::RemoveActorFromSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 60 · prototype

```
void UTakeRecorderSubsystemImplementation::RemoveActorFromSources(AActor * InActor)
```

[Разбор связанной реализации](symbols-0908.md#sym-907729)

<a id="sym-907814"></a>

## UTakeRecorderSubsystemImplementation::GetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 61 · prototype

```
AActor * UTakeRecorderSubsystemImplementation::GetSourceActor(UTakeRecorderSource * InSource) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907730)

<a id="sym-907815"></a>

## UTakeRecorderSubsystemImplementation::GetState

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 62 · prototype

```
ETakeRecorderState UTakeRecorderSubsystemImplementation::GetState() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907731)

<a id="sym-907816"></a>

## UTakeRecorderSubsystemImplementation::SetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 63 · prototype

```
void UTakeRecorderSubsystemImplementation::SetTakeNumber(int32 InNewTakeNumber,bool bEmitChanged=true)
```

[Разбор связанной реализации](symbols-0908.md#sym-907732)

<a id="sym-907817"></a>

## UTakeRecorderSubsystemImplementation::GetNextTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 64 · prototype

```
int32 UTakeRecorderSubsystemImplementation::GetNextTakeNumber(const FString & InSlate) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907733)

<a id="sym-907818"></a>

## UTakeRecorderSubsystemImplementation::GetNumberOfTakes

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 65 · prototype

```
void UTakeRecorderSubsystemImplementation::GetNumberOfTakes(const FString & InSlate,int32 & OutMaxTake,int32 & OutNumTakes) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907734)

<a id="sym-907819"></a>

## UTakeRecorderSubsystemImplementation::IncrementTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 66 · prototype

```
void UTakeRecorderSubsystemImplementation::IncrementTakeNumber()
```

[Разбор связанной реализации](symbols-0908.md#sym-907735)

<a id="sym-907820"></a>

## UTakeRecorderSubsystemImplementation::GetSlates

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 67 · prototype

```
TArray<FAssetData> UTakeRecorderSubsystemImplementation::GetSlates(FName InPackagePath=NAME_None) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907736)

<a id="sym-907821"></a>

## UTakeRecorderSubsystemImplementation::SetSlateName

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 68 · prototype

```
void UTakeRecorderSubsystemImplementation::SetSlateName(const FString & InSlateName,bool bEmitChanged=true)
```

[Разбор связанной реализации](symbols-0908.md#sym-907737)

<a id="sym-907822"></a>

## UTakeRecorderSubsystemImplementation::MarkFrame

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 69 · prototype

```
bool UTakeRecorderSubsystemImplementation::MarkFrame()
```

[Разбор связанной реализации](symbols-0908.md#sym-907738)

<a id="sym-907823"></a>

## UTakeRecorderSubsystemImplementation::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 70 · prototype

```
FFrameRate UTakeRecorderSubsystemImplementation::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907739)

<a id="sym-907824"></a>

## UTakeRecorderSubsystemImplementation::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 71 · prototype

```
void UTakeRecorderSubsystemImplementation::SetFrameRate(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0908.md#sym-907740)

<a id="sym-907825"></a>

## UTakeRecorderSubsystemImplementation::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 72 · prototype

```
void UTakeRecorderSubsystemImplementation::SetFrameRateFromTimecode()
```

[Разбор связанной реализации](symbols-0908.md#sym-907741)

<a id="sym-907826"></a>

## UTakeRecorderSubsystemImplementation::ImportPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 73 · prototype

```
void UTakeRecorderSubsystemImplementation::ImportPreset(const FAssetData & InPreset)
```

[Разбор связанной реализации](symbols-0908.md#sym-907742)

<a id="sym-907827"></a>

## UTakeRecorderSubsystemImplementation::IsReviewing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 74 · prototype

```
bool UTakeRecorderSubsystemImplementation::IsReviewing() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907743)

<a id="sym-907828"></a>

## UTakeRecorderSubsystemImplementation::IsRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 75 · prototype

```
bool UTakeRecorderSubsystemImplementation::IsRecording() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907744)

<a id="sym-907829"></a>

## UTakeRecorderSubsystemImplementation::TryGetSequenceCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 76 · prototype

```
bool UTakeRecorderSubsystemImplementation::TryGetSequenceCountdown(float & OutValue) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907745)

<a id="sym-907830"></a>

## UTakeRecorderSubsystemImplementation::SetSequenceCountdown

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 77 · prototype

```
void UTakeRecorderSubsystemImplementation::SetSequenceCountdown(float InSeconds)
```

[Разбор связанной реализации](symbols-0908.md#sym-907746)

<a id="sym-907831"></a>

## UTakeRecorderSubsystemImplementation::GetSourceRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 78 · prototype

```
TArray<UObject * > UTakeRecorderSubsystemImplementation::GetSourceRecordSettings(UTakeRecorderSource * InSource) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907747)

<a id="sym-907832"></a>

## UTakeRecorderSubsystemImplementation::GetGlobalRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 79 · prototype

```
FTakeRecorderParameters UTakeRecorderSubsystemImplementation::GetGlobalRecordSettings() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907748)

<a id="sym-907833"></a>

## UTakeRecorderSubsystemImplementation::SetGlobalRecordSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 80 · prototype

```
void UTakeRecorderSubsystemImplementation::SetGlobalRecordSettings(const FTakeRecorderParameters & InParameters)
```

[Разбор связанной реализации](symbols-0908.md#sym-907749)

<a id="sym-907834"></a>

## UTakeRecorderSubsystemImplementation::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 81 · prototype

```
UTakeMetaData * UTakeRecorderSubsystemImplementation::GetTakeMetaData() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907750)

<a id="sym-907835"></a>

## UTakeRecorderSubsystemImplementation::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 82 · prototype

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetLevelSequence() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907751)

<a id="sym-907836"></a>

## UTakeRecorderSubsystemImplementation::GetSuppliedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 83 · prototype

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetSuppliedLevelSequence() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907752)

<a id="sym-907837"></a>

## UTakeRecorderSubsystemImplementation::GetRecordingLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 84 · prototype

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetRecordingLevelSequence() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907753)

<a id="sym-907838"></a>

## UTakeRecorderSubsystemImplementation::GetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 85 · prototype

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetRecordIntoLevelSequence() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907754)

<a id="sym-907839"></a>

## UTakeRecorderSubsystemImplementation::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 86 · prototype

```
ULevelSequence * UTakeRecorderSubsystemImplementation::GetLastRecordedLevelSequence() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907755)

<a id="sym-907840"></a>

## UTakeRecorderSubsystemImplementation::GetTransientPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 87 · prototype

```
UTakePreset * UTakeRecorderSubsystemImplementation::GetTransientPreset() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907756)

<a id="sym-907841"></a>

## UTakeRecorderSubsystemImplementation::GetTakeRecorderMode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 88 · prototype

```
ETakeRecorderMode UTakeRecorderSubsystemImplementation::GetTakeRecorderMode() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907757)

<a id="sym-907842"></a>

## UTakeRecorderSubsystemImplementation::GetNamingTokensData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 89 · prototype

```
UTakeRecorderNamingTokensData * UTakeRecorderSubsystemImplementation::GetNamingTokensData() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907758)

<a id="sym-907843"></a>

## UTakeRecorderSubsystemImplementation::HasPendingChanges

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 90 · prototype

```
bool UTakeRecorderSubsystemImplementation::HasPendingChanges() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907759)

<a id="sym-907844"></a>

## UTakeRecorderSubsystemImplementation::GetPresetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 91 · prototype

```
UClass * UTakeRecorderSubsystemImplementation::GetPresetTargetRecordClass() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907760)

<a id="sym-907845"></a>

## UTakeRecorderSubsystemImplementation::SetPresetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 92 · prototype

```
void UTakeRecorderSubsystemImplementation::SetPresetTargetRecordClass(const TSubclassOf<ULevelSequence> InClass)
```

[Разбор связанной реализации](symbols-0908.md#sym-907761)

<a id="sym-907846"></a>

## UTakeRecorderSubsystemImplementation::AllocateTransientPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 99 · prototype

```
UTakePreset * UTakeRecorderSubsystemImplementation::AllocateTransientPreset()
```

[Разбор связанной реализации](symbols-0908.md#sym-907762)

Комментарий исходника

```
Allocate the preset required for interacting with this subsystem. Re-uses an existing preset if necessary.
```

<a id="sym-907847"></a>

## UTakeRecorderSubsystemImplementation::CacheMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 102 · prototype

```
void UTakeRecorderSubsystemImplementation::CacheMetaData()
```

[Разбор связанной реализации](symbols-0908.md#sym-907763)

Комментарий исходника

```
Cache the current available metadata.
```

<a id="sym-907848"></a>

## UTakeRecorderSubsystemImplementation::UpdateTransientDefaultSlateName

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 105 · prototype

```
void UTakeRecorderSubsystemImplementation::UpdateTransientDefaultSlateName()
```

[Разбор связанной реализации](symbols-0908.md#sym-907764)

Комментарий исходника

```
Update our transient slate data with the current default slate name.
```

<a id="sym-907849"></a>

## UTakeRecorderSubsystemImplementation::SetFrameRateImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 108 · prototype

```
void UTakeRecorderSubsystemImplementation::SetFrameRateImpl(const FFrameRate & InFrameRate,bool bFromTimecode)
```

[Разбор связанной реализации](symbols-0908.md#sym-907765)

Комментарий исходника

```
Sets the frame rate.
```

<a id="sym-907850"></a>

## UTakeRecorderSubsystemImplementation::OnAssetRegistryFilesLoaded

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 110 · prototype

```
void UTakeRecorderSubsystemImplementation::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-0908.md#sym-907766)

<a id="sym-907851"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingInitialized

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 111 · prototype

```
void UTakeRecorderSubsystemImplementation::OnRecordingInitialized(UTakeRecorder * Recorder)
```

[Разбор связанной реализации](symbols-0908.md#sym-907767)

<a id="sym-907852"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingStarted

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 112 · prototype

```
void UTakeRecorderSubsystemImplementation::OnRecordingStarted(UTakeRecorder * Recorder)
```

[Разбор связанной реализации](symbols-0908.md#sym-907768)

<a id="sym-907853"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingStopped

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 113 · prototype

```
void UTakeRecorderSubsystemImplementation::OnRecordingStopped(UTakeRecorder * Recorder)
```

[Разбор связанной реализации](symbols-0908.md#sym-907769)

<a id="sym-907854"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 114 · prototype

```
void UTakeRecorderSubsystemImplementation::OnRecordingFinished(UTakeRecorder * Recorder)
```

[Разбор связанной реализации](symbols-0908.md#sym-907770)

<a id="sym-907855"></a>

## UTakeRecorderSubsystemImplementation::OnRecordingCancelled

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 115 · prototype

```
void UTakeRecorderSubsystemImplementation::OnRecordingCancelled(UTakeRecorder * Recorder)
```

[Разбор связанной реализации](symbols-0908.md#sym-907771)

<a id="sym-907856"></a>

## UTakeRecorderSubsystemImplementation::OnTakeSlateChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 116 · prototype

```
void UTakeRecorderSubsystemImplementation::OnTakeSlateChanged(const FString & InSlate,UTakeMetaData * InTakeMetaData)
```

[Разбор связанной реализации](symbols-0908.md#sym-907772)

<a id="sym-907857"></a>

## UTakeRecorderSubsystemImplementation::OnTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 117 · prototype

```
void UTakeRecorderSubsystemImplementation::OnTakeNumberChanged(int32 InTakeNumber,UTakeMetaData * InTakeMetaData)
```

[Разбор связанной реализации](symbols-0908.md#sym-907773)

<a id="sym-907858"></a>

## UTakeRecorderSubsystemImplementation::SetLastLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 120 · prototype

```
void UTakeRecorderSubsystemImplementation::SetLastLevelSequence(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0908.md#sym-907774)

Комментарий исходника

```
Update the last level sequence.
```

<a id="sym-907859"></a>

## UTakeRecorderSubsystemImplementation::OnSourceAdded

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 123 · prototype

```
void UTakeRecorderSubsystemImplementation::OnSourceAdded(UTakeRecorderSource * Source)
```

[Разбор связанной реализации](symbols-0908.md#sym-907775)

Комментарий исходника

```
Callback when any source is added.
```

<a id="sym-907860"></a>

## UTakeRecorderSubsystemImplementation::OnSourceRemoved

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 126 · prototype

```
void UTakeRecorderSubsystemImplementation::OnSourceRemoved(UTakeRecorderSource * Source)
```

[Разбор связанной реализации](symbols-0908.md#sym-907776)

Комментарий исходника

```
Callback when any source is removed.
```

<a id="sym-907861"></a>

## UTakeRecorderSubsystemImplementation::OnSourceModified

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 129 · prototype

```
void UTakeRecorderSubsystemImplementation::OnSourceModified(UTakeRecorderSource * Source)
```

[Разбор связанной реализации](symbols-0908.md#sym-907777)

Комментарий исходника

```
Callback when any sources is modified.
```

<a id="sym-907862"></a>

## UTakeRecorderSubsystemImplementation::BindToNamingTokenEvents

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 132 · prototype

```
void UTakeRecorderSubsystemImplementation::BindToNamingTokenEvents()
```

[Разбор связанной реализации](symbols-0908.md#sym-907778)

Комментарий исходника

```
Setup bindings to our naming tokens.
```

<a id="sym-907863"></a>

## UTakeRecorderSubsystemImplementation::UnbindNamingTokensEvents

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 135 · prototype

```
void UTakeRecorderSubsystemImplementation::UnbindNamingTokensEvents()
```

[Разбор связанной реализации](symbols-0908.md#sym-907779)

Комментарий исходника

```
Remove bindings to our naming tokens.
```

<a id="sym-907864"></a>

## UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 138 · prototype

```
void UTakeRecorderSubsystemImplementation::OnTakeRecorderNamingTokensPreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0908.md#sym-907780)

Комментарий исходника

```
Called before our naming tokens class evaluates. Used to populate naming token data with our custom token definitions.
```

<a id="sym-907865"></a>

## UTakeRecorderSubsystemImplementation::OnTakePresetSettingsChanged

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 141 · prototype

```
void UTakeRecorderSubsystemImplementation::OnTakePresetSettingsChanged()
```

[Разбор связанной реализации](symbols-0908.md#sym-907782)

Комментарий исходника

```
Handles the UTakePresetSettings::RecordTargetClass changing: Recreates the transient level sequence if recording a transaction.
```

<a id="sym-907866"></a>

## UTakeRecorderSubsystemImplementation::OnPreForceDeleteObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/Recorder/TakeRecorderSubsystemImplementation.h, строка 144 · prototype

```
void UTakeRecorderSubsystemImplementation::OnPreForceDeleteObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0908.md#sym-907783)

Комментарий исходника

```
Callback when the engine is attempting to force delete objects.
```

<a id="sym-907867"></a>

## FSerializedRecorder::LoadRecordedSequencerFile

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 37 · function

```
bool FSerializedRecorder::LoadRecordedSequencerFile(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FString & InFileName,TFunction<void ()> InCompletionCallback)
```

AST · строки 37–106

```
40 Объявляет — TMovieSceneSerializer<FSerializedTypeFileHeader, FSerializedTypeFileHeader> Serializer;
42 Объявляет — FSerializedTypeFileHeader Header;
43 Объявляет — FText Error;
44 Объявляет — bool bFileExists = Serializer.DoesFileExist(InFileName);
45 Если (bFileExists)
47   Если (Serializer.OpenForRead(InFileName, Header, Error))
53     Вызывает Serializer.Close()
54     Объявляет — UMovieScene* InMovieScene = InMovieSceneSequence->GetMovieScene();
56     Если (Header.SerializedType == FName(TEXT("Sequence")))
58       Возвращает LoadSequenceFile(InMovieSceneSequence, PlaybackContext, InFileName, InCompletionCallback)
60     Иначе
60       Если (Header.SerializedType == FName(TEXT("Actor")))
62         Возвращает LoadActorFile(InMovieSceneSequence, PlaybackContext, InFileName, InCompletionCallback)
64       Иначе
64         Если (Header.SerializedType == FName(TEXT("Property")))
66           Возвращает LoadPropertyFile(InMovieSceneSequence, PlaybackContext, InFileName, InCompletionCallback)
68         Иначе
68           Если (Header.SerializedType == FName(TEXT("SubSequence")))
70             Возвращает LoadSubSequenceFile(InMovieSceneSequence, PlaybackContext, InFileName, InCompletionCallback)
73     Объявляет — static const FName MovieSceneSectionRecorderFactoryName("MovieSceneTrackRecorderFactory");
74     Объявляет — TArray<IMovieSceneTrackRecorderFactory*> ModularFactories = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneTrackRecorderFactory>(MovieSceneSectionRecorderFactoryName);
75     Перебор — for (IMovieSceneTrackRecorderFactory* Factory : ModularFactories)
77       Если (Factory->IsSerializable() && Factory->GetSerializedType() == Header.SerializedType)
79         Объявляет — UMovieSceneTrackRecorder* SectionRecorder = Factory->CreateTrackRecorderForObject();
80         Если (SectionRecorder)
82           Вызывает SectionRecorder->AddToRoot()
83           Если (SectionRecorder->LoadRecordedFile(InFileName, InMovieScene, ActorGuidToActorMap, [SectionRecorder, InCompletionCallback]() { SectionRecorder->RemoveFromRoot(); InCompletionCallback(); }) )
90             Возвращает true
92           Иначе
94             Вызывает SectionRecorder->RemoveFromRoot()
100   Иначе
102     Вызывает Serializer.Close()
105 Возвращает false
```

<a id="sym-907868"></a>

## FSerializedRecorder::LoadRecordedSequencerFile::__anon36c956e10102

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 84 · function

```
FSerializedRecorder::LoadRecordedSequencerFile::__anon36c956e10102()
```

Лямбда AST · строки 84–87

```
83 Захват лямбды — [SectionRecorder, InCompletionCallback]
85 Вызывает SectionRecorder->RemoveFromRoot()
86 Вызывает InCompletionCallback()
```

<a id="sym-907869"></a>

## FSerializedRecorder::LoadActorFile

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 108 · function

```
bool FSerializedRecorder::LoadActorFile(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FString & InFileName,TFunction<void ()> InCompletionCallback)
```

AST · строки 108–167

```
110 Объявляет — FText Error;
111 Объявляет — FActorFileHeader Header;
112 Объявляет — FActorSerializedFrame Frame;
113 Если (bLoadSequenceFile == false)
115   Вызывает ActorGuidToActorMap.Empty()
117 Объявляет — TSharedPtr<FActorSerializer> Serializer = MakeShared<FActorSerializer>();
119 Объявляет — bool bFileExists = Serializer->DoesFileExist(InFileName);
120 Если (bFileExists)
122   Если (Serializer->OpenForRead(InFileName, Header, Error))
124     Объявляет — AActor* Actor = SetActorPossesableOrSpawnable(InMovieSceneSequence, PlaybackContext, Header);
126     Вызывает Serializer->GetDataRanges([this, Actor, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, Actor, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]() { const TArray<FActorSerializedFrame>& InFrames = Serializer->ResultData; if (InFrames.Num() > 0) { for (const FActorSerializedFrame& SerializedFrame : InFrames) { const FActorProperty& VisitedFrame = SerializedFrame.Frame; if (VisitedFrame.Type == EActoryPropertyType::ComponentType) { SetComponentPossessable(InMovieSceneSequence, PlaybackContext, Actor, Header, VisitedFrame); } else { FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart); FilenamePart = FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName; if (VisitedFrame.Type == EActoryPropertyType::PropertyType) { FilenamePart = FilenamePart + FString("_") + VisitedFrame.PropertyName; } LoadRecordedSequencerFile(InMovieSceneSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback); } } } Serializer->Close(); InCompletionCallback(); }; //callback Serializer->ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
159     Возвращает true
161   Иначе
163     Вызывает Serializer->Close()
166 Возвращает false
```

<a id="sym-907870"></a>

## FSerializedRecorder::LoadActorFile::__anon36c956e10202

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 127 · function

```
FSerializedRecorder::LoadActorFile::__anon36c956e10202(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 127–158

```
126 Захват лямбды — [this, Actor, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]
128 Объявляет — auto OnReadComplete = [this, Actor, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]() { const TArray<FActorSerializedFrame>& InFrames = Serializer->ResultData; if (InFrames.Num() > 0) { for (const FActorSerializedFrame& SerializedFrame : InFrames) { const FActorProperty& VisitedFrame = SerializedFrame.Frame; if (VisitedFrame.Type == EActoryPropertyType::ComponentType) { SetComponentPossessable(InMovieSceneSequence, PlaybackContext, Actor, Header, VisitedFrame); } else { FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart); FilenamePart = FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName; if (VisitedFrame.Type == EActoryPropertyType::PropertyType) { FilenamePart = FilenamePart + FString("_") + VisitedFrame.PropertyName; } LoadRecordedSequencerFile(InMovieSceneSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback); } } } Serializer->Close(); InCompletionCallback(); };
157 Вызывает Serializer->ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-907871"></a>

## FSerializedRecorder::LoadActorFile::__anon36c956e10202::__anon36c956e10302

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 129 · function

```
FSerializedRecorder::LoadActorFile::__anon36c956e10202::__anon36c956e10302()
```

Лямбда AST · строки 129–156

```
128 Захват лямбды — [this, Actor, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]
130 Объявляет — const TArray<FActorSerializedFrame>& InFrames = Serializer->ResultData;
131 Если (InFrames.Num() > 0)
133   Перебор — for (const FActorSerializedFrame& SerializedFrame : InFrames)
135     Объявляет — const FActorProperty& VisitedFrame = SerializedFrame.Frame;
136     Если (VisitedFrame.Type == EActoryPropertyType::ComponentType)
138       Вызывает SetComponentPossessable(InMovieSceneSequence, PlaybackContext, Actor, Header, VisitedFrame)
140     Иначе
142       Объявляет — FString PathPart, FilenamePart, ExtensionPart;
143       Вызывает FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart)
144       Записывает в FilenamePart значение FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName
145       Если (VisitedFrame.Type == EActoryPropertyType::PropertyType)
147         Записывает в FilenamePart значение FilenamePart + FString("_") + VisitedFrame.PropertyName
149       Вызывает LoadRecordedSequencerFile(InMovieSceneSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback)
153 Вызывает Serializer->Close()
154 Вызывает InCompletionCallback()
```

<a id="sym-907872"></a>

## FSerializedRecorder::LoadSequenceFile

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 169 · function

```
bool FSerializedRecorder::LoadSequenceFile(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FString & InFileName,TFunction<void ()> InCompletionCallback)
```

AST · строки 169–218

```
171 Объявляет — FText Error;
172 Объявляет — FManifestFileHeader Header;
173 Объявляет — FManifestSerializedFrame Frame;
174 Записывает в bLoadSequenceFile значение true
175 Вызывает ActorGuidToActorMap.Empty()
177 Объявляет — TSharedPtr<FManifestSerializer> Serializer = MakeShared<FManifestSerializer>();
179 Объявляет — bool bFileExists = Serializer->DoesFileExist(InFileName);
180 Если (bFileExists)
182   Если (Serializer->OpenForRead(InFileName, Header, Error))
184     Вызывает Serializer->GetDataRanges([this, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]() { const TArray<FManifestSerializedFrame>& InFrames = Serializer->ResultData; if (InFrames.Num() > 0) { for (const FManifestSerializedFrame& SerializedFrame : InFrames) { const FManifestProperty& VisitedFrame = SerializedFrame.Frame; FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart); FilenamePart = FString("/") + VisitedFrame.UObjectName + FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName; LoadRecordedSequencerFile(InMovieSceneSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback); } } bLoadSequenceFile = false; Serializer->Close(); InCompletionCallback(); }; //callback Serializer->ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
209   Иначе
211     Записывает в bLoadSequenceFile значение false
212     Вызывает Serializer->Close()
214   Возвращает true
217 Возвращает false
```

<a id="sym-907873"></a>

## FSerializedRecorder::LoadSequenceFile::__anon36c956e10402

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 185 · function

```
FSerializedRecorder::LoadSequenceFile::__anon36c956e10402(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 185–207

```
184 Захват лямбды — [this, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]
186 Объявляет — auto OnReadComplete = [this, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]() { const TArray<FManifestSerializedFrame>& InFrames = Serializer->ResultData; if (InFrames.Num() > 0) { for (const FManifestSerializedFrame& SerializedFrame : InFrames) { const FManifestProperty& VisitedFrame = SerializedFrame.Frame; FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart); FilenamePart = FString("/") + VisitedFrame.UObjectName + FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName; LoadRecordedSequencerFile(InMovieSceneSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback); } } bLoadSequenceFile = false; Serializer->Close(); InCompletionCallback(); };
206 Вызывает Serializer->ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-907874"></a>

## FSerializedRecorder::LoadSequenceFile::__anon36c956e10402::__anon36c956e10502

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 187 · function

```
FSerializedRecorder::LoadSequenceFile::__anon36c956e10402::__anon36c956e10502()
```

Лямбда AST · строки 187–205

```
186 Захват лямбды — [this, Serializer, InFileName, InMovieSceneSequence, PlaybackContext, Header, InCompletionCallback]
188 Объявляет — const TArray<FManifestSerializedFrame>& InFrames = Serializer->ResultData;
189 Если (InFrames.Num() > 0)
191   Перебор — for (const FManifestSerializedFrame& SerializedFrame : InFrames)
193     Объявляет — const FManifestProperty& VisitedFrame = SerializedFrame.Frame;
195     Объявляет — FString PathPart, FilenamePart, ExtensionPart;
196     Вызывает FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart)
197     Записывает в FilenamePart значение FString("/") + VisitedFrame.UObjectName + FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName
198     Вызывает LoadRecordedSequencerFile(InMovieSceneSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback)
201 Записывает в bLoadSequenceFile значение false
202 Вызывает Serializer->Close()
203 Вызывает InCompletionCallback()
```

<a id="sym-907875"></a>

## FSerializedRecorder::LoadSubSequenceFile

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 221 · function

```
bool FSerializedRecorder::LoadSubSequenceFile(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FString & InFileName,TFunction<void ()> InCompletionCallback)
```

AST · строки 221–341

```
223 Объявляет — FText Error;
224 Объявляет — FManifestFileHeader Header;
225 Объявляет — FManifestSerializedFrame Frame;
227 Объявляет — TSharedPtr<FManifestSerializer> Serializer = MakeShared<FManifestSerializer>();
229 Объявляет — bool bFileExists = Serializer->DoesFileExist(InFileName);
230 Если (bFileExists)
232   Если (Serializer->OpenForRead(InFileName, Header, Error))
234     Объявляет — ULevelSequence* InRootSequence = CastChecked<ULevelSequence>(InMovieSceneSequence);
236     Объявляет — ULevelSequence* TargetSequence = InRootSequence;
237     Объявляет — const FString& SubSequenceName = Header.Name;
238     Записывает в TargetSequence значение UTakeRecorderSources::CreateSubSequenceForSource(InRootSequence, SubSequenceName, SubSequenceName)
239     Если (TargetSequence)
243       Объявляет — TOptional<int32> RowIndex;
244       Объявляет — const FString SequenceName = FPaths::GetBaseFilename(TargetSequence->GetPathName());
245       Объявляет — UMovieSceneSubTrack* SubsceneTrack = nullptr;
247       Перебор — for (UMovieSceneTrack* Track : InRootSequence->GetMovieScene()->GetTracks())
249         Если (Track->IsA<UMovieSceneSubTrack>())
252           Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
254             Объявляет — UMovieSceneSubSection* SubSection = CastChecked<UMovieSceneSubSection>(Section);
255             Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
258             Если (FPaths::GetBaseFilename(SubSequence->GetPathName()) == SequenceName)
260               Записывает в SubsceneTrack значение CastChecked<UMovieSceneSubTrack>(Track)
261               Вызывает SubsceneTrack->RemoveSection(*Section)
262               Записывает в RowIndex значение Section->GetRowIndex()
263               Выходит из ближайшего цикла или switch — break;
271       Если (!SubsceneTrack)
273         Записывает в SubsceneTrack значение CastChecked<UMovieSceneSubTrack>(InRootSequence->GetMovieScene()->AddTrack(UMovieSceneSubTrack::StaticClass()))
277       Ветка препроцессора — #if WITH_EDITOR
278         Вызывает SubsceneTrack->SetDisplayName(FText::FromString(SubSequenceName))
291       Если (!RowIndex.IsSet())
293         Записывает в RowIndex значение SubsceneTrack->GetMaxRowIndex() + 1
299       Объявляет — FFrameNumber RecordStartTime = FFrameNumber(0);
300       Объявляет — UMovieSceneSubSection* NewSubSection = SubsceneTrack->AddSequence(TargetSequence, RecordStartTime, 0);
302       Вызывает NewSubSection->SetRowIndex(RowIndex.GetValue())
303       Вызывает SubsceneTrack->FixRowIndices()
305       Вызывает Serializer->GetDataRanges([this, Serializer, InFileName, TargetSequence, PlaybackContext, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, Serializer, InFileName, TargetSequence, PlaybackContext, Header, InCompletionCallback]() { const TArray<FManifestSerializedFrame>& InFrames = Serializer->ResultData; if (InFrames.Num() > 0) { for (const FManifestSerializedFrame& SerializedFrame : InFrames) { const FManifestProperty& VisitedFrame = SerializedFrame.Frame; FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart); FilenamePart = FString("/") + VisitedFrame.UObjectName + FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName; LoadRecordedSequencerFile(TargetSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback); } } Serializer->Close(); InCompletionCallback(); }; //callback Serializer->ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
328       Возвращает true
330     Иначе
332       Вызывает Serializer->Close()
335   Иначе
337     Вызывает Serializer->Close()
340 Возвращает false
```

<a id="sym-907876"></a>

## FSerializedRecorder::LoadSubSequenceFile::__anon36c956e10602

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 306 · function

```
FSerializedRecorder::LoadSubSequenceFile::__anon36c956e10602(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 306–327

```
305 Захват лямбды — [this, Serializer, InFileName, TargetSequence, PlaybackContext, Header, InCompletionCallback]
307 Объявляет — auto OnReadComplete = [this, Serializer, InFileName, TargetSequence, PlaybackContext, Header, InCompletionCallback]() { const TArray<FManifestSerializedFrame>& InFrames = Serializer->ResultData; if (InFrames.Num() > 0) { for (const FManifestSerializedFrame& SerializedFrame : InFrames) { const FManifestProperty& VisitedFrame = SerializedFrame.Frame; FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart); FilenamePart = FString("/") + VisitedFrame.UObjectName + FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName; LoadRecordedSequencerFile(TargetSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback); } } Serializer->Close(); InCompletionCallback(); };
326 Вызывает Serializer->ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-907877"></a>

## FSerializedRecorder::LoadSubSequenceFile::__anon36c956e10602::__anon36c956e10702

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 308 · function

```
FSerializedRecorder::LoadSubSequenceFile::__anon36c956e10602::__anon36c956e10702()
```

Лямбда AST · строки 308–325

```
307 Захват лямбды — [this, Serializer, InFileName, TargetSequence, PlaybackContext, Header, InCompletionCallback]
309 Объявляет — const TArray<FManifestSerializedFrame>& InFrames = Serializer->ResultData;
310 Если (InFrames.Num() > 0)
312   Перебор — for (const FManifestSerializedFrame& SerializedFrame : InFrames)
314     Объявляет — const FManifestProperty& VisitedFrame = SerializedFrame.Frame;
316     Объявляет — FString PathPart, FilenamePart, ExtensionPart;
317     Вызывает FPaths::Split(InFileName, PathPart, FilenamePart, ExtensionPart)
318     Записывает в FilenamePart значение FString("/") + VisitedFrame.UObjectName + FString("/") + VisitedFrame.SerializedType.ToString() + FString("_") + VisitedFrame.UObjectName
319     Вызывает LoadRecordedSequencerFile(TargetSequence, PlaybackContext, PathPart + FilenamePart, InCompletionCallback)
322 Вызывает Serializer->Close()
323 Вызывает InCompletionCallback()
```

<a id="sym-907878"></a>

## FSerializedRecorder::LoadPropertyFile

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 343 · function

```
bool FSerializedRecorder::LoadPropertyFile(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FString & InFileName,TFunction<void ()> InCompletionCallback)
```

AST · строки 343–371

```
345 Объявляет — TMovieSceneSerializer<FPropertyFileHeader, FPropertyFileHeader> HeaderSerializer;
346 Объявляет — FPropertyFileHeader Header;
348 Объявляет — FMovieScenePropertyTrackRecorderFactory TrackRecorderFactory;
349 Объявляет — FText Error;
351 Объявляет — bool bFileExists = HeaderSerializer.DoesFileExist(InFileName);
352 Если (bFileExists)
354   Если (HeaderSerializer.OpenForRead(InFileName, Header, Error))
356     Вызывает HeaderSerializer.Close()
357     Объявляет — UMovieScene* InMovieScene = InMovieSceneSequence->GetMovieScene();
358     Объявляет — UMovieSceneTrackRecorder* SectionRecorder = TrackRecorderFactory.CreateTrackRecorderForPropertyEnum(Header.PropertyType, Header.PropertyName);
359     Если (SectionRecorder)
361       Возвращает SectionRecorder->LoadRecordedFile(InFileName, InMovieScene, ActorGuidToActorMap, InCompletionCallback)
363     Возвращает false
365   Иначе
367     Вызывает HeaderSerializer.Close()
370 Возвращает false
```

<a id="sym-907879"></a>

## FSerializedRecorder::SetActorPossesableOrSpawnable

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 373 · function

```
AActor * FSerializedRecorder::SetActorPossesableOrSpawnable(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FActorFileHeader & ActorHeader)
```

AST · строки 373–513

```
376 Объявляет — UMovieScene* MovieScene = InMovieSceneSequence->GetMovieScene();
378 Объявляет — AActor* Actor = nullptr;
379 Объявляет — FGuid PossessableGuid;
381 Если (ActorHeader.bRecordToPossessable)
383   Если (PlaybackContext)
385     Цикл — for (TActorIterator<AActor> ActorItr(PlaybackContext); ActorItr; ++ActorItr)
387       Объявляет — AActor *InActor = *ActorItr;
388       Если (InActor && InActor->GetName() == *ActorHeader.UObjectName)
390         Записывает в Actor значение InActor
391         Выходит из ближайшего цикла или switch — break;
395   Если (Actor)
397     Объявляет — UClass* InitPossessedObjectClass = UClass::TryFindTypeSlow<UClass>(ActorHeader.ClassName);
398     Записывает в PossessableGuid значение MovieScene->AddPossessable(ActorHeader.Label, InitPossessedObjectClass)
399     Вызывает InMovieSceneSequence->BindPossessableObject(PossessableGuid, *Actor, Actor->GetWorld())
402 Иначе
409   Объявляет — UClass* SpawnableClass = UClass::TryFindTypeSlow<UClass>(ActorHeader.ClassName);
410   Объявляет — UObject* NewInstance = NewObject<UObject>(MovieScene, SpawnableClass, FName(*ActorHeader.TemplateName));
412   Записывает в Actor значение CastChecked<AActor>(NewInstance)
413   Если (Actor->GetAttachParentActor() != nullptr)
417     Вызывает Actor->DetachFromActor(FDetachmentTransformRules(FAttachmentTransformRules(EAttachmentRule::KeepRelative, false), false))
421   Ветка препроцессора — #if WITH_EDITOR
422     Вызывает Actor->SetActorLabel(ActorHeader.Label)
426   Ветка препроцессора — #if WITH_EDITOR
427     Записывает в PossessableGuid значение MovieScene->AddPossessable(ActorHeader.Label, SpawnableClass)
428     Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
429     Записывает в CreateBindingParams.bAllowCustomBinding значение true
430     Записывает в CreateBindingParams.bSpawnable значение true
431     Записывает в CreateBindingParams.BindingNameOverride значение ActorHeader.Label
432     Записывает в CreateBindingParams.ReplacementGuid значение PossessableGuid
433     Вызывает FSequencerUtilities::CreateOrReplaceBinding(nullptr, InMovieSceneSequence, Actor, CreateBindingParams)
434     Ветка препроцессора — #else // WITH_EDITOR
436       Записывает в PossessableGuid значение MovieSceneHelpers::TryCreateCustomSpawnableBinding(InMovieSceneSequence, Actor)
439   Если (PossessableGuid.IsValid())
443     Объявляет — TInlineComponentArray<USkeletalMeshComponent*> SkeletalMeshComponents;
444     Вызывает Actor->GetComponents(SkeletalMeshComponents)
445     Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
447       Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
448       Записывает в SkeletalMeshComponent->bEnableUpdateRateOptimizations значение false
449       Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
450       Вызывает SkeletalMeshComponent->SetForcedLOD(1)
455     Если (Actor->IsA(APawn::StaticClass()))
457       Объявляет — APawn* Pawn = CastChecked<APawn>(Actor);
458       Записывает в Pawn->AutoPossessPlayer значение EAutoReceiveInput::Disabled
465     Объявляет — TInlineComponentArray<UMovementComponent*> MovementComponents;
466     Вызывает Actor->GetComponents(MovementComponents)
467     Перебор — for (UMovementComponent* MovementComponent : MovementComponents)
469       Записывает в MovementComponent->bAutoActivate значение false
473 Вызывает ActorGuidToActorMap.Add(PossessableGuid, Actor)
476 Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(PossessableGuid))
478   Если (!Possessable->Tags.Contains(*(ActorHeader.Label)))
480     Вызывает Possessable->Tags.AddUnique(FName(*(ActorHeader.Label)))
482   Вызывает Possessable->SetName(ActorHeader.Label)
486 Если (ActorHeader.FolderName.IsValid())
488   Объявляет — UMovieSceneFolder* FolderToUse = nullptr;
490   Ветка препроцессора — #if WITH_EDITOR
491     Перебор — for (UMovieSceneFolder* Folder : MovieScene->GetRootFolders())
493       Если (Folder->GetFolderName() == ActorHeader.FolderName)
495         Записывает в FolderToUse значение Folder
496         Выходит из ближайшего цикла или switch — break;
501   Если (FolderToUse == nullptr)
503     Записывает в FolderToUse значение NewObject<UMovieSceneFolder>(MovieScene, NAME_None, RF_Transactional)
504     Вызывает FolderToUse->SetFolderName(ActorHeader.FolderName)
505     Ветка препроцессора — #if WITH_EDITOR
506       Вызывает MovieScene->AddRootFolder(FolderToUse)
510   Вызывает FolderToUse->AddChildObjectBinding(PossessableGuid)
512 Возвращает Actor
```

<a id="sym-907880"></a>

## FSerializedRecorder::SetComponentPossessable

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/SerializedRecorder.cpp, строка 515 · function

```
void FSerializedRecorder::SetComponentPossessable(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,AActor * Actor,const FActorFileHeader & ActorHeader,const FActorProperty & ActorProperty)
```

AST · строки 515–538

```
517 Если (Actor)
520   Объявляет — UMovieScene* InMovieScene = InMovieSceneSequence->GetMovieScene();
522   Объявляет — UClass* InitPossessedObjectClass = UClass::TryFindTypeSlow<UClass>(ActorProperty.ClassName);
523   Объявляет — FGuid PossessableGuid = InMovieScene->AddPossessable(ActorProperty.UObjectName, InitPossessedObjectClass);
526   Объявляет — FMovieScenePossessable* ChildPossessablePtr = InMovieScene->FindPossessable(PossessableGuid);
527   Вызывает ChildPossessablePtr->SetParent(PossessableGuid, InMovieScene)
529   Перебор — for (UActorComponent* Component : Actor->GetComponents())
531     Если (Component->GetName() == ActorProperty.UObjectName)
533       Вызывает InMovieSceneSequence->BindPossessableObject(PossessableGuid, *Component, Actor)
534       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-907881"></a>

## UE::TakeRecorder::Private::IsValidPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.cpp, строка 17 · function

```
bool UE::TakeRecorder::Private::IsValidPath(const FString & InPathBase)
```

AST · строки 17–21

```
19 Объявляет — FString TestPath = InPathBase + TEXT("/") + "TestPackage";
20 Возвращает !InPathBase.IsEmpty() && FPackageName::IsValidLongPackageName(TestPath, false)
```

<a id="sym-907882"></a>

## UE::TakeRecorder::Private::SplitPackagePath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.cpp, строка 29 · function

```
TTuple<FString,FString> UE::TakeRecorder::Private::SplitPackagePath(const FString & InPath)
```

AST · строки 29–46

```
31 Объявляет — int32 DelimIndex = InPath.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromStart, 1);
33 Объявляет — FString RightPart;
34 Объявляет — FString LeftPart;
35 Если (DelimIndex != INDEX_NONE)
37   Записывает в RightPart значение InPath.Right(InPath.Len() - DelimIndex)
38   Записывает в LeftPart значение InPath.Left(DelimIndex)
40 Иначе
42   Записывает в LeftPart значение InPath
45 Возвращает {LeftPart, RightPart}
```

<a id="sym-907883"></a>

## UE::TakeRecorder::Private::GetDefaultProjectPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.cpp, строка 48 · function

```
FString UE::TakeRecorder::Private::GetDefaultProjectPath()
```

AST · строки 48–68

```
50 Ветка препроцессора — #if WITH_EDITOR
52   Объявляет — FString AssetPath;
53   Объявляет — const FString DefaultFilesystemDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
54   Если (DefaultFilesystemDirectory.IsEmpty() || !FPackageName::TryConvertFilenameToLongPackageName(DefaultFilesystemDirectory, AssetPath))
56     Возвращает TEXT("/Game")
58   Если (AssetPath.EndsWith(TEXT("/")))
60     Возвращает AssetPath.Left(AssetPath.Len()-1)
62   Возвращает AssetPath
63   Ветка препроцессора — #else // WITH_EDITOR
66     Возвращает FPaths::ProjectContentDir()
```

<a id="sym-907884"></a>

## UE::TakeRecorder::Private::ResolvePathToProject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.cpp, строка 70 · function

```
FString UE::TakeRecorder::Private::ResolvePathToProject(const FString & InPath)
```

AST · строки 70–87

```
72 Объявляет — const FString FixedPathStr = InPath.StartsWith(TEXT("/")) ? InPath : TEXT("/") + InPath;
73 Объявляет — const FString DefaultProjectPath = GetDefaultProjectPath();
75 Объявляет — const FString FullProjectPath = DefaultProjectPath + FixedPathStr;
76 Объявляет — const bool bFullProjectPathExists = FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*FullProjectPath);
78 Объявляет — TTuple<FString, FString> Parts = SplitPackagePath(FixedPathStr);
79 Объявляет — FString PossibleMountPoint = Parts.Get<0>() + TEXT("/");
81 Если (!bFullProjectPathExists && FPackageName::MountPointExists(PossibleMountPoint))
83   Возвращает InPath
86 Возвращает FullProjectPath
```

<a id="sym-907885"></a>

## UE::TakeRecorder::Private::RemoveProjectFromPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.cpp, строка 89 · function

```
FString UE::TakeRecorder::Private::RemoveProjectFromPath(const FString & InPath)
```

AST · строки 89–98

```
91 Объявляет — FString DefaultPath = GetDefaultProjectPath();
92 Если (InPath.StartsWith(TEXT("/Game")) || (!DefaultPath.IsEmpty() && InPath.StartsWith(DefaultPath)))
94   Объявляет — TTuple<FString, FString> Parts = SplitPackagePath(InPath);
95   Возвращает Parts.Get<1>()
97 Возвращает InPath
```

<a id="sym-907886"></a>

## UE::TakeRecorder::Private::IsValidPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.h, строка 10 · prototype

```
bool UE::TakeRecorder::Private::IsValidPath(const FString & InPathBase)
```

[Разбор связанной реализации](symbols-0908.md#sym-907881)

Комментарий исходника

```
Returns if the provided path is valid for the project
```

<a id="sym-907887"></a>

## UE::TakeRecorder::Private::GetDefaultProjectPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.h, строка 13 · prototype

```
FString UE::TakeRecorder::Private::GetDefaultProjectPath()
```

[Разбор связанной реализации](symbols-0908.md#sym-907883)

Комментарий исходника

```
Return the current default project path.
```

<a id="sym-907888"></a>

## UE::TakeRecorder::Private::ResolvePathToProject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.h, строка 16 · prototype

```
FString UE::TakeRecorder::Private::ResolvePathToProject(const FString & InPath)
```

[Разбор связанной реализации](symbols-0908.md#sym-907884)

Комментарий исходника

```
Resolve a path relative to the current project.
```

<a id="sym-907889"></a>

## UE::TakeRecorder::Private::RemoveProjectFromPath

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderDirectoryHelpers.h, строка 19 · prototype

```
FString UE::TakeRecorder::Private::RemoveProjectFromPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0908.md#sym-907885)

Комментарий исходника

```
Remove the /Game or /Project part of the path.
```

<a id="sym-907890"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 55 · prototype

```
IMPLEMENT_MODULE(FTakeRecorderModule,TakeRecorder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-907891"></a>

## ITakeRecorderDropHandler::GetDropHandlers

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 65 · function

```
TArray<ITakeRecorderDropHandler * > ITakeRecorderDropHandler::GetDropHandlers()
```

AST · строки 65–68

```
67 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<ITakeRecorderDropHandler>(ModularFeatureName)
```

<a id="sym-907892"></a>

## FTakeRecorderModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 70 · function

```
void FTakeRecorderModule::StartupModule()
```

AST · строки 70–82

```
72 Вызывает RegisterSettings()
73 Вызывает RegisterSerializedRecorder()
75 Ветка препроцессора — #if WITH_EDITOR
76   Если (GEditor)
78     Вызывает GEditor->OnEditorClose().AddRaw(this, &FTakeRecorderModule::OnEditorClose)
```

<a id="sym-907893"></a>

## FTakeRecorderModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 84 · function

```
void FTakeRecorderModule::ShutdownModule()
```

AST · строки 84–96

```
86 Ветка препроцессора — #if WITH_EDITOR
87   Если (GEditor)
89     Вызывает GEditor->OnEditorClose().RemoveAll(this)
92   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
95 Вызывает UnregisterSerializedRecorder()
```

<a id="sym-907894"></a>

## FTakeRecorderModule::PopulateSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 98 · function

```
void FTakeRecorderModule::PopulateSourcesMenu(TSharedRef<FExtender> InExtender,UTakeRecorderSources * InSources) const
```

Передаёт управление SourcesMenuExtenderEvent.Broadcast с аргументами InExtender, InSources. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает SourcesMenuExtenderEvent.Broadcast(InExtender, InSources)
```

<a id="sym-907895"></a>

## FTakeRecorderModule::GetPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 103 · function

```
UTakePreset * FTakeRecorderModule::GetPendingTake() const
```

AST · строки 103–111

```
105 Если (UE::IsSavingPackage(nullptr) || IsGarbageCollectingAndLockingUObjectHashTables())
107   Вызывает UE_LOGF(LogTakesCore, Verbose, "Cannot call FTakeRecorderModule::GetPendingTake while saving a package or garbage collecting.")
108   Возвращает nullptr
110 Возвращает FindObject<UTakePreset>(nullptr, TEXT("/Temp/TakeRecorder/PendingTake.PendingTake"))
```

<a id="sym-907896"></a>

## FTakeRecorderModule::RegisterExternalObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 113 · function

```
void FTakeRecorderModule::RegisterExternalObject(UObject * InExternalObject)
```

AST · строки 113–117

```
115 Вызывает ExternalObjects.Add(InExternalObject)
116 Вызывает ExternalObjectAddRemoveEvent.Broadcast(InExternalObject, true)
```

<a id="sym-907897"></a>

## FTakeRecorderModule::UnregisterExternalObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 119 · function

```
void FTakeRecorderModule::UnregisterExternalObject(UObject * InExternalObject)
```

AST · строки 119–123

```
121 Вызывает ExternalObjectAddRemoveEvent.Broadcast(InExternalObject, false)
122 Вызывает ExternalObjects.Remove(InExternalObject)
```

<a id="sym-907898"></a>

## FTakeRecorderModule::RegisterSourcesMenuExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 125 · function

```
FDelegateHandle FTakeRecorderModule::RegisterSourcesMenuExtension(const FOnExtendSourcesMenu & InExtension)
```

Возвращает результат SourcesMenuExtenderEvent.Add с аргументами InExtension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает SourcesMenuExtenderEvent.Add(InExtension)
```

<a id="sym-907899"></a>

## FTakeRecorderModule::RegisterSourcesExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 130 · function

```
void FTakeRecorderModule::RegisterSourcesExtension(const FSourceExtensionData & InData)
```

Выполняет присваивание SourceExtensionData из InData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–133

```
132 Записывает в SourceExtensionData значение InData
```

<a id="sym-907900"></a>

## FTakeRecorderModule::UnregisterSourcesExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 135 · function

```
void FTakeRecorderModule::UnregisterSourcesExtension()
```

AST · строки 135–138

```
137 Записывает в SourceExtensionData значение FSourceExtensionData()
```

<a id="sym-907901"></a>

## FTakeRecorderModule::UnregisterSourcesMenuExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 140 · function

```
void FTakeRecorderModule::UnregisterSourcesMenuExtension(FDelegateHandle Handle)
```

Передаёт управление SourcesMenuExtenderEvent.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает SourcesMenuExtenderEvent.Remove(Handle)
```

<a id="sym-907902"></a>

## FTakeRecorderModule::RegisterSettingsObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 145 · function

```
void FTakeRecorderModule::RegisterSettingsObject(UObject * InSettingsObject)
```

AST · строки 145–148

```
147 Вызывает GetMutableDefault<UTakeRecorderProjectSettings>()->AdditionalSettings.Add(InSettingsObject)
```

<a id="sym-907903"></a>

## FTakeRecorderModule::RegisterSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 150 · function

```
void FTakeRecorderModule::RegisterSettings()
```

AST · строки 150–161

```
152 Вызывает RegisterSettingsObject(GetMutableDefault<UMovieSceneTakeSettings>())
153 Вызывает RegisterSettingsObject(GetMutableDefault<UTakePresetSettings>())
155 Вызывает GetMutableDefault<UTakeRecorderUserSettings>()->LoadConfig()
156 Объявляет — const bool bSaveRecordedAssetsOverride = CVarTakeRecorderSaveRecordedAssetsOverride.GetValueOnGameThread() != 0;
157 Если (bSaveRecordedAssetsOverride)
159   Записывает в GetMutableDefault<UTakeRecorderUserSettings>()->Settings.bSaveRecordedAssets значение bSaveRecordedAssetsOverride
```

<a id="sym-907904"></a>

## FTakeRecorderModule::RegisterSerializedRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 163 · function

```
void FTakeRecorderModule::RegisterSerializedRecorder()
```

AST · строки 163–167

```
165 Записывает в SerializedRecorder значение MakeShared<FSerializedRecorder>()
166 Вызывает IModularFeatures::Get().RegisterModularFeature(FSerializedRecorder::ModularFeatureName, SerializedRecorder.Get())
```

<a id="sym-907905"></a>

## FTakeRecorderModule::UnregisterSerializedRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 169 · function

```
void FTakeRecorderModule::UnregisterSerializedRecorder() const
```

AST · строки 169–172

```
171 Вызывает IModularFeatures::Get().UnregisterModularFeature(FSerializedRecorder::ModularFeatureName, SerializedRecorder.Get())
```

<a id="sym-907906"></a>

## FTakeRecorderModule::OnEditorClose

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.cpp, строка 174 · function

```
void FTakeRecorderModule::OnEditorClose()
```

AST · строки 174–180

```
176 Если (UTakeRecorder* ActiveRecorder = UTakeRecorder::GetActiveRecorder())
178   Вызывает ActiveRecorder->Stop()
```

<a id="sym-907907"></a>

## FTakeRecorderModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 22 · prototype

```
void FTakeRecorderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907892)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-907908"></a>

## FTakeRecorderModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 23 · prototype

```
void FTakeRecorderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0908.md#sym-907893)

<a id="sym-907909"></a>

## FTakeRecorderModule::PopulateSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 27 · prototype

```
void FTakeRecorderModule::PopulateSourcesMenu(TSharedRef<FExtender> InExtender,UTakeRecorderSources * InSources) const
```

[Разбор связанной реализации](symbols-0908.md#sym-907894)

Комментарий исходника

```
~ Begin ITakeRecorderModule Interface
```

<a id="sym-907910"></a>

## FTakeRecorderModule::GetPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 28 · prototype

```
UTakePreset * FTakeRecorderModule::GetPendingTake() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907895)

<a id="sym-907911"></a>

## FTakeRecorderModule::GetToolbarExtensionGenerators

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 29 · function

```
FOnGenerateWidgetExtensions & FTakeRecorderModule::GetToolbarExtensionGenerators()
```

Границы Ctags · строки 29–29

```
29 Возвращает ToolbarExtensionGenerators
```

<a id="sym-907912"></a>

## FTakeRecorderModule::GetRecordButtonExtensionGenerators

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 30 · function

```
FOnGenerateWidgetExtensions & FTakeRecorderModule::GetRecordButtonExtensionGenerators()
```

Границы Ctags · строки 30–30

```
30 Возвращает ButtonExtensionGenerators
```

<a id="sym-907913"></a>

## FTakeRecorderModule::GetExternalObjectAddRemoveEventDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 31 · function

```
FOnExternalObjectAddRemoveEvent & FTakeRecorderModule::GetExternalObjectAddRemoveEventDelegate()
```

Границы Ctags · строки 31–31

```
31 Возвращает ExternalObjectAddRemoveEvent
```

<a id="sym-907914"></a>

## FTakeRecorderModule::GetRecordErrorCheckGenerator

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 32 · function

```
FOnRecordErrorCheck & FTakeRecorderModule::GetRecordErrorCheckGenerator()
```

Границы Ctags · строки 32–32

```
32 Возвращает RecordErrorCheck
```

<a id="sym-907915"></a>

## FTakeRecorderModule::GetExternalObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 33 · function

```
TArray<TWeakObjectPtr<>> & FTakeRecorderModule::GetExternalObjects()
```

Границы Ctags · строки 33–33

```
33 Возвращает ExternalObjects
```

<a id="sym-907916"></a>

## FTakeRecorderModule::GetLastLevelSequenceProvider

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 34 · function

```
FLastRecordedLevelSequenceProvider & FTakeRecorderModule::GetLastLevelSequenceProvider()
```

Границы Ctags · строки 34–34

```
34 Возвращает LastLevelSequenceProvider
```

<a id="sym-907917"></a>

## FTakeRecorderModule::GetCanReviewLastRecordedLevelSequenceDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 35 · function

```
FCanReviewLastRecordedLevelSequence & FTakeRecorderModule::GetCanReviewLastRecordedLevelSequenceDelegate()
```

Границы Ctags · строки 35–35

```
35 Возвращает CanReviewLastRecordedSequence
```

<a id="sym-907918"></a>

## FTakeRecorderModule::RegisterExternalObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 36 · prototype

```
void FTakeRecorderModule::RegisterExternalObject(UObject * InExternalObject)
```

[Разбор связанной реализации](symbols-0908.md#sym-907896)

<a id="sym-907919"></a>

## FTakeRecorderModule::UnregisterExternalObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 37 · prototype

```
void FTakeRecorderModule::UnregisterExternalObject(UObject * InExternalObject)
```

[Разбор связанной реализации](symbols-0908.md#sym-907897)

<a id="sym-907920"></a>

## FTakeRecorderModule::OnForceSaveAsPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 38 · function

```
FOnForceSaveAsPreset & FTakeRecorderModule::OnForceSaveAsPreset()
```

Границы Ctags · строки 38–38

```
38 Возвращает ForceSaveAsPresetEvent
```

<a id="sym-907921"></a>

## FTakeRecorderModule::RegisterSourcesMenuExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 39 · prototype

```
FDelegateHandle FTakeRecorderModule::RegisterSourcesMenuExtension(const FOnExtendSourcesMenu & InExtension)
```

[Разбор связанной реализации](symbols-0908.md#sym-907898)

<a id="sym-907922"></a>

## FTakeRecorderModule::RegisterSourcesExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 40 · prototype

```
void FTakeRecorderModule::RegisterSourcesExtension(const FSourceExtensionData & InData)
```

[Разбор связанной реализации](symbols-0908.md#sym-907899)

<a id="sym-907923"></a>

## FTakeRecorderModule::UnregisterSourcesExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 41 · prototype

```
void FTakeRecorderModule::UnregisterSourcesExtension()
```

[Разбор связанной реализации](symbols-0908.md#sym-907900)

<a id="sym-907924"></a>

## FTakeRecorderModule::UnregisterSourcesMenuExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 42 · prototype

```
void FTakeRecorderModule::UnregisterSourcesMenuExtension(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0908.md#sym-907901)

<a id="sym-907925"></a>

## FTakeRecorderModule::RegisterSettingsObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 43 · prototype

```
void FTakeRecorderModule::RegisterSettingsObject(UObject * InSettingsObject)
```

[Разбор связанной реализации](symbols-0908.md#sym-907902)

<a id="sym-907926"></a>

## FTakeRecorderModule::GetSourcesExtensionData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 44 · function

```
FSourceExtensionData & FTakeRecorderModule::GetSourcesExtensionData()
```

Границы Ctags · строки 44–44

```
44 Возвращает SourceExtensionData
```

<a id="sym-907927"></a>

## FTakeRecorderModule::RegisterSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 49 · prototype

```
void FTakeRecorderModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0908.md#sym-907903)

<a id="sym-907928"></a>

## FTakeRecorderModule::RegisterSerializedRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 51 · prototype

```
void FTakeRecorderModule::RegisterSerializedRecorder()
```

[Разбор связанной реализации](symbols-0908.md#sym-907904)

<a id="sym-907929"></a>

## FTakeRecorderModule::UnregisterSerializedRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 52 · prototype

```
void FTakeRecorderModule::UnregisterSerializedRecorder() const
```

[Разбор связанной реализации](symbols-0908.md#sym-907905)

<a id="sym-907930"></a>

## FTakeRecorderModule::OnEditorClose

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 54 · prototype

```
void FTakeRecorderModule::OnEditorClose()
```

[Разбор связанной реализации](symbols-0908.md#sym-907906)

<a id="sym-907931"></a>

## FTakeRecorderModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderModule.h, строка 58 · prototype

```
FTakeRecorderModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnExtendSourcesMenuEvent,TSharedRef<FExtender>,UTakeRecorderSources *)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtendSourcesMenuEvent,TSharedRef<FExtender>,UTakeRecorderSources *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-907932"></a>

## UTakeRecorderNamingTokensData::FindOrAddTokenKeysForField

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderNamingTokensData.cpp, строка 7 · function

```
TArray<FString> & UTakeRecorderNamingTokensData::FindOrAddTokenKeysForField(const FString & InFieldName)
```

Границы Ctags · строки 7–19

```
9 Если (FTakeRecorderNamingTokensFieldMapping* Match = FieldToUndefinedKeys.FindByPredicate([&InFieldName](const FTakeRecorderNamingTokensFieldMapping& Fields) { return Fields.FieldName == InFieldName; }))
14   Возвращает Match->UndefinedKeys
16 Объявляет — FTakeRecorderNamingTokensFieldMapping Data;
17 Записывает в Data.FieldName значение InFieldName
18 Возвращает FieldToUndefinedKeys.Add_GetRef(Data).UndefinedKeys
```

<a id="sym-907933"></a>

## UTakeRecorderNamingTokensData::FindOrAddTokenKeysForField::__anon981316c20102

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderNamingTokensData.cpp, строка 10 · function

```
UTakeRecorderNamingTokensData::FindOrAddTokenKeysForField::__anon981316c20102(const FTakeRecorderNamingTokensFieldMapping& Fields)
```

Лямбда AST · строки 10–12

```
9 Захват лямбды — [&InFieldName]
11 Возвращает Fields.FieldName == InFieldName
```

<a id="sym-907934"></a>

## UTakeRecorderNamingTokensData::IsTokenKeyUndefined

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderNamingTokensData.cpp, строка 21 · function

```
bool UTakeRecorderNamingTokensData::IsTokenKeyUndefined(const FString & InTokenKey) const
```

AST · строки 21–32

```
23 Перебор — for (const FTakeRecorderNamingTokensFieldMapping& TokenFieldMapping : FieldToUndefinedKeys)
25   Если (TokenFieldMapping.UndefinedKeys.Contains(InTokenKey))
27     Возвращает true
31 Возвращает false
```

<a id="sym-907935"></a>

## UTakeRecorderOverlayWidget::UTakeRecorderOverlayWidget

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderOverlayWidget.cpp, строка 7 · function

```
UTakeRecorderOverlayWidget::UTakeRecorderOverlayWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в Recorder значение nullptr
```

<a id="sym-907936"></a>

## UTakeRecorderUserSettings::UTakeRecorderUserSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderSettings.cpp, строка 11 · function

```
UTakeRecorderUserSettings::UTakeRecorderUserSettings()
```

AST · строки 11–23

```
13 Записывает в Settings.bMaximizeViewport значение false
14 Записывает в Settings.CountdownSeconds значение 3.f
15 Записывает в Settings.EngineTimeDilation значение 1.f
16 Записывает в Settings.bRemoveRedundantTracks значение true
17 Записывает в Settings.bSaveRecordedAssets значение true
18 Записывает в Settings.bAutoLock значение true
19 Записывает в Settings.bAutoSerialize значение false
20 Записывает в PresetSaveDir.Path значение TEXT("/Cinematics/Takes/Presets/")
21 Записывает в bIsSequenceOpen значение true
22 Записывает в bShowUserSettingsOnUI значение false
```

<a id="sym-907937"></a>

## UTakeRecorderUserSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderSettings.cpp, строка 26 · function

```
void UTakeRecorderUserSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 26–35

```
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
29 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
31   Вызывает SetPresetSaveDir(PresetSaveDir.Path)
33   Вызывает SaveConfig()
```

<a id="sym-907938"></a>

## UTakeRecorderUserSettings::SetPresetSaveDir

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderSettings.cpp, строка 38 · function

```
void UTakeRecorderUserSettings::SetPresetSaveDir(const FString & InPath)
```

AST · строки 38–41

```
40 Записывает в PresetSaveDir.Path значение UE::TakeRecorder::Private::RemoveProjectFromPath(InPath)
```

<a id="sym-907939"></a>

## UTakeRecorderUserSettings::GetResolvedPresetSaveDir

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderSettings.cpp, строка 43 · function

```
FString UTakeRecorderUserSettings::GetResolvedPresetSaveDir() const
```

Возвращает результат UE::TakeRecorder::Private::ResolvePathToProject с аргументами PresetSaveDir.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает UE::TakeRecorder::Private::ResolvePathToProject(PresetSaveDir.Path)
```

<a id="sym-907940"></a>

## UTakeRecorderProjectSettings::UTakeRecorderProjectSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderSettings.cpp, строка 48 · function

```
UTakeRecorderProjectSettings::UTakeRecorderProjectSettings()
```

AST · строки 48–55

```
50 Записывает в Settings.RootTakeSaveDir.Path значение TEXT("/Cinematics/Takes")
51 Записывает в Settings.TakeSaveDir значение TEXT("Takes_{year}{month}{day}/{slate}_{take}")
52 Записывает в Settings.DefaultSlate значение TEXT("Scene_1")
53 Записывает в Settings.bRecordSourcesIntoSubSequences значение true
54 Записывает в Settings.bRecordToPossessable значение false
```

<a id="sym-907941"></a>

## UTakeRecorderProjectSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Private/TakeRecorderSettings.cpp, строка 58 · function

```
void UTakeRecorderProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–68

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
61 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
63   Записывает в Settings.RootTakeSaveDir.Path значение UE::TakeRecorder::Private::RemoveProjectFromPath(Settings.RootTakeSaveDir.Path)
66   Вызывает SaveConfig()
```

<a id="sym-907942"></a>

## ITakeRecorderDropHandler::GetDropHandlers

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderDropHandler.h, строка 22 · prototype

```
TArray<ITakeRecorderDropHandler * > ITakeRecorderDropHandler::GetDropHandlers()
```

[Разбор связанной реализации](symbols-0908.md#sym-907891)

Комментарий исходника

```
Get all the currently registered drop handlers
```

<a id="sym-907943"></a>

## ITakeRecorderDropHandler::~ITakeRecorderDropHandler

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderDropHandler.h, строка 26 · prototype

```
ITakeRecorderDropHandler::~ITakeRecorderDropHandler()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-907944"></a>

## ITakeRecorderDropHandler::HandleOperation

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderDropHandler.h, строка 35 · prototype

```
void ITakeRecorderDropHandler::HandleOperation(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907945"></a>

## ITakeRecorderDropHandler::CanHandleOperation

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderDropHandler.h, строка 44 · prototype

```
bool ITakeRecorderDropHandler::CanHandleOperation(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907946"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnExtendSourcesMenu,TSharedRef<FExtender>,UTakeRecorderSources *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendSourcesMenu,TSharedRef<FExtender>,UTakeRecorderSources *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-907947"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnRecordErrorCheck,FText &)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecordErrorCheck,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-907948"></a>

## DECLARE_DELEGATE

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 38 · prototype

```
DECLARE_DELEGATE(FOnForceSaveAsPreset)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnForceSaveAsPreset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-907949"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 44 · prototype

```
DECLARE_DELEGATE_OneParam(FLastRecordedLevelSequenceProvider,ULevelSequence *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FLastRecordedLevelSequenceProvider,ULevelSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-907950"></a>

## DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 49 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanReviewLastRecordedLevelSequence)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanReviewLastRecordedLevelSequence). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-907951"></a>

## ITakeRecorderModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 61 · prototype

```
ITakeRecorderModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnExternalObjectAddRemoveEvent,UObject *,bool)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalObjectAddRemoveEvent,UObject *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-907952"></a>

## ITakeRecorderModule::FSourceExtensionData::DECLARE_DELEGATE_FourParams

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 69 · prototype

```
ITakeRecorderModule::FSourceExtensionData::DECLARE_DELEGATE_FourParams(FAddActorSource,UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRecord,bool bReduceKeys,bool bShowProgress)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FAddActorSource,UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRecord,bool bReduceKeys,bool bShowProgress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-907953"></a>

## ITakeRecorderModule::FSourceExtensionData::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 74 · prototype

```
ITakeRecorderModule::FSourceExtensionData::DECLARE_DELEGATE_TwoParams(FRemoveActorSource,UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRemove)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FRemoveActorSource,UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRemove). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-907954"></a>

## ITakeRecorderModule::FSourceExtensionData::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 79 · prototype

```
ITakeRecorderModule::FSourceExtensionData::DECLARE_DELEGATE_RetVal_OneParam(AActor *,FGetSourceActor,UTakeRecorderSource * Source)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (AActor *,FGetSourceActor,UTakeRecorderSource * Source). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-907955"></a>

## ITakeRecorderModule::Get

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 106 · function

```
ITakeRecorderModule & ITakeRecorderModule::Get()
```

Границы Ctags · строки 106–109

```
108 Возвращает FModuleManager::LoadModuleChecked<ITakeRecorderModule>("TakeRecorder")
```

<a id="sym-907956"></a>

## ITakeRecorderModule::IsAvailable

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 111 · function

```
bool ITakeRecorderModule::IsAvailable()
```

AST · строки 111–114

```
113 Возвращает FModuleManager::Get().IsModuleLoaded( "TakeRecorder" )
```

<a id="sym-907957"></a>

## ITakeRecorderModule::PopulateSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 116 · prototype

```
void ITakeRecorderModule::PopulateSourcesMenu(TSharedRef<FExtender> InExtender,UTakeRecorderSources * InSources) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907958"></a>

## ITakeRecorderModule::GetPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 119 · prototype

```
UTakePreset * ITakeRecorderModule::GetPendingTake() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907959"></a>

## ITakeRecorderModule::RegisterSourcesMenuExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 124 · prototype

```
FDelegateHandle ITakeRecorderModule::RegisterSourcesMenuExtension(const FOnExtendSourcesMenu & InExtension)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907960"></a>

## ITakeRecorderModule::RegisterSourcesExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 129 · prototype

```
void ITakeRecorderModule::RegisterSourcesExtension(const FSourceExtensionData & InData)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907961"></a>

## ITakeRecorderModule::UnregisterSourcesExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 134 · prototype

```
void ITakeRecorderModule::UnregisterSourcesExtension()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907962"></a>

## ITakeRecorderModule::OnForceSaveAsPreset

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 139 · prototype

```
FOnForceSaveAsPreset & ITakeRecorderModule::OnForceSaveAsPreset()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907963"></a>

## ITakeRecorderModule::GetLastLevelSequenceProvider

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 144 · prototype

```
FLastRecordedLevelSequenceProvider & ITakeRecorderModule::GetLastLevelSequenceProvider()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907964"></a>

## ITakeRecorderModule::GetCanReviewLastRecordedLevelSequenceDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 149 · prototype

```
FCanReviewLastRecordedLevelSequence & ITakeRecorderModule::GetCanReviewLastRecordedLevelSequenceDelegate()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907965"></a>

## ITakeRecorderModule::UnregisterSourcesMenuExtension

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 154 · prototype

```
void ITakeRecorderModule::UnregisterSourcesMenuExtension(FDelegateHandle Handle)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907966"></a>

## ITakeRecorderModule::RegisterSettingsObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 160 · prototype

```
void ITakeRecorderModule::RegisterSettingsObject(UObject * InSettingsObject)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907967"></a>

## ITakeRecorderModule::RegisterExternalObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 166 · prototype

```
void ITakeRecorderModule::RegisterExternalObject(UObject * InExternalObject)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907968"></a>

## ITakeRecorderModule::UnregisterExternalObject

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 171 · prototype

```
void ITakeRecorderModule::UnregisterExternalObject(UObject * InExternalObject)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907969"></a>

## ITakeRecorderModule::GetToolbarExtensionGenerators

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 177 · prototype

```
FOnGenerateWidgetExtensions & ITakeRecorderModule::GetToolbarExtensionGenerators()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907970"></a>

## ITakeRecorderModule::GetRecordButtonExtensionGenerators

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 183 · prototype

```
FOnGenerateWidgetExtensions & ITakeRecorderModule::GetRecordButtonExtensionGenerators()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907971"></a>

## ITakeRecorderModule::GetRecordErrorCheckGenerator

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 188 · prototype

```
FOnRecordErrorCheck & ITakeRecorderModule::GetRecordErrorCheckGenerator()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907972"></a>

## ITakeRecorderModule::GetExternalObjectAddRemoveEventDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 193 · prototype

```
FOnExternalObjectAddRemoveEvent & ITakeRecorderModule::GetExternalObjectAddRemoveEventDelegate()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907973"></a>

## ITakeRecorderModule::GetExternalObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 198 · prototype

```
TArray<TWeakObjectPtr<>> & ITakeRecorderModule::GetExternalObjects()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907974"></a>

## ITakeRecorderModule::GetSourcesExtensionData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderModule.h, строка 200 · prototype

```
FSourceExtensionData & ITakeRecorderModule::GetSourcesExtensionData()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907975"></a>

## ITakeRecorderTabContent::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 27 · function

```
ITakeRecorderTabContent::SLATE_BEGIN_ARGS(ITakeRecorderTabContent)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-907976"></a>

## ITakeRecorderTabContent::~ITakeRecorderTabContent

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 30 · prototype

```
SLATE_END_ARGS () ITakeRecorderTabContent::~ITakeRecorderTabContent()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-907977"></a>

## ITakeRecorderTabContent::GetTitle

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 33 · prototype

```
FText ITakeRecorderTabContent::GetTitle() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907978"></a>

## ITakeRecorderTabContent::GetIcon

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 36 · prototype

```
const FSlateBrush * ITakeRecorderTabContent::GetIcon() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907979"></a>

## ITakeRecorderTabContent::GetMode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 42 · prototype

```
TOptional<ETakeRecorderPanelMode> ITakeRecorderTabContent::GetMode() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907980"></a>

## ITakeRecorderTabContent::SetupForRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 48 · prototype

```
void ITakeRecorderTabContent::SetupForRecording(ULevelSequence * LevelSequenceAsset)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907981"></a>

## ITakeRecorderTabContent::SetupForRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 55 · prototype

```
void ITakeRecorderTabContent::SetupForRecording(UTakePreset * BasePreset)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907982"></a>

## ITakeRecorderTabContent::SetupForRecordingInto

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 62 · prototype

```
void ITakeRecorderTabContent::SetupForRecordingInto(ULevelSequence * LevelSequenceAsset)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907983"></a>

## ITakeRecorderTabContent::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 67 · prototype

```
void ITakeRecorderTabContent::SetupForEditing(UTakePreset * Preset)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907984"></a>

## ITakeRecorderTabContent::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 74 · prototype

```
void ITakeRecorderTabContent::SetupForEditing(TSharedPtr<FTakePresetToolkit> InToolkit)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907985"></a>

## ITakeRecorderTabContent::SetupForViewing

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 81 · prototype

```
void ITakeRecorderTabContent::SetupForViewing(ULevelSequence * LevelSequence)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907986"></a>

## ITakeRecorderTabContent::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 87 · prototype

```
ULevelSequence * ITakeRecorderTabContent::GetLevelSequence() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907987"></a>

## ITakeRecorderTabContent::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 93 · prototype

```
ULevelSequence * ITakeRecorderTabContent::GetLastRecordedLevelSequence() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907988"></a>

## ITakeRecorderTabContent::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 100 · prototype

```
UTakeMetaData * ITakeRecorderTabContent::GetTakeMetaData() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907989"></a>

## ITakeRecorderTabContent::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 106 · prototype

```
FFrameRate ITakeRecorderTabContent::GetFrameRate() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907990"></a>

## ITakeRecorderTabContent::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 112 · prototype

```
void ITakeRecorderTabContent::SetFrameRate(FFrameRate InFrameRate)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907991"></a>

## ITakeRecorderTabContent::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 118 · prototype

```
void ITakeRecorderTabContent::SetFrameRateFromTimecode(bool bInFromTimecode)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907992"></a>

## ITakeRecorderTabContent::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 124 · prototype

```
UTakeRecorderSources * ITakeRecorderTabContent::GetSources() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907993"></a>

## ITakeRecorderTabContent::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 131 · prototype

```
void ITakeRecorderTabContent::StartRecording() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907994"></a>

## ITakeRecorderTabContent::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 137 · prototype

```
void ITakeRecorderTabContent::StopRecording() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907995"></a>

## ITakeRecorderTabContent::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 143 · prototype

```
void ITakeRecorderTabContent::ClearPendingTake()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907996"></a>

## ITakeRecorderTabContent::CanStartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 150 · prototype

```
bool ITakeRecorderTabContent::CanStartRecording(FText & ErrorText) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907997"></a>

## ITakeRecorderTabContent::GetTakeRecorderPanel

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/ITakeRecorderTabContent.h, строка 153 · prototype

```
const TWeakPtr<STakeRecorderPanel> & ITakeRecorderTabContent::GetTakeRecorderPanel() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907998"></a>

## ITakeRecorderSubsystemInterface::SetTargetSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/Recorder/ITakeRecorderSubsystemInterface.h, строка 29 · prototype

```
void ITakeRecorderSubsystemInterface::SetTargetSequence(const FTakeRecorderSequenceParameters & InData=FTakeRecorderSequenceParameters ())
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-907999"></a>

## ITakeRecorderSubsystemInterface::SetRecordIntoLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/Recorder/ITakeRecorderSubsystemInterface.h, строка 30 · prototype

```
void ITakeRecorderSubsystemInterface::SetRecordIntoLevelSequence(ULevelSequence * LevelSequence)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-908000"></a>

## ITakeRecorderSubsystemInterface::CanReviewLastRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorder/Public/Recorder/ITakeRecorderSubsystemInterface.h, строка 31 · prototype

```
bool ITakeRecorderSubsystemInterface::CanReviewLastRecording() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

